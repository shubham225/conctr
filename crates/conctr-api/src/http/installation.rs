use conctr_auth::{AuthError, WorkspaceAuth, local_accounts::LocalAccounts};
use conctr_config::WorkspaceConfig;
use std::sync::Arc;

#[derive(Clone, Default)]
pub(super) struct Installation {
    auth: Option<Arc<WorkspaceAuth>>,
    pub(super) workspaces: Option<conctr_storage::SqlWorkspaces>,
    pub(super) credentials: Option<Arc<conctr_storage::SqlCredentials>>,
    pub(super) public_origin: Option<String>,
}

impl Installation {
    pub(super) fn open(settings: &WorkspaceConfig) -> Result<Self, String> {
        let directory = LocalAccounts::handoff_directory()
            .map_err(|_| "Cannot resolve the private password handoff directory")?;
        let database = conctr_storage::Database::connect(settings.database_url())
            .map_err(|err| err.to_string())?;
        let store = conctr_storage::SqlAccounts::new(database.clone());
        let credential_key = directory.join("credentials.key");
        let accounts = LocalAccounts::with_store(directory, Box::new(store))
            .map_err(|_| "Cannot prepare workspace accounts or the first-login invitation")?;
        let auth = WorkspaceAuth::new(accounts);
        if let Some(path) = auth.initialize()? {
            // The operator needs this prompt even when informational logging is disabled.
            eprintln!(
                "Conctr first login — username admin. Read the temporary password from {}",
                path.display()
            );
        }
        let credentials = conctr_storage::SqlCredentials::open(database.clone(), &credential_key)
            .map_err(|_| "Cannot open the credential store. Verify the private credentials.key file and database access.")?;
        Ok(Self {
            auth: Some(Arc::new(auth)),
            workspaces: Some(conctr_storage::SqlWorkspaces::new(database)),
            credentials: Some(Arc::new(credentials)),
            public_origin: settings.public_origin.clone(),
        })
    }

    pub(super) fn auth(&self) -> Result<&Arc<WorkspaceAuth>, AuthError> {
        self.auth.as_ref().ok_or(AuthError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use conctr_auth::{Account, AccountStore, PasswordLogin, Role, local_accounts::SetupError};
    use std::io;
    use tower::ServiceExt;

    struct TestStore(Option<Account>);

    impl AccountStore for TestStore {
        fn provisioned(&self) -> io::Result<bool> {
            Ok(self.0.is_some())
        }

        fn load(&self) -> io::Result<Vec<Account>> {
            Ok(vec![
                self.0
                    .clone()
                    .expect("pending workspace must not load accounts"),
            ])
        }

        fn create_first(&self, _: &Account) -> Result<(), SetupError> {
            Err(SetupError::Denied)
        }

        fn replace_hash(&self, _: &Account, _: &str) -> Result<(), SetupError> {
            Err(SetupError::Denied)
        }
    }

    #[tokio::test]
    async fn activity_renews_the_cookie_and_logout_revokes_the_session() {
        let directory = tempfile::tempdir().unwrap();
        let password = "workspace test password";
        let account = Account::new("operator".into(), Role::Member, password).unwrap();
        let store = TestStore(Some(account));
        let accounts = LocalAccounts::with_store(directory.path().into(), Box::new(store)).unwrap();
        let auth = WorkspaceAuth::new(accounts);
        let PasswordLogin::Session(token) = auth.login("operator", password).unwrap() else {
            panic!("a provisioned account must receive a session");
        };
        let original_cookie = format!("__Host-conctr-session={token}");
        let router = super::super::routes(Installation {
            auth: Some(Arc::new(auth)),
            workspaces: None,
            credentials: None,
            public_origin: None,
        });
        let request = |path, cookie: &str| {
            Request::post(crate::api_path(path))
                .header("x-request-client", "conctr")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap()
        };
        let forbidden = router
            .clone()
            .oneshot(
                Request::get(crate::api_path(
                    "/workspaces/00000000-0000-4000-8000-000000000001/credentials",
                ))
                .header("x-request-client", "conctr")
                .header(header::COOKIE, &original_cookie)
                .body(Body::empty())
                .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(forbidden.status(), StatusCode::SERVICE_UNAVAILABLE);
        let renewed = router
            .clone()
            .oneshot(request("/auth/session/renew", &original_cookie))
            .await
            .unwrap();
        assert_eq!(renewed.status(), StatusCode::OK);
        let header = renewed.headers()[header::SET_COOKIE].to_str().unwrap();
        assert!(header.contains("Max-Age=900"));
        let cookie = header.split(';').next().unwrap().to_owned();
        let body = to_bytes(renewed.into_body(), 1024).await.unwrap();
        let data: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(data["data"]["username"], "operator");
        assert_eq!(data["data"]["remaining_seconds"], 900);

        let logout = router
            .clone()
            .oneshot(request("/auth/logout", &original_cookie))
            .await
            .unwrap();
        assert_eq!(logout.status(), StatusCode::NO_CONTENT);
        let revoked = router
            .oneshot(request("/auth/session/renew", &cookie))
            .await
            .unwrap();
        assert_eq!(revoked.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn pending_workspace_accepts_session_lookup_and_logout_with_stale_cookie() {
        let directory = tempfile::tempdir().unwrap();
        let accounts =
            LocalAccounts::with_store(directory.path().into(), Box::new(TestStore(None))).unwrap();
        let router = super::super::routes(Installation {
            auth: Some(Arc::new(WorkspaceAuth::new(accounts))),
            workspaces: None,
            credentials: None,
            public_origin: None,
        });
        let request = |path| {
            Request::post(crate::api_path(path))
                .header("x-request-client", "conctr")
                .header(header::COOKIE, "__Host-conctr-session=previous-process")
                .body(Body::empty())
                .unwrap()
        };
        let session = router
            .clone()
            .oneshot(request("/auth/session"))
            .await
            .unwrap();
        assert_eq!(session.status(), StatusCode::OK);
        let body = to_bytes(session.into_body(), 1024).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            serde_json::json!({"data":null})
        );

        let logout = router.oneshot(request("/auth/logout")).await.unwrap();
        assert_eq!(logout.status(), StatusCode::NO_CONTENT);
        assert!(
            logout.headers()[header::SET_COOKIE]
                .to_str()
                .unwrap()
                .contains("Max-Age=0")
        );
    }
}

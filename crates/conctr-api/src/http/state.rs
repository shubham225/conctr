use conctr_auth::{AuthError, WorkspaceAuth, account_provisioner::AccountProvisioner};
use conctr_config::WorkspaceConfig;
use conctr_storage::{Database, SqlAccounts};
use std::{path::Path, sync::Arc};

use crate::http::{Kind, Problem};

#[derive(Clone, Default)]
pub(super) struct ConctrState {
    auth: Option<Arc<WorkspaceAuth>>,
    pub(super) storage: Option<Storage>,
    pub(super) public_origin: Option<String>,
}

#[derive(Clone)]
pub(super) struct Storage {
    pub(super) workspaces: conctr_storage::WorkspacesRepository,
    pub(super) credentials: Arc<conctr_storage::CredentialsRepository>,
}

impl Storage {
    fn open(database: Database, key_path: &Path) -> Result<Self, String> {
        let credentials = conctr_storage::CredentialsRepository::open(database.clone(), key_path)
            .map_err(|e| format!("Cannot open the credential store. Verify the private credentials.key file and database access: {e}"))?;
        Ok(Self {
            workspaces: conctr_storage::WorkspacesRepository::new(database),
            credentials: Arc::new(credentials),
        })
    }
}

impl ConctrState {
    pub(super) fn open(settings: &WorkspaceConfig) -> Result<Self, String> {
        let directory = AccountProvisioner::handoff_directory()
            .map_err(|_| "Cannot resolve the private password handoff directory")?;
        let database = Database::connect(settings.database_url()).map_err(|err| err.to_string())?;
        let store = SqlAccounts::new(database.clone());
        let credential_key = directory.join("credentials.key");
        let accounts = AccountProvisioner::with_store(directory, Box::new(store))
            .map_err(|_| "Cannot prepare workspace accounts or the first-login invitation")?;
        let auth = WorkspaceAuth::new(accounts);
        if let Some(path) = auth.initialize()? {
            // The operator needs this prompt even when informational logging is disabled.
            eprintln!(
                "Conctr first login — username admin. Read the temporary password from {}",
                path.display()
            );
        }

        let storage = Storage::open(database.clone(), &credential_key)?;

        Ok(Self {
            auth: Some(Arc::new(auth)),
            storage: Some(storage),
            public_origin: settings.public_origin.clone(),
        })
    }

    pub(super) fn auth(&self) -> Result<&Arc<WorkspaceAuth>, AuthError> {
        self.auth.as_ref().ok_or(AuthError::Unavailable)
    }

    pub(super) fn storage(&self) -> Result<&Storage, Problem> {
        self.storage
            .as_ref()
            .ok_or_else(|| Problem::new(Kind::Unavailable, "Storage is unavailable."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use conctr_auth::{
        Account, AccountStore, PasswordLogin, Role, account_provisioner::SetupError,
    };
    use std::{collections::HashMap, io, sync::Mutex};
    use tower::ServiceExt;

    struct TestStore(Option<Account>, Mutex<HashMap<String, u64>>);

    impl AccountStore for TestStore {
        fn provisioned(&self) -> io::Result<bool> {
            Ok(self.0.is_some())
        }

        fn find_by_username(&self, username: &str) -> io::Result<Option<Account>> {
            Ok(self
                .0
                .clone()
                .filter(|account| account.username == username))
        }

        fn create_session(&self, jti: &str, _: &Account, expires: u64) -> io::Result<bool> {
            self.1.lock().unwrap().insert(jti.into(), expires);
            Ok(true)
        }

        fn find_session(
            &self,
            jti: &str,
            account_id: &str,
            now: u64,
        ) -> io::Result<Option<(Account, u64)>> {
            let expires = self.1.lock().unwrap().get(jti).copied();
            Ok(self
                .0
                .clone()
                .filter(|account| account.id == account_id)
                .zip(expires.filter(|expires| *expires > now)))
        }

        fn renew_session(&self, jti: &str, expires: u64, now: u64) -> io::Result<bool> {
            let mut sessions = self.1.lock().unwrap();
            let Some(current) = sessions.get_mut(jti).filter(|current| **current > now) else {
                return Ok(false);
            };
            *current = (*current).max(expires);
            Ok(true)
        }

        fn delete_session(&self, jti: &str) -> io::Result<()> {
            self.1.lock().unwrap().remove(jti);
            Ok(())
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
        let account = Account::new(
            "operator".into(),
            Role::Member,
            password,
            None,
            "Operator".into(),
        )
        .unwrap();
        let store = TestStore(Some(account), Mutex::default());
        let accounts =
            AccountProvisioner::with_store(directory.path().into(), Box::new(store)).unwrap();
        let auth = WorkspaceAuth::new(accounts);
        let PasswordLogin::Session(token) = auth.login("operator", password).unwrap() else {
            panic!("a provisioned account must receive a session");
        };
        let original_cookie = format!("__Host-conctr-session={token}");
        let router = super::super::routes(ConctrState {
            auth: Some(Arc::new(auth)),
            storage: None,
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
        let accounts = AccountProvisioner::with_store(
            directory.path().into(),
            Box::new(TestStore(None, Mutex::default())),
        )
        .unwrap();
        let router = super::super::routes(ConctrState {
            auth: Some(Arc::new(WorkspaceAuth::new(accounts))),
            storage: None,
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

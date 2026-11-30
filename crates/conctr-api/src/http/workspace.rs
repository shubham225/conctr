use super::Problem;
use conctr_auth::{AuthError, WorkspaceAuth, local_accounts::LocalAccounts};
use conctr_config::WorkspaceConfig;
use std::sync::Arc;

#[derive(Clone, Default)]
pub(super) struct Workspace {
    auth: Option<Arc<WorkspaceAuth>>,
    pub(super) public_origin: Option<String>,
}

impl Workspace {
    pub(super) fn open(settings: &WorkspaceConfig) -> Result<Self, String> {
        let directory = LocalAccounts::handoff_directory()
            .map_err(|_| "Cannot resolve the private password handoff directory")?;
        let database = conctr_storage::Database::connect(settings.database_url())
            .map_err(|err| err.to_string())?;
        let store = conctr_storage::SqlAccounts::new(database);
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
        Ok(Self {
            auth: Some(Arc::new(auth)),
            public_origin: settings.public_origin.clone(),
        })
    }

    pub(super) fn auth(&self) -> Result<&Arc<WorkspaceAuth>, Problem> {
        self.auth
            .as_ref()
            .ok_or_else(|| AuthError::Unavailable.into())
    }
}

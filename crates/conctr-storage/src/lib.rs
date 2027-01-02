//! Database connection and persistence repositories for the Conctr server.
mod accounts;
mod database;

pub use accounts::SqlAccounts;
pub use database::Database;

mod credentials;
pub use credentials::{CatalogRow, CredentialsRepository, ShareRow};

mod workspaces;
pub use workspaces::{UserRow, WorkspaceAccess, WorkspacesRepository};

/// Audit timestamp in Unix seconds, taken from the application clock.
pub(crate) fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

//! SQLx gives each test its own database on the PostgreSQL test server.
use conctr_auth::{AuthError, PasswordLogin, WorkspaceAuth, local_accounts::LocalAccounts};
use conctr_storage::{Database, SqlAccounts};
use sqlx::{ConnectOptions, MySqlPool, PgPool};
use std::{fs, path::Path};

fn workspace(url: &str, directory: &Path) -> WorkspaceAuth {
    let store = SqlAccounts::new(Database::connect(url).unwrap());
    WorkspaceAuth::new(LocalAccounts::with_store(directory.into(), Box::new(store)).unwrap())
}

#[sqlx::test(migrations = false)]
#[ignore = "requires DATABASE_URL for a disposable PostgreSQL instance"]
async fn postgres_first_login_recovery_and_restart(pool: PgPool) {
    first_login_recovery_and_restart(pool.connect_options().to_url_lossy().as_str())
}

#[sqlx::test(migrations = false)]
#[ignore = "requires DATABASE_URL for a disposable MariaDB instance"]
async fn mariadb_first_login_recovery_and_restart(pool: MySqlPool) {
    first_login_recovery_and_restart(pool.connect_options().to_url_lossy().as_str())
}

fn first_login_recovery_and_restart(url: &str) {
    let dir = tempfile::tempdir().unwrap();
    let auth = workspace(url, dir.path());
    let setup = fs::read_to_string(auth.initialize().unwrap().unwrap()).unwrap();
    let old = "original test password";
    let new = "different test password";
    let session = auth.first_password(&setup, old).unwrap();
    assert!(auth.first_password(&setup, new).is_err());
    auth.request_recovery("admin").unwrap();
    let handoff = fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let data: serde_json::Value = serde_json::from_slice(&fs::read(handoff).unwrap()).unwrap();
    auth.set_password("admin", data["temporary_password"].as_str().unwrap(), new)
        .unwrap();
    assert!(
        auth.session_authority()
            .unwrap()
            .principal(&session)
            .is_err()
    );
    drop(auth);
    let restarted = workspace(url, dir.path());
    assert!(restarted.initialize().unwrap().is_none());
    assert!(matches!(
        restarted.login("admin", old),
        Err(AuthError::InvalidCredentials)
    ));
    assert!(matches!(
        restarted.login("admin", new),
        Ok(PasswordLogin::Session(_))
    ));
}

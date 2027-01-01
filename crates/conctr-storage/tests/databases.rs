//! SQLx gives each test its own database on the PostgreSQL test server.
use conctr_auth::{
    AuthError, PasswordLogin, WorkspaceAuth, account_provisioner::AccountProvisioner,
};
use conctr_storage::{Database, SqlAccounts};
use sqlx::{ConnectOptions, PgPool};
use std::{fs, path::Path};

fn workspace(url: &str, directory: &Path) -> WorkspaceAuth {
    let store = SqlAccounts::new(Database::connect(url).unwrap());
    WorkspaceAuth::new(AccountProvisioner::with_store(directory.into(), Box::new(store)).unwrap())
}

#[sqlx::test(migrations = false)]
#[ignore = "requires DATABASE_URL for a disposable PostgreSQL instance"]
async fn postgres_first_login_recovery_and_restart(pool: PgPool) {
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
    drop(auth);
    let auth = workspace(url, dir.path());
    assert!(auth.session_principal(&session).is_ok());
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
    assert!(matches!(
        auth.session_principal(&session),
        Err(AuthError::InvalidSession)
    ));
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

#[sqlx::test(migrations = false)]
#[ignore = "requires DATABASE_URL for a disposable PostgreSQL instance"]
async fn postgres_credentials_are_encrypted_and_resolvable(pool: PgPool) {
    use conctr_core::CredentialMaterial;
    use conctr_storage::{CredentialsRepository, WorkspacesRepository};

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("credentials.key");
    let db = Database::connect(pool.connect_options().to_url_lossy().as_str()).unwrap();
    let auth = workspace(
        pool.connect_options().to_url_lossy().as_str(),
        directory.path(),
    );
    let invitation = fs::read_to_string(auth.initialize().unwrap().unwrap()).unwrap();
    let session = auth
        .first_password(&invitation, "test administrator password")
        .unwrap();
    let actor = auth.session_principal(&session).unwrap().account_id;
    let spaces = WorkspacesRepository::new(db.clone());
    let source = spaces
        .create(
            &actor,
            "ERP-CRM",
            "",
            false,
            conctr_core::WorkspaceColor::Indigo,
        )
        .await
        .unwrap()
        .0
        .into();
    let consumer = spaces
        .create(
            &actor,
            "ERP-SYSX",
            "",
            false,
            conctr_core::WorkspaceColor::Teal,
        )
        .await
        .unwrap()
        .0
        .into();
    let repository = CredentialsRepository::open(db.clone(), &path).unwrap();
    let material = CredentialMaterial::Bearer {
        token: String::from("test-token-value").into(),
    };
    let entry = repository
        .create(source, "Invoice target", "", "", &material)
        .await
        .unwrap();
    let ciphertext: Vec<u8> =
        sqlx::query_scalar("SELECT sealed_material FROM conctr_credentials WHERE id = $1")
            .bind(uuid::Uuid::from(entry.id))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        !ciphertext
            .windows(b"test-token-value".len())
            .any(|bytes| bytes == b"test-token-value")
    );
    drop(repository);

    assert!(CredentialsRepository::open(db.clone(), &directory.path().join("wrong.key")).is_err());
    let repository = CredentialsRepository::open(db, &path).unwrap();
    assert!(
        repository
            .material(consumer, source, entry.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        repository
            .grant_use(source, entry.id, consumer, &actor)
            .await
            .unwrap()
    );
    assert!(!repository.delete(consumer, entry.id).await.unwrap());
    let CredentialMaterial::Bearer { token } = repository
        .material(consumer, source, entry.id)
        .await
        .unwrap()
        .unwrap()
    else {
        panic!("unexpected method");
    };
    assert_eq!(token.expose(), "test-token-value");
    repository
        .revoke_use(source, entry.id, consumer)
        .await
        .unwrap();
    assert!(
        repository
            .material(source, source, entry.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(repository.delete(source, entry.id).await.unwrap());
    assert!(
        repository
            .material(consumer, source, entry.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrations = false)]
#[ignore = "requires DATABASE_URL for a disposable PostgreSQL instance"]
async fn postgres_profile_and_active_state_persist(pool: PgPool) {
    profile_and_active_state(pool.connect_options().to_url_lossy().as_str())
}

fn profile_and_active_state(url: &str) {
    let dir = tempfile::tempdir().unwrap();
    let auth = workspace(url, dir.path());
    let setup = fs::read_to_string(auth.initialize().unwrap().unwrap()).unwrap();
    let password = "original test password";
    let admin = auth.first_password(&setup, password).unwrap();

    let id = auth
        .create_member(&admin, "ravi".into(), password, None, "Ravi K".into())
        .unwrap();
    let Ok(PasswordLogin::Session(member)) = auth.login("ravi", password) else {
        panic!("member cannot sign in");
    };
    auth.update_profile(&member, "Ravi", Some("https://example.test/a.svg"))
        .unwrap();
    let principal = auth.session_principal(&member).unwrap();
    assert_eq!(principal.display_name, "Ravi");
    assert_eq!(
        principal.avatar_url.as_deref(),
        Some("https://example.test/a.svg")
    );

    assert!(auth.set_active(&member, &id, false).is_err());
    auth.set_active(&admin, &id, false).unwrap();
    assert!(auth.session_principal(&member).is_err());
    assert!(auth.login("ravi", password).is_err());
    auth.set_active(&admin, &id, true).unwrap();
    assert!(auth.login("ravi", password).is_ok());
}

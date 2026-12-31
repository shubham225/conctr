use crate::{
    AuthError, Authority, Principal, Role,
    local_accounts::{LocalAccounts, SetupError},
};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock, RwLock, RwLockReadGuard},
};

/// Local password authentication and the session authority for one workspace.
pub struct WorkspaceAuth {
    accounts: LocalAccounts,
    authority: OnceLock<RwLock<Authority>>,
    recovery: Mutex<crate::recovery::Recovery>,
}

/// Owned session metadata that can outlive the authority read lock.
pub struct SessionPrincipal {
    /// Stable local account identifier.
    pub account_id: String,
    /// Current account name.
    pub username: String,
    /// Current workspace role.
    pub role: Role,
    /// Time until the session expires, in seconds.
    pub remaining_seconds: u64,
}

impl From<Principal<'_>> for SessionPrincipal {
    fn from(principal: Principal<'_>) -> Self {
        Self {
            account_id: principal.account_id.to_owned(),
            username: principal.username.to_owned(),
            role: principal.role,
            remaining_seconds: principal.remaining_seconds,
        }
    }
}

/// A renewed session and its replacement token.
pub struct RenewedSession {
    /// Signed token for the existing session.
    pub token: String,
    /// Identity and lifetime associated with the replacement token.
    pub principal: SessionPrincipal,
}

/// A valid installation invitation requires a new password before issuing a session.
pub enum PasswordLogin {
    SetPassword,
    Session(String),
}

impl WorkspaceAuth {
    /// Bind this service to a previously opened account store.
    pub fn new(accounts: LocalAccounts) -> Self {
        Self {
            accounts,
            authority: OnceLock::new(),
            recovery: Mutex::default(),
        }
    }

    /// Prepare sessions or return the invitation path for the operator.
    pub fn initialize(&self) -> Result<Option<&Path>, String> {
        let invitation = self
            .accounts
            .invitation()
            .map_err(|_| "Cannot read the admin setup file.")?;
        if invitation.is_none() {
            self.load()?;
        }
        Ok(invitation)
    }

    fn load(&self) -> Result<&RwLock<Authority>, String> {
        if let Some(authority) = self.authority.get() {
            return Ok(authority);
        }
        // Publish one authority even if concurrent callers load the account store.
        // Failed loads leave the slot empty so the next request can retry.
        let authority = load_authority(self.accounts.store.as_ref())?;
        Ok(self.authority.get_or_init(|| RwLock::new(authority)))
    }

    // Pending setup must never cache missing account records.
    fn authority(&self) -> Result<RwLockReadGuard<'_, Authority>, AuthError> {
        if self
            .accounts
            .invitation()
            .map_err(|_| AuthError::Unavailable)?
            .is_some()
        {
            return Err(AuthError::InvalidSession);
        }
        self.load()
            .map_err(|_| AuthError::Unavailable)?
            .read()
            .map_err(|_| AuthError::Unavailable)
    }

    fn session_authority(&self) -> Result<RwLockReadGuard<'_, Authority>, AuthError> {
        self.authority
            .get()
            .ok_or(AuthError::InvalidSession)?
            .read()
            .map_err(|_| AuthError::Unavailable)
    }

    /// Read an issued session without accessing the account store.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable authority.
    pub fn session_principal(&self, token: &str) -> Result<SessionPrincipal, AuthError> {
        self.session_authority()?.principal(token).map(Into::into)
    }

    /// Renew an unexpired session after application activity.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable authority.
    pub fn renew_session(&self, token: &str) -> Result<RenewedSession, AuthError> {
        let authority = self.session_authority()?;
        let (token, principal) = authority.renew_session(token)?;

        Ok(RenewedSession {
            token,
            principal: principal.into(),
        })
    }

    /// Provision a member using an active installation administrator session.
    pub fn create_member(
        &self,
        token: &str,
        username: String,
        password: &str,
        avatar_url: Option<String>,
        display_name: String,
    ) -> Result<String, SetupError> {
        if self
            .session_principal(token)
            .map_err(|_| SetupError::Denied)?
            .role
            != Role::Admin
        {
            return Err(SetupError::Denied);
        }

        let account =
            crate::Account::new(username, Role::Member, password, avatar_url, display_name)
                .map_err(SetupError::Invalid)?;
        self.load()
            .map_err(|_| SetupError::Storage)?
            .write()
            .map_err(|_| SetupError::Storage)?
            .create_member(self.accounts.store.as_ref(), account)
    }

    /// Revoke an issued session without accessing the account store.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable authority.
    pub fn logout(&self, token: &str) -> Result<(), AuthError> {
        self.session_authority()?.logout(token)
    }

    /// Validate an invitation or sign in with a provisioned account.
    pub fn login(&self, username: &str, password: &str) -> Result<PasswordLogin, AuthError> {
        if self
            .accounts
            .invitation()
            .map_err(|_| AuthError::Unavailable)?
            .is_some()
        {
            return match self.accounts.accepts_invitation(username, password) {
                Ok(true) => Ok(PasswordLogin::SetPassword),
                Ok(false) => Err(AuthError::InvalidCredentials),
                Err(_) => Err(AuthError::Unavailable),
            };
        }
        if self
            .recovery
            .lock()
            .map_err(|_| AuthError::Unavailable)?
            .accepts(username, password)
        {
            return Ok(PasswordLogin::SetPassword);
        }
        self.authority()?
            .password_login(username, password)
            .map(PasswordLogin::Session)
    }

    /// Generate a private, expiring password for an existing account.
    ///
    /// Returns the path for the operator when a new handoff is created.
    ///
    /// # Errors
    ///
    /// Returns an error if the account store or private handoff is unavailable.
    pub fn request_recovery(&self, username: &str) -> Result<Option<PathBuf>, AuthError> {
        if self
            .accounts
            .invitation()
            .map_err(|_| AuthError::Unavailable)?
            .is_some()
        {
            return Ok(None);
        }
        let mut recovery = self.recovery.lock().map_err(|_| AuthError::Unavailable)?;
        if self.authority()?.account(username).is_some() {
            return recovery
                .issue(&self.accounts.directory, username)
                .map_err(|_| AuthError::Unavailable);
        }
        Ok(None)
    }
    /// Exchange a temporary password for a permanent password and a new session.
    pub fn set_password(
        &self,
        username: &str,
        temporary: &str,
        password: &str,
    ) -> Result<String, SetupError> {
        if self.accounts.invitation()?.is_some() && username == "admin" {
            return self.first_password(temporary, password);
        }
        let mut recovery = self.recovery.lock().map_err(|_| SetupError::Storage)?;
        if !recovery.accepts(username, temporary) {
            return Err(SetupError::Denied);
        }
        if password == temporary {
            return Err(SetupError::Invalid("Choose a different password."));
        }
        // Keep the recovery invitation reserved while hashing. Other sessions
        // can still use the authority until the replacement is ready to write.
        let hash = crate::account::hash_password(password).map_err(SetupError::Invalid)?;
        let mut authority = self
            .load()
            .map_err(|_| SetupError::Storage)?
            .write()
            .map_err(|_| SetupError::Storage)?;
        let token =
            authority.replace_password_hash(self.accounts.store.as_ref(), username, hash)?;
        recovery.consume(username);
        Ok(token)
    }

    /// Redeem the installation invitation and issue the administrator's first session.
    pub fn first_password(&self, temporary: &str, password: &str) -> Result<String, SetupError> {
        self.accounts.complete(temporary, password)?;
        self.authority()
            .and_then(|authority| authority.password_login("admin", password))
            .map_err(|e| match e {
                AuthError::InvalidCredentials => SetupError::Denied,
                _ => SetupError::Storage,
            })
    }
}

// These diagnostics stay in the server terminal. Account contents (including
// password hashes) must never be interpolated into configuration errors.
fn load_authority(store: &dyn crate::AccountStore) -> Result<Authority, String> {
    let accounts = store
        .load()
        .map_err(|_| "Cannot read provisioned accounts. Check the configured account store.")?;
    Authority::from_accounts(accounts).map_err(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_preserves_identity_and_revokes_only_the_recovered_account() {
        use crate::{Account, Role};
        let dir = tempfile::tempdir().unwrap();
        let old = "previous local password";
        let new = "new local test password";
        let member =
            Account::new("member".into(), Role::Member, old, None, "Member".into()).unwrap();
        let admin = Account::new("admin".into(), Role::Admin, old, None, "Member".into()).unwrap();
        let id = member.id.clone();
        let store = crate::store::TestStore::default();
        *store.0.lock().unwrap() = vec![member, admin];
        let open = || {
            WorkspaceAuth::new(
                LocalAccounts::with_store(dir.path().to_path_buf(), Box::new(store.clone()))
                    .unwrap(),
            )
        };
        let workspace = open();
        workspace.request_recovery("missing").unwrap();
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
        workspace.request_recovery("member").unwrap();
        workspace.request_recovery("member").unwrap();
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
        let file = dir
            .path()
            .read_dir()
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let handoff: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let temp = handoff["temporary_password"].as_str().unwrap();
        let login = |name| {
            workspace
                .authority()
                .unwrap()
                .password_login(name, old)
                .unwrap()
        };
        let member_session = login("member");
        let admin_session = login("admin");
        assert!(matches!(
            workspace.login("member", temp),
            Ok(PasswordLogin::SetPassword)
        ));
        assert!(matches!(
            workspace.set_password("admin", temp, new),
            Err(SetupError::Denied)
        ));
        assert!(matches!(
            workspace.set_password("member", temp, "short"),
            Err(SetupError::Invalid(_))
        ));
        let session = workspace.set_password("member", temp, new).unwrap();
        let auth = workspace.authority().unwrap();
        assert!(auth.principal(&admin_session).is_ok());
        assert!(auth.principal(&member_session).is_err());
        assert!(auth.principal(&session).unwrap().role == Role::Member);
        drop(auth);
        assert!(!file.exists());
        assert!(matches!(
            workspace.set_password("member", temp, new),
            Err(SetupError::Denied)
        ));
        let stored = crate::AccountStore::load(&store).unwrap();
        assert_eq!(stored[0].id, id);
        assert!(stored[0].password_hash.starts_with("$2b$12$"));
        assert!(matches!(
            open().login("member", old),
            Err(AuthError::InvalidCredentials)
        ));
        assert!(matches!(
            open().login("member", new),
            Ok(PasswordLogin::Session(_))
        ));
    }

    #[test]
    fn a_failed_account_load_can_be_retried() {
        use crate::{Account, AccountStore, Role};
        use std::{
            io,
            sync::atomic::{AtomicBool, Ordering},
        };

        struct FlakyStore {
            account: Account,
            fail_load: AtomicBool,
        }

        impl AccountStore for FlakyStore {
            fn provisioned(&self) -> io::Result<bool> {
                Ok(true)
            }

            fn load(&self) -> io::Result<Vec<Account>> {
                if self.fail_load.swap(false, Ordering::Relaxed) {
                    return Err(io::Error::other("temporary storage failure"));
                }
                Ok(vec![self.account.clone()])
            }

            fn create_first(&self, _: &Account) -> Result<(), SetupError> {
                Err(SetupError::Denied)
            }

            fn replace_hash(&self, _: &Account, _: &str) -> Result<(), SetupError> {
                Err(SetupError::Storage)
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let store = FlakyStore {
            account: Account::new(
                "admin".into(),
                Role::Admin,
                "workspace test password",
                None,
                "Member".into(),
            )
            .unwrap(),
            fail_load: true.into(),
        };
        let accounts =
            LocalAccounts::with_store(dir.path().to_path_buf(), Box::new(store)).unwrap();
        let workspace = WorkspaceAuth::new(accounts);
        assert!(workspace.initialize().is_err());
        assert!(workspace.initialize().unwrap().is_none());
    }

    #[test]
    fn pending_setup_can_become_an_active_session_without_restarting() {
        let dir = tempfile::tempdir().unwrap();
        let accounts = LocalAccounts::with_store(
            dir.path().to_path_buf(),
            Box::<crate::store::TestStore>::default(),
        )
        .unwrap();
        let workspace = WorkspaceAuth::new(accounts);
        let invitation = workspace.initialize().unwrap().unwrap();
        let temporary = std::fs::read_to_string(invitation).unwrap();
        assert!(matches!(
            workspace.authority(),
            Err(AuthError::InvalidSession)
        ));
        assert!(matches!(
            workspace.login("admin", &temporary),
            Ok(PasswordLogin::SetPassword)
        ));

        let password = "workspace test password";
        let token = workspace.first_password(&temporary, password).unwrap();
        assert!(workspace.initialize().unwrap().is_none());
        assert_eq!(
            workspace
                .authority()
                .unwrap()
                .principal(&token)
                .unwrap()
                .username,
            "admin"
        );
        assert!(matches!(
            workspace.first_password(&temporary, password),
            Err(SetupError::Denied)
        ));
        assert!(matches!(
            workspace.login("admin", password),
            Ok(PasswordLogin::Session(_))
        ));
    }
}

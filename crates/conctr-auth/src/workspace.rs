use crate::{
    AuthError, Authority, Role,
    account_provisioner::{AccountProvisioner, SetupError},
};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

/// Local password authentication and the session authority for one workspace.
pub struct WorkspaceAuth {
    provisioner: AccountProvisioner,
    authority: OnceLock<Authority>,
    recovery: Mutex<crate::recovery::Recovery>,
}

/// Owned session metadata that can outlive the authority read lock.
pub struct SessionPrincipal {
    /// Stable local account identifier.
    pub account_id: String,
    /// Current account name.
    pub username: String,
    /// Name shown in the product.
    pub display_name: String,
    /// Chosen profile picture.
    pub avatar_url: Option<String>,
    /// Current workspace role.
    pub role: Role,
    /// Time until the session expires, in seconds.
    pub remaining_seconds: u64,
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
    pub fn new(provisioner: AccountProvisioner) -> Self {
        Self {
            provisioner,
            authority: OnceLock::new(),
            recovery: Mutex::default(),
        }
    }

    /// Prepare sessions or return the invitation path for the operator.
    pub fn initialize(&self) -> Result<Option<&Path>, String> {
        let invitation = self
            .provisioner
            .invitation()
            .map_err(|_| "Cannot read the admin setup file.")?;
        if invitation.is_none() {
            self.load()?;
        }
        Ok(invitation)
    }

    fn load(&self) -> Result<&Authority, String> {
        if let Some(authority) = self.authority.get() {
            return Ok(authority);
        }
        // Publish one authority even if concurrent callers load the account store.
        // Failed loads leave the slot empty so the next request can retry.
        let signing_key = AccountProvisioner::load_signing_key(&self.provisioner.directory)
            .map_err(|_| "Cannot load the session signing key.")?;
        Ok(self.authority.get_or_init(|| Authority::new(signing_key)))
    }

    // Pending setup must never cache missing account records.
    fn authority(&self) -> Result<&Authority, AuthError> {
        if self
            .provisioner
            .invitation()
            .map_err(|_| AuthError::Unavailable)?
            .is_some()
        {
            return Err(AuthError::InvalidSession);
        }
        self.load().map_err(|_| AuthError::Unavailable)
    }

    /// Read an issued session from the configured account store.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable authority.
    pub fn session_principal(&self, token: &str) -> Result<SessionPrincipal, AuthError> {
        self.authority()?.principal(self.store(), token)
    }

    /// Renew an unexpired session after application activity.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable authority.
    pub fn renew_session(&self, token: &str) -> Result<RenewedSession, AuthError> {
        let (token, principal) = self.authority()?.renew_session(self.store(), token)?;
        Ok(RenewedSession { token, principal })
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
        let principal = self
            .session_principal(token)
            .map_err(|_| SetupError::Denied)?;
        if principal.role != Role::Admin {
            return Err(SetupError::Denied);
        }

        let account =
            crate::Account::new(username, Role::Member, password, avatar_url, display_name)
                .map_err(SetupError::Invalid)?;
        self.load().map_err(|_| SetupError::Storage)?.create_member(
            self.store(),
            &principal.account_id,
            account,
        )
    }

    /// Change the signed-in account's own display name and picture.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable storage.
    pub fn update_profile(
        &self,
        token: &str,
        display_name: &str,
        avatar_url: Option<&str>,
    ) -> Result<(), SetupError> {
        let principal = self
            .session_principal(token)
            .map_err(|_| SetupError::Denied)?;
        self.store()
            .update_profile(&principal.account_id, display_name, avatar_url)
    }

    /// Enable or disable a member using an administrator session.
    ///
    /// # Errors
    ///
    /// Returns an error unless the caller is an administrator and the target a member.
    pub fn set_active(
        &self,
        token: &str,
        account_id: &str,
        active: bool,
    ) -> Result<(), SetupError> {
        let principal = self
            .session_principal(token)
            .map_err(|_| SetupError::Denied)?;
        if principal.role != Role::Admin {
            return Err(SetupError::Denied);
        }
        self.store()
            .set_active(&principal.account_id, account_id, active)
    }

    /// Revoke an issued session without accessing the account store.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid session or unavailable authority.
    pub fn logout(&self, token: &str) -> Result<(), AuthError> {
        self.authority()?.logout(self.store(), token)
    }

    /// Validate an invitation or sign in with a provisioned account.
    pub fn login(&self, username: &str, password: &str) -> Result<PasswordLogin, AuthError> {
        if self
            .provisioner
            .invitation()
            .map_err(|_| AuthError::Unavailable)?
            .is_some()
        {
            return match self.provisioner.accepts_invitation(username, password) {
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
            .password_login(self.store(), username, password)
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
            .provisioner
            .invitation()
            .map_err(|_| AuthError::Unavailable)?
            .is_some()
        {
            return Ok(None);
        }
        let mut recovery = self.recovery.lock().map_err(|_| AuthError::Unavailable)?;
        if self
            .store()
            .find_by_username(username)
            .map_err(|_| AuthError::Unavailable)?
            .is_some_and(|account| account.active)
        {
            return recovery
                .issue(&self.provisioner.directory, username)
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
        if self.provisioner.invitation()?.is_some() && username == "admin" {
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
        let token = self
            .load()
            .map_err(|_| SetupError::Storage)?
            .replace_password_hash(self.store(), username, hash)?;
        recovery.consume(username);
        Ok(token)
    }

    /// Redeem the installation invitation and issue the administrator's first session.
    pub fn first_password(&self, temporary: &str, password: &str) -> Result<String, SetupError> {
        self.provisioner.complete(temporary, password)?;
        self.authority()
            .and_then(|authority| authority.password_login(self.store(), "admin", password))
            .map_err(|e| match e {
                AuthError::InvalidCredentials => SetupError::Denied,
                _ => SetupError::Storage,
            })
    }
}

impl WorkspaceAuth {
    fn store(&self) -> &dyn crate::AccountStore {
        self.provisioner.store.as_ref()
    }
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
        *store.accounts.lock().unwrap() = vec![member, admin];
        let open = || {
            WorkspaceAuth::new(
                AccountProvisioner::with_store(dir.path().to_path_buf(), Box::new(store.clone()))
                    .unwrap(),
            )
        };
        let workspace = open();
        workspace.initialize().unwrap();
        workspace.request_recovery("missing").unwrap();
        assert_eq!(dir.path().read_dir().unwrap().count(), 1); // session.key
        workspace.request_recovery("member").unwrap();
        workspace.request_recovery("member").unwrap();
        assert_eq!(dir.path().read_dir().unwrap().count(), 2);
        let file = dir
            .path()
            .read_dir()
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| !path.ends_with("session.key"))
            .unwrap();
        let handoff: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let temp = handoff["temporary_password"].as_str().unwrap();
        let login = |name| {
            let PasswordLogin::Session(token) = workspace.login(name, old).unwrap() else {
                panic!("expected a session");
            };
            token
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
        assert!(workspace.session_principal(&admin_session).is_ok());
        assert!(workspace.session_principal(&member_session).is_err());
        assert!(workspace.session_principal(&session).unwrap().role == Role::Member);
        assert!(!file.exists());
        assert!(matches!(
            workspace.set_password("member", temp, new),
            Err(SetupError::Denied)
        ));
        let stored = store.accounts.lock().unwrap().clone();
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
        assert!(open().session_principal(&session).is_ok());
    }

    #[test]
    fn pending_setup_can_become_an_active_session_without_restarting() {
        let dir = tempfile::tempdir().unwrap();
        let accounts = AccountProvisioner::with_store(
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
            workspace.session_principal(&token).unwrap().username,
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

    #[test]
    fn profile_updates_are_visible_to_existing_sessions() {
        use crate::{Account, Role};
        let password = "a long account profile password";
        let store = crate::store::TestStore::default();
        store.accounts.lock().unwrap().push(
            Account::new(
                "member".into(),
                Role::Member,
                password,
                None,
                "Member".into(),
            )
            .unwrap(),
        );
        let directory = tempfile::tempdir().unwrap();
        let auth = WorkspaceAuth::new(
            AccountProvisioner::with_store(directory.path().into(), Box::new(store)).unwrap(),
        );
        let PasswordLogin::Session(token) = auth.login("member", password).unwrap() else {
            panic!("expected a session");
        };

        auth.update_profile(
            &token,
            "Ravi K",
            Some("https://api.dicebear.com/11.x/bottts/svg?seed=Ravi&tags=mood:positive"),
        )
        .unwrap();

        let principal = auth.session_principal(&token).unwrap();
        assert_eq!(principal.display_name, "Ravi K");
        assert_eq!(
            principal.avatar_url.as_deref(),
            Some("https://api.dicebear.com/11.x/bottts/svg?seed=Ravi&tags=mood:positive")
        );
    }

    #[test]
    fn deactivated_members_lose_access_until_reactivated() {
        use crate::{Account, Role};
        let password = "a long member password";
        let member = Account::new("m".into(), Role::Member, password, None, "M".into()).unwrap();
        let id = member.id.clone();
        let store = crate::store::TestStore::default();
        store.accounts.lock().unwrap().push(member);
        let dir = tempfile::tempdir().unwrap();
        let provisioner =
            AccountProvisioner::with_store(dir.path().into(), Box::new(store.clone())).unwrap();
        let auth = WorkspaceAuth::new(provisioner);
        let PasswordLogin::Session(token) = auth.login("m", password).unwrap() else {
            panic!("expected a session");
        };
        crate::AccountStore::set_active(&store, "admin", &id, false).unwrap();
        assert!(auth.session_principal(&token).is_err());
        assert!(auth.login("m", password).is_err());
        crate::AccountStore::set_active(&store, "admin", &id, true).unwrap();
        assert!(auth.login("m", password).is_ok());
    }
}

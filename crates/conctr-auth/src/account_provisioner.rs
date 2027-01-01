//! First-run provisioning for a single-workspace installation.
use crate::{Account, Role};
use rand::{RngCore, rngs::OsRng};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use subtle::ConstantTimeEq;
use tempfile::NamedTempFile;
use uuid::Uuid;

/// Private operator handoffs for an installation backed by an account store.
pub struct AccountProvisioner {
    pub(crate) directory: PathBuf,
    pub(crate) store: Box<dyn crate::AccountStore>,
    invitation: Option<PathBuf>,
    setup_finished: std::sync::atomic::AtomicBool,
}

impl AccountProvisioner {
    /// Resolve the OS user's private Conctr handoff directory.
    pub fn handoff_directory() -> io::Result<PathBuf> {
        dirs::config_dir()
            .map(|dir| dir.join("conctr"))
            .ok_or_else(|| io::Error::other("Cannot locate user configuration directory"))
    }

    /// Use the supplied account store and a directory for private handoffs.
    pub fn with_store(directory: PathBuf, store: Box<dyn crate::AccountStore>) -> io::Result<Self> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&directory)?;
        if store.provisioned()? {
            return Ok(Self {
                directory,
                invitation: None,
                setup_finished: true.into(),
                store,
            });
        }
        let invitation = directory.join("initial-admin-password");
        if !invitation.try_exists()? {
            let secret = Uuid::new_v4().simple().to_string();
            match publish(&invitation, secret.as_bytes()) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        Ok(Self {
            directory,
            invitation: Some(invitation),
            setup_finished: false.into(),
            store,
        })
    }

    pub(crate) fn load_signing_key(directory: &Path) -> io::Result<[u8; 32]> {
        let path = directory.join("session.key");
        if !path.try_exists()? {
            let mut key = [0u8; 32];
            OsRng.try_fill_bytes(&mut key).map_err(io::Error::other)?;
            match publish(&path, &key) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        fs::read(&path)?
            .try_into() // fails unless exactly 32 bytes
            .map_err(|_| io::Error::other("session.key must be 32 bytes"))
    }

    /// Return the handoff path only while the store accepts initial provisioning.
    pub fn invitation(&self) -> io::Result<Option<&Path>> {
        if self
            .setup_finished
            .load(std::sync::atomic::Ordering::Acquire)
        {
            return Ok(None);
        }
        if self.store.provisioned()? {
            self.setup_finished
                .store(true, std::sync::atomic::Ordering::Release);
            Ok(None)
        } else {
            Ok(self.invitation.as_deref())
        }
    }

    pub fn accepts_invitation(&self, username: &str, password: &str) -> io::Result<bool> {
        let Some(path) = self.invitation()? else {
            return Ok(false);
        };
        let secret = match fs::read(path) {
            Ok(secret) => secret,
            // A concurrent completion can remove the file after invitation().
            Err(error)
                if error.kind() == io::ErrorKind::NotFound && self.invitation()?.is_none() =>
            {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        Ok(username == "admin"
            && secret.len() == 32
            && bool::from(secret.ct_eq(password.as_bytes())))
    }

    /// Recheck the invitation at commit time. Atomic creation ensures two
    /// browsers finishing setup concurrently cannot overwrite each other's choice.
    pub fn complete(&self, temporary: &str, password: &str) -> Result<(), SetupError> {
        if !self.accepts_invitation("admin", temporary)? {
            return Err(SetupError::Denied);
        }
        if password == temporary {
            return Err(SetupError::Invalid("Choose a different password."));
        }
        let account = Account::new(
            "admin".into(),
            Role::Admin,
            password,
            Some(
                "https://api.dicebear.com/11.x/bottts/svg?seed=demo&tags=mood:positive".to_string(),
            ),
            "Admin".into(),
        )
        .map_err(SetupError::Invalid)?;
        self.store.create_first(&account)?;
        self.setup_finished
            .store(true, std::sync::atomic::Ordering::Release);
        // The account store is the commit point. The temporary password is
        // already invalid even if removing the private file fails.
        if let Some(path) = &self.invitation {
            let _ = fs::remove_file(path);
        }
        Ok(())
    }
}

/// Public errors contain no password or hash.
#[derive(Debug)]
pub enum SetupError {
    /// The temporary password was rejected.
    Denied,
    /// The new password does not satisfy the password policy.
    Invalid(&'static str),
    /// The account store or handoff could not be accessed.
    Storage,
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Denied => "Password setup denied",
            Self::Invalid(message) => message,
            Self::Storage => "Password setup storage unavailable",
        })
    }
}

impl std::error::Error for SetupError {}

impl From<io::Error> for SetupError {
    fn from(_: io::Error) -> Self {
        Self::Storage
    }
}
impl From<serde_json::Error> for SetupError {
    fn from(_: serde_json::Error) -> Self {
        Self::Storage
    }
}

// tempfile creates a private file and publishes the complete contents without
// replacing any existing file. Readers never observe a partial JSON document.
pub(crate) fn publish(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Missing account directory"))?;
    let mut file = NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PasswordLogin, WorkspaceAuth, store::TestStore};

    #[test]
    fn signing_key_is_private_and_stable_across_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let first = AccountProvisioner::load_signing_key(dir.path()).unwrap();
        let restarted = AccountProvisioner::load_signing_key(dir.path()).unwrap();
        assert_eq!(first, restarted);
        assert_eq!(
            fs::metadata(dir.path().join("session.key")).unwrap().len(),
            32
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(dir.path().join("session.key"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o077,
                0
            );
        }
    }

    #[test]
    fn separate_directories_get_independent_private_invitations() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("workspace config");
        let first =
            AccountProvisioner::with_store(nested.join("operators"), Box::<TestStore>::default())
                .unwrap();
        let second =
            AccountProvisioner::with_store(nested.join("members"), Box::<TestStore>::default())
                .unwrap();
        let code = fs::read_to_string(first.invitation().unwrap().unwrap()).unwrap();
        assert!(first.accepts_invitation("admin", &code).unwrap());
        assert!(!second.accepts_invitation("admin", &code).unwrap());
        first.complete(&code, "a new admin password").unwrap();
        assert!(first.invitation().unwrap().is_none());
        assert!(second.invitation().unwrap().unwrap().is_file());
    }

    #[test]
    fn setup_survives_restart_and_is_consumed_once() {
        let dir = tempfile::tempdir().unwrap();
        let store = TestStore::default();
        let open = || {
            AccountProvisioner::with_store(dir.path().to_path_buf(), Box::new(store.clone()))
                .unwrap()
        };
        let accounts = open();
        let path = accounts.invitation().unwrap().unwrap();
        let secret = fs::read_to_string(path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
        }
        let restarted = open();
        assert!(restarted.accepts_invitation("admin", &secret).unwrap());
        assert!(matches!(
            accounts.complete("wrong", "a new admin password"),
            Err(SetupError::Denied)
        ));
        assert!(matches!(
            accounts.complete(&secret, "short"),
            Err(SetupError::Invalid(_))
        ));
        accounts.complete(&secret, "a new admin password").unwrap();
        assert!(!path.exists());
        assert!(matches!(
            restarted.complete(&secret, "another admin password"),
            Err(SetupError::Denied)
        ));
        let permanent = open();
        assert!(permanent.invitation().unwrap().is_none());
        let auth = WorkspaceAuth::new(permanent);
        assert!(matches!(
            auth.login("admin", "a new admin password"),
            Ok(PasswordLogin::Session(_))
        ));
        assert!(auth.login("admin", &secret).is_err());
    }
}

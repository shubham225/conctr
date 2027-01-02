//! Persistence operations required by workspace authentication.
use crate::{Account, account_provisioner::SetupError};
use std::io;
#[cfg(test)]
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Account backends serve a single workspace. Implementations must preserve
/// identity on password changes and guard initial provisioning against races.
pub trait AccountStore: Send + Sync {
    /// Distinguish a fresh installation from an existing account collection.
    fn provisioned(&self) -> io::Result<bool>;
    /// Find an account by its exact login name.
    fn find_by_username(&self, username: &str) -> io::Result<Option<Account>>;
    /// Persist a session only if the account still has the supplied password hash.
    fn create_session(&self, jti: &str, account: &Account, expires: u64) -> io::Result<bool>;
    /// Find a valid session and its current account details.
    fn find_session(
        &self,
        jti: &str,
        account_id: &str,
        now: u64,
    ) -> io::Result<Option<(Account, u64)>>;
    /// Extend an unexpired session without shortening a concurrent renewal.
    fn renew_session(&self, jti: &str, expires: u64, now: u64) -> io::Result<bool>;
    /// Revoke one session.
    fn delete_session(&self, jti: &str) -> io::Result<()>;
    /// Atomically provision the first account if the store is still fresh.
    fn create_first(&self, account: &Account) -> Result<(), SetupError>;
    /// Persist a new local account after installation setup.
    fn create_member(&self, _actor: &str, _account: &Account) -> Result<(), SetupError> {
        Err(SetupError::Storage)
    }
    /// Change the name and picture shown for an account.
    fn update_profile(
        &self,
        _account_id: &str,
        _display_name: &str,
        _avatar_url: Option<&str>,
    ) -> Result<(), SetupError> {
        Err(SetupError::Storage)
    }
    /// Enable or disable a member. Disabling also revokes its sessions.
    fn set_active(&self, _actor: &str, _account_id: &str, _active: bool) -> Result<(), SetupError> {
        Err(SetupError::Storage)
    }
    /// Replace the hash only while the persisted record matches the caller's copy.
    fn replace_hash(&self, previous: &Account, hash: &str) -> Result<(), SetupError>;
}

#[cfg(test)]
#[derive(Clone, Default)]
pub(crate) struct TestStore {
    pub accounts: Arc<Mutex<Vec<Account>>>,
    sessions: Arc<Mutex<HashMap<String, (String, u64)>>>,
}

#[cfg(test)]
impl AccountStore for TestStore {
    fn provisioned(&self) -> io::Result<bool> {
        Ok(!self.accounts.lock().unwrap().is_empty())
    }
    fn find_by_username(&self, username: &str) -> io::Result<Option<Account>> {
        Ok(self
            .accounts
            .lock()
            .unwrap()
            .iter()
            .find(|a| a.username == username)
            .cloned())
    }
    fn create_session(&self, jti: &str, account: &Account, expires: u64) -> io::Result<bool> {
        let accounts = self.accounts.lock().unwrap();
        if !accounts.iter().any(|row| {
            row.id == account.id && row.password_hash == account.password_hash && row.active
        }) {
            return Ok(false);
        }
        self.sessions
            .lock()
            .unwrap()
            .insert(jti.into(), (account.id.clone(), expires));
        Ok(true)
    }
    fn find_session(
        &self,
        jti: &str,
        account_id: &str,
        now: u64,
    ) -> io::Result<Option<(Account, u64)>> {
        let account = self
            .accounts
            .lock()
            .unwrap()
            .iter()
            .find(|row| row.id == account_id)
            .cloned();
        let sessions = self.sessions.lock().unwrap();
        let Some((id, expires)) = sessions
            .get(jti)
            .filter(|(id, expires)| id == account_id && *expires > now)
        else {
            return Ok(None);
        };
        Ok(account
            .filter(|row| row.id == *id)
            .map(|account| (account, *expires)))
    }
    fn renew_session(&self, jti: &str, expires: u64, now: u64) -> io::Result<bool> {
        let mut sessions = self.sessions.lock().unwrap();
        let Some((_, current)) = sessions.get_mut(jti).filter(|(_, current)| *current > now) else {
            return Ok(false);
        };
        *current = (*current).max(expires);
        Ok(true)
    }
    fn delete_session(&self, jti: &str) -> io::Result<()> {
        self.sessions.lock().unwrap().remove(jti);
        Ok(())
    }
    fn create_first(&self, account: &Account) -> Result<(), SetupError> {
        let mut rows = self.accounts.lock().unwrap();
        if !rows.is_empty() {
            return Err(SetupError::Denied);
        }
        rows.push(account.clone());
        Ok(())
    }
    fn update_profile(
        &self,
        account_id: &str,
        display_name: &str,
        avatar_url: Option<&str>,
    ) -> Result<(), SetupError> {
        let mut rows = self.accounts.lock().unwrap();
        let row = rows
            .iter_mut()
            .find(|account| account.id == account_id && account.active)
            .ok_or(SetupError::Denied)?;
        row.display_name = display_name.to_owned();
        row.avatar_url = avatar_url.map(str::to_owned);
        Ok(())
    }
    fn set_active(&self, _: &str, account_id: &str, active: bool) -> Result<(), SetupError> {
        let mut rows = self.accounts.lock().unwrap();
        let row = rows
            .iter_mut()
            .find(|a| a.id == account_id && a.role == crate::Role::Member)
            .ok_or(SetupError::Denied)?;
        row.active = active;
        if !active {
            self.sessions
                .lock()
                .unwrap()
                .retain(|_, (id, _)| id != account_id);
        }
        Ok(())
    }
    fn replace_hash(&self, previous: &Account, hash: &str) -> Result<(), SetupError> {
        let mut rows = self.accounts.lock().unwrap();
        let row = rows
            .iter_mut()
            .find(|a| a.id == previous.id && a.password_hash == previous.password_hash)
            .ok_or(SetupError::Storage)?;
        row.password_hash = hash.into();
        self.sessions
            .lock()
            .unwrap()
            .retain(|_, (id, _)| id != &previous.id);
        Ok(())
    }
}

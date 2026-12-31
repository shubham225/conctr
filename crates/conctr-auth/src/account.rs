use crate::AuthError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Roles are assigned by the workspace account store.
#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Access the workspace shell and authenticated general APIs.
    Member,
    /// Workspace administrator.
    Admin,
}

/// Values an application may use after a successful session check.
pub(crate) struct Principal<'a> {
    pub account_id: &'a str,
    pub username: &'a str,
    pub role: Role,
    pub remaining_seconds: u64,
}

/// Provisioned account. Keeping the local ID independent of the login name lets
/// future identity providers map their verified (issuer, subject) to the same ID.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub role: Role,
    pub password_hash: String,
    pub avatar_url: Option<String>,
    pub display_name: String,
    pub active: bool,
}

impl Account {
    /// Apply the same password policy and bcrypt parameters in the CLI and
    /// the first-login form. Each account gets an independent random salt.
    pub fn new(
        username: String,
        role: Role,
        password: &str,
        avatar_url: Option<String>,
        display_name: String,
    ) -> Result<Self, &'static str> {
        if username.trim().is_empty() || username.len() > 128 {
            return Err("Choose a username between 1 and 128 bytes.");
        }
        let password_hash = hash_password(password)?;
        Ok(Self {
            id: Uuid::new_v4().to_string(),
            username,
            role,
            password_hash,
            avatar_url,
            display_name,
            active: true,
        })
    }
}

const BCRYPT_COST: u32 = 12;
// The non-truncating API counts bcrypt's terminating byte.
const MAX_BCRYPT_PASSWORD_BYTES: usize = 71;

fn fits_bcrypt(password: &str) -> bool {
    password.len() <= MAX_BCRYPT_PASSWORD_BYTES && !password.contains('\0')
}

pub(crate) fn hash_password(password: &str) -> Result<String, &'static str> {
    if !fits_bcrypt(password) || password.chars().count() < 15 {
        return Err("Use at least 15 characters and at most 71 bytes, without NUL characters.");
    }
    bcrypt::non_truncating_hash(password, BCRYPT_COST).map_err(|_| "Cannot hash password.")
}

pub(crate) fn validate_password_hash(encoded: &str) -> Result<(), AuthError> {
    let hash: bcrypt::HashParts = encoded.parse().map_err(|_| AuthError::Unavailable)?;
    if !(10..=14).contains(&hash.get_cost()) {
        return Err(AuthError::Unavailable);
    }
    Ok(())
}

pub(crate) fn verify_password(encoded: &str, password: &str) -> Result<bool, AuthError> {
    if !fits_bcrypt(password) {
        return Ok(false);
    }
    bcrypt::non_truncating_verify(password, encoded).map_err(|_| AuthError::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bcrypt_uses_random_salts_and_never_truncates_passwords() {
        let password = "é".repeat(35) + "a";
        let hash = hash_password(&password).unwrap();
        assert!(hash.starts_with("$2b$12$"));
        assert_ne!(hash, hash_password(&password).unwrap());
        assert!(validate_password_hash(&hash).is_ok());
        assert!(verify_password(&hash, &password).unwrap());
        let too_long = password + "b";
        assert!(hash_password(&too_long).is_err());
        assert!(!verify_password(&hash, &too_long).unwrap());
        assert!(hash_password("long password with a \0").is_err());
    }
}

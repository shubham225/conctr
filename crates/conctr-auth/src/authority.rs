use crate::{
    Account, AccountStore,
    account::{hash_password, validate_password_hash, verify_password},
    account_provisioner::SetupError,
};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use uuid::Uuid;

/// Maximum session idle time in seconds. Activity can renew an unexpired session.
pub const SESSION_SECONDS: u64 = 15 * 60;
const ISSUER: &str = "conctr";
const AUDIENCE: &str = "conctr-api";

/// Signed JWT payload. Role and workspace policy are looked up on each request.
#[derive(Serialize, Deserialize)]
struct Claims {
    iss: String,
    aud: String,
    sub: String,
    exp: u64,
    jti: String,
}

/// Failure categories safe to translate into HTTP status codes.
#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    /// The supplied username or password was rejected.
    InvalidCredentials,
    /// The session is absent, expired, invalid or revoked.
    InvalidSession,
    /// Authentication could not be completed.
    Unavailable,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidCredentials => "Invalid credentials",
            Self::InvalidSession => "Invalid session",
            Self::Unavailable => "Authentication unavailable",
        })
    }
}

impl std::error::Error for AuthError {}

/// Signs tokens. Account and session records remain in the configured store.
pub(crate) struct Authority {
    signing_key: [u8; 32],
}

fn dummy_hash() -> Result<&'static str, AuthError> {
    static HASH: OnceLock<String> = OnceLock::new();
    if let Some(hash) = HASH.get() {
        return Ok(hash);
    }
    let hash = hash_password("dummy password for timing").map_err(|_| AuthError::Unavailable)?;
    Ok(HASH.get_or_init(|| hash))
}

fn unavailable(_: std::io::Error) -> AuthError {
    AuthError::Unavailable
}

impl Authority {
    pub(crate) fn new(signing_key: [u8; 32]) -> Self {
        Self { signing_key }
    }

    /// Run on a blocking thread. Unknown usernames still incur a password hash check.
    pub(crate) fn password_login(
        &self,
        store: &dyn AccountStore,
        username: &str,
        password: &str,
    ) -> Result<String, AuthError> {
        if username.len() > 128 || password.is_empty() {
            return Err(AuthError::InvalidCredentials);
        }
        let account = store.find_by_username(username).map_err(unavailable)?;
        let encoded = match &account {
            Some(account) => account.password_hash.as_str(),
            None => dummy_hash()?,
        };
        validate_password_hash(encoded)?;
        let matches = verify_password(encoded, password)?;
        match account {
            Some(account) if matches && account.active => self.issue_session(store, &account),
            _ => Err(AuthError::InvalidCredentials),
        }
    }

    fn issue_session(
        &self,
        store: &dyn AccountStore,
        account: &Account,
    ) -> Result<String, AuthError> {
        let claims = Claims {
            iss: ISSUER.into(),
            aud: AUDIENCE.into(),
            sub: account.id.clone(),
            jti: Uuid::new_v4().to_string(),
            exp: get_current_timestamp() + SESSION_SECONDS,
        };
        let token = self.sign(&claims)?;
        if !store
            .create_session(&claims.jti, account, claims.exp)
            .map_err(unavailable)?
        {
            // The password changed while it was being checked.
            return Err(AuthError::InvalidCredentials);
        }
        Ok(token)
    }

    fn sign(&self, claims: &Claims) -> Result<String, AuthError> {
        encode(
            &Header::new(Algorithm::HS256),
            claims,
            &EncodingKey::from_secret(&self.signing_key),
        )
        .map_err(|_| AuthError::Unavailable)
    }

    fn verify(
        &self,
        store: &dyn AccountStore,
        token: &str,
    ) -> Result<(Claims, Account, u64), AuthError> {
        let mut rules = Validation::new(Algorithm::HS256);
        rules.set_issuer(&[ISSUER]);
        rules.set_audience(&[AUDIENCE]);
        rules.set_required_spec_claims(&["iss", "aud", "sub", "exp"]);
        rules.leeway = 0;
        let claims = decode::<Claims>(token, &DecodingKey::from_secret(&self.signing_key), &rules)
            .map_err(|_| AuthError::InvalidSession)?
            .claims;
        let now = get_current_timestamp();
        let (account, expires) = store
            .find_session(&claims.jti, &claims.sub, now)
            .map_err(unavailable)?
            .ok_or(AuthError::InvalidSession)?;
        if !account.active || claims.exp <= now || claims.exp > expires {
            return Err(AuthError::InvalidSession);
        }
        Ok((claims, account, expires))
    }

    pub(crate) fn principal(
        &self,
        store: &dyn AccountStore,
        token: &str,
    ) -> Result<crate::SessionPrincipal, AuthError> {
        let (claims, account, _) = self.verify(store, token)?;
        Ok(crate::SessionPrincipal {
            account_id: account.id,
            username: account.username,
            display_name: account.display_name,
            avatar_url: account.avatar_url,
            role: account.role,
            remaining_seconds: claims.exp.saturating_sub(get_current_timestamp()),
        })
    }

    pub(crate) fn renew_session(
        &self,
        store: &dyn AccountStore,
        token: &str,
    ) -> Result<(String, crate::SessionPrincipal), AuthError> {
        let (mut claims, account, expires) = self.verify(store, token)?;
        let now = get_current_timestamp();
        claims.exp = expires.max(now + SESSION_SECONDS);
        let token = self.sign(&claims)?;
        if !store
            .renew_session(&claims.jti, claims.exp, now)
            .map_err(unavailable)?
        {
            return Err(AuthError::InvalidSession);
        }
        Ok((
            token,
            crate::SessionPrincipal {
                account_id: account.id,
                username: account.username,
                display_name: account.display_name,
                avatar_url: account.avatar_url,
                role: account.role,
                remaining_seconds: claims.exp - now,
            },
        ))
    }

    pub(crate) fn logout(&self, store: &dyn AccountStore, token: &str) -> Result<(), AuthError> {
        let (claims, _, _) = self.verify(store, token)?;
        store.delete_session(&claims.jti).map_err(unavailable)
    }

    pub(crate) fn create_member(
        &self,
        store: &dyn AccountStore,
        actor: &str,
        account: Account,
    ) -> Result<String, SetupError> {
        if store.find_by_username(&account.username)?.is_some() {
            return Err(SetupError::Invalid("Choose an unused username."));
        }
        store.create_member(actor, &account)?;
        Ok(account.id)
    }

    pub(crate) fn replace_password_hash(
        &self,
        store: &dyn AccountStore,
        username: &str,
        hash: String,
    ) -> Result<String, SetupError> {
        let mut account = store
            .find_by_username(username)?
            .filter(|account| account.active)
            .ok_or(SetupError::Denied)?;
        store.replace_hash(&account, &hash)?;
        account.password_hash = hash;
        self.issue_session(store, &account)
            .map_err(|_| SetupError::Storage)
    }
}

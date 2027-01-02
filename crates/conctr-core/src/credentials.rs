//! Target authentication material and shareable credential references.
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroize;

/// Stable credential reference stored by an endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CredentialId(Uuid);

impl From<Uuid> for CredentialId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}
impl From<CredentialId> for Uuid {
    fn from(id: CredentialId) -> Self {
        id.0
    }
}
impl std::fmt::Display for CredentialId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::str::FromStr for CredentialId {
    type Err = uuid::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Authentication configured for an outbound target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialKind {
    #[serde(rename = "oauth1")]
    OAuth1,
    #[serde(rename = "oauth2")]
    OAuth2,
    Jwt,
    Bearer,
    ApiKey,
    Basic,
    UsernamePassword,
}

impl CredentialKind {
    /// Methods supported by the credential catalog.
    pub const ALL: [Self; 7] = [
        Self::OAuth1,
        Self::OAuth2,
        Self::Jwt,
        Self::Bearer,
        Self::ApiKey,
        Self::Basic,
        Self::UsernamePassword,
    ];

    /// Stable storage and wire value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OAuth1 => "oauth1",
            Self::OAuth2 => "oauth2",
            Self::Jwt => "jwt",
            Self::Bearer => "bearer",
            Self::ApiKey => "api_key",
            Self::Basic => "basic",
            Self::UsernamePassword => "username_password",
        }
    }
}
impl std::str::FromStr for CredentialKind {
    type Err = InvalidCredential;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or(InvalidCredential("Unknown credential method."))
    }
}

/// Safe catalog data that can be sent to a management client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialSummary {
    /// Stable endpoint reference.
    pub id: CredentialId,
    /// Display name chosen by the operator.
    pub name: String,
    /// Public description visible in the workspace catalog.
    #[serde(default)]
    pub description: String,
    /// Public label for the configured account, header, or client.
    #[serde(default)]
    pub identifier: String,
    /// Creation and last modification times in Unix seconds, when recorded.
    pub created_on: Option<i64>,
    /// Last modification time in Unix seconds.
    pub modified_on: Option<i64>,
    /// Configured authentication method.
    pub kind: CredentialKind,
}

/// Write-only secret with explicit access and no Debug or Clone implementation.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(String);
impl From<String> for Secret {
    fn from(value: String) -> Self {
        Self(value)
    }
}
impl Secret {
    /// Borrow secret material for an authorized outbound authentication operation.
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// Location of an API key on outbound requests. Existing keys use a header.
#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiKeyPlacement {
    /// Use a named HTTP header.
    #[default]
    Header,
    /// Use a named URL query parameter.
    Query,
}

/// Material required by a target's configured authentication method.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CredentialMaterial {
    /// OAuth 1.0a consumer and access token pairs.
    #[serde(rename = "oauth1")]
    OAuth1 {
        consumer_key: Secret,
        consumer_secret: Secret,
        token: Secret,
        token_secret: Secret,
    },
    /// OAuth 2.0 client credentials grant.
    #[serde(rename = "oauth2")]
    OAuth2 {
        token_url: Secret,
        client_id: Secret,
        client_secret: Secret,
        scope: Option<Secret>,
    },
    /// Pre-issued JWT sent as a bearer token.
    Jwt { token: Secret },
    /// Opaque bearer access token.
    Bearer { token: Secret },
    /// API key sent in a named header.
    ApiKey {
        #[serde(default)]
        placement: ApiKeyPlacement,
        header: Secret,
        key: Secret,
    },
    /// HTTP Basic authentication.
    Basic { username: Secret, password: Secret },
    /// Generic username/password for connector-specific authentication.
    UsernamePassword { username: Secret, password: Secret },
}

/// Validation feedback that never includes submitted material.
#[derive(Debug)]
pub struct InvalidCredential(&'static str);
impl std::fmt::Display for InvalidCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for InvalidCredential {}
impl InvalidCredential {
    /// Safe validation message.
    pub fn message(&self) -> &'static str {
        self.0
    }
}

/// Normalize a display name and enforce the catalog length limit.
pub fn credential_name(name: &str) -> Result<&str, InvalidCredential> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
        return Err(InvalidCredential(
            "Enter a credential name of 1–100 characters.",
        ));
    }
    Ok(name)
}

impl CredentialMaterial {
    /// Authentication method represented by this material.
    pub fn kind(&self) -> CredentialKind {
        match self {
            Self::OAuth1 { .. } => CredentialKind::OAuth1,
            Self::OAuth2 { .. } => CredentialKind::OAuth2,
            Self::Jwt { .. } => CredentialKind::Jwt,
            Self::Bearer { .. } => CredentialKind::Bearer,
            Self::ApiKey { .. } => CredentialKind::ApiKey,
            Self::Basic { .. } => CredentialKind::Basic,
            Self::UsernamePassword { .. } => CredentialKind::UsernamePassword,
        }
    }

    /// Validate required fields before saving them.
    pub fn validate(&self) -> Result<(), InvalidCredential> {
        fn required(values: &[&Secret]) -> Result<(), InvalidCredential> {
            if values.iter().any(|value| {
                let text = value.expose();
                text.trim().is_empty() || text.len() > 8192 || text.chars().any(char::is_control)
            }) {
                return Err(InvalidCredential(
                    "Complete each required field with a single line of up to 8,192 bytes.",
                ));
            }
            Ok(())
        }
        match self {
            Self::OAuth1 {
                consumer_key,
                consumer_secret,
                token,
                token_secret,
            } => required(&[consumer_key, consumer_secret, token, token_secret]),
            Self::OAuth2 {
                token_url,
                client_id,
                client_secret,
                scope,
            } => {
                required(&[token_url, client_id, client_secret])?;
                if !matches!(url::Url::parse(token_url.expose()), Ok(url)
                    if url.scheme() == "https" && url.host().is_some() && url.username().is_empty()
                    && url.password().is_none() && url.fragment().is_none())
                {
                    return Err(InvalidCredential(
                        "Enter an HTTPS token URL without embedded credentials or a fragment.",
                    ));
                }
                if let Some(scope) = scope {
                    required(&[scope])?;
                }
                Ok(())
            }
            Self::Jwt { token } => {
                required(&[token])?;
                let mut parts = token.expose().split('.');
                if parts.clone().count() != 3
                    || !parts.all(|part| {
                        !part.is_empty()
                            && part.bytes().all(|byte| {
                                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')
                            })
                    })
                {
                    return Err(InvalidCredential(
                        "Enter a signed JWT in compact three-part format.",
                    ));
                }
                Ok(())
            }
            Self::Bearer { token } => {
                required(&[token])?;
                if !token.expose().bytes().all(|byte| byte.is_ascii_graphic()) {
                    return Err(InvalidCredential(
                        "Enter a token without spaces or non-ASCII characters.",
                    ));
                }
                Ok(())
            }
            Self::ApiKey {
                placement,
                header,
                key,
            } => {
                if *placement == ApiKeyPlacement::Query {
                    return required(&[header, key]);
                }
                required(&[header, key])?;
                if http::HeaderName::from_bytes(header.expose().as_bytes()).is_err()
                    || http::HeaderValue::from_str(key.expose()).is_err()
                {
                    return Err(InvalidCredential(
                        "Enter a valid HTTP header name and API key value.",
                    ));
                }
                Ok(())
            }
            Self::Basic { username, password } => {
                required(&[username, password])?;
                if username.expose().contains(':') {
                    return Err(InvalidCredential(
                        "A Basic authentication username cannot contain a colon.",
                    ));
                }
                Ok(())
            }
            Self::UsernamePassword { username, password } => required(&[username, password]),
        }
    }
}

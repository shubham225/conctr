/// Public session information. The signed token travels only in the HTTP cookie.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInfo {
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    /// Whether to show installation administration controls.
    pub installation_admin: bool,
    /// Calculated by the server so client clock skew cannot prevent sign-in.
    pub remaining_seconds: u64,
}

/// Changes the signed-in account may make to its own profile.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateProfile {
    pub display_name: String,
    pub avatar_url: Option<String>,
}

/// The first-run invitation unlocks password setup. Only a completed login
/// creates a session that can access workspace APIs.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum LoginOutcome {
    SetPassword,
    SignedIn,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub username: String,
    pub password: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct FirstPassword {
    pub username: String,
    pub temporary: String,
    pub password: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryRequest {
    pub username: String,
}

//! Workspace management contracts shared by server and clients.
use crate::credentials::{CredentialId, CredentialSummary};
use serde::{Deserialize, Serialize};

pub use conctr_core::{AVATAR_URLS, MemberPreview, Permission, WorkspaceColor, WorkspaceId};

fn active_by_default() -> bool {
    true
}

/// Visible workspace metadata. Public discovery can return entries the caller cannot open.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceSummary {
    pub id: WorkspaceId,
    pub name: String,
    pub description: String,
    pub public: bool,
    pub can_open: bool,
    /// Owner's account ID.
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub owner_name: String,
    /// Accent color for the workspace avatar.
    #[serde(default)]
    pub color: WorkspaceColor,
}

/// Workspace summary and effective capabilities for the signed-in account.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceDetails {
    pub workspace: WorkspaceSummary,
    pub permissions: Vec<Permission>,
    pub can_transfer: bool,
}

/// Initial workspace settings, private by default.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateWorkspace {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub public: bool,
    /// Accent color for the new workspace. Defaults to indigo.
    #[serde(default)]
    pub color: WorkspaceColor,
}

/// Settings to update.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateWorkspace {
    pub name: Option<String>,
    pub description: Option<String>,
    pub public: Option<bool>,
    /// Replacement accent color, when provided.
    #[serde(default)]
    pub color: Option<WorkspaceColor>,
}

/// A local account or team.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub id: String,
    pub name: String,
    /// Name shown in the product. Teams use their name.
    #[serde(default)]
    pub display_name: String,
    /// Team description; empty for accounts.
    #[serde(default)]
    pub description: String,
    /// Random members of a team, for its combined picture.
    #[serde(default)]
    pub members: Vec<MemberPreview>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    /// Inactive accounts cannot sign in.
    #[serde(default = "active_by_default")]
    pub active: bool,
    /// Whether this account has full installation administrator access.
    #[serde(default)]
    pub installation_admin: bool,
}

/// Access grant recipient.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipientKind {
    User,
    Team,
}

/// Directory entries and current workspace grants.
#[derive(Clone, Serialize, Deserialize)]
pub struct AccessDirectory {
    pub users: Vec<DirectoryEntry>,
    pub teams: Vec<DirectoryEntry>,
    pub grants: Vec<GrantChange>,
}

/// One direct user or team permission grant.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrantChange {
    pub recipient: RecipientKind,
    pub recipient_id: String,
    pub permission: Permission,
    pub enabled: bool,
}

/// A use grant on a credential for a named workspace.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CredentialShareChange {
    pub credential_id: CredentialId,
    pub recipient: WorkspaceId,
    pub enabled: bool,
}

/// A shared credential summary with its source and recipient.
#[derive(Clone, Serialize, Deserialize)]
pub struct CredentialShare {
    pub credential: CredentialSummary,
    pub source: WorkspaceId,
    pub source_name: String,
    pub recipient: WorkspaceId,
    pub recipient_name: String,
}

/// List shares visible to the caller in each direction.
#[derive(Clone, Serialize, Deserialize)]
pub struct CredentialShares {
    pub incoming: Vec<CredentialShare>,
    pub outgoing: Vec<CredentialShare>,
}

/// Team fields, for both creation and update.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTeam {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

/// Change membership of one local account in a team.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeamMembership {
    pub account_id: String,
    pub enabled: bool,
}

/// Select a new workspace owner by local account ID.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferOwnership {
    pub account_id: String,
}

/// Provision a local member with an initial password.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateUser {
    pub username: String,
    pub password: String,
    pub avatar_url: Option<String>,
    pub display_name: String,
}

/// Enable or disable a member account.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetUserActive {
    pub active: bool,
}

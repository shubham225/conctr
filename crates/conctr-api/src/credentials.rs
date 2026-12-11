//! Management HTTP contracts. Credential material only travels in writes.
use conctr_core::WorkspaceId;
pub use conctr_core::{
    ApiKeyPlacement, CredentialId, CredentialKind, CredentialMaterial, CredentialSummary, Secret,
};
use serde::{Deserialize, Serialize};

/// Create a credential with the supplied authentication material.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCredential {
    /// Public catalog description.
    #[serde(default)]
    pub description: String,
    /// Public catalog identifier supplied separately from encrypted material.
    #[serde(default)]
    pub identifier: String,
    pub name: String,
    pub material: CredentialMaterial,
}

/// Rename or rotate a credential. Omit material to preserve the stored value.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateCredential {
    /// Public catalog description.
    #[serde(default)]
    pub description: Option<String>,
    /// Public catalog identifier supplied separately from encrypted material.
    #[serde(default)]
    pub identifier: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<CredentialMaterial>,
}

/// A credential in the workspace catalog and its sharing metadata.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CredentialCatalogEntry {
    /// Credential summary without authentication material.
    pub credential: CredentialSummary,
    /// Workspace that owns this credential.
    pub source: WorkspaceId,
    /// Display name of the source workspace.
    pub source_name: String,
    /// Workspaces that can use this credential through an outgoing share.
    pub shared_with: Vec<CredentialRecipient>,
}

/// Recipient of an outgoing credential share.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CredentialRecipient {
    /// Recipient workspace.
    pub id: WorkspaceId,
    /// Display name of the recipient workspace.
    pub name: String,
}

//! Management HTTP contracts. Credential material only travels in writes.
pub use conctr_core::{
    CredentialId, CredentialKind, CredentialMaterial, CredentialSummary, Secret,
};
use serde::{Deserialize, Serialize};

/// Create a credential with the supplied authentication material.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCredential {
    pub name: String,
    pub material: CredentialMaterial,
}

/// Rename or rotate a credential. Omit material to preserve the stored value.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateCredential {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<CredentialMaterial>,
}

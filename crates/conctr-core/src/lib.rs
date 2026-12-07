//! Reserved for Conctr domain values and business rules.

mod credentials;
pub use credentials::{
    CredentialId, CredentialKind, CredentialMaterial, CredentialSummary, InvalidCredential, Secret,
    credential_name,
};

mod workspaces;
pub use workspaces::{Permission, WorkspaceColor, WorkspaceId};

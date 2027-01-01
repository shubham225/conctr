//! Reserved for Conctr domain values and business rules.

mod avatars;
pub use avatars::AVATAR_URLS;

mod credentials;
pub use credentials::{
    ApiKeyPlacement, CredentialId, CredentialKind, CredentialMaterial, CredentialSummary,
    InvalidCredential, Secret, credential_name,
};

mod workspaces;
pub use workspaces::{Permission, WorkspaceColor, WorkspaceId};

//! Reserved for Conctr domain values and business rules.

mod avatars;
pub use avatars::AVATAR_URLS;

mod audit;
pub use audit::{Audit, ServiceError};

pub mod teams;
pub use teams::{MemberPreview, Team, TeamInput, TeamRepository};

mod credentials;
pub use credentials::{
    ApiKeyPlacement, CredentialId, CredentialKind, CredentialMaterial, CredentialSummary,
    InvalidCredential, Secret, credential_name,
};

pub mod workspaces;
pub use workspaces::{
    NewWorkspace, Permission, Workspace, WorkspaceChanges, WorkspaceColor, WorkspaceId,
    WorkspaceRepository,
};

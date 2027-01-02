use serde::{Deserialize, Serialize};
use uuid::Uuid;

mod service;
pub use service::{
    NewWorkspace, Workspace, WorkspaceChanges, WorkspaceRepository, create, delete, get, list,
    update,
};

/// Stable identifier for an integration workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkspaceId(Uuid);

impl From<Uuid> for WorkspaceId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<WorkspaceId> for Uuid {
    fn from(id: WorkspaceId) -> Self {
        id.0
    }
}

impl std::fmt::Display for WorkspaceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for WorkspaceId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Accent color displayed with a workspace's name.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceColor {
    /// Indigo, the default for existing and new workspaces.
    #[default]
    Indigo,
    /// Teal.
    Teal,
    /// Coral.
    Coral,
    /// Pink.
    Pink,
    /// Blue.
    Blue,
    /// Violet.
    Violet,
}

impl WorkspaceColor {
    /// The supported colors in picker order.
    pub const ALL: [Self; 6] = [
        Self::Indigo,
        Self::Teal,
        Self::Coral,
        Self::Pink,
        Self::Blue,
        Self::Violet,
    ];

    /// Stable key used by storage and the management API.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Indigo => "indigo",
            Self::Teal => "teal",
            Self::Coral => "coral",
            Self::Pink => "pink",
            Self::Blue => "blue",
            Self::Violet => "violet",
        }
    }
}

macro_rules! permissions {
    ($($variant:ident => $key:literal, $label:literal;)*) => {
        /// Workspace capabilities recognized by this version of Conctr.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum Permission {
            $(#[doc = $label] #[serde(rename = $key)] $variant,)*
        }

        impl Permission {
            /// All supported permissions, in display order.
            pub const ALL: &[Self] = &[$(Self::$variant,)*];

            /// Stable persistence and API key.
            pub const fn key(self) -> &'static str {
                match self { $(Self::$variant => $key,)* }
            }

            /// Human-readable capability label.
            pub const fn label(self) -> &'static str {
                match self { $(Self::$variant => $label,)* }
            }
        }
    };
}

permissions! {
    Read => "workspace.read", "Open workspace";
    Update => "workspace.update", "Edit workspace settings";
    Visibility => "workspace.visibility.update", "Change workspace visibility";
    ManageAccess => "workspace.access.manage", "Manage access";
    ReadCredentials => "credential.read", "View credential summaries";
    CreateCredentials => "credential.create", "Create credentials";
    UpdateCredentials => "credential.update", "Edit credentials";
    DeleteCredentials => "credential.delete", "Delete credentials";
    UseCredentials => "credential.use", "Use shared credentials";
    ShareCredentials => "credential.share", "Share credentials";
}

impl Permission {
    /// Whether the capability is reserved for installation administrators.
    pub const fn administrator_only(self) -> bool {
        matches!(self, Self::Update | Self::Visibility | Self::ManageAccess)
    }
}

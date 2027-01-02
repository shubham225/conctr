//! Local account authentication and revocable Conctr API sessions.
//! HTTP cookies and Dioxus types belong in the transport adapter.
mod account;
pub mod account_provisioner;
mod attempts;
mod authority;

pub use account::{Account, Role};
pub use attempts::LoginAttempts;
pub(crate) use authority::Authority;
pub use authority::{AuthError, SESSION_SECONDS};

mod recovery;
mod store;
mod workspace;
pub use store::AccountStore;
pub use workspace::{PasswordLogin, RenewedSession, SessionPrincipal, WorkspaceAuth};

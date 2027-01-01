//! Shared product UI and routing for Conctr launchers.
mod credentials;
mod dashboard;
mod profile;
mod routes;
mod shell;
mod sign_in;
mod workspaces;
use shell::Shell;

/// Host the management router alongside the server-rendered product app.
///
/// Supply validated workspace settings after initializing process logging.
///
/// # Errors
///
/// Returns an error when workspace storage or account setup fails.
///
/// # Panics
///
/// Dioxus panics if the HTTP listener cannot bind or serving fails.
#[cfg(feature = "server")]
pub fn serve_workspace(workspace: &conctr_config::WorkspaceConfig) -> Result<(), String> {
    use dioxus::server::{DioxusRouterExt, ServeConfig};

    let management = conctr_api_dioxus::initialize(workspace)?;
    tracing::info!("workspace.initialized");

    dioxus::serve(move || {
        let management = management.clone();
        async move {
            Ok(management.merge(
                dioxus::server::axum::Router::new()
                    .serve_dioxus_application(ServeConfig::default(), App),
            ))
        }
    })
}
pub use routes::Route;

use dioxus::prelude::*;

/// Call before launching a native renderer. Dioxus installs its local development
/// URL during launch. Packaged clients should send passwords only to an explicit
/// HTTPS endpoint chosen when building the app.
///
/// # Errors
///
/// Returns an error if the origin is invalid, absent in a release build, or
/// conflicts with an already configured Dioxus server URL.
pub fn configure_native_api() -> Result<(), &'static str> {
    static CONFIGURED: std::sync::OnceLock<Result<(), &'static str>> = std::sync::OnceLock::new();
    *CONFIGURED.get_or_init(|| {
        let Some(origin) = option_env!("CONCTR_NATIVE_API_ORIGIN") else {
            return if cfg!(debug_assertions) {
                Ok(())
            } else {
                Err("Build native clients with an HTTPS CONCTR_NATIVE_API_ORIGIN.")
            };
        };
        let origin = native_origin(origin).ok_or(
            "CONCTR_NATIVE_API_ORIGIN must be an HTTPS origin with no credentials, path, query or fragment.",
        )?;
        match dioxus::fullstack::get_server_url() {
            "" => dioxus::fullstack::set_server_url(origin),
            existing if existing == origin => {}
            _ => return Err("Dioxus already has a different server URL."),
        }
        Ok(())
    })
}

fn native_origin(origin: &str) -> Option<&str> {
    let origin = origin.strip_suffix('/').unwrap_or(origin);
    let authority = origin.strip_prefix("https://")?;
    if authority.is_empty()
        || authority.contains(['/', '\\', '?', '#', '@'])
        || origin.chars().any(char::is_whitespace)
        || origin.chars().any(char::is_control)
    {
        return None;
    }
    url::Url::parse(origin).ok()?;
    Some(origin)
}

#[cfg(test)]
mod tests {
    use super::native_origin;

    #[test]
    fn native_origin_accepts_only_an_https_authority() {
        assert_eq!(
            native_origin("https://example.test/"),
            Some("https://example.test")
        );
        assert_eq!(
            native_origin("https://[::1]:8443"),
            Some("https://[::1]:8443")
        );
        for invalid in [
            "http://example.test",
            "https://",
            "https://example.test:abc",
            "https://example.test/workspace",
            "https://example.test//",
            "https://example.test?query",
            "https://example.test#fragment",
            "https://user@example.test",
        ] {
            assert_eq!(native_origin(invalid), None, "{invalid}");
        }
    }
}

/// Shared application. Native launchers may supply their own window title bar.
#[component]
pub fn App() -> Element {
    rsx! { AppWithTitlebar {} }
}

/// Shared application with an optional platform-provided title bar.
#[component]
pub fn AppWithTitlebar(#[props(default)] window_titlebar: Option<Element>) -> Element {
    use_context_provider(|| window_titlebar);
    rsx! { sign_in::SessionGate {} }
}

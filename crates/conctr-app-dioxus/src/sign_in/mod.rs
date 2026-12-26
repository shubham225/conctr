//! The UI remembers only the account name and expiry. The browser or native
//! HTTP cookie jar automatically attaches the secret cookie to API requests.
use crate::{Route, workspaces::WorkspaceNavigation};
mod form;
mod recovery_form;
mod scenes;
use conctr_api_dioxus::{SessionInfo, current_session, renew_session};
use conctr_ui_dioxus::{
    assets::images,
    composed::loading::ConctrLoader,
    ui::{
        theme::{Theme, ThemeProvider},
        toast::{ToastType, use_toast},
    },
};
use dioxus::prelude::*;
use form::LoginForm;
use web_time::{Duration, Instant};

#[css_module("/src/sign_in/style.css")]
struct Styles;
const CSS: Asset = asset!("/src/sign_in/style.css", AssetOptions::css_module());

pub(super) type SessionState = Signal<Option<SessionInfo>>;

#[component]
pub(super) fn SessionGate() -> Element {
    let session = use_context_provider(|| Signal::new(None::<SessionInfo>));
    let ready = use_signal(|| false);
    let titlebar = use_context::<Option<Element>>();

    let dark = use_signal(|| false);
    let creating = use_signal(|| false);
    let current = use_signal(|| None);
    use_context_provider(|| WorkspaceNavigation {
        current,
        creating,
        dark,
    });

    let remaining_seconds = session.read().as_ref().map(|info| info.remaining_seconds);

    // If used logged-in then render to SignedIn Element
    if let Some(remaining_seconds) = remaining_seconds {
        return rsx! { SignedIn { remaining_seconds } };
    }

    rsx! {
        document::Stylesheet { href: CSS }
        document::Title { "Sign in | Conctr" }

        ThemeProvider { theme: Theme::Light,
            div { class: "flex min-h-svh flex-col bg-card",
                {titlebar}
                if !ready() {
                  SessionCheck { ready }
                } else {
                  main { class: "grid flex-1 grid-cols-[minmax(0,1.42fr)_minmax(21rem,1fr)] [@media(max-width:46.25rem)]:grid-cols-1",
                    scenes::ScenePanel {}
                    section { class: "grid place-items-center px-8 py-12 [@media(max-width:46.25rem)]:px-6 [@media(max-width:46.25rem)]:py-8 [&_h1]:text-2xl",
                      div { class: "grid w-full max-w-[23rem] gap-6",
                        img { class: "size-12", alt: "", src: images::HUB }
                        LoginForm {}
                      }
                    }
                  }
                }
            }
        }
    }
}

#[component]
fn SessionCheck(mut ready: Signal<bool>) -> Element {
    let mut session = use_context::<SessionState>();
    let toast = use_toast();

    // Run after hydration so the initial response can be shared safely.
    use_effect(move || {
        spawn(async move {
            let result = current_session().await;
            if let Err(error) = &result {
                let status = match error {
                    ServerFnError::ServerError { code, .. } => Some(*code),
                    _ => None,
                };
                tracing::warn!(status, "client.session_check.failed");
            }
            match result {
                Ok(info) => session.set(info),
                Err(ServerFnError::ServerError { code: 403, .. }) => toast.push(
                    "Session check blocked",
                    "Open the localhost address printed by the server, or use the configured public HTTPS address.",
                    ToastType::Warning,
                ),
                Err(_) => toast.push(
                    "Session check failed",
                    "Make sure the Conctr fullstack server is running, then sign in again.",
                    ToastType::Error,
                ),
            }
            ready.set(true);
        });
    });

    rsx! { ConctrLoader { fullscreen: true, text: "Checking your session…" } }
}

#[component]
fn SignedIn(remaining_seconds: u64) -> Element {
    const ACTIVITY_INTERVAL: Duration = Duration::from_secs(5 * 60);
    const EXPIRY_LEAD: Duration = Duration::from_secs(30);
    let mut session = use_context::<SessionState>();
    let mut activity = use_signal(|| false);

    // One task serializes renewals. Idle tabs also recheck at expiry, since
    // another tab may have renewed the same cookie.
    use_future(move || async move {
        let mut deadline = Instant::now() + Duration::from_secs(remaining_seconds);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            // Leave time to renew a nearly expired cookie, including after a reload.
            let delay = if remaining > EXPIRY_LEAD {
                (remaining - EXPIRY_LEAD).min(ACTIVITY_INTERVAL)
            } else {
                remaining
            };
            wait(delay).await;

            let active = *activity.peek();
            if active {
                activity.set(false);
                match renew_session().await {
                    Ok(info) => {
                        deadline = Instant::now() + Duration::from_secs(info.remaining_seconds);
                        continue;
                    }
                    Err(ServerFnError::ServerError { code: 401, .. }) => {
                        session.set(None);
                        break;
                    }
                    Err(_) => {
                        // Retry activity after transient network failures.
                        activity.set(true);
                    }
                }
            }

            if Instant::now() >= deadline {
                match current_session().await {
                    Ok(Some(info)) if info.remaining_seconds > 0 => {
                        deadline = Instant::now() + Duration::from_secs(info.remaining_seconds);
                    }
                    _ => {
                        // Input received during the check can only renew a valid cookie.
                        session.set(None);
                        break;
                    }
                }
            }
        }
    });

    rsx! {
        div {
            class: "contents",
            onkeydown: move |_| activity.set(true),
            onpointerdown: move |_| activity.set(true),
            onpointermove: move |_| {
                if !*activity.peek() {
                    activity.set(true);
                }
            },
            onwheel: move |_| activity.set(true),
            Router::<Route> {}
        }
    }
}

async fn wait(duration: Duration) {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(
        u32::try_from(duration.as_millis())
            .unwrap_or(u32::MAX)
            .max(1),
    )
    .await;
    #[cfg(not(target_arch = "wasm32"))]
    tokio::time::sleep(duration).await;
}

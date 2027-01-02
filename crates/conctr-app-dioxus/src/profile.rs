//! Avatar display, avatar selection and the signed-in account's profile page.
use conctr_api_dioxus::{AVATAR_URLS, UpdateProfile};
use conctr_ui_dioxus::ui::{
    avatar::{Avatar, AvatarFallback, AvatarImage},
    button::Button,
    input::Input,
    label::Label,
};
use dioxus::prelude::*;
use icons;

/// A profile picture on a rounded tile, or the name's initial when none is set.
#[component]
pub(crate) fn AccountAvatar(
    url: Option<String>,
    name: String,
    #[props(default = "size-8".to_string())] class: String,
) -> Element {
    let initial = name.chars().next().unwrap_or('?').to_uppercase();
    rsx! {
        Avatar { class: "rounded-[28%] bg-secondary after:rounded-[28%] {class}",
            // Avatars are transparent, so the initial must not be drawn behind them.
            if let Some(src) = url {
                AvatarImage { key: "{src}", src: src.clone(), alt: "", class: "rounded-none object-contain p-[8%]" }
            } else {
                AvatarFallback { class: "rounded-[28%]", "{initial}" }
            }
        }
    }
}

/// Radio group of the available profile pictures.
#[component]
pub(crate) fn AvatarPicker(mut selected: Signal<Option<String>>) -> Element {
    rsx! {
        fieldset { class: "grid min-w-0 gap-2",
            legend { class: "mb-2 text-sm font-medium", "Choose an avatar" }
            div { class: "grid grid-cols-4 gap-2 sm:grid-cols-6",
                for (index, url) in AVATAR_URLS.into_iter().enumerate() {
                    label { key: "{url}", class: "cursor-pointer",
                        input {
                            r#type: "radio",
                            name: "avatar",
                            class: "peer sr-only",
                            aria_label: "Avatar {index + 1}",
                            checked: selected.read().as_deref() == Some(url),
                            onchange: move |_| selected.set(Some(url.to_string())),
                        }
                        span { class: "grid aspect-square place-items-center rounded-xl border border-border bg-secondary p-2 hover:border-primary peer-checked:border-primary peer-checked:ring-2 peer-checked:ring-primary peer-focus-visible:outline-2 peer-focus-visible:outline-offset-4",
                            img { class: "size-full object-contain", src: url, alt: "" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(crate) fn ProfilePage() -> Element {
    let mut session = use_context::<crate::sign_in::SessionState>();
    let current = session.peek().clone();
    let username = current
        .as_ref()
        .map_or_else(String::new, |info| info.username.clone());
    let mut display_name = use_signal(|| {
        current
            .as_ref()
            .map_or_else(String::new, |info| info.display_name.clone())
    });
    let selected = use_signal(|| current.as_ref().and_then(|info| info.avatar_url.clone()));
    let mut busy = use_signal(|| false);
    let mut status = use_signal(|| None::<String>);
    rsx! {
        form { method: "post", class: "mx-auto grid w-full max-w-xl content-start gap-4",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() { return; }
                let input = UpdateProfile { display_name: display_name(), avatar_url: selected() };
                busy.set(true);
                status.set(None);
                spawn(async move {
                    match conctr_api_dioxus::update_profile(input).await {
                        Ok(()) => match conctr_api_dioxus::current_session().await {
                            Ok(info) => {
                                session.set(info);
                                status.set(Some("Profile saved".into()));
                            }
                            Err(_) => status.set(Some("Profile saved. Reload to see it.".into())),
                        },
                        Err(error) => status.set(Some(error.to_string())),
                    }
                    busy.set(false);
                });
            },
            h1 { class: "text-2xl font-semibold", "Profile" }
            div { class: "flex items-center gap-4 rounded-2xl border border-border bg-card p-4",
                AccountAvatar { url: selected(), name: display_name(), class: "size-24" }
                div { class: "grid min-w-0 gap-1",
                    p { class: "wrap-anywhere text-xl font-semibold", "{display_name}" }
                    p { class: "wrap-anywhere text-sm text-muted-foreground", "Signed in as {username}" }
                }
            }
            div { class: "grid gap-2",
                Label { html_for: "profile-display-name", "Display name" }
                Input { id: "profile-display-name", value: display_name(), required: true,
                    oninput: move |event: FormEvent| display_name.set(event.value()) }
            }
            AvatarPicker { selected }
            if let Some(message) = status() { p { role: "status", class: "text-sm", "{message}" } }
            div { class: "flex justify-end",
                Button { button_type: "submit", disabled: busy(), "Save profile" }
            }
        }
    }
}

/// A team's picture: up to three of its members overlapped.
#[component]
pub(crate) fn TeamAvatars(members: Vec<conctr_api_dioxus::MemberPreview>) -> Element {
    rsx! {
        div { class: "flex shrink-0 -space-x-2", aria_hidden: "true",
            if members.is_empty() {
                Avatar { class: "size-8", AvatarFallback { icons::Users { class: "size-4" } } }
            }
            for (index, member) in members.into_iter().enumerate() {
                AccountAvatar { key: "{index}", url: member.avatar_url, name: member.display_name, class: "isolate size-9 rounded-full after:rounded-full ring-2 ring-card [&_img]:p-[16%]" }
            }
        }
    }
}

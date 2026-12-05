use super::{Editor, kind_label, message};
use conctr_api_dioxus::{
    CreateCredential, CredentialKind, CredentialMaterial, Secret, UpdateCredential,
    create_credential, delete_credential, update_credential,
};
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertVariant},
    button::{Button, ButtonVariant},
    dialog::{DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle},
    input::InputType,
    input_group::{InputGroup, InputGroupInput},
    label::Label,
    select::{Select, SelectContent, SelectOption, SelectTrigger, SelectValue},
};
use dioxus::prelude::*;

#[component]
pub(super) fn CredentialEditor(
    edit: Editor,
    busy: Signal<bool>,
    on_cancel: EventHandler<()>,
    on_saved: EventHandler<&'static str>,
) -> Element {
    let (id, initial_name, initial_kind) = match &edit {
        Editor::Create => (None, "", CredentialKind::ApiKey),
        Editor::Edit(entry) => (Some(entry.id), entry.name.as_str(), entry.kind),
    };
    let mut method = use_signal(|| initial_kind);
    let mut rotate = use_signal(|| false);
    let mut confirming = use_signal(|| false);
    let mut busy = busy;
    let mut failure = use_signal(|| None::<String>);
    let show_material = id.is_none() || rotate();
    let kind = method();

    rsx! {
        DialogBody {
            DialogHeader { class: "text-start",
                DialogTitle {
                    if id.is_some() { "Edit credential" } else { "New credential" }
                }
                DialogDescription {
                    if id.is_some() { "Rename this credential or replace its saved authentication details." }
                    else { "Choose how the target accepts authentication." }
                }
            }
            if let Some(error) = failure.read().as_deref() {
                Alert { variant: AlertVariant::Destructive, "{error}" }
            }
            if confirming() {
                div { class: "grid gap-4", role: "alert",
                    p { class: "wrap-anywhere text-sm", "Delete {initial_name}? An endpoint using this credential will lose access." }
                    DialogFooter {
                        Button { variant: ButtonVariant::Destructive, disabled: busy(), onclick: move |_| {
                            let Some(id) = id else { return; };
                            if busy() { return; }
                            busy.set(true);
                            failure.set(None);
                            spawn(async move {
                                match delete_credential(id).await {
                                    Ok(()) => on_saved.call("Credential deleted."),
                                    Err(error) => {
                                        failure.set(Some(message(&error).to_owned()));
                                        busy.set(false);
                                    }
                                }
                            });
                        }, if busy() { "Deleting…" } else { "Delete credential" } }
                        Button { variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| confirming.set(false), "Go back" }
                    }
                }
            } else {
                form { class: "grid gap-4", method: "post",
                    onsubmit: move |event| {
                        event.prevent_default();
                        if busy() { return; }
                        let mut values = event.values();
                        let mut take = |name: &str| take_text(&mut values, name);
                        let name = take("credential-name");
                        let material = show_material.then(|| material(kind, take));
                        failure.set(None);
                        busy.set(true);
                        spawn(async move {
                            let result = match (id, material) {
                                (Some(id), material) => update_credential(id, UpdateCredential { name, material }).await,
                                (None, Some(material)) => create_credential(CreateCredential { name, material }).await,
                                (None, None) => unreachable!("new credentials always use authentication material"),
                            };
                            match result {
                                Ok(_) => on_saved.call(if id.is_some() { "Credential saved." } else { "Credential added." }),
                                Err(error) => {
                                    failure.set(Some(message(&error).to_owned()));
                                    busy.set(false);
                                }
                            }
                        });
                    },
                    div { class: "grid gap-2",
                        Label { html_for: "credential-name", "Name" }
                        InputGroup {
                            InputGroupInput { id: "credential-name", name: "credential-name",
                                value: initial_name, readonly: busy(), autocomplete: "off", required: true }
                        }
                    }
                    if show_material {
                        fieldset { class: "grid min-w-0 gap-2", disabled: busy(),
                            legend { class: "mb-2 text-sm font-medium", "Authentication method" }
                            Select { class: "w-full", default_value: kind_label(initial_kind),
                                on_change: move |value: Option<String>| {
                                    if !busy() && let Some(kind) = CredentialKind::ALL.into_iter()
                                        .find(|kind| value.as_deref() == Some(kind_label(*kind))) {
                                        method.set(kind);
                                    }
                                },
                                SelectTrigger {
                                    span { class: "sr-only", "Authentication method" }
                                    SelectValue {}
                                }
                                SelectContent { class: "w-full",
                                    for option in CredentialKind::ALL {
                                        SelectOption { key: "{option.as_str()}", value: kind_label(option), "{kind_label(option)}" }
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "grid gap-2 border-t border-border pt-4",
                            p { class: "text-sm text-muted-foreground", "{kind_label(initial_kind)} authentication" }
                            Button { button_type: "button", variant: ButtonVariant::Outline,
                                disabled: busy(), onclick: move |_| rotate.set(true), "Replace authentication details"
                            }
                        }
                    }
                    if show_material {
                        fieldset { key: "{kind.as_str()}", class: "grid min-w-0 gap-3", disabled: busy(),
                            legend { class: "sr-only", "Authentication details" }
                            for &(field, label, secret, required) in fields(kind) {
                                div { key: "{field}", class: "grid gap-2",
                                    Label { html_for: field, "{label}" }
                                    InputGroup {
                                        InputGroupInput { id: field, name: field,
                                            r#type: if secret { InputType::Password } else { InputType::Text },
                                            autocomplete: if secret { "new-password" } else { "off" },
                                            required,
                                        }
                                    }
                                }
                            }
                        }
                    }
                    DialogFooter { class: "border-t border-border pt-4",
                        Button { button_type: "submit", disabled: busy(), if busy() { "Saving…" } else { "Save credential" } }
                        Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                        if id.is_some() {
                            Button { button_type: "button", variant: ButtonVariant::Ghost, class: "text-destructive",
                                disabled: busy(), onclick: move |_| { failure.set(None); confirming.set(true); }, "Delete"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn take_text(values: &mut [(String, dioxus::html::FormValue)], name: &str) -> String {
    match values.iter_mut().find(|(key, _)| key == name) {
        Some((_, dioxus::html::FormValue::Text(value))) => std::mem::take(value),
        _ => String::new(),
    }
}

type Field = (&'static str, &'static str, bool, bool);

fn fields(kind: CredentialKind) -> &'static [Field] {
    match kind {
        CredentialKind::OAuth1 => &[
            ("consumer-key", "Consumer key", false, true),
            ("consumer-secret", "Consumer secret", true, true),
            ("token", "Access token", true, true),
            ("token-secret", "Access token secret", true, true),
        ],
        CredentialKind::OAuth2 => &[
            ("token-url", "Token URL", false, true),
            ("client-id", "Client ID", false, true),
            ("client-secret", "Client secret", true, true),
            ("scope", "Scope (optional)", false, false),
        ],
        CredentialKind::Jwt => &[("token", "Signed JWT", true, true)],
        CredentialKind::Bearer => &[("token", "Access token", true, true)],
        CredentialKind::ApiKey => &[
            ("header", "Header name", false, true),
            ("key", "API key", true, true),
        ],
        CredentialKind::Basic | CredentialKind::UsernamePassword => &[
            ("username", "Username", false, true),
            ("password", "Password", true, true),
        ],
    }
}

fn material(kind: CredentialKind, mut take: impl FnMut(&str) -> String) -> CredentialMaterial {
    let mut secret = |field: &str| Secret::from(take(field));
    match kind {
        CredentialKind::OAuth1 => CredentialMaterial::OAuth1 {
            consumer_key: secret("consumer-key"),
            consumer_secret: secret("consumer-secret"),
            token: secret("token"),
            token_secret: secret("token-secret"),
        },
        CredentialKind::OAuth2 => {
            let token_url = secret("token-url");
            let client_id = secret("client-id");
            let client_secret = secret("client-secret");
            let scope = take("scope");
            CredentialMaterial::OAuth2 {
                token_url,
                client_id,
                client_secret,
                scope: (!scope.trim().is_empty()).then(|| scope.into()),
            }
        }
        CredentialKind::Jwt => CredentialMaterial::Jwt {
            token: secret("token"),
        },
        CredentialKind::Bearer => CredentialMaterial::Bearer {
            token: secret("token"),
        },
        CredentialKind::ApiKey => CredentialMaterial::ApiKey {
            header: secret("header"),
            key: secret("key"),
        },
        CredentialKind::Basic => CredentialMaterial::Basic {
            username: secret("username"),
            password: secret("password"),
        },
        CredentialKind::UsernamePassword => CredentialMaterial::UsernamePassword {
            username: secret("username"),
            password: secret("password"),
        },
    }
}

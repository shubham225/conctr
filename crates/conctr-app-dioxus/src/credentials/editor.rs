use super::{Editor, kind_label, message};
use conctr_api_dioxus::{
    CreateCredential, CredentialKind, CredentialMaterial, Secret, UpdateCredential, WorkspaceId,
    create_credential, delete_credential, update_credential,
};
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertDescription, AlertTitle, AlertVariant},
    badge::{Badge, BadgeVariant},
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
    workspace: WorkspaceId,
    can_update: bool,
    can_delete: bool,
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
    let mut confirming = use_signal(|| id.is_some() && !can_update && can_delete);
    let mut busy = busy;
    let mut failure = use_signal(|| None::<String>);
    let show_material = id.is_none() || rotate();
    let kind = method();

    rsx! {
        DialogBody { class: "gap-0",
            DialogHeader { class: "flex-row items-start gap-3 border-b border-border bg-background px-4 py-5 text-start sm:px-6",
                span { class: "grid size-10 shrink-0 place-items-center rounded-md bg-muted text-primary", aria_hidden: "true",
                    icons::KeyRound { class: "size-5" }
                }
                div { class: "grid gap-1",
                    DialogTitle { class: "font-heading text-xl leading-normal",
                        if confirming() { "Delete credential?" }
                        else if id.is_some() { "Edit credential" }
                        else { "New credential" }
                    }
                    DialogDescription {
                        if confirming() { "Review the impact before deleting this credential." }
                        else if id.is_some() { "Update the name or replace the authentication details." }
                        else { "Save authentication details for an outbound endpoint." }
                    }
                }
            }
            if let Some(error) = failure.read().as_deref() {
                div { class: "px-4 pt-4 sm:px-6",
                    Alert { variant: AlertVariant::Destructive, "{error}" }
                }
            }
            if confirming() {
                div { class: "px-4 py-5 sm:px-6",
                    Alert { variant: AlertVariant::Destructive,
                        AlertTitle { class: "wrap-anywhere", "{initial_name}" }
                        AlertDescription { "This deletes the credential and revokes all of its workspace shares." }
                    }
                }
                DialogFooter { class: "flex-col border-t border-border bg-background px-4 py-4 sm:px-6",
                    Button { variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| {
                        if can_update {
                            failure.set(None);
                            confirming.set(false);
                        } else {
                            on_cancel.call(());
                        }
                    }, if can_update { "Go back" } else { "Cancel" } }
                    Button { variant: ButtonVariant::Destructive, disabled: busy(), onclick: move |_| {
                        let Some(id) = id else { return; };
                        if busy() { return; }
                        busy.set(true);
                        failure.set(None);
                        spawn(async move {
                            match delete_credential(workspace, id).await {
                                Ok(()) => on_saved.call("Credential deleted."),
                                Err(error) => {
                                    failure.set(Some(message(&error).to_owned()));
                                    busy.set(false);
                                }
                            }
                        });
                    }, if busy() { "Deleting…" } else { "Delete credential" } }
                }
            } else {
                form { method: "post",
                    onsubmit: move |event| {
                        event.prevent_default();
                        if busy() || (id.is_some() && !can_update) { return; }
                        let mut values = event.values();
                        let mut take = |name: &str| take_text(&mut values, name);
                        let name = take("credential-name");
                        let material = show_material.then(|| material(kind, take));
                        failure.set(None);
                        busy.set(true);
                        spawn(async move {
                            let result = match (id, material) {
                                (Some(id), material) => update_credential(workspace, id, UpdateCredential { name, material }).await,
                                (None, Some(material)) => create_credential(workspace, CreateCredential { name, material }).await,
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
                    div { class: "grid gap-5 px-4 py-5 sm:px-6",
                        div { class: "grid gap-2",
                            Label { html_for: "credential-name", "Credential name" }
                            InputGroup {
                                InputGroupInput { id: "credential-name", name: "credential-name",
                                    value: initial_name, readonly: busy(), autocomplete: "off", required: true }
                            }
                        }
                        section { class: "grid min-w-0 gap-4 rounded-lg border border-border bg-background p-4", aria_labelledby: "credential-authentication",
                            h4 { id: "credential-authentication", class: "font-heading text-sm font-semibold", "Authentication" }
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
                                        SelectContent { class: "w-full data-[state=closed]:hidden",
                                            for option in CredentialKind::ALL {
                                                SelectOption { key: "{option.as_str()}", value: kind_label(option), "{kind_label(option)}" }
                                            }
                                        }
                                    }
                                }
                            } else {
                                div { class: "grid justify-items-start gap-3",
                                    Badge { variant: BadgeVariant::Secondary, class: "whitespace-normal", "{kind_label(initial_kind)}" }
                                    p { class: "text-sm text-muted-foreground", "Saved authentication values are hidden." }
                                    Button { button_type: "button", variant: ButtonVariant::Outline,
                                        disabled: busy(), onclick: move |_| rotate.set(true), "Replace authentication details"
                                    }
                                }
                            }
                            if show_material {
                                fieldset { key: "{kind.as_str()}", class: "grid min-w-0 gap-x-4 gap-y-3 sm:grid-cols-2", disabled: busy(),
                                    legend { class: "sr-only", "Authentication details" }
                                    for &(field, label, secret, required) in fields(kind) {
                                        div { key: "{field}", class: if field == "token-url" || fields(kind).len() == 1 { "grid min-w-0 gap-2 sm:col-span-2" } else { "grid min-w-0 gap-2" },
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
                        }
                    }
                    DialogFooter { class: "flex-col gap-2 border-t border-border bg-background px-4 py-4 sm:px-6",
                        if id.is_some() && can_delete {
                            Button { button_type: "button", variant: ButtonVariant::Ghost, class: "text-destructive sm:me-auto",
                                disabled: busy(), onclick: move |_| { failure.set(None); confirming.set(true); }, "Delete"
                            }
                        }
                        Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                        Button { button_type: "submit", disabled: busy() || (id.is_some() && !can_update),
                            if busy() { "Saving…" } else if id.is_some() { "Save changes" } else { "Add credential" }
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

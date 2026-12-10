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
    field::FieldLabel,
    input::InputType,
    input_group::{InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput},
    label::Label,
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
    let mut revealed = use_signal(|| None::<&'static str>);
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
                        else { "Save authentication details to reuse across connections." }
                    }
                }
            }
            if confirming() && let Some(error) = failure.read().as_deref() {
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
                        let material = show_material.then(|| {
                            material(kind, |field| take(&format!("{}-{field}", kind.as_str())))
                        });
                        revealed.set(None);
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
                                    div { class: "grid gap-2 sm:grid-cols-2",
                                        for option in CredentialKind::ALL {
                                            FieldLabel { key: "{option.as_str()}",
                                                class: "w-full cursor-pointer items-start gap-3 rounded-lg border border-border bg-card p-3 hover:border-ring has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-ring",
                                                input { r#type: "radio", name: "authentication-type",
                                                    value: option.as_str(), checked: kind == option,
                                                    class: "mt-0.5 size-4 shrink-0 accent-primary",
                                                    aria_labelledby: "credential-kind-{option.as_str()}",
                                                    aria_describedby: "credential-kind-help-{option.as_str()}",
                                                    onchange: move |_| {
                                                        method.set(option);
                                                        revealed.set(None);
                                                        failure.set(None);
                                                    }
                                                }
                                                span { class: "grid gap-1",
                                                    span { id: "credential-kind-{option.as_str()}", class: "leading-snug", "{kind_label(option)}" }
                                                    span { id: "credential-kind-help-{option.as_str()}", class: "text-xs leading-snug font-normal text-muted-foreground", "{kind_description(option)}" }
                                                }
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
                                if let Some((label, value, help)) = method_setting(kind) {
                                    div { class: "grid gap-1 rounded-md border border-border bg-card px-3 py-2",
                                        dl { class: "flex flex-wrap items-baseline gap-x-3 gap-y-1 text-sm",
                                            dt { class: "text-muted-foreground", "{label}" }
                                            dd { class: "font-medium", "{value}" }
                                        }
                                        p { class: "text-xs text-muted-foreground", "{help}" }
                                    }
                                }
                                for option in CredentialKind::ALL {
                                    fieldset { key: "{option.as_str()}",
                                        class: if kind == option { "grid min-w-0 gap-x-4 gap-y-3 sm:grid-cols-2" } else { "hidden" },
                                        hidden: kind != option, disabled: busy() || kind != option,
                                        legend { class: "sr-only", "{kind_label(option)} details" }
                                        for &(field, label, secret, required) in fields(option) {
                                            CredentialField { key: "{field}", option, field, label, secret, required, revealed }
                                        }
                                    }
                                }
                                div { class: "grid gap-1 rounded-md border border-dashed border-border bg-card px-3 py-2",
                                    p { class: "text-xs text-muted-foreground", "Authentication preview" }
                                    code { class: "wrap-anywhere font-mono text-xs", "{request_preview(kind)}" }
                                }
                            }
                        }
                    }
                    if let Some(error) = failure.read().as_deref() {
                        div { class: "px-4 pb-4 sm:px-6",
                            Alert { variant: AlertVariant::Destructive, "{error}" }
                        }
                    }
                    DialogFooter { class: "sticky bottom-0 flex-row flex-wrap justify-end gap-2 border-t border-border bg-background px-4 py-4 sm:px-6",
                        if id.is_some() && can_delete {
                            Button { button_type: "button", variant: ButtonVariant::Ghost, class: "text-destructive sm:me-auto",
                                disabled: busy(), onclick: move |_| { failure.set(None); confirming.set(true); }, "Delete"
                            }
                        }
                        Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                        Button { button_type: "submit", disabled: busy() || (id.is_some() && !can_update),
                            if busy() { "Saving…" } else if id.is_some() { "Save changes" } else { "Create credential" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CredentialField(
    option: CredentialKind,
    field: &'static str,
    label: &'static str,
    secret: bool,
    required: bool,
    mut revealed: Signal<Option<&'static str>>,
) -> Element {
    let id = format!("credential-{}-{field}", option.as_str());
    let visible = revealed() == Some(field);
    let input_type = match field {
        "token-url" => InputType::Url,
        _ if secret && !visible => InputType::Password,
        _ => InputType::Text,
    };
    let placeholder = match field {
        "token-url" => Some("https://provider.example/oauth/token"),
        "scope" => Some("e.g. read write"),
        "header" => Some("X-API-Key"),
        _ => None,
    };
    let wide = matches!(field, "token-url" | "scope") || fields(option).len() == 1;

    rsx! {
        div { class: if wide { "grid min-w-0 gap-2 sm:col-span-2" } else { "grid min-w-0 gap-2" },
            Label { html_for: id.clone(), "{label}" }
            InputGroup { class: "h-10",
                InputGroupInput { id, name: format!("{}-{field}", option.as_str()), r#type: input_type,
                    placeholder: placeholder.map(str::to_owned), autocomplete: if secret { "new-password" } else { "off" }, required }
                if secret {
                    InputGroupAddon { align: InputGroupAddonAlign::InlineEnd,
                        Button { button_type: "button", variant: ButtonVariant::Ghost,
                            class: "h-8 px-2 text-xs",
                            aria_label: if visible { format!("Hide {label}") } else { format!("Show {label}") },
                            onclick: move |_| revealed.set((!visible).then_some(field)),
                            if visible { "Hide" } else { "Show" }
                        }
                    }
                }
            }
        }
    }
}

fn kind_description(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::OAuth1 => "Sign requests with key and token pairs",
        CredentialKind::OAuth2 => "Get a token using client credentials",
        CredentialKind::Jwt => "Use a pre-issued signed JWT",
        CredentialKind::Bearer => "Use a fixed access token",
        CredentialKind::ApiKey => "Send a key in a request header",
        CredentialKind::Basic => "Send an HTTP Basic header",
        CredentialKind::UsernamePassword => "Supply credentials to a connector",
    }
}

fn method_setting(kind: CredentialKind) -> Option<(&'static str, &'static str, &'static str)> {
    match kind {
        CredentialKind::OAuth2 => Some((
            "Grant type",
            "Client credentials",
            "The provider issues a token for the client without a user signing in.",
        )),
        CredentialKind::ApiKey => Some((
            "Add to",
            "Request header",
            "Use the header name specified by your provider.",
        )),
        _ => None,
    }
}

fn request_preview(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::OAuth1 => "Authorization: OAuth oauth_signature=…",
        CredentialKind::OAuth2 => "Authorization: Bearer <provider access token>",
        CredentialKind::Jwt => "Authorization: Bearer <signed JWT>",
        CredentialKind::Bearer => "Authorization: Bearer ••••••••",
        CredentialKind::ApiKey => "<header name>: ••••••••",
        CredentialKind::Basic => "Authorization: Basic ••••••••",
        CredentialKind::UsernamePassword => "The connector supplies the username and password.",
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
            ("scope", "Scopes (optional)", false, false),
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

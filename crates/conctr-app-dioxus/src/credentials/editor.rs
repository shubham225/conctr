use super::{Editor, METHODS, MethodIcon, kind_label, message};
use conctr_api_dioxus::{
    ApiKeyPlacement, CreateCredential, CredentialKind, CredentialMaterial, CredentialSummary,
    Secret, UpdateCredential, WorkspaceId, create_credential, delete_credential, update_credential,
};
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertDescription, AlertTitle, AlertVariant},
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonSize, ButtonVariant},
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
    deleting: bool,
    busy: Signal<bool>,
    on_cancel: EventHandler<()>,
    on_saved: EventHandler<(Option<CredentialSummary>, &'static str)>,
    share_count: Option<usize>,
    on_share: EventHandler<()>,
) -> Element {
    let (id, initial_name, initial_kind) = match &edit {
        Editor::Create => (None, "", CredentialKind::Basic),
        Editor::Edit(entry) => (Some(entry.id), entry.name.as_str(), entry.kind),
    };
    let initial_description = match &edit {
        Editor::Edit(entry) => entry.description.as_str(),
        Editor::Create => "",
    };
    let mut query_key = use_signal(|| false);
    let mut method = use_signal(|| initial_kind);
    let mut revealed = use_signal(|| None::<&'static str>);
    let mut rotate = use_signal(|| false);
    let confirming = deleting;
    let mut busy = busy;
    let mut failure = use_signal(|| None::<String>);
    let show_material = id.is_none() || rotate();
    let kind = method();

    rsx! {
        DialogBody { class: "flex h-full min-h-0 flex-col gap-0",
            DialogHeader { class: "flex-row items-start justify-between gap-3 border-b border-border bg-card px-4 py-5 text-start sm:px-6",
                div { class: "grid gap-1",
                    DialogTitle { class: "font-heading text-xl leading-normal",
                        if confirming { "Delete credential?" }
                        else if id.is_some() { "Edit credential" }
                        else { "New credential" }
                    }
                    DialogDescription {
                        if confirming { "Review the impact before deleting this credential." }
                        else if id.is_some() { "{initial_name}" }
                        else { "Create once, reuse in any connection." }
                    }
                }
                Button { variant: ButtonVariant::Ghost, size: ButtonSize::IconSm, aria_label: "Close", disabled: busy(), onclick: move |_| on_cancel.call(()), icons::X { class: "size-4" } }
            }
            if confirming && let Some(error) = failure.read().as_deref() {
                div { class: "px-4 pt-4 sm:px-6",
                    Alert { variant: AlertVariant::Destructive, "{error}" }
                }
            }
            if confirming {
                div { class: "px-4 py-5 sm:px-6",
                    Alert { variant: AlertVariant::Destructive,
                        AlertTitle { class: "wrap-anywhere", "{initial_name}" }
                        AlertDescription { "This deletes the credential and revokes all of its workspace shares." }
                    }
                }
                DialogFooter { class: "flex-col border-t border-border bg-card px-4 py-4 sm:px-6",
                    Button { variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                    Button { variant: ButtonVariant::Destructive, disabled: busy(), onclick: move |_| {
                        let Some(id) = id else { return; };
                        if busy() { return; }
                        busy.set(true);
                        failure.set(None);
                        spawn(async move {
                            match delete_credential(workspace, id).await {
                                Ok(()) => on_saved.call((None, "Credential deleted.")),
                                Err(error) => {
                                    failure.set(Some(message(&error).to_owned()));
                                    busy.set(false);
                                }
                            }
                        });
                    }, if busy() { "Deleting…" } else { "Delete credential" } }
                }
            } else {
                form { method: "post", class: "flex min-h-0 flex-1 flex-col",
                    onsubmit: move |event| {
                        event.prevent_default();
                        if busy() || (id.is_some() && !can_update) { return; }
                        let mut values = event.values();
                        let mut take = |name: &str| take_text(&mut values, name);
                        let name = take("credential-name");
                        let description = take("credential-description");
                        let material = show_material.then(|| {
                            material(kind, query_key(), |field| take_text(&mut values, &format!("{}-{field}", kind.as_str())))
                        });
                        let identifier = material.as_ref().map(public_identifier);
                        revealed.set(None);
                        failure.set(None);
                        busy.set(true);
                        spawn(async move {
                            let result = match (id, material) {
                                (Some(id), material) => update_credential(workspace, id, UpdateCredential { name, material, description: Some(description), identifier }).await,
                                (None, Some(material)) => create_credential(workspace, CreateCredential { name, material, description, identifier: identifier.unwrap_or_default() }).await,
                                (None, None) => Err(ServerFnError::new("Enter authentication details.")),
                            };
                            match result {
                                Ok(summary) => on_saved.call((Some(summary), if id.is_some() { "Credential saved." } else { "Credential created." })),
                                Err(error) => {
                                    failure.set(Some(message(&error).to_owned()));
                                    busy.set(false);
                                }
                            }
                        });
                    },
                    div { class: "grid min-h-0 flex-1 content-start gap-5 overflow-auto px-4 py-5 sm:px-6",
                        section { class: "grid gap-3 border-b border-border pb-5", aria_label: "Authentication method",
                            if id.is_none() {
                                fieldset { class: "grid min-w-0 gap-2", disabled: busy(),
                                    legend { class: "mb-3 font-semibold", "Authentication method" }
                                    div { class: "grid gap-2 min-[701px]:grid-cols-2",
                                        for option in METHODS {
                                            FieldLabel { key: "{option.as_str()}", html_for: "credential-method-{option.as_str()}",
                                                class: "w-full cursor-pointer items-center gap-2 rounded-lg border border-border bg-card p-2 hover:border-ring has-[:checked]:border-primary has-[:checked]:bg-accent has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-ring",
                                                input { id: "credential-method-{option.as_str()}", r#type: "radio", name: "authentication-type",
                                                    value: option.as_str(), checked: kind == option,
                                                    class: "sr-only",
                                                    aria_labelledby: "credential-kind-{option.as_str()}",
                                                    aria_describedby: "credential-kind-help-{option.as_str()}",
                                                    onchange: move |_| {
                                                        method.set(option);
                                                        revealed.set(None);
                                                        failure.set(None);
                                                    }
                                                }
                                                MethodIcon { kind: option }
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
                                }
                            }
                        }
                        section { class: "grid gap-3 border-b border-border pb-5",
                            h3 { class: "font-semibold", "Details" }
                            div { class: "grid gap-1", Label { html_for: "credential-name", "Credential name" }
                                InputGroup { class: "h-10", InputGroupInput { id: "credential-name", name: "credential-name", placeholder: "e.g. Salesforce production", value: initial_name, required: true, readonly: busy() } }
                                p { class: "text-xs text-muted-foreground", "Shown when picking a credential for a connection." }
                            }
                            div { class: "grid gap-1", Label { html_for: "credential-description", "Description (optional)" }
                                InputGroup { class: "h-10", InputGroupInput { id: "credential-description", name: "credential-description", placeholder: "What is this used for?", value: initial_description, readonly: busy() } }
                            }
                        }
                        section { class: "grid gap-3",
                            h3 { class: "font-semibold", "{kind_label(kind)} settings" }
                            if id.is_some() {
                                div { class: "grid justify-items-start gap-2",
                                    if rotate() {
                                        Button { button_type: "button", variant: ButtonVariant::Ghost, disabled: busy(),
                                            onclick: move |_| { rotate.set(false); revealed.set(None); }, "Keep saved details"
                                        }
                                    } else {
                                        Button { button_type: "button", variant: ButtonVariant::Outline,
                                            disabled: busy(), onclick: move |_| rotate.set(true), "Replace authentication details"
                                        }
                                    }
                                }
                            }
                            if show_material {
                                if kind == CredentialKind::ApiKey {
                                    conctr_ui_dioxus::composed::table_view::TableFilter { label: "Send key in", placeholder: "Header", value: if query_key() { "Query parameter" } else { "" },
                                        on_change: move |value: String| query_key.set(value == "Query parameter"),
                                        conctr_ui_dioxus::ui::select::SelectOption { value: "Query parameter", "Query parameter" }
                                    }
                                } else if kind == CredentialKind::OAuth2 || kind == CredentialKind::Bearer {
                                    div { class: "grid gap-1", Label { html_for: "credential-method-setting", if kind == CredentialKind::OAuth2 { "Grant type" } else { "Header prefix" } }
                                        InputGroup { class: "h-10", InputGroupInput { id: "credential-method-setting", readonly: true, value: if kind == CredentialKind::OAuth2 { "Client credentials" } else { "Bearer" } } }
                                    }
                                }
                                fieldset { class: "grid min-w-0 gap-x-4 gap-y-3 sm:grid-cols-2",
                                    disabled: busy(),
                                    legend { class: "sr-only", "{kind_label(kind)} details" }
                                    for &(field, label, secret, required) in fields(kind) {
                                        CredentialField { key: "{kind.as_str()}-{field}", option: kind, field, label, secret, required, revealed }
                                    }
                                }
                                if matches!(kind, CredentialKind::Basic | CredentialKind::OAuth2 | CredentialKind::ApiKey) {
                                    p { class: "text-xs text-muted-foreground", "The identifier is visible to workspaces with access. Saved secrets stay hidden." }
                                }
                            }
                        }
                    }
                    if let Some(error) = failure.read().as_deref() {
                        div { class: "px-4 pb-4 sm:px-6",
                            Alert { variant: AlertVariant::Destructive, "{error}" }
                        }
                    }
                    DialogFooter { class: "shrink-0 flex-row flex-wrap justify-end gap-2 border-t border-border bg-card px-4 py-4 sm:px-6",
                        if let Some(count) = share_count {
                            div { class: "me-auto flex flex-wrap items-center gap-2",
                                Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_share.call(()),
                                    span { aria_hidden: "true", icons::Users { class: "size-4" } } "Share"
                                }
                                span { class: "text-xs text-muted-foreground",
                                    if count == 0 { "Only this workspace" }
                                    else { "{count} selected" }
                                }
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
    // Keep the draft when the renderer updates the input type during a reveal.
    let mut draft = use_signal(|| Secret::from(String::new()));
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
    let wide = !matches!(
        (option, field),
        (CredentialKind::OAuth2, "client-id" | "client-secret")
    );

    rsx! {
        div { class: if wide { "grid min-w-0 gap-2 sm:col-span-2" } else { "grid min-w-0 gap-2" },
            Label { html_for: id.clone(), "{label}" }
            InputGroup { class: "h-10",
                InputGroupInput { id, name: format!("{}-{field}", option.as_str()), r#type: input_type,
                    placeholder: placeholder.map(str::to_owned), autocomplete: if secret { "new-password" } else { "off" },
                    value: secret.then(|| draft.read().expose().to_owned()),
                    oninput: secret.then(|| EventHandler::new(move |event: FormEvent| draft.set(event.value().into()))),
                    required
                }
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
        CredentialKind::OAuth2 => "Client credentials",
        CredentialKind::Jwt => "Use a pre-issued signed JWT",
        CredentialKind::Bearer => "A fixed access token",
        CredentialKind::ApiKey => "Header or query parameter",
        CredentialKind::Basic => "Username and password",
        CredentialKind::UsernamePassword => "Supply credentials to a connector",
    }
}

// Only the fields disclosed as public by the editor belong in catalog responses.
fn public_identifier(material: &CredentialMaterial) -> String {
    match material {
        CredentialMaterial::Basic { username, .. } => username.expose().to_owned(),
        CredentialMaterial::OAuth2 { client_id, .. } => client_id.expose().to_owned(),
        CredentialMaterial::ApiKey {
            placement, header, ..
        } => {
            let location = match placement {
                ApiKeyPlacement::Header => "Header",
                ApiKeyPlacement::Query => "Query",
            };
            format!("{location}: {}", header.expose())
        }
        CredentialMaterial::Bearer { .. } => "Prefix: Bearer".into(),
        _ => String::new(),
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
            ("header", "Key name", false, true),
            ("key", "API key", true, true),
        ],
        CredentialKind::Basic | CredentialKind::UsernamePassword => &[
            ("username", "Username", false, true),
            ("password", "Password", true, true),
        ],
    }
}

fn material(
    kind: CredentialKind,
    query_key: bool,
    mut take: impl FnMut(&str) -> String,
) -> CredentialMaterial {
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
            placement: if query_key {
                ApiKeyPlacement::Query
            } else {
                ApiKeyPlacement::Header
            },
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

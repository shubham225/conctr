use conctr_api_dioxus::{CredentialId, CredentialKind, CredentialSummary, credentials};
use conctr_ui_dioxus::composed::table_view::{TablePanel, TableSearch, TableToolbar};
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertVariant},
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonSize, ButtonVariant},
    dialog::ModalDialog,
    table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableWrapper},
};
use dioxus::prelude::*;

mod editor;
use editor::CredentialEditor;

#[derive(Clone, PartialEq)]
enum Editor {
    Create,
    Edit(CredentialSummary),
}

#[component]
pub(crate) fn CredentialCatalog() -> Element {
    let mut search = use_signal(String::new);
    let mut search_input = use_signal(String::new);
    let mut pages = use_signal(|| vec![None::<CredentialId>]);
    let mut editor = use_signal(|| None::<Editor>);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<&'static str>);
    let mut catalog = use_resource(move || {
        let filter = search();
        let after = pages.read().last().copied().flatten();
        async move { credentials(&filter, after).await }
    });

    let state = catalog.read();
    let open = editor.read();
    let available = matches!(&*state, Some(Ok(_)));
    let dialog_label = if matches!(open.as_ref(), Some(Editor::Edit(_))) {
        "Edit credential"
    } else {
        "New credential"
    };
    rsx! {
        div { class: "grid gap-6",
            header { class: "flex flex-wrap items-start justify-between gap-4",
                div { class: "grid gap-2",
                    h1 { class: "text-balance text-3xl font-semibold", "Credentials" }
                    p { class: "text-pretty text-muted-foreground", "Manage authentication for outbound endpoints" }
                }
                Button { disabled: !available, onclick: move |_| editor.set(Some(Editor::Create)),
                    span { aria_hidden: "true", icons::Plus { class: "size-4" } }
                    "New credential"
                }
            }
            if let Some(message) = notice() {
                p { class: "text-sm text-muted-foreground", role: "status", "{message}" }
            }
            TablePanel { title: "Saved credentials", description: "Authentication shared by outbound endpoints",
                form { method: "post",
                    onsubmit: move |event| {
                        event.prevent_default();
                        search.set(search_input.peek().trim().to_owned());
                        pages.set(vec![None]);
                        notice.set(None);
                    },
                    TableToolbar { label: "Credential search",
                        TableSearch { id: "credential-search", label: "Search by name", value: search_input(),
                            on_change: move |value| search_input.set(value)
                        }
                        Button { button_type: "submit", variant: ButtonVariant::Outline, "Search" }
                        if !search.read().is_empty() {
                            Button { button_type: "button", variant: ButtonVariant::Ghost, onclick: move |_| {
                                search_input.set(String::new());
                                search.set(String::new());
                                pages.set(vec![None]);
                            }, "Clear" }
                        }
                    }
                }
                match &*state {
                    None => rsx! { p { class: "border-t border-border p-6 text-sm text-muted-foreground", role: "status", "Loading credentials…" } },
                    Some(Err(error)) => rsx! {
                        div { class: "grid justify-items-start gap-3 border-t border-border p-6",
                            Alert { variant: AlertVariant::Destructive, "{message(error)}" }
                            Button { variant: ButtonVariant::Outline, onclick: move |_| catalog.restart(), "Try again" }
                        }
                    },
                    Some(Ok(page)) => {
                        let next = page.next;
                        rsx! {
                            TableWrapper {
                                Table {
                                    TableHeader {
                                        TableRow {
                                            TableHead { "Name" }
                                            TableHead { class: "whitespace-normal!", "Authentication method" }
                                            TableHead { span { class: "sr-only", "Actions" } }
                                        }
                                    }
                                    TableBody {
                                        for entry in &page.items {
                                            CredentialRow { key: "{entry.id}", entry: entry.clone(),
                                                on_edit: move |entry| editor.set(Some(Editor::Edit(entry)))
                                            }
                                        }
                                    }
                                }
                            }
                            if page.items.is_empty() {
                                div { class: "grid justify-items-center gap-2 border-t border-border px-4 py-10 text-center text-sm text-muted-foreground",
                                    span { aria_hidden: "true", icons::KeyRound { class: "size-5" } }
                                    if !search.read().is_empty() {
                                        strong { class: "font-medium text-foreground", "No matching credentials" }
                                        p { "Try another name or clear the search." }
                                    } else if pages.read().len() == 1 {
                                        strong { class: "font-medium text-foreground", "No credentials yet" }
                                        p { "Add the authentication details your first outbound endpoint will use." }
                                    } else {
                                        strong { class: "font-medium text-foreground", "No more credentials" }
                                    }
                                }
                            }
                            footer { class: "flex flex-wrap items-center justify-between gap-3 border-t border-border px-5 py-3 text-xs text-muted-foreground",
                                span { aria_live: "polite",
                                    if page.items.len() == 1 { "1 credential on this page" }
                                    else { "{page.items.len()} credentials on this page" }
                                }
                                if page.next.is_some() || pages.read().len() > 1 {
                                    nav { class: "flex flex-wrap items-center gap-2", aria_label: "Credential pages",
                                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, disabled: pages.read().len() <= 1,
                                            onclick: move |_| { pages.write().pop(); }, "Previous"
                                        }
                                        span { "Page {pages.read().len()}" }
                                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, disabled: page.next.is_none(),
                                            onclick: move |_| {
                                                if let Some(next) = next { pages.write().push(Some(next)); }
                                            }, "Next"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ModalDialog {
                id: "credential-dialog",
                label: dialog_label,
                open: open.is_some(),
                busy: busy(),
                on_cancel: move |_| editor.set(None),
                if let Some(edit) = open.as_ref() {
                    CredentialEditor { edit: edit.clone(), busy,
                        on_cancel: move |_| editor.set(None),
                        on_saved: move |message| {
                            busy.set(false);
                            editor.set(None);
                            search.set(String::new());
                            search_input.set(String::new());
                            pages.set(vec![None]);
                            notice.set(Some(message));
                            catalog.restart();
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CredentialRow(entry: CredentialSummary, on_edit: EventHandler<CredentialSummary>) -> Element {
    let label = format!("Edit {}", entry.name);
    rsx! {
        TableRow {
            TableCell {
                div { class: "flex min-w-24 items-center gap-2",
                    span { class: "shrink-0 text-muted-foreground", aria_hidden: "true", icons::KeyRound { class: "size-4" } }
                    span { class: "font-medium wrap-anywhere", "{entry.name}" }
                }
            }
            TableCell { Badge { variant: BadgeVariant::Outline, "{kind_label(entry.kind)}" } }
            TableCell { class: "w-px text-right",
                Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, aria_label: label,
                    onclick: move |_| on_edit.call(entry.clone()), "Edit"
                }
            }
        }
    }
}

fn kind_label(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::OAuth1 => "OAuth 1.0a",
        CredentialKind::OAuth2 => "OAuth 2.0",
        CredentialKind::Jwt => "JWT bearer",
        CredentialKind::Bearer => "Bearer token",
        CredentialKind::ApiKey => "API key",
        CredentialKind::Basic => "HTTP Basic",
        CredentialKind::UsernamePassword => "Username and password",
    }
}

fn message(error: &ServerFnError) -> &str {
    match error {
        ServerFnError::ServerError {
            code: 422, message, ..
        } => message,
        ServerFnError::ServerError { code: 403, .. } => {
            "Workspace administrator access is required."
        }
        ServerFnError::ServerError { code: 401, .. } => "Your session expired. Sign in again.",
        ServerFnError::ServerError { code: 404, .. } => {
            "This credential was removed. Close the editor and refresh the list."
        }
        _ => "The credential request failed. Try again.",
    }
}

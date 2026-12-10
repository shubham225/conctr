use conctr_api_dioxus::{
    CredentialCatalogEntry, CredentialId, CredentialKind, CredentialShareChange, CredentialSummary,
    Permission, WorkspaceId, credential_catalog, set_credential_share,
};
use conctr_ui_dioxus::composed::table_view::TableSearch;
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertVariant},
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonSize, ButtonVariant},
    dialog::ModalDialog,
    table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableWrapper},
};
use dioxus::prelude::*;

mod editor;
mod sharing;
use editor::CredentialEditor;

#[derive(Clone, PartialEq)]
enum Editor {
    Create,
    Edit(CredentialSummary),
}

#[component]
pub(crate) fn CredentialCatalog(workspace: WorkspaceId, permissions: Vec<Permission>) -> Element {
    let mut search = use_signal(String::new);
    let mut search_input = use_signal(String::new);
    let mut pages = use_signal(|| vec![None::<CredentialId>]);
    let mut editor = use_signal(|| None::<Editor>);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<&'static str>);
    let mut sharing = use_signal(|| None::<CredentialSummary>);
    let mut share_busy = use_signal(|| false);
    let mut share_error = use_signal(|| None::<String>);
    let mut catalog = use_resource(move || {
        let filter = search();
        let after = pages.read().last().copied().flatten();
        async move { credential_catalog(workspace, &filter, after).await }
    });

    let change_share = use_callback(move |(credential_id, recipient, enabled)| {
        if share_busy() {
            return;
        }
        share_busy.set(true);
        share_error.set(None);
        notice.set(None);
        spawn(async move {
            match set_credential_share(
                workspace,
                CredentialShareChange {
                    credential_id,
                    recipient,
                    enabled,
                },
            )
            .await
            {
                Ok(()) => {
                    sharing.set(None);
                    catalog.restart();
                    notice.set(Some(if enabled {
                        "Credential shared for use."
                    } else {
                        "Credential share revoked."
                    }));
                }
                Err(error) => share_error.set(Some(message(&error).to_owned())),
            }
            share_busy.set(false);
        });
    });

    let state = catalog.read();
    let open = editor.read();
    let available = matches!(&*state, Some(Ok(_)));
    let can_update = permissions.contains(&Permission::UpdateCredentials);
    let can_delete = permissions.contains(&Permission::DeleteCredentials);
    let dialog_label = match open.as_ref() {
        Some(Editor::Edit(_)) if can_update => "Edit credential",
        Some(Editor::Edit(_)) => "Delete credential",
        _ => "New credential",
    };
    rsx! {
        div { class: "grid min-w-0 gap-6",
            header { class: "flex flex-wrap items-end justify-between gap-4",
                div { class: "grid gap-2",
                    h1 { class: "font-heading text-2xl font-semibold sm:text-3xl", "Credentials" }
                    p { class: "text-pretty text-muted-foreground", "Manage the authentication your outbound endpoints use." }
                }
                if permissions.contains(&Permission::CreateCredentials) {
                Button { disabled: !available, onclick: move |_| editor.set(Some(Editor::Create)),
                    span { aria_hidden: "true", icons::Plus { class: "size-4" } }
                    "New credential"
                }
                }
            }
            if let Some(message) = notice() {
                p { class: "rounded-md border border-border bg-card px-4 py-3 text-sm", role: "status", "{message}" }
            }
            if sharing.read().is_none() {
                if let Some(error) = share_error() { Alert { variant: AlertVariant::Destructive, "{error}" } }
            }
            section { class: "min-w-0 overflow-hidden rounded-lg border border-border bg-card", aria_labelledby: "saved-credentials",
                form { class: "flex flex-wrap items-center justify-between gap-3 px-4 py-4 sm:px-6",
                    method: "post", role: "search", aria_label: "Credentials",
                    onsubmit: move |event| {
                        event.prevent_default();
                        search.set(search_input.peek().trim().to_owned());
                        pages.set(vec![None]);
                        notice.set(None);
                    },
                    h2 { id: "saved-credentials", class: "font-heading text-lg font-semibold", "Saved credentials" }
                    div { class: "flex w-full flex-wrap items-center gap-2 [&_.cn-data-search]:min-w-32 [&_.cn-data-search]:flex-1 sm:w-auto",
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
                            TableWrapper { class: "max-h-none rounded-none! border-0! border-t!",
                                Table { class: "min-w-[32rem] max-w-none table-auto [&_td]:h-14! [&_td]:px-3! [&_th]:h-12! [&_th]:px-3! sm:[&_td]:px-6! sm:[&_th]:px-6!",
                                    TableHeader {
                                        TableRow {
                                            TableHead { "Name" }
                                            TableHead { class: "whitespace-normal!",
                                                span { class: "sm:hidden", "Method" }
                                                span { class: "hidden sm:inline", "Authentication method" }
                                            }
                                            TableHead { "Info" }
                                            TableHead { class: "text-end!", "Actions" }
                                        }
                                    }
                                    TableBody {
                                        for entry in &page.items {
                                            CredentialRow { key: "{entry.credential.id}", item: entry.clone(), workspace, can_update, can_delete,
                                                can_share: permissions.contains(&Permission::ShareCredentials),
                                                share_busy: share_busy(),
                                                on_share: move |entry| { share_error.set(None); sharing.set(Some(entry)); },
                                                on_revoke: move |(id, recipient)| change_share.call((id, recipient, false)),
                                                on_edit: move |entry| editor.set(Some(Editor::Edit(entry)))
                                            }
                                        }
                                    }
                                }
                            }
                            if page.items.is_empty() {
                                div { class: "grid justify-items-center gap-2 px-4 py-12 text-center text-sm text-muted-foreground",
                                    span { class: "mb-2 grid size-12 place-items-center rounded-lg bg-muted text-primary", aria_hidden: "true", icons::KeyRound { class: "size-5" } }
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
                            footer { class: "flex flex-wrap items-center justify-between gap-3 border-t border-border bg-background px-4 py-3 text-sm text-muted-foreground tabular-nums sm:px-6",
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
            sharing::ShareDialog { workspace, entry: sharing(), error: share_error(), busy: share_busy(),
                on_cancel: move |_| { share_error.set(None); sharing.set(None); },
                on_select: move |(id, recipient)| change_share.call((id, recipient, true))
            }
            ModalDialog {
                id: "credential-dialog",
                label: dialog_label,
                class: "w-[min(40rem,calc(100%-2rem))]! scroll-pb-28 p-0 sm:p-0",
                open: open.is_some(),
                busy: busy(),
                on_cancel: move |_| editor.set(None),
                if let Some(edit) = open.as_ref() {
                    CredentialEditor { edit: edit.clone(), busy, workspace, can_update, can_delete,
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
fn CredentialRow(
    item: CredentialCatalogEntry,
    workspace: WorkspaceId,
    can_update: bool,
    can_delete: bool,
    can_share: bool,
    share_busy: bool,
    on_share: EventHandler<CredentialSummary>,
    on_revoke: EventHandler<(CredentialId, WorkspaceId)>,
    on_edit: EventHandler<CredentialSummary>,
) -> Element {
    let owned = item.source == workspace;
    let entry = item.credential;
    let id = entry.id;
    let action = if can_update { "Edit" } else { "Delete" };
    let label = format!("{action} {}", entry.name);
    let share_entry = entry.clone();
    rsx! {
        TableRow { class: "focus-within:bg-muted",
            TableCell {
                div { class: "flex min-w-0 items-center gap-3",
                    span { class: "hidden size-9 shrink-0 place-items-center rounded-md bg-muted text-primary sm:grid", aria_hidden: "true", icons::KeyRound { class: "size-4" } }
                    span { class: "font-medium wrap-anywhere", "{entry.name}" }
                }
            }
            TableCell { Badge { variant: BadgeVariant::Secondary, class: "wrap-anywhere whitespace-normal text-start", "{kind_label(entry.kind)}" } }
            TableCell { class: "min-w-32 whitespace-normal! text-sm text-muted-foreground",
                if !owned {
                    span { "Shared by {item.source_name}" }
                } else if item.shared_with.is_empty() {
                    span { "Owned here" }
                } else {
                    span { "Shared with" }
                    ul { class: "grid gap-1",
                        for recipient in &item.shared_with {
                            li { key: "{recipient.id}", class: "flex flex-wrap items-center gap-x-2",
                                span { class: "wrap-anywhere", "{recipient.name}" }
                                if can_share {
                                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, disabled: share_busy,
                                        aria_label: "Revoke {share_entry.name} for {recipient.name}",
                                        onclick: { let recipient = recipient.id; move |_| on_revoke.call((id, recipient)) }, "Revoke"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            TableCell { class: "w-px text-end",
                if owned {
                    div { class: "flex flex-wrap justify-end gap-1",
                        if can_update || can_delete {
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, class: "pointer-coarse:min-h-11", aria_label: label,
                                onclick: move |_| on_edit.call(entry.clone()), "{action}"
                            }
                        }
                        if can_share {
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, class: "pointer-coarse:min-h-11", disabled: share_busy,
                                aria_label: "Share {share_entry.name}", onclick: move |_| on_share.call(share_entry.clone()), "Share"
                            }
                        }
                    }
                } else {
                    span { class: "text-sm text-muted-foreground", "Use only" }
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
            code: 409 | 422,
            message,
            ..
        } => message,
        ServerFnError::ServerError { code: 403, .. } => {
            "This action requires additional credential access."
        }
        ServerFnError::ServerError { code: 401, .. } => "Your session expired. Sign in again.",
        ServerFnError::ServerError { code: 404, .. } => {
            "This credential was removed. Close the editor and refresh the list."
        }
        _ => "The credential request failed. Try again.",
    }
}

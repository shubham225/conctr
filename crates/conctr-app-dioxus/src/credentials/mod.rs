use conctr_api_dioxus::{
    CredentialCatalogEntry, CredentialId, CredentialKind, CredentialShareChange, CredentialSummary,
    Permission, WorkspaceId, credential_catalog, set_credential_share,
};
use conctr_ui_dioxus::{
    composed::table_view::{TableFilter, TableSearch},
    ui::{
        alert::{Alert, AlertVariant},
        badge::{Badge, BadgeVariant},
        button::{Button, ButtonSize, ButtonVariant},
        card::Card,
        dialog::ModalDialog,
        dropdown_menu::*,
        select::SelectOption,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableWrapper},
        toast::{ToastType, use_toast},
    },
};
use dioxus::prelude::*;

mod editor;
mod sharing;
use editor::CredentialEditor;
use sharing::{Recipient, ShareDialog};

const METHODS: [CredentialKind; 4] = [
    CredentialKind::Basic,
    CredentialKind::ApiKey,
    CredentialKind::Bearer,
    CredentialKind::OAuth2,
];
const PAGE_SIZE: usize = 6;

#[derive(Clone, PartialEq)]
enum Editor {
    Create,
    Edit(CredentialSummary),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Panel {
    Create,
    View(CredentialId),
    Edit(CredentialId),
    Delete(CredentialId),
}

#[derive(Clone, Copy, PartialEq)]
enum Access {
    All,
    Owned,
    Shared,
}

#[component]
pub(crate) fn CredentialCatalog(workspace: WorkspaceId, permissions: Vec<Permission>) -> Element {
    let mut search = use_signal(String::new);
    let mut kind = use_signal(|| None::<CredentialKind>);
    let mut access = use_signal(|| Access::All);
    let mut cards = use_signal(|| false);
    let mut size = use_signal(|| PAGE_SIZE);
    let mut alphabetical = use_signal(|| false);
    let mut page = use_signal(|| 0_usize);
    let mut panel = use_signal(|| None::<Panel>);
    let mut picking = use_signal(|| false);
    let mut draft = use_signal(Vec::<Recipient>::new);
    let mut busy = use_signal(|| false);
    let toast = use_toast();
    let mut feedback = use_signal(|| None::<Result<&'static str, String>>);
    let mut catalog = use_resource(move || load_catalog(workspace));
    use_effect(move || {
        document::eval(
            r#"
            const main = document.getElementById('workspace-content');
            if (!main) return;
            const onKey = event => {
                if (event.key === '/' && !event.ctrlKey && !event.metaKey && !event.altKey &&
                    !event.target.closest('input, textarea, select, [contenteditable=true]') && !document.querySelector('dialog[open]')) {
                    const field = main.querySelector('#credential-search');
                    if (field) { event.preventDefault(); field.focus(); }
                }
            };
            const controller = new AbortController();
            document.addEventListener('keydown', onKey, {signal: controller.signal});
            const observer = new MutationObserver(() => {
                if (!main.isConnected) { controller.abort(); observer.disconnect(); }
            });
            observer.observe(document.body, {childList: true, subtree: true});
        "#,
        );
    });
    let state = catalog.read();
    let entries = state
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .map_or(&[][..], Vec::as_slice);
    let owned = |entry: &CredentialCatalogEntry| entry.source == workspace;
    let query = search.read().trim().to_lowercase();
    let mut matching = entries
        .iter()
        .filter(|entry| {
            (kind().is_none() || kind() == Some(entry.credential.kind))
                && match access() {
                    Access::All => true,
                    Access::Owned => owned(entry),
                    Access::Shared => !owned(entry),
                }
                && (query.is_empty()
                    || entry.credential.name.to_lowercase().contains(&query)
                    || entry.credential.description.to_lowercase().contains(&query)
                    || entry.credential.identifier.to_lowercase().contains(&query)
                    || entry.source_name.to_lowercase().contains(&query)
                    || kind_label(entry.credential.kind)
                        .to_lowercase()
                        .contains(&query))
        })
        .collect::<Vec<_>>();
    if alphabetical() {
        matching.sort_by_cached_key(|entry| entry.credential.name.to_lowercase());
    } else {
        matching.sort_by_key(|entry| std::cmp::Reverse(entry.credential.updated_at));
    }
    let total = matching.len();
    let last_page = total.saturating_sub(1) / size();
    let current = page().min(last_page);
    let first = current * size();
    let visible = &matching[first..(first + size()).min(total)];
    let selected = panel();
    let item = match selected {
        Some(Panel::View(id) | Panel::Edit(id) | Panel::Delete(id)) => {
            entries.iter().find(|entry| entry.credential.id == id)
        }
        _ => None,
    };
    let can_create = permissions.contains(&Permission::CreateCredentials);
    let can_update = permissions.contains(&Permission::UpdateCredentials);
    let can_delete = permissions.contains(&Permission::DeleteCredentials);
    let can_share = permissions.contains(&Permission::ShareCredentials);
    let may_share = can_share && item.is_none_or(owned);
    let edit_recipients = original_recipients(item);
    let saved_recipients = edit_recipients.clone();
    let view_recipients = edit_recipients.clone();
    let view_id = item.map(|entry| entry.credential.id);
    let edit = match selected {
        Some(Panel::Create) => Some(Editor::Create),
        Some(Panel::Edit(_) | Panel::Delete(_)) => {
            item.map(|entry| Editor::Edit(entry.credential.clone()))
        }
        _ => None,
    };
    let editing = matches!(selected, Some(Panel::Create | Panel::Edit(_)));
    let viewing = matches!(selected, Some(Panel::View(_)));
    let deleting = matches!(selected, Some(Panel::Delete(_)));
    let dialog_label = if viewing {
        "Credential details"
    } else if deleting {
        "Delete credential"
    } else if editing && item.is_some() {
        "Edit credential"
    } else {
        "New credential"
    };
    let close_editor = move |_| {
        panel.set(match selected {
            Some(Panel::Edit(id) | Panel::Delete(id)) => Some(Panel::View(id)),
            _ => None,
        });
    };

    rsx! {
        div { class: "mx-auto grid w-full max-w-7xl min-w-0 gap-4",
            header { class: "flex flex-wrap items-center justify-between gap-4",
                div { class: "grid gap-1",
                    h1 { class: "font-heading text-2xl font-semibold sm:text-3xl", "Credentials" }
                    p { class: "text-pretty text-muted-foreground", "Manage reusable credentials for target APIs and share them across workspaces." }
                }
                if can_create {
                    Button { disabled: busy(), onclick: move |_| { draft.set(Vec::new()); panel.set(Some(Panel::Create)); },
                        span { aria_hidden: "true", icons::Plus { class: "size-4" } } "New credential"
                    }
                }
            }
            if let Some(Err(error)) = feedback() {
                Alert { variant: AlertVariant::Destructive, "{error}" }
            }
            match &*state {
                None => rsx! { p { role: "status", class: "text-sm text-muted-foreground", "Loading credentials…" } },
                Some(Err(error)) => rsx! {
                    div { class: "grid justify-items-start gap-3",
                        Alert { variant: AlertVariant::Destructive, "{message(error)}" }
                        Button { variant: ButtonVariant::Outline, onclick: move |_| catalog.restart(), "Try again" }
                    }
                },
                Some(Ok(_)) => rsx! {
                    div { class: "my-2 grid grid-cols-3 gap-2 min-[701px]:gap-4", aria_label: "Workspace credential summary",
                        Summary { label: "Available credentials", value: Some(entries.len()), icon: rsx! { icons::KeyRound { class: "size-5" } } }
                        Summary { label: "Shared by us", value: Some(entries.iter().filter(|entry| owned(entry) && !entry.shared_with.is_empty()).count()), icon: rsx! { icons::Users { class: "size-5" } } }
                        Summary { label: "Connections using credentials", value: None, icon: rsx! { icons::Plug { class: "size-4" } } }
                    }
                    div { class: "grid min-w-0 gap-4",
                        div { class: "flex flex-wrap items-center gap-2", role: "search", aria_label: "Credential filters",
                            div { class: "relative min-w-0 basis-full min-[701px]:max-w-[26rem] min-[701px]:flex-1 [&_.cn-data-search]:w-full! [&_input]:pe-9",
                                TableSearch { id: "credential-search", label: "Search credentials", value: search(),
                                    on_change: move |value| { search.set(value); page.set(0); }
                                }

                            if search().is_empty() {
                                    kbd { class: "pointer-events-none absolute end-3 top-1/2 -translate-y-1/2 text-xs text-muted-foreground", "/" }
                                } else {
                                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::IconSm, class: "absolute end-1 top-1/2 -translate-y-1/2", aria_label: "Clear search",
                                        onclick: move |_| { search.set(String::new()); page.set(0); }, icons::X { class: "size-4" }
                                    }
                                }
                            }
                            TableFilter { label: "Ownership", placeholder: "All credentials",
                                value: match access() { Access::All => "", Access::Owned => "Owned here", Access::Shared => "Shared with us" },
                                on_change: move |v: String| { access.set(match v.as_str() { "Owned here" => Access::Owned, "Shared with us" => Access::Shared, _ => Access::All }); page.set(0); },
                                SelectOption { value: "Owned here", "Owned here" } SelectOption { value: "Shared with us", "Shared with us" }
                            }
                            TableFilter { label: "Sort by", placeholder: "Recently updated", value: if alphabetical() { "Name A to Z" } else { "" },
                                on_change: move |v: String| { alphabetical.set(v == "Name A to Z"); page.set(0); },
                                SelectOption { value: "Name A to Z", "Name A to Z" }
                                li { role: "option", aria_disabled: "true", title: "Connection usage is not tracked yet", class: "px-2 py-1.5 text-sm text-muted-foreground", "Most used" }
                            }
                            div { class: "ms-auto hidden rounded-md border border-border min-[701px]:flex", role: "group", aria_label: "Credential layout",
                                Button { title: "Table view", aria_label: selection_label("Table view", !cards()), variant: choice_variant(!cards()), size: ButtonSize::IconSm,
                                    onclick: move |_| cards.set(false), span { aria_hidden: "true", icons::List { class: "size-4" } }
                                }
                                Button { title: "Card view", aria_label: selection_label("Card view", cards()), variant: choice_variant(cards()), size: ButtonSize::IconSm,
                                    onclick: move |_| cards.set(true), span { aria_hidden: "true", icons::LayoutGrid { class: "size-4" } }
                                }
                            }
                        }
                        div { class: "flex flex-wrap gap-2", role: "group", aria_label: "Authentication methods",
                            Button { aria_label: selection_label("All methods", kind().is_none()), variant: choice_variant(kind().is_none()),
                                size: ButtonSize::Sm, class: "h-8 rounded-full border border-border px-3",
                                onclick: move |_| { kind.set(None); page.set(0); }, "All {entries.len()}"
                            }
                            for method in METHODS.into_iter().chain(CredentialKind::ALL.into_iter().filter(|method| !METHODS.contains(method)
                                && entries.iter().any(|entry| entry.credential.kind == *method))) {
                                {
                                    let count = entries.iter().filter(|entry| entry.credential.kind == method).count();
                                    rsx! {
                                        Button { key: "{method.as_str()}", aria_label: selection_label(kind_label(method), kind() == Some(method)),
                                            variant: choice_variant(kind() == Some(method)), size: ButtonSize::Sm, class: "h-8 rounded-full border border-border px-3",
                                            onclick: move |_| { kind.set(Some(method)); page.set(0); }, "{kind_label(method)} {count}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    section { class: "min-w-0 overflow-hidden rounded-lg border border-border bg-card shadow-sm", aria_label: "Saved credentials",
                        if visible.is_empty() {
                            div { class: "grid justify-items-center gap-3 px-4 py-12 text-center text-sm text-muted-foreground",
                                icons::KeyRound { class: "size-6 text-primary" }
                                if entries.is_empty() {
                                    strong { class: "text-foreground", "No credentials yet" }
                                    p { "Create a credential for a target API." }
                                    if can_create { Button { onclick: move |_| { draft.set(Vec::new()); panel.set(Some(Panel::Create)); }, "New credential" } }
                                }
                                else {
                                    strong { class: "text-foreground", "No matching credentials" }
                                    Button { variant: ButtonVariant::Outline, onclick: move |_| {
                                        search.set(String::new()); access.set(Access::All); kind.set(None); page.set(0);
                                    }, "Clear filters" }
                                }
                            }
                        } else {
                            if !cards() {
                                TableWrapper { class: "hidden max-h-none rounded-none! border-0! min-[701px]:block",
                                    Table { class: "min-w-[58rem] max-w-none table-auto [&_td]:h-auto! [&_td]:p-3! [&_th]:p-3! [&_th]:bg-muted",
                                        TableHeader { TableRow {
                                            TableHead { "Name" }
                                            TableHead { "Method" }
                                            TableHead { "Identifier" }
                                            TableHead { "Sharing" }
                                            TableHead { "Used by" }
                                            TableHead { "Updated" }
                                            TableHead { span { class: "sr-only", "Actions" } }
                                        } }
                                        TableBody {
                                            for entry in visible {
                                                {
                                                    let id = entry.credential.id;
                                                    rsx! {
                                                        TableRow { key: "{id}",
                                                            TableCell {
                                                                div { class: "flex min-w-0 items-center gap-3",
                                                                    MethodIcon { kind: entry.credential.kind }
                                                                    RecordName { credential: entry.credential.clone(), on_open: move |_| { feedback.set(None); panel.set(Some(Panel::View(id))); } }
                                                                }
                                                            }
                                                            TableCell { MethodBadge { kind: entry.credential.kind } }
                                                            TableCell { class: "max-w-52 wrap-anywhere", "{identifier(&entry.credential)}" }
                                                            TableCell { SharingLabel { item: (*entry).clone(), workspace } }
                                                            TableCell { span { title: "Connection usage is not tracked yet", "—" } }
                                                            TableCell { class: "text-muted-foreground", "{elapsed(entry.credential.updated_at)}" }
                                                            TableCell { class: "text-end",
                                                                RecordActions { name: entry.credential.name.clone(), edit: owned(entry) && can_update, delete: owned(entry) && can_delete,
                                                                    on_action: { let recipients = original_recipients(Some(entry)); move |action| {
                                                                        feedback.set(None); draft.set(recipients.clone()); panel.set(Some(action));
                                                                    } }, id
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: if cards() { "grid gap-3 p-4 sm:grid-cols-2 xl:grid-cols-3" } else { "grid gap-3 p-4 sm:grid-cols-2 min-[701px]:hidden" },
                                for entry in visible {
                                    {
                                        let id = entry.credential.id;
                                        rsx! {
                                            Card { key: "{id}", class: "min-w-0 gap-3 p-4",
                                                div { class: "flex min-w-0 items-center gap-3",
                                                    MethodIcon { kind: entry.credential.kind }
                                                    RecordName { credential: entry.credential.clone(), on_open: move |_| { feedback.set(None); panel.set(Some(Panel::View(id))); } }
                                                    div { class: "ms-auto", RecordActions { name: entry.credential.name.clone(), edit: owned(entry) && can_update, delete: owned(entry) && can_delete,
                                                                    on_action: { let recipients = original_recipients(Some(entry)); move |action| {
                                                                        feedback.set(None); draft.set(recipients.clone()); panel.set(Some(action));
                                                                    } }, id
                                                                } }
                                                }
                                                MethodBadge { kind: entry.credential.kind }
                                                dl { class: "grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm",
                                                    dt { class: "text-muted-foreground", "Identifier" } dd { class: "wrap-anywhere", "{identifier(&entry.credential)}" }
                                                    dt { class: "text-muted-foreground", "Secret" } dd { HiddenSecret {} }
                                                }
                                                div { class: "flex flex-wrap items-center justify-between gap-2 border-t border-border pt-3 text-xs text-muted-foreground",
                                                    SharingLabel { item: (*entry).clone(), workspace } span { "{elapsed(entry.credential.updated_at)}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if total > 0 {
                            footer { class: "flex flex-wrap items-center justify-between gap-2 border-t border-border p-3 text-sm tabular-nums",
                                span { role: "status", "Showing {first + 1}–{first + visible.len()} of {total} credentials" }
                                nav { class: "ms-auto flex flex-wrap items-center gap-2", aria_label: "Credential pages",
                                    span { class: "text-muted-foreground", "Rows" }
                                    TableFilter { label: "Rows", placeholder: "6", value: size().to_string(),
                                        on_change: move |v: String| { size.set(v.parse().unwrap_or(PAGE_SIZE)); page.set(0); },
                                        SelectOption { value: "12", "12" } SelectOption { value: "24", "24" }
                                    }
                                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::IconSm, aria_label: "Previous page", disabled: current == 0,
                                        onclick: move |_| page.set(current.saturating_sub(1)), icons::ChevronLeft { class: "size-4" } }
                                    for n in 0..=last_page {
                                        if last_page < 7 || n == 0 || n == last_page || n.abs_diff(current) <= 1 {
                                            Button { variant: choice_variant(n == current), size: ButtonSize::IconSm, aria_label: selection_label(&format!("Page {}", n + 1), n == current), onclick: move |_| page.set(n), "{n + 1}" }
                                        } else if n == 1 || n + 1 == last_page { span { "…" } }
                                    }
                                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::IconSm, aria_label: "Next page", disabled: current == last_page,
                                        onclick: move |_| page.set(current + 1), icons::ChevronRight { class: "size-4" } }
                                }
                            }
                        }
                    }
                },
            }
            ModalDialog {
                id: "credential-dialog",
                label: dialog_label,
                class: if deleting { "p-0 sm:p-0" } else {
                    "fixed inset-y-0 end-0 start-auto m-0 h-dvh max-h-none! w-[min(35rem,100%)]! max-w-full overflow-hidden! rounded-none border-y-0 border-e-0 p-0 sm:p-0"
                },
                open: !picking() && (edit.is_some() || (viewing && item.is_some())),
                busy: busy(),
                on_cancel: close_editor,
                if viewing && let Some(entry) = item {
                    CredentialDetails { item: entry.clone(), workspace, busy: busy(), can_update, can_delete, can_share, feedback: feedback(),
                        on_close: move |_| panel.set(None),
                        on_edit: move |id| { draft.set(edit_recipients.clone()); panel.set(Some(Panel::Edit(id))); },
                        on_delete: move |id| panel.set(Some(Panel::Delete(id))),
                        on_share: move |selection| { feedback.set(None); draft.set(selection); picking.set(true); }
                    }
                }
                if let Some(edit) = edit {
                    CredentialEditor { key: "{selected:?}", edit, busy, workspace, can_update, deleting,
                        share_count: (may_share && editing).then_some(draft.read().len()),
                        on_share: move |_| picking.set(true),
                        on_cancel: close_editor,
                        on_saved: move |(summary, success): (Option<CredentialSummary>, &'static str)| {
                            let desired = draft();
                            let original = saved_recipients.clone();
                            let id = summary.as_ref().map(|entry| entry.id);
                            panel.set(None);
                            spawn(async move {
                                let result = if let Some(id) = id {
                                    update_shares(workspace, id, original, desired).await
                                } else { Ok(()) };
                                busy.set(false);
                                draft.set(Vec::new());
                                match result {
                                    Ok(()) => {
                                        feedback.set(None);
                                        toast.push(success, "", ToastType::Success);
                                    }
                                    Err(_) => feedback.set(Some(Err(format!("{success} Some sharing changes could not be confirmed. Check workspace access before retrying.")))),
                                }
                                catalog.restart();
                            });
                        }
                    }
                }
            }
            if picking() {
                ShareDialog { workspace, selection: draft(), staged: editing,
                    on_cancel: move |_| picking.set(false),
                    on_done: move |selection| {
                        picking.set(false);
                        if editing {
                            draft.set(selection);
                            return;
                        }
                        let Some(id) = view_id else { return; };
                        let original = view_recipients.clone();
                        busy.set(true);
                        spawn(async move {
                            let result = update_shares(workspace, id, original, selection).await;
                            catalog.restart();
                            busy.set(false);
                            feedback.set(Some(result.map(|()| "Workspace access updated.").map_err(|error| {
                                format!("Sharing changes could not be confirmed. {} Check workspace access before retrying.", message(&error))
                            })));
                        });
                    }
                }
            }
        }
    }
}

async fn load_catalog(
    workspace: WorkspaceId,
) -> Result<Vec<CredentialCatalogEntry>, ServerFnError> {
    let mut cursor = None;
    let mut entries = Vec::new();
    loop {
        let result = credential_catalog(workspace, "", cursor).await?;
        entries.extend(result.items);
        let Some(next) = result.next else {
            return Ok(entries);
        };
        if Some(next) == cursor {
            return Err(ServerFnError::new("Invalid credential catalog cursor."));
        }
        cursor = Some(next);
    }
}

fn original_recipients(item: Option<&CredentialCatalogEntry>) -> Vec<Recipient> {
    item.into_iter()
        .flat_map(|entry| &entry.shared_with)
        .map(|recipient| (recipient.id, recipient.name.clone()))
        .collect()
}

async fn update_shares(
    workspace: WorkspaceId,
    credential_id: CredentialId,
    original: Vec<Recipient>,
    desired: Vec<Recipient>,
) -> Result<(), ServerFnError> {
    let additions = desired
        .iter()
        .filter(|(id, _)| !original.iter().any(|(old, _)| id == old))
        .map(|(id, _)| (*id, true));
    let removals = original
        .iter()
        .filter(|(id, _)| !desired.iter().any(|(new, _)| id == new))
        .map(|(id, _)| (*id, false));
    for (recipient, enabled) in removals.chain(additions) {
        set_credential_share(
            workspace,
            CredentialShareChange {
                credential_id,
                recipient,
                enabled,
            },
        )
        .await?;
    }
    Ok(())
}

#[component]
fn Summary(label: String, value: Option<usize>, icon: Element) -> Element {
    rsx! {
        Card { class: "min-w-0 flex-row items-center gap-2 p-2 sm:gap-3 sm:p-4",
            span { class: "hidden size-10 shrink-0 place-items-center rounded-md bg-accent text-primary sm:grid", aria_hidden: "true", {icon} }
            div { class: "grid min-w-0 gap-1",
                strong { class: "text-lg leading-none tabular-nums sm:text-xl", {value.map_or_else(|| "—".into(), |n| n.to_string())} }
                span { class: "text-xs text-pretty text-muted-foreground sm:text-sm", "{label}" }
            }
        }
    }
}

#[component]
fn SharingLabel(item: CredentialCatalogEntry, workspace: WorkspaceId) -> Element {
    rsx! {
        span { class: "inline-flex items-center gap-1 text-xs text-muted-foreground",
            if item.source == workspace && item.shared_with.is_empty() { icons::LockKeyhole { class: "size-4" } }
            else { icons::Users { class: "size-4" } }
            if item.source == workspace { "{share_label(item.shared_with.len())}" }
            else { "Shared by {item.source_name}" }
        }
    }
}

#[component]
fn RecordName(credential: CredentialSummary, on_open: EventHandler<()>) -> Element {
    rsx! { div { class: "grid min-w-0 justify-items-start",
        Button { variant: ButtonVariant::Link, class: "h-auto min-h-7 whitespace-normal p-0 text-start font-semibold text-foreground", onclick: move |_| on_open.call(()), "{credential.name}" }
        small { class: "wrap-anywhere text-muted-foreground", if credential.description.is_empty() { "No description" } else { "{credential.description}" } }
    } }
}

#[component]
fn RecordActions(
    id: CredentialId,
    name: String,
    edit: bool,
    delete: bool,
    on_action: EventHandler<Panel>,
) -> Element {
    rsx! {
        DropdownMenu { align: DropdownMenuAlign::End,
            DropdownMenuTrigger { class: "size-9 border-none bg-transparent p-0", span { class: "sr-only", "Actions for {name}" } icons::EllipsisVertical { class: "size-4" } }
            DropdownMenuContent { class: "grid data-[state=closed]:invisible! data-[state=open]:visible! transition-none!",
                for (label, action, enabled) in [("View details", Panel::View(id), true), ("Edit", Panel::Edit(id), edit), ("Delete", Panel::Delete(id), delete)] {
                    if enabled {
                        div { onclick: move |_| on_action.call(action), DropdownMenuAction { class: "rounded px-3 py-2", "{label}" } }
                    }
                }
            }
        }
    }
}

fn identifier(c: &CredentialSummary) -> &str {
    if !c.identifier.is_empty() {
        &c.identifier
    } else if c.kind == CredentialKind::Bearer {
        "Prefix: Bearer"
    } else {
        "—"
    }
}

fn elapsed(time: Option<i64>) -> String {
    let Some(time) = time else {
        return "—".into();
    };
    let now = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    match now.saturating_sub(time) / 86400 {
        i64::MIN..=0 => "Today".into(),
        1 => "Yesterday".into(),
        days @ 2..30 => format!("{days} days ago"),
        30..60 => "1 month ago".into(),
        days => format!("{} months ago", days / 30),
    }
}

#[component]
fn HiddenSecret() -> Element {
    rsx! { Badge { variant: BadgeVariant::Outline, icons::LockKeyhole { class: "size-3" } "Hidden" } }
}

fn choice_variant(selected: bool) -> ButtonVariant {
    if selected {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    }
}

fn selection_label(label: &str, selected: bool) -> String {
    if selected {
        format!("{label}, selected")
    } else {
        label.to_owned()
    }
}

fn share_label(count: usize) -> String {
    match count {
        0 => "Only this workspace".into(),
        1 => "Shared with 1 workspace".into(),
        _ => format!("Shared with {count} workspaces"),
    }
}

#[component]
fn CredentialDetails(
    item: CredentialCatalogEntry,
    workspace: WorkspaceId,
    busy: bool,
    can_update: bool,
    can_delete: bool,
    can_share: bool,
    feedback: Option<Result<&'static str, String>>,
    on_close: EventHandler<()>,
    on_edit: EventHandler<CredentialId>,
    on_delete: EventHandler<CredentialId>,
    on_share: EventHandler<Vec<Recipient>>,
) -> Element {
    let id = item.credential.id;
    let owned = item.source == workspace;
    let recipients = original_recipients(Some(&item));
    rsx! {
        div { class: "flex h-full min-h-0 flex-col",
            header { class: "flex items-start justify-between gap-3 border-b border-border px-4 py-5 sm:px-6",
                div { class: "grid gap-2",
                    h2 { class: "wrap-anywhere font-heading text-xl font-semibold", "{item.credential.name}" }
                    MethodBadge { kind: item.credential.kind }
                }
                Button { variant: ButtonVariant::Ghost, size: ButtonSize::Icon, aria_label: "Close credential details",
                    disabled: busy, onclick: move |_| on_close.call(()), icons::X { class: "size-4" }
                }
            }
            div { class: "grid min-h-0 flex-1 content-start gap-5 overflow-auto px-4 py-5 sm:px-6",
                section { class: "grid gap-3 border-b border-border pb-5",
                    h3 { class: "font-semibold", "Details" }
                    dl { class: "grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm [&_dt]:text-muted-foreground [&_dd]:wrap-anywhere",
                        dt { "Description" } dd { if item.credential.description.is_empty() { "None" } else { "{item.credential.description}" } }
                        dt { "Owner" } dd { "{item.source_name}" }
                        dt { "Created" } dd { "{elapsed(item.credential.created_at)}" }
                        dt { "Updated" } dd { "{elapsed(item.credential.updated_at)}" }
                    }
                }
                section { class: "grid gap-3 border-b border-border pb-5",
                    h3 { class: "font-semibold", "Authentication" }
                    dl { class: "grid grid-cols-[auto_1fr] items-center gap-x-4 gap-y-2 text-sm [&_dt]:text-muted-foreground",
                        dt { "Identifier" } dd { class: "wrap-anywhere", "{identifier(&item.credential)}" }
                        dt { "Secret" } dd { class: "flex items-center gap-2", "••••••••••••" HiddenSecret {} }
                    }
                    p { class: "rounded-md bg-muted p-3 text-sm text-muted-foreground", "Saved secrets are write-only. Edit the credential to replace them." }
                }
                section { class: "grid gap-3",
                    h3 { class: "font-semibold", "Workspace access" }
                    p { class: "text-sm text-muted-foreground", "Owned by {item.source_name}" }
                    SharingLabel { item: item.clone(), workspace }
                    if let Some(Ok(message)) = feedback {
                        p { role: "status", class: "text-sm text-muted-foreground", "{message}" }
                    }
                    if let Some(Err(error)) = feedback {
                        Alert { variant: AlertVariant::Destructive, "{error}" }
                    }
                    if owned && can_share {
                        Button { variant: ButtonVariant::Outline, disabled: busy,
                            onclick: move |_| on_share.call(recipients.clone()), span { aria_hidden: "true", icons::Users { class: "size-4" } } "Share"
                        }
                    }
                }
            }
            footer { class: "flex shrink-0 flex-wrap justify-end gap-2 border-t border-border px-4 py-4 sm:px-6",
                if owned && can_delete {
                    Button { variant: ButtonVariant::Ghost, class: "me-auto text-destructive", disabled: busy,
                        onclick: move |_| on_delete.call(id), "Delete"
                    }
                }
                Button { variant: ButtonVariant::Outline, disabled: busy, onclick: move |_| on_close.call(()), "Close" }
                if owned && can_update {
                    Button { disabled: busy, onclick: move |_| on_edit.call(id), "Edit credential" }
                }
            }
        }
    }
}

fn method_colors(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::ApiKey => "bg-(--cn-amber-soft) text-(--cn-amber-text)",
        CredentialKind::Bearer => "bg-(--cn-teal-soft) text-(--cn-teal-text)",
        CredentialKind::OAuth2 => "bg-(--cn-coral-soft) text-(--cn-coral-text)",
        _ => "bg-(--cn-primary-soft) text-primary",
    }
}

#[component]
fn MethodIcon(kind: CredentialKind) -> Element {
    use conctr_ui_dioxus::assets::icons::mono;
    let image = match kind {
        CredentialKind::Basic | CredentialKind::UsernamePassword => Some(mono::BASIC),
        CredentialKind::ApiKey => Some(mono::APIKEY),
        CredentialKind::OAuth2 => Some(mono::OAUTH2),
        CredentialKind::Jwt => Some(mono::JWT),
        _ => None,
    };
    rsx! {
        span { class: "grid size-10 shrink-0 place-items-center rounded-md {method_colors(kind)}", aria_hidden: "true",
            if let Some(image) = image { img { src: image, alt: "", class: "size-5 dark:invert" } }
            else { icons::Shield { class: "size-4" } }
        }
    }
}

#[component]
fn MethodBadge(kind: CredentialKind) -> Element {
    let variant = match kind {
        CredentialKind::Basic => BadgeVariant::Info,
        CredentialKind::ApiKey => BadgeVariant::Warning,
        CredentialKind::Bearer => BadgeVariant::Success,
        CredentialKind::OAuth2 => BadgeVariant::Accent,
        _ => BadgeVariant::Secondary,
    };
    rsx! { Badge { variant, class: method_colors(kind), "{kind_label(kind)}" } }
}

fn kind_label(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::OAuth1 => "OAuth 1.0a",
        CredentialKind::OAuth2 => "OAuth 2.0",
        CredentialKind::Jwt => "JWT bearer",
        CredentialKind::Bearer => "Bearer token",
        CredentialKind::ApiKey => "API key",
        CredentialKind::Basic => "Basic Auth",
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
        ServerFnError::ServerError { code: 404, .. } => "This credential is no longer available.",
        _ => "The request failed. Try again.",
    }
}

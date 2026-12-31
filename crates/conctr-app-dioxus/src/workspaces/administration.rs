use super::*;
use conctr_api_dioxus::{CreateTeam, CreateUser, DirectoryEntry, RecipientKind};
use conctr_ui_dioxus::ui::{
    avatar::{Avatar, AvatarFallback},
    dialog::ModalDialog,
    input::InputType,
    table::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum People {
    Users,
    Teams,
}

impl People {
    fn kind(self) -> RecipientKind {
        match self {
            Self::Users => RecipientKind::User,
            Self::Teams => RecipientKind::Team,
        }
    }
}

#[component]
pub(super) fn AdministrationPage(
    id: Option<WorkspaceId>,
    people: People,
    mut directory: super::settings::SettingsDirectory,
) -> Element {
    let teams = people == People::Teams;
    let title = if teams { "Teams" } else { "Users" };
    let create_label = if teams { "Create team" } else { "Add user" };
    let mut search = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut creating = use_signal(|| false);
    let mut editing = use_signal(|| None::<DirectoryEntry>);
    let mut membership = use_signal(|| None::<DirectoryEntry>);
    let session = use_context::<crate::sign_in::SessionState>();
    let current_user = session.read().as_ref().map(|user| user.username.clone());
    let state = directory.read();
    let filter = search().trim().to_lowercase();
    rsx! {
        header { class: "flex flex-wrap items-end justify-between gap-4",
            div { class: "grid gap-1",
                h1 { class: "font-heading text-2xl font-semibold", "{title}" }
                p { class: "text-sm text-muted-foreground",
                    if teams {
                        "Group users who need the same workspace permissions."
                    } else {
                        "Manage installation accounts and their direct workspace permissions."
                    }
                }
            }
            Button { onclick: move |_| creating.set(true),
                span { aria_hidden: "true", icons::Plus { class: "size-4" } }
                "{create_label}"
            }
        }
        div { class: "grid max-w-xs gap-2",
            Label { html_for: "settings-people-search", class: "sr-only", "Search {title.to_lowercase()}" }
            Input { id: "settings-people-search", r#type: InputType::Search,
                placeholder: "Search {title.to_lowercase()}", value: search(),
                oninput: move |event: FormEvent| search.set(event.value())
            }
        }
        match &*state {
            Some(Ok(data)) => {
                let entries = if teams { &data.teams } else { &data.users };
                let filtered: Vec<_> = entries.iter().filter(|entry| entry.name.to_lowercase().contains(&filter)).collect();
                let total = entries.len();
                let visible = filtered.len();
                let total_label = if total == 1 {
                    if teams { "1 team" } else { "1 user" }.to_string()
                } else {
                    format!("{total} {}", title.to_lowercase())
                };
                rsx! {
                    TableWrapper { class: "max-h-none rounded-[10px]",
                        Table { class: "max-w-none md:[&_tr>:first-child]:pl-5! md:[&_tr>:last-child]:pr-5! md:[&_thead_th]:text-xs max-md:[&_thead]:sr-only max-md:[&_tbody]:grid max-md:[&_tr]:grid max-md:[&_tr]:gap-1 max-md:[&_tr]:border-b max-md:[&_tr]:p-3 max-md:[&_td]:h-auto! max-md:[&_td]:border-0! max-md:[&_td]:p-1!",
                            TableHeader {
                                TableRow {
                                    TableHead { if teams { "Team" } else { "User" } }
                                    if id.is_some() { TableHead { "Workspace permissions" } }
                                    if teams || id.is_some() { TableHead { class: "text-end!", "Actions" } }
                                }
                            }
                            TableBody {
                                for entry in filtered {
                                    {
                                        let count = data.grants.iter().filter(|grant| grant.recipient == people.kind() && grant.recipient_id == entry.id && !grant.permission.administrator_only()).count();
                                        let is_self = !teams && current_user.as_deref() == Some(entry.name.as_str());
                                        let for_permissions = entry.clone();
                                        let for_membership = entry.clone();
                                        rsx! {
                                            TableRow { key: "{entry.id}",
                                                TableCell { class: "font-medium",
                                                    div { class: "flex min-w-32 items-center gap-3",
                                                        Avatar { class: "size-[30px]",
                                                            AvatarFallback { class: if is_self { "bg-(--cn-primary-soft) font-semibold text-primary" } else { "bg-muted font-semibold text-muted-foreground" },
                                                                if teams { icons::Users { class: "size-4" } } else { "{entry.name.chars().next().unwrap_or_default().to_uppercase()}" }
                                                            }
                                                        }
                                                        span { class: "wrap-anywhere", "{entry.name}" }
                                                        if is_self { span { class: "rounded-md border border-border px-1.5 text-[11px] font-normal text-muted-foreground", "You" } }
                                                    }
                                                }
                                                if id.is_some() {
                                                    TableCell { class: "text-sm text-muted-foreground",
                                                        if entry.installation_admin { span { class: "rounded-md bg-muted px-2 py-1 text-xs text-foreground", "All permissions" } } else if count == 0 { "No direct grants" } else if count == 1 { "1 permission" } else { "{count} permissions" }
                                                    }
                                                }
                                                if teams || id.is_some() {
                                                    TableCell {
                                                        div { class: "flex flex-wrap gap-1 md:justify-end",
                                                            if teams {
                                                                Button { variant: ButtonVariant::Ghost, class: "h-8 px-2 text-primary", aria_label: "Manage members of {entry.name}",
                                                                    onclick: move |_| membership.set(Some(for_membership.clone())), "Members" }
                                                            }
                                                            if id.is_some() {
                                                                Button { variant: ButtonVariant::Ghost, class: "h-8 gap-1 px-2 text-primary",
                                                                    aria_label: if entry.installation_admin { format!("View workspace permissions for {}", entry.name) } else { format!("Edit workspace permissions for {}", entry.name) },
                                                                    onclick: move |_| editing.set(Some(for_permissions.clone())), "Permissions" icons::ArrowRight { class: "size-3.5" } }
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
                    }
                    div { class: "text-xs text-muted-foreground", role: "status",
                        if visible == 0 {
                            if filter.is_empty() { "No {title.to_lowercase()} yet." } else { "No matching {title.to_lowercase()}." }
                        } else if visible == total {
                            "{total_label}"
                        } else {
                            "{visible} of {total} {title.to_lowercase()}"
                        }
                    }
                }
            },
            Some(Err(error)) => rsx! { Alert { variant: AlertVariant::Destructive, "{error}" } },
            None => rsx! { p { role: "status", "Loading {title.to_lowercase()}…" } },
        }
        ModalDialog { id: "create-directory-entry", label: create_label, open: creating(), busy: busy(), on_cancel: move |_| creating.set(false),
            if creating() {
                if teams {
                    NewTeam { busy, on_saved: move |_| { creating.set(false); directory.restart(); }, on_cancel: move |_| creating.set(false) }
                } else {
                    CreateAccount { busy, on_saved: move |_| { creating.set(false); directory.restart(); }, on_cancel: move |_| creating.set(false) }
                }
            }
        }
        ModalDialog { id: "workspace-grant-dialog", label: "Workspace permissions", open: editing.read().is_some(), busy: busy(),
            on_cancel: move |_| editing.set(None),
            if let (Some(id), Some(recipient), Some(Ok(data))) = (id, editing(), state.as_ref()) {
                access::GrantEditor { id, recipient, kind: people.kind(), grants: data.grants.clone(), busy,
                    on_cancel: move |_| editing.set(None),
                    on_changed: move |_| directory.restart()
                }
            }
        }
        if let (Some(team), Some(Ok(data))) = (membership(), state.as_ref()) {
            super::team_members::TeamMembershipDialog {
                key: "{team.id}", team, users: data.users.clone(), grants: data.grants.clone(), scoped: id.is_some(),
                busy, on_close: move |_| membership.set(None),
            }
        }
    }
}

#[component]
fn CreateAccount(
    mut busy: Signal<bool>,
    on_saved: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut status = use_signal(|| None::<String>);
    rsx! {
        form { method: "post", class: "grid content-start gap-3",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() { return; }
                // TODO: Add updated account fields in the frontend
                let input = CreateUser { username: username(), password: std::mem::take(&mut *password.write()), avatar_url: None, display_name: username() };
                busy.set(true);
                spawn(async move {
                    match conctr_api_dioxus::create_user(input).await {
                        Ok(_) => { busy.set(false); on_saved.call(()); }
                        Err(error) => status.set(Some(error.to_string())),
                    }
                    busy.set(false);
                });
            },
            h2 { class: "text-balance font-heading text-xl font-semibold", "Create user" }
            Label { html_for: "new-user-name", "Username" }
            Input { id: "new-user-name", value: username(), required: true, oninput: move |event: FormEvent| username.set(event.value()) }
            Label { html_for: "new-user-password", "Initial password" }
            Input { id: "new-user-password", r#type: InputType::Password, value: password(), required: true, oninput: move |event: FormEvent| password.set(event.value()) }
            p { class: "text-pretty text-sm text-muted-foreground", "Use at least 15 characters. Deliver the password to the user privately." }
            if let Some(message) = status() { p { role: "status", "{message}" } }
            div { class: "flex justify-end gap-2",
                Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                Button { button_type: "submit", disabled: busy(), "Create user" }
            }
        }
    }
}

#[component]
fn NewTeam(
    mut busy: Signal<bool>,
    on_saved: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut status = use_signal(|| None::<String>);
    rsx! {
        form { method: "post", class: "grid content-start gap-3",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() { return; }
                let input = CreateTeam { name: name() };
                busy.set(true);
                spawn(async move {
                    match conctr_api_dioxus::create_team(input).await {
                        Ok(_) => { busy.set(false); on_saved.call(()); }
                        Err(error) => status.set(Some(error.to_string())),
                    }
                    busy.set(false);
                });
            },
            h2 { class: "text-balance font-heading text-xl font-semibold", "Create team" }
            Label { html_for: "new-team-name", "Name" }
            Input { id: "new-team-name", value: name(), required: true, oninput: move |event: FormEvent| name.set(event.value()) }
            if let Some(message) = status() { p { role: "status", "{message}" } }
            div { class: "flex justify-end gap-2",
                Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                Button { button_type: "submit", disabled: busy(), "Create team" }
            }
        }
    }
}

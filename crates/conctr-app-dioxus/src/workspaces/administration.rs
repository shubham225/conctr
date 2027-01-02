use super::*;
use crate::profile::{AccountAvatar, AvatarPicker, TeamAvatars};
use conctr_api_dioxus::{AVATAR_URLS, CreateTeam, CreateUser, DirectoryEntry, RecipientKind};
use conctr_ui_dioxus::ui::{dialog::ModalDialog, input::InputType, table::*};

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
    let mut renaming = use_signal(|| None::<DirectoryEntry>);
    let mut deleting = use_signal(|| None::<DirectoryEntry>);
    let session = use_context::<crate::sign_in::SessionState>();
    let current_user = session.read().as_ref().map(|user| user.username.clone());
    let mut status_error = use_signal(|| None::<String>);
    let mut changing = use_signal(|| false);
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
                let filtered: Vec<_> = entries.iter().filter(|entry| entry.name.to_lowercase().contains(&filter) || entry.display_name.to_lowercase().contains(&filter)).collect();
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
                                    TableHead { class: "text-end!", "Actions" }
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
                                                        if teams {
                                                            TeamAvatars { members: entry.members.clone() }
                                                            span { class: "grid",
                                                                span { class: "wrap-anywhere", "{entry.name}" }
                                                                if !entry.description.is_empty() { span { class: "wrap-anywhere text-xs font-normal text-muted-foreground", "{entry.description}" } }
                                                            }
                                                        } else {
                                                            AccountAvatar { url: entry.avatar_url.clone(), name: entry.display_name.clone(), class: "size-[30px]" }
                                                            span { class: "grid",
                                                                span { class: "wrap-anywhere", "{entry.display_name}" }
                                                                span { class: "wrap-anywhere text-xs font-normal text-muted-foreground", "{entry.name}" }
                                                            }
                                                            if !entry.active { span { class: "rounded-md bg-muted px-1.5 text-xs font-normal text-muted-foreground", "Inactive" } }
                                                        }
                                                        if is_self { span { class: "rounded-md border border-border px-1.5 text-[11px] font-normal text-muted-foreground", "You" } }
                                                    }
                                                }
                                                if id.is_some() {
                                                    TableCell { class: "text-sm text-muted-foreground",
                                                        if entry.installation_admin { span { class: "rounded-md bg-muted px-2 py-1 text-xs text-foreground", "All permissions" } } else if count == 0 { "No direct grants" } else if count == 1 { "1 permission" } else { "{count} permissions" }
                                                    }
                                                }
                                                TableCell {
                                                        div { class: "flex flex-wrap gap-1 md:justify-end",
                                                            if !teams && !entry.installation_admin {
                                                                {
                                                                    let account_id = entry.id.clone();
                                                                    let active = entry.active;
                                                                    rsx! {
                                                                        Button { variant: ButtonVariant::Ghost, class: "h-8 px-2 text-primary", disabled: changing(),
                                                                            aria_label: if active { format!("Deactivate {}", entry.name) } else { format!("Activate {}", entry.name) },
                                                                            onclick: move |_| {
                                                                                let account_id = account_id.clone();
                                                                                changing.set(true);
                                                                                status_error.set(None);
                                                                                spawn(async move {
                                                                                    match conctr_api_dioxus::set_user_active(&account_id, !active).await {
                                                                                        Ok(()) => directory.restart(),
                                                                                        Err(error) => status_error.set(Some(error.to_string())),
                                                                                    }
                                                                                    changing.set(false);
                                                                                });
                                                                            },
                                                                            if active { "Deactivate" } else { "Activate" }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            if teams {
                                                                Button { variant: ButtonVariant::Ghost, class: "h-8 px-2 text-primary", aria_label: "Manage members of {entry.name}",
                                                                    onclick: move |_| membership.set(Some(for_membership.clone())), "Members" }
                                                                {
                                                                    let for_rename = entry.clone();
                                                                    let for_delete = entry.clone();
                                                                    rsx! {
                                                                        Button { variant: ButtonVariant::Ghost, class: "h-8 px-2 text-primary", aria_label: "Edit {entry.name}",
                                                                            onclick: move |_| renaming.set(Some(for_rename.clone())), "Edit" }
                                                                        Button { variant: ButtonVariant::Ghost, class: "h-8 px-2 text-destructive", aria_label: "Delete {entry.name}",
                                                                            onclick: move |_| deleting.set(Some(for_delete.clone())), "Delete" }
                                                                    }
                                                                }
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
        if let Some(message) = status_error() { Alert { variant: AlertVariant::Destructive, "{message}" } }
        ModalDialog { id: "create-directory-entry", label: create_label, open: creating(), busy: busy(), on_cancel: move |_| creating.set(false),
            if creating() {
                if teams {
                    TeamForm { busy, on_saved: move |_| { creating.set(false); directory.restart(); }, on_cancel: move |_| creating.set(false) }
                } else {
                    CreateAccount { busy, on_saved: move |_| { creating.set(false); directory.restart(); }, on_cancel: move |_| creating.set(false) }
                }
            }
        }
        ModalDialog { id: "edit-team", label: "Edit team", open: renaming.read().is_some(), busy: busy(), on_cancel: move |_| renaming.set(None),
            if let Some(team) = renaming() {
                TeamForm { key: "{team.id}", team, busy, on_saved: move |_| { renaming.set(None); directory.restart(); }, on_cancel: move |_| renaming.set(None) }
            }
        }
        ModalDialog { id: "delete-team", label: "Delete team", open: deleting.read().is_some(), busy: changing(), on_cancel: move |_| deleting.set(None),
            if let Some(team) = deleting() {
                div { class: "grid gap-3",
                    h2 { class: "font-heading text-xl font-semibold", "Delete {team.name}?" }
                    p { class: "text-sm text-muted-foreground", "Its members lose the workspace permissions this team gave them." }
                    div { class: "flex justify-end gap-2",
                        Button { variant: ButtonVariant::Outline, disabled: changing(), onclick: move |_| deleting.set(None), "Cancel" }
                        Button { variant: ButtonVariant::Destructive, disabled: changing(),
                            onclick: move |_| {
                                let id = team.id.clone();
                                changing.set(true);
                                status_error.set(None);
                                spawn(async move {
                                    match conctr_api_dioxus::delete_team(&id).await {
                                        Ok(()) => directory.restart(),
                                        Err(error) => status_error.set(Some(error.to_string())),
                                    }
                                    deleting.set(None);
                                    changing.set(false);
                                });
                            },
                            "Delete team"
                        }
                    }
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
    let mut display_name = use_signal(String::new);
    let avatar = use_signal(|| Some(AVATAR_URLS[0].to_string()));
    let mut status = use_signal(|| None::<String>);
    rsx! {
        form { method: "post", class: "grid content-start gap-3",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() { return; }
                let input = CreateUser { username: username(), password: std::mem::take(&mut *password.write()), avatar_url: avatar(), display_name: display_name() };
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
            Label { html_for: "new-user-display-name", "Display name" }
            Input { id: "new-user-display-name", value: display_name(), required: true, oninput: move |event: FormEvent| display_name.set(event.value()) }
            AvatarPicker { selected: avatar }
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
fn TeamForm(
    #[props(optional)] team: Option<DirectoryEntry>,
    mut busy: Signal<bool>,
    on_saved: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let id = team.as_ref().map(|team| team.id.clone());
    let editing = id.is_some();
    let mut name = use_signal(|| {
        team.as_ref()
            .map_or_else(String::new, |team| team.name.clone())
    });
    let mut description = use_signal(|| {
        team.as_ref()
            .map_or_else(String::new, |team| team.description.clone())
    });
    let mut status = use_signal(|| None::<String>);
    rsx! {
        form { method: "post", class: "grid content-start gap-3",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() { return; }
                let input = CreateTeam { name: name(), description: description() };
                let id = id.clone();
                busy.set(true);
                spawn(async move {
                    let result = match id {
                        Some(id) => conctr_api_dioxus::update_team(&id, input).await,
                        None => conctr_api_dioxus::create_team(input).await.map(drop),
                    };
                    match result {
                        Ok(()) => { busy.set(false); on_saved.call(()); }
                        Err(error) => status.set(Some(error.to_string())),
                    }
                    busy.set(false);
                });
            },
            h2 { class: "text-balance font-heading text-xl font-semibold", if editing { "Edit team" } else { "Create team" } }
            Label { html_for: "team-name", "Name" }
            Input { id: "team-name", value: name(), required: true, oninput: move |event: FormEvent| name.set(event.value()) }
            Label { html_for: "team-description", "Description (optional)" }
            Input { id: "team-description", value: description(), oninput: move |event: FormEvent| description.set(event.value()) }
            if let Some(message) = status() { p { role: "status", "{message}" } }
            div { class: "flex justify-end gap-2",
                Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                Button { button_type: "submit", disabled: busy(), if editing { "Save team" } else { "Create team" } }
            }
        }
    }
}

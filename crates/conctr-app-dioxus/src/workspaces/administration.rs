use super::*;
use conctr_api_dioxus::{
    AccessDirectory, CreateTeam, CreateUser, DirectoryEntry, RecipientKind, TeamMembership,
};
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
pub(super) fn AdministrationPage(id: Option<WorkspaceId>, people: People) -> Element {
    let teams = people == People::Teams;
    let title = if teams { "Teams" } else { "Users" };
    let create_label = if teams { "Create team" } else { "Add user" };
    let mut search = use_signal(String::new);
    let busy = use_signal(|| false);
    let mut creating = use_signal(|| false);
    let mut editing = use_signal(|| None::<DirectoryEntry>);
    let mut membership = use_signal(|| None::<DirectoryEntry>);
    let mut directory = use_resource(move || async move {
        if let Some(id) = id {
            conctr_api_dioxus::workspace_access(id).await
        } else {
            let users = conctr_api_dioxus::users().await?;
            let teams = if teams {
                conctr_api_dioxus::teams().await?
            } else {
                Vec::new()
            };
            Ok(AccessDirectory {
                users,
                teams,
                grants: Vec::new(),
            })
        }
    });
    let state = directory.read();
    let filter = search().trim().to_lowercase();
    rsx! {
        header { class: "flex flex-wrap items-start justify-between gap-3",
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
        div { class: "grid max-w-sm gap-2",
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
                    TableWrapper { class: "max-h-none",
                        Table {
                            TableHeader {
                                TableRow {
                                    TableHead { if teams { "Team" } else { "User" } }
                                    if id.is_some() { TableHead { "Workspace permissions" } }
                                    if teams || id.is_some() { TableHead { class: "text-right", "Actions" } }
                                }
                            }
                            TableBody {
                                for entry in filtered {
                                    {
                                        let count = data.grants.iter().filter(|grant| grant.recipient == people.kind() && grant.recipient_id == entry.id && !grant.permission.administrator_only()).count();
                                        let for_permissions = entry.clone();
                                        let for_membership = entry.clone();
                                        rsx! {
                                            TableRow { key: "{entry.id}",
                                                TableCell { class: "font-medium",
                                                    div { class: "flex min-w-32 items-center gap-3",
                                                        WorkspaceMark { name: entry.name.clone(), compact: true }
                                                        span { class: "wrap-anywhere", "{entry.name}" }
                                                    }
                                                }
                                                if id.is_some() {
                                                    TableCell { class: "text-sm text-muted-foreground",
                                                        if entry.installation_admin { "All permissions" } else if count == 0 { "No direct grants" } else if count == 1 { "1 permission" } else { "{count} permissions" }
                                                    }
                                                }
                                                if teams || id.is_some() {
                                                    TableCell {
                                                        div { class: "flex flex-wrap justify-end gap-1",
                                                            if teams {
                                                                Button { variant: ButtonVariant::Ghost, aria_label: "Manage members of {entry.name}",
                                                                    onclick: move |_| membership.set(Some(for_membership.clone())), "Members" }
                                                            }
                                                            if id.is_some() {
                                                                Button { variant: ButtonVariant::Outline,
                                                                    aria_label: if entry.installation_admin { format!("View workspace permissions for {}", entry.name) } else { format!("Edit workspace permissions for {}", entry.name) },
                                                                    onclick: move |_| editing.set(Some(for_permissions.clone())), "Permissions" }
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
                        div { class: "border-t border-border px-4 py-3 text-sm text-muted-foreground", role: "status",
                            if visible == 0 {
                                if filter.is_empty() { "No {title.to_lowercase()} yet." } else { "No matching {title.to_lowercase()}." }
                            } else if visible == total {
                                "{total_label}"
                            } else {
                                "{visible} of {total} {title.to_lowercase()}"
                            }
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
        ModalDialog { id: "team-membership", label: "Team members", open: membership.read().is_some(), busy: busy(), on_cancel: move |_| membership.set(None),
            if let (Some(team), Some(Ok(data))) = (membership(), state.as_ref()) {
                div { class: "grid gap-4",
                    h2 { class: "font-heading text-xl font-semibold", "{team.name} members" }
                    TeamMembers { key: "{team.id}", team, users: data.users.clone(), busy }
                    Button { variant: ButtonVariant::Outline, class: "justify-self-end", disabled: busy(), onclick: move |_| membership.set(None), "Close" }
                }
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
                let input = CreateUser { username: username(), password: std::mem::take(&mut *password.write()) };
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

#[component]
fn TeamMembers(
    team: DirectoryEntry,
    users: Vec<DirectoryEntry>,
    mut busy: Signal<bool>,
) -> Element {
    let mut members = use_resource(use_reactive((&team.id,), |(id,)| async move {
        conctr_api_dioxus::team_members(&id).await
    }));
    let mut feedback = use_signal(|| None::<String>);
    let mut search = use_signal(String::new);
    let change = use_callback(move |(account_id, enabled)| {
        if busy() {
            return;
        }
        let team_id = team.id.clone();
        busy.set(true);
        feedback.set(None);
        spawn(async move {
            match conctr_api_dioxus::set_team_member(
                &team_id,
                TeamMembership {
                    account_id,
                    enabled,
                },
            )
            .await
            {
                Ok(()) => {
                    members.restart();
                    feedback.set(Some("Team membership updated.".into()));
                }
                Err(error) => feedback.set(Some(error.to_string())),
            }
            busy.set(false);
        });
    });
    let filter = search().trim().to_lowercase();
    rsx! {
        Label { html_for: "team-member-search", class: "sr-only", "Search users" }
        Input { id: "team-member-search", r#type: InputType::Search, placeholder: "Search users", value: search(),
            oninput: move |event: FormEvent| search.set(event.value())
        }
        if let Some(message) = feedback() { p { class: "text-sm text-muted-foreground", role: "status", "{message}" } }
        match &*members.read() {
            None => rsx! { p { role: "status", "Loading members…" } },
            Some(Err(error)) => rsx! { Alert { variant: AlertVariant::Destructive, "{error}" } },
            Some(Ok(selected)) => rsx! {
                div { class: "grid max-h-72 gap-4 overflow-y-auto rounded-md",
                    for (is_member, title, empty, action) in [
                        (true, "Current members", "No matching members.", "Remove"),
                        (false, "Available users", "No matching users to add.", "Add"),
                    ] {
                        section { class: "grid gap-1",
                            h3 { class: "px-2 text-sm font-medium", "{title}" }
                            if !users.iter().any(|user| selected.contains(&user.id) == is_member && user.name.to_lowercase().contains(&filter)) {
                                p { class: "px-2 text-sm text-muted-foreground", "{empty}" }
                            }
                            ul { class: "divide-y divide-border",
                                for user in users.iter().filter(|user| selected.contains(&user.id) == is_member && user.name.to_lowercase().contains(&filter)) {
                                    {
                                        let account = user.id.clone();
                                        rsx! {
                                            li { key: "{user.id}", class: "flex items-center justify-between gap-3 px-2 py-1",
                                                span { class: "min-w-0 wrap-anywhere text-sm", "{user.name}" }
                                                Button { variant: ButtonVariant::Outline, disabled: busy(), aria_label: "{action} {user.name}",
                                                    onclick: move |_| change.call((account.clone(), !is_member)), "{action}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
        }
    }
}

use super::*;
use conctr_api_dioxus::{DirectoryEntry, GrantChange, RecipientKind, TeamMembership};
use conctr_ui_dioxus::ui::{
    avatar::{Avatar, AvatarFallback},
    button::ButtonSize,
    dialog::ModalDialog,
    input::InputType,
    table::*,
};
use std::collections::{HashMap, HashSet};

const PAGE_SIZE: usize = 7;

#[component]
pub(super) fn TeamMembershipDialog(
    team: DirectoryEntry,
    users: Vec<DirectoryEntry>,
    grants: Vec<GrantChange>,
    scoped: bool,
    mut busy: Signal<bool>,
    on_close: EventHandler<()>,
) -> Element {
    let mut adding = use_signal(|| false);
    let mut search = use_signal(String::new);
    let filter = search().trim().to_lowercase();
    let mut failure = use_signal(|| None::<String>);
    let mut members = use_resource(use_reactive((&team.id,), |(id,)| async move {
        conctr_api_dioxus::team_members(&id).await
    }));
    let team_id = team.id.clone();
    let remove = use_callback(move |account_id: String| {
        if busy() {
            return;
        }
        let team_id = team_id.clone();
        busy.set(true);
        failure.set(None);
        spawn(async move {
            let result = conctr_api_dioxus::set_team_member(
                &team_id,
                TeamMembership {
                    account_id,
                    enabled: false,
                },
            )
            .await;
            if let Err(error) = result {
                failure.set(Some(error.to_string()));
            }
            members.clear();
            members.restart();
            busy.set(false);
        });
    });
    let close = move |_| {
        if adding() {
            adding.set(false);
        } else {
            on_close.call(());
        }
    };
    rsx! {
        ModalDialog { id: "team-membership", label: "Team membership", open: true, busy: busy(),
            class: "[--panel-width:40rem]! p-0 sm:p-0", on_cancel: close,
            if adding() {
                AddMembers {
                    team, users, grants, scoped, members, busy,
                    on_cancel: move |_| adding.set(false),
                    on_saved: move |_| {
                        failure.set(None);
                        members.clear();
                        members.restart();
                        adding.set(false);
                    },
                }
            } else {
                div { class: "grid gap-4 p-4 sm:p-6",
                    header { class: "flex flex-wrap items-center justify-between gap-3",
                        h2 { class: "font-semibold", "{team.name} members" }
                        Button { disabled: busy() || !matches!(&*members.read(), Some(Ok(_))),
                            onclick: move |_| adding.set(true), "Add members"
                        }
                    }
                    if let Some(error) = failure() { Alert { variant: AlertVariant::Destructive, "{error}" } }
                    match &*members.read() {
                        None => rsx! { p { role: "status", "Loading members…" } },
                        Some(Err(error)) => rsx! {
                            Alert { variant: AlertVariant::Destructive, "{error}" }
                            Button { variant: ButtonVariant::Outline, onclick: move |_| members.restart(), "Reload members" }
                        },
                        Some(Ok(current)) => rsx! {
                            Label { html_for: "current-team-member-search", class: "sr-only", "Search current members" }
                            Input { id: "current-team-member-search", r#type: InputType::Search,
                                placeholder: "Search current members", value: search(),
                                oninput: move |event: FormEvent| search.set(event.value()),
                            }
                            if current.is_empty() { p { class: "text-sm text-muted-foreground", "No members yet." } }
                            else if !users.iter().any(|user| current.contains(&user.id) && user.name.to_lowercase().contains(&filter)) {
                                p { class: "text-sm text-muted-foreground", "No matching members." }
                            }
                            ul { class: "max-h-72 divide-y divide-border overflow-y-auto scrollbar-gutter-stable",
                                for user in users.iter().filter(|user| current.contains(&user.id) && user.name.to_lowercase().contains(&filter)) {
                                    {
                                        let account = user.id.clone();
                                        rsx! {
                                            li { key: "{user.id}", class: "flex items-center justify-between gap-3 py-1 pe-2",
                                                span { class: "min-w-0 wrap-anywhere text-sm", "{user.name}" }
                                                Button { variant: ButtonVariant::Outline, disabled: busy(), aria_label: "Remove {user.name}",
                                                    onclick: move |_| remove.call(account.clone()), "Remove"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                    Button { variant: ButtonVariant::Outline, class: "justify-self-end", disabled: busy(), onclick: move |_| on_close.call(()), "Close" }
                }
            }
        }
    }
}

#[component]
fn AddMembers(
    team: DirectoryEntry,
    users: Vec<DirectoryEntry>,
    grants: Vec<GrantChange>,
    scoped: bool,
    mut members: Resource<Result<Vec<String>, ServerFnError>>,
    mut busy: Signal<bool>,
    on_saved: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut search = use_signal(String::new);
    let mut only_selected = use_signal(|| false);
    let mut selected = use_signal(HashSet::<String>::new);
    let mut page = use_signal(|| 0_usize);
    let mut failure = use_signal(|| None::<String>);
    let state = members.read();
    let current: HashSet<_> = match &*state {
        Some(Ok(ids)) => ids.iter().collect(),
        _ => HashSet::new(),
    };
    let ready = matches!(&*state, Some(Ok(_)));
    let picked = selected.read();
    let pending: Vec<_> = users
        .iter()
        .filter(|user| picked.contains(&user.id) && !current.contains(&user.id))
        .map(|user| user.id.clone())
        .collect();
    let count = pending.len();
    let filter = search().trim().to_lowercase();
    let selected_only = only_selected();
    let filtered: Vec<_> = users
        .iter()
        .filter(|user| {
            (!selected_only || (picked.contains(&user.id) && !current.contains(&user.id)))
                && user.name.to_lowercase().contains(&filter)
        })
        .collect();
    let total = filtered.len();
    let last_page = total.saturating_sub(1) / PAGE_SIZE;
    let visible_page = page().min(last_page);
    let start = visible_page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total);
    let rows = &filtered[start..end];
    let available: Vec<_> = rows
        .iter()
        .filter(|user| !current.contains(&user.id))
        .map(|user| user.id.clone())
        .collect();
    let all_checked = !available.is_empty() && available.iter().all(|id| picked.contains(id));
    let mut user_grants = HashMap::new();
    let mut team_grants = 0;
    for grant in grants
        .iter()
        .filter(|grant| grant.enabled && !grant.permission.administrator_only())
    {
        match grant.recipient {
            RecipientKind::User => *user_grants.entry(&grant.recipient_id).or_insert(0) += 1,
            RecipientKind::Team if grant.recipient_id == team.id => team_grants += 1,
            RecipientKind::Team => {}
        }
    }
    let team_id = team.id.clone();
    let submit = move |_| {
        if busy() || !ready || pending.is_empty() {
            return;
        }
        let pending = pending.clone();
        let team_id = team_id.clone();
        busy.set(true);
        failure.set(None);
        spawn(async move {
            for account_id in pending {
                let input = TeamMembership {
                    account_id: account_id.clone(),
                    enabled: true,
                };
                if let Err(error) = conctr_api_dioxus::set_team_member(&team_id, input).await {
                    failure.set(Some(format!("Could not finish adding members. {error}")));
                    // Refresh membership before allowing another submission.
                    members.clear();
                    members.restart();
                    busy.set(false);
                    return;
                }
                selected.write().remove(&account_id);
            }
            busy.set(false);
            on_saved.call(());
        });
    };

    rsx! {
        div { class: "flex max-h-[calc(100dvh-2rem-2px)] min-h-0 flex-col text-[13px]",
            header { class: "flex items-start justify-between gap-3 px-4 pt-5 pb-4 sm:px-6",
                div { class: "min-w-0",
                    h2 { class: "wrap-anywhere font-heading! text-base font-semibold", tabindex: "-1",
                        onmounted: move |event| async move { let _ = event.set_focus(true).await; },
                        "Add members to {team.name}"
                    }
                    p { class: "mt-1 text-muted-foreground",
                        if scoped && team_grants == 1 { "Selected users get this team's 1 permission in this workspace." }
                        else if scoped && team_grants > 1 { "Selected users get this team's {team_grants} permissions in this workspace." }
                        else { "Selected users inherit this team's workspace permissions." }
                    }
                }
                Button { variant: ButtonVariant::Ghost, size: ButtonSize::Icon, class: "size-8 shrink-0 pointer-coarse:size-11",
                    aria_label: "Close add members", disabled: busy(), onclick: move |_| on_cancel.call(()), icons::X { class: "size-4" }
                }
            }
            div { class: "flex flex-wrap gap-2 px-4 pb-3 sm:px-6",
                div { class: "min-w-0 flex-[1_1_15rem]",
                    Label { html_for: "team-member-search", class: "sr-only", "Search users" }
                    Input { id: "team-member-search", class: "w-full", r#type: InputType::Search,
                        placeholder: "Search by username…", value: search(), disabled: busy(),
                        oninput: move |event: FormEvent| { search.set(event.value()); page.set(0); },
                    }
                }
                label { class: "inline-flex min-h-9 items-center rounded-lg border border-border px-3 font-medium hover:bg-muted has-[:enabled]:cursor-pointer has-[:disabled]:opacity-45 has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-ring has-[[aria-checked=true]]:bg-(--cn-primary-soft) has-[[aria-checked=true]]:text-primary pointer-coarse:min-h-11",
                    Checkbox { class: "sr-only", checked: selected_only, disabled: busy(), aria_label: "Selected only ({count})",
                        on_change: move |next| { only_selected.set(next); page.set(0); },
                    }
                    "Selected only ({count})"
                }
            }
            TableWrapper { class: "mx-4 h-[418px] max-h-none min-h-24 rounded-[10px] scrollbar-gutter-stable sm:mx-6",
                Table { class: "table-fixed text-[13px]",
                    TableHeader {
                        TableRow {
                            TableHead { class: "w-11",
                                Checkbox { checked: all_checked, disabled: busy() || !ready || available.is_empty(),
                                    aria_label: "Select all available users on this page",
                                    on_change: move |checked| {
                                        let mut picked = selected.write();
                                        for id in &available {
                                            if checked { picked.insert(id.clone()); } else { picked.remove(id); }
                                        }
                                        page.set(visible_page);
                                    },
                                }
                            }
                            TableHead { class: "text-xs", "User" }
                            if scoped { TableHead { class: "w-2/5 text-xs", "Direct permissions" } }
                        }
                    }
                    TableBody {
                        if ready {
                            for user in rows {
                                {
                                    let id = user.id.clone();
                                    let existing = current.contains(&id);
                                    let checked = picked.contains(&id);
                                    let direct = user_grants.get(&id).copied().unwrap_or(0);
                                    rsx! {
                                        TableRow { key: "{id}", data_state: (checked && !existing).then(|| "selected".to_owned()),
                                            TableCell {
                                                Checkbox { checked: existing || checked, disabled: existing || busy(), aria_label: "Select {user.name}",
                                                    on_change: move |checked| {
                                                        if checked { selected.write().insert(id.clone()); } else { selected.write().remove(&id); }
                                                        page.set(visible_page);
                                                    },
                                                }
                                            }
                                            TableCell {
                                                div { class: "flex flex-wrap items-center gap-x-2.5 gap-y-1",
                                                    Avatar { class: "size-7",
                                                        AvatarFallback { class: "bg-(--cn-primary-soft) font-semibold text-primary",
                                                            "{user.name.chars().next().unwrap_or_default().to_uppercase()}"
                                                        }
                                                    }
                                                    span { class: "min-w-0 wrap-anywhere font-medium", "{user.name}" }
                                                    if existing { span { class: "rounded-md border border-border px-1.5 text-[11px] text-muted-foreground", "Already a member" } }
                                                }
                                            }
                                            if scoped {
                                                TableCell { class: "text-muted-foreground",
                                                    if user.installation_admin { "All permissions" }
                                                    else if direct == 0 { "No direct grants" }
                                                    else if direct == 1 { "1 permission" }
                                                    else { "{direct} permissions" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(Err(error)) = &*state {
                    div { class: "grid justify-items-center gap-2 p-4",
                        Alert { variant: AlertVariant::Destructive, "{error}" }
                        Button { variant: ButtonVariant::Outline, onclick: move |_| members.restart(), "Reload members" }
                    }
                } else if !ready {
                    p { class: "p-6 text-center text-muted-foreground", role: "status", "Loading members…" }
                } else if total == 0 {
                    p { class: "p-6 text-center text-muted-foreground", "No users match your search or filter." }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 text-xs text-muted-foreground sm:px-6",
                span { role: "status",
                    if !ready { "" }
                    else if total == 0 { "0 users" }
                    else { "{start + 1}–{end} of {total} users" }
                }
                div { class: "flex gap-1.5",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, class: "h-7 px-2.5 text-xs!", disabled: busy() || !ready || visible_page == 0,
                        onclick: move |_| page.set(visible_page.saturating_sub(1)), "Previous"
                    }
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, class: "h-7 px-2.5 text-xs!", disabled: busy() || !ready || visible_page == last_page,
                        onclick: move |_| page.set(visible_page + 1), "Next"
                    }
                }
            }
            if let Some(error) = failure() {
                div { class: "px-4 pb-3 sm:px-6", Alert { variant: AlertVariant::Destructive, "{error}" } }
            }
            footer { class: "flex flex-wrap items-center justify-between gap-3 border-t border-border bg-muted/40 px-4 py-3.5 sm:px-6",
                div { class: "flex items-center gap-2",
                    span { class: "font-medium", role: "status", "{count} selected" }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, class: "text-primary", disabled: busy() || count == 0,
                        onclick: move |_| { selected.write().clear(); only_selected.set(false); page.set(0); }, "Clear"
                    }
                }
                div { class: "flex gap-2",
                    Button { variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                    Button { disabled: busy() || !ready || count == 0, onclick: submit,
                        if busy() { "Adding members…" }
                        else if count == 0 { "Add members" }
                        else if count == 1 { "Add 1 member" }
                        else { "Add {count} members" }
                    }
                }
            }
        }
    }
}

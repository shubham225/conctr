use super::*;
use administration::People;
use conctr_api_dioxus::{AccessDirectory, DirectoryEntry, TransferOwnership, WorkspaceColor};
use conctr_ui_dioxus::ui::{
    card::CardFooter, dialog::ModalDialog, radio_button::RadioGroup, radio_button::RadioGroupItem,
};

pub(super) type SettingsDirectory = Resource<Result<AccessDirectory, ServerFnError>>;

#[component]
pub(crate) fn SettingsPage(
    #[props(optional)] id: Option<WorkspaceId>,
    #[props(optional)] people: Option<People>,
) -> Element {
    let session = use_context::<crate::sign_in::SessionState>();
    let admin = session
        .read()
        .as_ref()
        .is_some_and(|user| user.installation_admin);
    let general = id.map_or(Route::SelectWorkspaceSettings {}, |id| Route::Settings {
        id,
    });
    let users = id.map_or(Route::Administration {}, |id| {
        Route::WorkspaceAdministration { id }
    });
    let teams = id.map_or(Route::TeamsAdministration {}, |id| Route::WorkspaceTeams {
        id,
    });
    let directory = use_resource(use_reactive(
        (&id, &people, &admin),
        |(id, people, admin)| async move {
            if admin && people.is_some() {
                if let Some(id) = id {
                    return conctr_api_dioxus::workspace_access(id).await;
                }
            }
            let users = if admin {
                conctr_api_dioxus::users().await?
            } else {
                Vec::new()
            };
            let teams = if admin && people == Some(People::Teams) {
                conctr_api_dioxus::teams().await?
            } else {
                Vec::new()
            };
            Ok(AccessDirectory {
                users,
                teams,
                grants: Vec::new(),
            })
        },
    ));
    let user_count = directory
        .read()
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .map(|data| data.users.len());
    let nav = use_navigator();
    rsx! {
        div { class: "grid flex-1 grid-rows-[auto_1fr] md:grid-cols-[clamp(12rem,17vw,15.5rem)_minmax(0,1fr)] md:grid-rows-1",
            nav { aria_label: "Settings sections", class: "flex flex-wrap items-start gap-x-4 gap-y-2 border-b border-border bg-card px-3 py-3 md:flex-col md:items-stretch md:gap-4 md:border-r md:border-b-0 md:py-5",
                p { class: "w-full px-2.5 text-[15px] font-semibold", "Settings" }
                div { class: "grid content-start gap-1",
                    p { class: "px-2 text-xs font-medium text-muted-foreground", "Workspace" }
                    SettingsLink { to: general, active: people.is_none() }
                }
                if admin {
                    div { class: "grid content-start gap-1",
                        p { class: "px-2 text-xs font-medium text-muted-foreground", "People" }
                        div { class: "flex gap-1 md:grid",
                            SettingsLink { to: users, count: user_count, active: people == Some(People::Users) }
                            SettingsLink { to: teams, active: people == Some(People::Teams) }
                        }
                    }
                }
            }
            div { class: "mx-auto grid w-full min-w-0 max-w-[64rem] content-start gap-5 p-[clamp(1rem,2.5vw,2rem)] md:py-6",
                if let Some(people) = people {
                    if admin {
                        administration::AdministrationPage { id, people, directory }
                    } else {
                        Alert { variant: AlertVariant::Destructive, "Installation administrator access is required." }
                    }
                } else if let Some(id) = id {
                    WorkspaceSettings { key: "{id}", id, admin }
                } else {
                    section { class: "grid max-w-xl gap-3", aria_labelledby: "workspace-settings-heading",
                        h1 { id: "workspace-settings-heading", class: "font-heading text-2xl font-semibold", "Choose a workspace" }
                        picker::WorkspacePicker { current: None, on_select: move |id| { nav.push(Route::Settings { id }); } }
                    }
                }
            }
        }
    }
}

#[component]
fn SettingsLink(to: Route, active: bool, #[props(optional)] count: Option<usize>) -> Element {
    let label = to.label();
    rsx! {
        Link { to,
            class: "flex min-h-9 items-center justify-between gap-2 rounded-lg px-2.5 pointer-coarse:min-h-11 text-sm text-muted-foreground hover:bg-muted hover:text-foreground aria-[current=page]:bg-(--cn-primary-soft) aria-[current=page]:font-medium aria-[current=page]:text-primary",
            "aria-current": active.then_some("page"),
            "{label}"
            if let Some(count) = count { span { class: "text-xs tabular-nums text-muted-foreground", "{count}" } }
        }
    }
}

#[component]
fn WorkspaceSettings(id: WorkspaceId, admin: bool) -> Element {
    let mut details = use_context::<WorkspaceDetailsResource>();
    let state = details.read();
    match workspace_result(&state, id) {
        None => rsx! { p { role: "status", "Loading workspace…" } },
        Some(Err(error)) => rsx! { Alert { variant: AlertVariant::Destructive, "{error}" } },
        Some(Ok(data)) => rsx! {
            header { class: "grid gap-1",
                h1 { class: "font-heading text-2xl font-semibold", "General" }
                p { class: "text-sm text-muted-foreground", "Name, appearance and how people discover {data.workspace.name}." }
                if !admin {
                    p { class: "text-sm text-muted-foreground", "Only installation administrators can change these settings." }
                }
            }
            WorkspaceMetadata { data: data.clone(), editable: admin, on_saved: move |_| details.restart() }
            WorkspaceVisibility { id, public: data.workspace.public, editable: admin, on_saved: move |_| details.restart() }
            if admin && data.can_transfer {
                TransferCard { id, on_saved: move |_| details.restart() }
            }
        },
    }
}

#[component]
fn WorkspaceMetadata(
    data: WorkspaceDetails,
    editable: bool,
    on_saved: EventHandler<()>,
) -> Element {
    let id = data.workspace.id;
    let mut name = use_signal(|| data.workspace.name.clone());
    let mut description = use_signal(|| data.workspace.description.clone());
    let mut color = use_signal(|| data.workspace.color.key().to_string());
    let mut busy = use_signal(|| false);
    let mut feedback = use_signal(|| None::<Result<String, String>>);
    let mut copy_status = use_signal(|| None::<&'static str>);
    let selected = color();
    let selected_color = WorkspaceColor::ALL
        .into_iter()
        .find(|choice| choice.key() == selected)
        .unwrap_or_default();
    let name_changed = name() != data.workspace.name;
    let description_changed = description() != data.workspace.description;
    let color_changed = selected_color != data.workspace.color;
    let changed = name_changed || description_changed || color_changed;
    rsx! {
        Card { size: CardSize::Sm, class: "gap-0 overflow-hidden rounded-[10px] py-0 shadow-none",
            CardHeader { class: "gap-1 px-5! pt-4",
                h2 { class: "font-semibold", "Workspace" }
                p { class: "text-sm text-muted-foreground", "Shown in the switcher and on the workspace selection page." }
            }
            form { method: "post",
                onsubmit: move |event| {
                    event.prevent_default();
                    if !editable || busy() || !changed { return; }
                    let input = UpdateWorkspace {
                        name: name_changed.then(|| name()),
                        description: description_changed.then(|| description()),
                        public: None,
                        color: color_changed.then_some(selected_color),
                    };
                    busy.set(true);
                    feedback.set(None);
                    spawn(async move {
                        match conctr_api_dioxus::update_workspace(id, input).await {
                            Ok(saved) => {
                                name.set(saved.name);
                                description.set(saved.description);
                                color.set(saved.color.key().to_string());
                                feedback.set(Some(Ok("Workspace settings saved.".into())));
                                on_saved.call(());
                            }
                            Err(error) => feedback.set(Some(Err(error.to_string()))),
                        }
                        busy.set(false);
                    });
                },
                CardContent { class: "grid gap-4 px-5! pt-4 pb-5",
                    div { class: "flex flex-wrap items-center gap-4 [&_legend]:sr-only [&_[role=radio]]:rounded-full [&_[role=radio]]:size-6 pointer-coarse:[&_[role=radio]]:size-11",
                        WorkspaceMark { name: name(), color: selected_color }
                        WorkspaceColorOptions { prefix: "settings-workspace", selection: color, disabled: !editable || busy() }
                    }
                    div { class: "grid gap-2",
                        Label { html_for: "workspace-name", "Name" }
                        Input { id: "workspace-name", value: name(), readonly: !editable, disabled: busy(), required: true,
                            oninput: move |event: FormEvent| name.set(event.value())
                        }
                    }
                    div { class: "grid gap-2",
                        Label { html_for: "workspace-description", "Description (optional)" }
                        Input { id: "workspace-description", value: description(), readonly: !editable, disabled: busy(),
                            oninput: move |event: FormEvent| description.set(event.value())
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-2 text-xs text-muted-foreground",
                        span { "Workspace ID" }
                        code { class: "break-all text-foreground", "{id}" }
                        Button { variant: ButtonVariant::Outline, button_type: "button", size: conctr_ui_dioxus::ui::button::ButtonSize::Sm,
                            aria_label: "Copy workspace ID", onclick: move |_| async move {
                                let eval = document::eval("await navigator.clipboard.writeText(await dioxus.recv());");
                                let _ = eval.send(id.to_string());
                                copy_status.set(Some(if eval.join::<()>().await.is_ok() { "Workspace ID copied." } else { "Select the workspace ID to copy it." }));
                            }, "Copy"
                        }
                        if let Some(status) = copy_status() { span { role: "status", "{status}" } }
                    }
                    MutationFeedback { message: feedback() }
                }
                if editable {
                    CardFooter { class: "justify-end gap-2 border-t border-border bg-muted/40 px-5! py-3!",
                        span { class: "me-auto text-xs text-muted-foreground", if changed { "Unsaved changes" } else { "No unsaved changes" } }
                        if changed { Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(),
                            onclick: move |_| {
                                name.set(data.workspace.name.clone());
                                description.set(data.workspace.description.clone());
                                color.set(data.workspace.color.key().to_string());
                                feedback.set(None);
                            }, "Cancel"
                        } }
                        Button { button_type: "submit", disabled: busy() || !changed, "Save changes" }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkspaceVisibility(
    id: WorkspaceId,
    public: bool,
    editable: bool,
    on_saved: EventHandler<()>,
) -> Element {
    let selection = use_signal(|| {
        if public {
            "public".to_string()
        } else {
            "private".to_string()
        }
    });
    let current = selection() == "public";
    let mut busy = use_signal(|| false);
    let mut feedback = use_signal(|| None::<Result<String, String>>);
    rsx! {
        Card { size: CardSize::Sm, class: "gap-0 overflow-hidden rounded-[10px] py-0 shadow-none",
            CardHeader { class: "gap-1 px-5! pt-4",
                h2 { class: "font-semibold", "Discovery" }
                p { class: "text-sm text-muted-foreground", "Control who can find this workspace." }
            }
            form { method: "post",
                onsubmit: move |event| {
                    event.prevent_default();
                    if !editable || busy() || public == current { return; }
                    busy.set(true);
                    feedback.set(None);
                    spawn(async move {
                        let input = UpdateWorkspace { name: None, description: None, public: Some(current), color: None };
                        match conctr_api_dioxus::update_workspace(id, input).await {
                            Ok(_) => { feedback.set(Some(Ok("Access settings saved.".into()))); on_saved.call(()); }
                            Err(error) => feedback.set(Some(Err(error.to_string()))),
                        }
                        busy.set(false);
                    });
                },
                CardContent { class: "grid gap-3 px-5! py-4",
                    fieldset { class: "grid gap-2",
                        legend { class: "sr-only", "Workspace discovery" }
                        RadioGroup { value: selection, class: "gap-0 overflow-hidden rounded-lg border border-border",
                            for (key, label, help) in [
                                ("private", "Private", "Only people with access can find this workspace."),
                                ("public", "Public discovery", "Signed-in users can find the workspace. Opening it still requires access."),
                            ] {
                                div { class: "flex items-start gap-3 border-b border-border p-3 last:border-b-0 has-[[aria-checked=true]]:bg-(--cn-primary-soft)",
                                    RadioGroupItem { id: "workspace-discovery-{key}", value: key, disabled: !editable || busy(), class: "mt-1" }
                                    Label { html_for: "workspace-discovery-{key}", class: "grid gap-1",
                                        span { "{label}" }
                                        span { class: "text-xs font-normal text-muted-foreground", "{help}" }
                                    }
                                }
                            }
                        }
                    }
                    MutationFeedback { message: feedback() }
                }
                if editable && public != current {
                    CardFooter { class: "justify-end border-t border-border bg-muted/40 px-5! py-3!",
                        Button { button_type: "submit", disabled: busy() || public == current, "Save access settings" }
                    }
                }
            }
        }
    }
}

#[component]
fn TransferCard(id: WorkspaceId, on_saved: EventHandler<()>) -> Element {
    let mut open = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut feedback = use_signal(|| None::<Result<String, String>>);
    rsx! {
        Card { size: CardSize::Sm, class: "gap-0 overflow-hidden rounded-[10px] border-destructive/30 py-0 shadow-none",
            CardHeader { class: "border-b border-destructive/20 bg-destructive/5 px-5! py-3.5",
                h2 { class: "font-semibold text-destructive", "Danger zone" }
            }
            CardContent { class: "grid gap-3 px-5! py-4",
                div { class: "grid items-center gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:gap-5",
                    div { class: "grid gap-1",
                        h3 { class: "text-sm font-medium", "Workspace owner" }
                        p { class: "text-xs text-muted-foreground", "Assign a different owner. Installation administrators keep control of workspace settings and access." }
                    }
                    Button { variant: ButtonVariant::Outline,
                        class: "border-destructive/40 text-destructive hover:bg-destructive/10 hover:text-destructive dark:border-destructive/40 dark:bg-transparent dark:hover:bg-destructive/10",
                        onclick: move |_| { feedback.set(None); open.set(true); },
                        "Transfer ownership…"
                    }
                }
                MutationFeedback { message: feedback() }
            }
        }
        ModalDialog { id: "transfer-workspace", label: "Transfer workspace ownership", open: open(), busy: busy(),
            on_cancel: move |_| open.set(false),
            if open() {
                TransferForm { busy, on_cancel: move |_| open.set(false), on_transfer: move |recipient: DirectoryEntry| {
                    if busy() { return; }
                    busy.set(true);
                    feedback.set(None);
                    spawn(async move {
                        match conctr_api_dioxus::transfer_workspace(id, TransferOwnership { account_id: recipient.id }).await {
                            Ok(()) => {
                                feedback.set(Some(Ok("Workspace ownership transferred.".into())));
                                on_saved.call(());
                            }
                            Err(error) => feedback.set(Some(Err(error.to_string()))),
                        }
                        busy.set(false);
                        open.set(false);
                    });
                } }
            }
        }
    }
}

#[component]
fn TransferForm(
    busy: Signal<bool>,
    on_cancel: EventHandler<()>,
    on_transfer: EventHandler<DirectoryEntry>,
) -> Element {
    let users = use_resource(conctr_api_dioxus::users);
    let mut selected = use_signal(|| None::<DirectoryEntry>);
    rsx! {
        div { class: "grid gap-4",
            h2 { class: "font-heading text-xl font-semibold", "Transfer workspace ownership" }
            if let Some(user) = selected() {
                p { "Transfer ownership to {user.name}?" }
                div { class: "flex flex-wrap justify-end gap-2",
                    Button { variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| selected.set(None), "Back" }
                    Button { variant: ButtonVariant::Destructive, disabled: busy(),
                        onclick: move |_| on_transfer.call(user.clone()), "Transfer ownership"
                    }
                }
            } else {
                p { class: "text-sm text-muted-foreground", "Choose an account to become the workspace owner." }
                match &*users.read() {
                    Some(Ok(users)) => rsx! {
                        ul { class: "grid max-h-64 gap-1 overflow-y-auto",
                            for user in users {
                                {
                                    let target = user.clone();
                                    let display = &user.name;
                                    rsx! {
                                        li { key: "{user.id}",
                                            Button { variant: ButtonVariant::Ghost, class: "w-full justify-start",
                                                onclick: move |_| selected.set(Some(target.clone())), "{display}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    Some(Err(error)) => rsx! { Alert { variant: AlertVariant::Destructive, "{error}" } },
                    None => rsx! { p { role: "status", "Loading users…" } },
                }
                Button { variant: ButtonVariant::Outline, onclick: move |_| on_cancel.call(()), "Cancel" }
            }
        }
    }
}

#[component]
fn MutationFeedback(message: Option<Result<String, String>>) -> Element {
    match message {
        Some(Ok(message)) => {
            rsx! { p { class: "text-sm text-muted-foreground", role: "status", "{message}" } }
        }
        Some(Err(message)) => rsx! { Alert { variant: AlertVariant::Destructive, "{message}" } },
        None => rsx! {},
    }
}

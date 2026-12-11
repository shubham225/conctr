use super::{choice_variant, selection_label};
use conctr_api_dioxus::{WorkspaceId, workspaces};
use conctr_ui_dioxus::{
    composed::table_view::TableSearch,
    ui::{
        alert::{Alert, AlertVariant},
        button::{Button, ButtonSize, ButtonVariant},
        checkbox::Checkbox,
        dialog::ModalDialog,
    },
};
use dioxus::prelude::*;

pub(super) type Recipient = (WorkspaceId, String);

#[component]
pub(super) fn ShareDialog(
    workspace: WorkspaceId,
    selection: Vec<Recipient>,
    staged: bool,
    on_cancel: EventHandler<()>,
    on_done: EventHandler<Vec<Recipient>>,
) -> Element {
    let mut selected = use_signal(|| selection);
    let mut selected_only = use_signal(|| false);
    let mut search = use_signal(String::new);
    let mut cursors = use_signal(|| vec![None::<WorkspaceId>]);
    let mut results = use_resource(move || {
        let query = search().trim().to_owned();
        let cursor = cursors.read().last().copied().flatten();
        async move { workspaces(&query, cursor).await }
    });
    let selected_count = selected.read().len();
    rsx! {
        ModalDialog { id: "credential-sharing", label: "Share credential", class: "w-[min(32rem,calc(100%-2rem))] overflow-auto", open: true, on_cancel,
            div { class: "grid min-w-0 gap-4",
                header { class: "grid gap-1",
                    h2 { class: "font-heading text-xl font-semibold", "Share credential" }
                    p { class: "text-pretty text-sm text-muted-foreground",
                        if staged { "Selected workspaces can use this credential after you save it." }
                        else { "Selected workspaces can use this credential. Clear a selection to revoke access." }
                    }
                }
                div { class: "grid gap-1 [&_.cn-data-search]:w-full!",
                    label { class: "text-sm font-semibold", r#for: "credential-workspace-search", "Search workspaces" }
                    TableSearch { id: "credential-workspace-search", label: "Search workspaces", value: search(),
                        on_change: move |query| { search.set(query); cursors.set(vec![None]); }
                    }
                }
                div { class: "flex flex-wrap gap-2", role: "group", aria_label: "Filter workspaces",
                    Button { class: "rounded-full border border-border", size: ButtonSize::Sm, variant: choice_variant(!selected_only()),
                        aria_label: selection_label("All workspaces", !selected_only()), onclick: move |_| selected_only.set(false), "All workspaces"
                    }
                    Button { class: "rounded-full border border-border", size: ButtonSize::Sm, variant: choice_variant(selected_only()),
                        aria_label: selection_label(&format!("Selected workspaces ({selected_count})"), selected_only()), onclick: move |_| selected_only.set(true), "Selected ({selected_count})"
                    }
                }
                if selected_only() {
                    {
                        let query = search().trim().to_lowercase();
                        let visible = selected.read().iter().filter(|(_, name)| name.to_lowercase().contains(&query)).cloned().collect::<Vec<_>>();
                        rsx! {
                            if visible.is_empty() {
                                p { class: "text-sm text-muted-foreground", role: "status", "No matching selected workspaces." }
                            }
                            ul { class: "grid max-h-72 gap-2 overflow-auto p-1", aria_label: "Selected workspaces",
                                for (id, name) in visible {
                                    RecipientChoice { key: "{id}", name, checked: true,
                                        on_change: move |_| selected.write().retain(|(current, _)| *current != id)
                                    }
                                }
                            }
                        }
                    }
                } else {
                    match &*results.read() {
                        None => rsx! { p { role: "status", "Loading workspaces…" } },
                        Some(Err(error)) => rsx! {
                            Alert { variant: AlertVariant::Destructive, "{super::message(error)}" }
                            Button { variant: ButtonVariant::Outline, onclick: move |_| results.restart(), "Try again" }
                        },
                        Some(Ok(page)) => {
                            let visible = page.items.iter().filter(|item| item.id != workspace);
                            let next = page.next;
                            rsx! {
                                if visible.clone().next().is_none() {
                                    p { class: "text-sm text-muted-foreground", role: "status", "No eligible workspaces on this page." }
                                }
                                if visible.clone().count() > 0 { p { role: "status", class: "text-xs text-muted-foreground", "{visible.clone().count()} workspaces on this page" } }
                                ul { class: "grid max-h-72 gap-2 overflow-auto p-1", aria_label: "Available workspaces",
                                    for item in visible {
                                        {
                                            let id = item.id;
                                            let name = item.name.clone();
                                            let checked = selected.read().iter().any(|(current, _)| *current == id);
                                            rsx! {
                                                RecipientChoice { key: "{id}", name: name.clone(), checked,
                                                    on_change: move |checked| {
                                                        let mut selection = selected.write();
                                                        selection.retain(|(current, _)| *current != id);
                                                        if checked { selection.push((id, name.clone())); }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if next.is_some() || cursors.read().len() > 1 {
                                    div { class: "flex flex-wrap gap-2",
                                        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: cursors.read().len() <= 1,
                                            onclick: move |_| { cursors.write().pop(); }, "Previous"
                                        }
                                        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: next.is_none(),
                                            onclick: move |_| { if let Some(next) = next { cursors.write().push(Some(next)); } }, "Next"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "flex flex-wrap justify-end gap-2",
                    Button { variant: ButtonVariant::Outline, onclick: move |_| on_cancel.call(()), "Cancel" }
                    Button { onclick: move |_| on_done.call(selected()), if staged { "Done" } else { "Save sharing" } }
                }
            }
        }
    }
}

#[component]
fn RecipientChoice(name: String, checked: bool, on_change: EventHandler<bool>) -> Element {
    let initials: String = name
        .split_whitespace()
        .take(2)
        .filter_map(|part| part.chars().next())
        .collect();
    rsx! {
        li { class: "relative flex min-h-11 items-center gap-3 rounded-md border border-border bg-card px-3 py-2 has-[button[aria-checked=true]]:bg-accent",
            Checkbox { class: "after:absolute after:inset-0 after:cursor-pointer", checked, aria_label: "Select {name}", on_change }
            span { aria_hidden: "true", class: "grid size-7 shrink-0 place-items-center rounded-md bg-accent text-xs font-semibold text-primary", "{initials}" }
            span { class: "wrap-anywhere text-sm", "{name}" }
        }
    }
}

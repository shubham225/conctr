use crate::{
    Route,
    workspaces::{WorkspaceMark, WorkspaceNavigation},
};
use conctr_api_dioxus::{WorkspaceColor, WorkspaceId};
use conctr_ui_dioxus::ui::{
    button::{Button, ButtonVariant},
    dropdown_menu::*,
};
use dioxus::prelude::*;

const SWITCHER_JS: &str = include_str!("workspace_switcher.js");
// Rows in the list, including the current workspace.
const MAX_ITEMS: usize = 5;
const NOTE_CLASS: &str = "px-2 py-1 text-sm text-muted-foreground";

#[component]
pub(super) fn WorkspaceSwitcher(
    id: Option<WorkspaceId>,
    name: Option<String>,
    color: WorkspaceColor,
) -> Element {
    let mut navigation = use_context::<WorkspaceNavigation>();
    let route = use_route::<Route>();
    let workspaces = use_resource(use_reactive(&id, |_| async {
        conctr_api_dioxus::workspaces("", None).await
    }));
    // Workspace ids opened in this browser, newest first.
    let recent = use_resource(use_reactive(&id, |id| async move {
        let mut eval = document::eval(
            r#"
            const id = await dioxus.recv();
            const key = 'recent-workspaces';
            let list = [];
            try { list = JSON.parse(localStorage.getItem(key)) || []; } catch {}
            if (id) {
                list = [id, ...list.filter(other => other !== id)].slice(0, 20);
                try { localStorage.setItem(key, JSON.stringify(list)); } catch {}
            }
            return list;
            "#,
        );
        let _ = eval.send(id.map(|id| id.to_string()));
        eval.join::<Vec<String>>().await.unwrap_or_default()
    }));
    let label = name.as_deref().unwrap_or(if id.is_some() {
        "Workspace"
    } else {
        "Workspaces"
    });
    rsx! {
        div { id: "breadcrumb-workspace-switcher", class: "min-w-0 [&>[data-name=DropdownMenu]]:min-w-0",
            // The shared dropdown owns dismissal and positioning. Add focus navigation for these links.
            onmounted: move |_| {
                document::eval(SWITCHER_JS);
            },
            DropdownMenu {
                DropdownMenuTrigger {
                    class: "h-9 max-w-full gap-2 border-transparent bg-transparent px-1.5 text-foreground hover:border-border hover:bg-muted pointer-coarse:h-11",
                    span { class: "sr-only", "Switch workspace: " }
                    WorkspaceMark { name: name.clone(), color, compact: true }
                    span { class: "min-w-0 truncate", "{label}" }
                    span { class: "shrink-0 text-muted-foreground", aria_hidden: "true",
                        icons::ChevronsUpDown { class: "size-4" }
                    }
                }
                DropdownMenuContent {
                    position: DropdownMenuPosition::Bottom,
                    class: "grid h-fit! max-h-[calc(100dvh-5rem)]! content-start overflow-y-auto w-72 max-w-[calc(100vw-5rem)] gap-1 rounded-lg p-1.5 shadow-lg data-[state=closed]:invisible! data-[state=open]:visible! transition-none!",
                    DropdownMenuLabel { class: "mb-0 text-xs text-muted-foreground", "Workspaces" }
                    DropdownMenuGroup { class: "grid h-fit! max-h-60 content-start gap-1 overflow-y-auto",
                        if let Some(name) = &name {
                            DropdownMenuItem { class: "min-h-10 gap-2 bg-primary/10 font-medium text-primary",
                                WorkspaceMark { name: name.clone(), color, compact: true }
                                span { class: "min-w-0 flex-1 truncate", "{name}" }
                                span { class: "sr-only", "Current workspace" }
                                span { aria_hidden: "true", icons::Check { class: "size-4 shrink-0" } }
                            }
                        }
                        match &*workspaces.read() {
                            Some(Ok(page)) => {
                                let recent = recent.read().clone().unwrap_or_default();
                                let mut others: Vec<_> = page
                                    .items
                                    .iter()
                                    .filter(|item| item.can_open && Some(item.id) != id)
                                    .collect();
                                // Recently opened first; the rest keep the API's order.
                                others.sort_by_cached_key(|item| {
                                    let item_id = item.id.to_string();
                                    recent.iter().position(|r| *r == item_id).unwrap_or(usize::MAX)
                                });
                                others.truncate(MAX_ITEMS - usize::from(name.is_some()));
                                let empty = others.is_empty();
                                rsx! {
                                    for item in others {
                                        DropdownMenuItem { key: "{item.id}", class: "p-0",
                                            Link { to: route.in_workspace(item.id), class: "flex min-h-10 w-full min-w-0 items-center gap-2 rounded-sm px-2 py-1 pointer-coarse:min-h-11",
                                                WorkspaceMark { name: item.name.clone(), color: item.color, compact: true }
                                                span { class: "truncate", "{item.name}" }
                                            }
                                        }
                                    }
                                    if empty && name.is_none() {
                                        li { class: NOTE_CLASS, "No workspaces to open." }
                                    }
                                }
                            }
                            Some(Err(_)) => rsx! { li { class: NOTE_CLASS, "Could not load workspaces." } },
                            None => rsx! { li { class: NOTE_CLASS, role: "status", "Loading workspaces…" } },
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuItem { class: "p-0",
                            Link { to: Route::Workspaces {}, class: "flex min-h-10 w-full items-center rounded-sm px-2 pointer-coarse:min-h-11", "View all workspaces" }
                        }
                        DropdownMenuItem { class: "p-0",
                            div { class: "w-full", "data-workspace-create": "",
                                Button { variant: ButtonVariant::Ghost,
                                    class: "min-h-10 w-full justify-start rounded-sm px-2 pointer-coarse:min-h-11",
                                    onclick: move |_| navigation.creating.set(true),
                                    span { aria_hidden: "true", icons::Plus { class: "size-4" } }
                                    "Create workspace"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

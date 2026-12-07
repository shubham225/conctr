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
    let label = name.as_deref().unwrap_or(if id.is_some() {
        "Workspace"
    } else {
        "Workspaces"
    });
    rsx! {
        div { id: "breadcrumb-workspace-switcher", class: "min-w-0 [&>[data-name=DropdownMenu]]:min-w-0",
            // The shared dropdown owns dismissal and positioning. Add focus navigation for these links.
            onmounted: move |_| {
                document::eval(
                    r#"
                    const root = document.getElementById('breadcrumb-workspace-switcher');
                    const trigger = root.querySelector('[data-name="DropdownMenuTrigger"]');
                    const panel = root.querySelector('[data-name="DropdownMenuContent"]');
                    const isOpen = () => panel.dataset.state === 'open';
                    const links = () => [...panel.querySelectorAll('a[href], [data-workspace-create] button')];
                    trigger.setAttribute('aria-controls', panel.id);
                    trigger.setAttribute('aria-expanded', 'false');
                    const sync = () => {
                        trigger.setAttribute('aria-expanded', String(isOpen()));
                        if (!isOpen() && panel.contains(document.activeElement)) trigger.focus();
                    };
                    new MutationObserver(sync).observe(panel, {attributeFilter: ['data-state']});
                    root.addEventListener('keydown', event => {
                        if (!isOpen()) return;
                        if (event.key === 'Escape') {
                            event.preventDefault();
                            event.stopPropagation();
                            trigger.click();
                            trigger.focus();
                            return;
                        }
                        const items = links();
                        const index = items.indexOf(document.activeElement);
                        const positions = {
                            ArrowDown: (index + 1) % items.length,
                            ArrowUp: (index <= 0 ? items.length : index) - 1,
                            Home: 0,
                            End: items.length - 1,
                        };
                        if (Object.hasOwn(positions, event.key)) {
                            event.preventDefault();
                            items[positions[event.key]]?.focus();
                        }
                    });
                    root.addEventListener('focusout', event => {
                        if (isOpen() && event.relatedTarget && !root.contains(event.relatedTarget)) trigger.click();
                    });
                    panel.addEventListener('click', event => {
                        if (!isOpen()) return;
                        if (event.target.closest('[data-workspace-create]')) {
                            trigger.click();
                            trigger.focus();
                        } else if (event.target.closest('a[href]')) {
                            trigger.click();
                        }
                    });
                    "#,
                );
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
                    class: "grid w-72 max-w-[calc(100vw-5rem)] gap-1 rounded-lg p-1.5 shadow-lg data-[state=closed]:invisible! data-[state=open]:visible! transition-none!",
                    DropdownMenuLabel { class: "mb-0 text-xs text-muted-foreground", "Workspaces" }
                    DropdownMenuGroup { class: "grid max-h-48 gap-1 overflow-y-auto",
                        if let Some(name) = &name {
                            DropdownMenuItem { class: "min-h-10 gap-2 bg-primary/10 font-medium text-primary",
                                WorkspaceMark { name: name.clone(), color, compact: true }
                                span { class: "min-w-0 flex-1 truncate", "{name}" }
                                span { class: "sr-only", "Current workspace" }
                                span { aria_hidden: "true", icons::Check { class: "size-4 shrink-0" } }
                            }
                        }
                        match &*workspaces.read() {
                            Some(Ok(page)) => rsx! {
                                for item in page.items.iter().filter(|item| item.can_open && Some(item.id) != id).take(8) {
                                    DropdownMenuItem { key: "{item.id}", class: "p-0",
                                        Link { to: route.in_workspace(item.id), class: "flex min-h-10 w-full min-w-0 items-center gap-2 rounded-sm px-2 py-1 pointer-coarse:min-h-11",
                                            WorkspaceMark { name: item.name.clone(), color: item.color, compact: true }
                                            span { class: "truncate", "{item.name}" }
                                        }
                                    }
                                }
                                if name.is_none() && !page.items.iter().any(|item| item.can_open) {
                                    li { class: "px-2 py-1 text-sm text-muted-foreground", "No workspaces to open." }
                                }
                            },
                            Some(Err(_)) => rsx! { li { class: "px-2 py-1 text-sm text-muted-foreground", "Could not load workspaces." } },
                            None => rsx! { li { class: "px-2 py-1 text-sm text-muted-foreground", role: "status", "Loading workspaces…" } },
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

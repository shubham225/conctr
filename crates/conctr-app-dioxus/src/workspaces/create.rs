use super::*;
use conctr_api_dioxus::{CreateWorkspace, WorkspaceColor};
use conctr_ui_dioxus::ui::{collapsible::*, dialog::ModalDialog};

#[component]
pub(crate) fn CreateWorkspaceDialog(
    open: bool,
    on_cancel: EventHandler<()>,
    on_created: EventHandler<WorkspaceId>,
) -> Element {
    let busy = use_signal(|| false);
    rsx! {
        ModalDialog { id: "create-workspace-dialog", label: "Create workspace", open, busy: busy(),
            class: "w-[min(30rem,calc(100vw-2rem))]",
            on_cancel: move |_| on_cancel.call(()),
            if open {
                CreateWorkspaceForm { busy, on_cancel, on_created }
            }
        }
    }
}

#[component]
fn CreateWorkspaceForm(
    mut busy: Signal<bool>,
    on_cancel: EventHandler<()>,
    on_created: EventHandler<WorkspaceId>,
) -> Element {
    let mut name = use_signal(String::new);
    let selection = use_signal(|| WorkspaceColor::default().key().to_string());
    let selected = selection();
    let color = WorkspaceColor::ALL
        .into_iter()
        .find(|choice| choice.key() == selected)
        .unwrap_or_default();
    let mut public = use_signal(|| false);
    let mut failure = use_signal(|| None::<String>);
    let label = name();
    let label = label.trim();
    let valid_name = (1..=100).contains(&label.chars().count());
    rsx! {
        form { method: "post", class: "grid gap-5",
            onsubmit: move |event| {
                event.prevent_default();
                if busy() || !valid_name { return; }
                let input = CreateWorkspace {
                    name: name(),
                    description: form_text(&event.values(), "description"),
                    public: public(),
                    color,
                };
                busy.set(true);
                failure.set(None);
                spawn(async move {
                    match conctr_api_dioxus::create_workspace(input).await {
                        Ok(item) => {
                            busy.set(false);
                            on_created.call(item.id);
                        }
                        Err(error) => {
                            failure.set(Some(error.to_string()));
                            busy.set(false);
                        }
                    }
                });
            },
            header { class: "grid gap-1",
                h2 { class: "font-heading text-xl font-semibold", "Create workspace" }
                p { class: "text-sm text-muted-foreground", "A workspace keeps your team's integration work together." }
            }
            Card { size: CardSize::Sm, class: "gap-0 bg-muted/50 shadow-none",
                CardContent { class: "flex items-center gap-3",
                    WorkspaceMark { name: if label.is_empty() { "A".to_string() } else { label.to_string() }, color }
                    div { class: "grid min-w-0 gap-1",
                        span { class: "truncate text-sm font-semibold",
                            if label.is_empty() { "Your workspace" } else { "{label}" }
                        }
                        span { class: "text-xs text-muted-foreground", "ID assigned on creation" }
                    }
                }
            }
            div { class: "grid gap-2",
                Label { html_for: "new-workspace-name", "Workspace name" }
                Input { id: "new-workspace-name", name: "name", required: true, disabled: busy(), placeholder: "Acme Labs",
                    value: name(), oninput: move |event: FormEvent| name.set(event.value())
                }
                if label.chars().count() > 100 {
                    p { class: "text-sm text-destructive", role: "status", "Enter a name of at most 100 characters." }
                }
            }
            WorkspaceColorOptions { prefix: "workspace", selection, disabled: busy() }
            Collapsible {
                CollapsibleTrigger { class: "inline-flex min-h-9 items-center gap-2 rounded-sm text-sm font-medium text-muted-foreground hover:text-foreground",
                    icons::ChevronDown { class: "size-4" }
                    "Description and visibility"
                }
                CollapsibleContent { class: "grid gap-3 data-[state=closed]:invisible", outer_class: "transition-none data-[state=closed]:invisible",
                    div { class: "grid gap-2 pt-2",
                        Label { html_for: "new-workspace-description", "Description (optional)" }
                        Input { id: "new-workspace-description", name: "description", disabled: busy() }
                    }
                    div { class: "flex items-center gap-2",
                        Checkbox { checked: public(), disabled: busy(), aria_label: "Public discovery", on_change: move |next| public.set(next) }
                        span { class: "text-sm", "List in public workspace discovery" }
                    }
                    p { class: "text-xs text-muted-foreground", "Opening a public workspace still requires access." }
                }
            }
            if let Some(error) = failure() {
                Alert { variant: AlertVariant::Destructive, "{error}" }
            }
            footer { class: "flex flex-wrap justify-end gap-2 border-t border-border pt-4",
                Button { button_type: "button", variant: ButtonVariant::Outline, disabled: busy(), onclick: move |_| on_cancel.call(()), "Cancel" }
                Button { button_type: "submit", disabled: busy() || !valid_name,
                    if busy() { "Creating…" } else { "Create workspace" }
                }
            }
        }
    }
}

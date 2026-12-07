use crate::workspaces::WorkspacePicker;
use conctr_api_dioxus::{CredentialSummary, WorkspaceId};
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertVariant},
    button::{Button, ButtonVariant},
    dialog::ModalDialog,
};
use dioxus::prelude::*;

#[component]
pub(super) fn ShareDialog(
    workspace: WorkspaceId,
    entry: Option<CredentialSummary>,
    busy: bool,
    error: Option<String>,
    on_cancel: EventHandler<()>,
    on_select: EventHandler<(conctr_api_dioxus::CredentialId, WorkspaceId)>,
) -> Element {
    rsx! {
        ModalDialog { id: "credential-sharing", label: "Share credential", open: entry.is_some(), busy, on_cancel,
            if let Some(entry) = entry {
                div { class: "grid gap-4",
                    h2 { class: "text-balance font-heading text-xl font-semibold", "Share {entry.name}" }
                    p { class: "text-pretty text-sm text-muted-foreground", "Choose a workspace to grant server-side use. The recipient can act with the privileges of this credential." }
                    if let Some(error) = error { Alert { variant: AlertVariant::Destructive, "{error}" } }
                    if busy {
                        p { role: "status", "Saving share…" }
                    } else {
                        WorkspacePicker { current: Some(workspace), share_target: true,
                            on_select: move |recipient| on_select.call((entry.id, recipient))
                        }
                    }
                    Button { class: "justify-self-end", variant: ButtonVariant::Outline, disabled: busy, onclick: move |_| on_cancel.call(()), "Cancel" }
                }
            }
        }
    }
}

//! Conctr facade for Rust UI `alert_dialog`.
pub use crate::rust_ui::ui::alert_dialog::*;

use dioxus::prelude::*;

use super::dialog::use_dialog_trigger_id;

/// Confirmation modal. The browser handles focus containment and Escape.
#[component]
pub fn AlertDialogContent(
    #[props(into, optional)] class: Option<String>,
    children: Element,
) -> Element {
    let Some(id) = use_dialog_trigger_id() else {
        return VNode::empty();
    };
    let class = tw_merge::tw_merge!(
        "cn-dialog-md m-auto max-h-[85dvh] rounded-xl border border-border bg-card p-4 text-card-foreground shadow-lg backdrop:bg-(--cn-scrim) sm:p-6",
        class.as_deref().unwrap_or("")
    );
    rsx! {
        dialog {
            id,
            class,
            role: "alertdialog",
            "data-name": "DialogContent",
            "data-state": "closed",
            "data-cn-modal": "dialog",
            onmounted: move |_| super::native_modal::bind(),
            {children}
        }
    }
}

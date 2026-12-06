//! Conctr facade for Rust UI `dialog`.
pub use crate::rust_ui::ui::dialog::*;

use dioxus::prelude::*;

/// Maximum panel width. All sizes retain a gutter on narrow viewports.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DialogSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

/// Dialog panel with responsive sizing and optional close controls.
#[component]
pub fn DialogContent(
    #[props(default)] size: DialogSize,
    #[props(into, optional)] class: Option<String>,
    #[props(default = true)] show_close_button: bool,
    #[props(default = true)] close_on_backdrop_click: bool,
    children: Element,
) -> Element {
    let size_class = match size {
        DialogSize::Sm => "cn-dialog-sm",
        DialogSize::Md => "cn-dialog-md",
        DialogSize::Lg => "cn-dialog-lg",
        DialogSize::Xl => "cn-dialog-xl",
    };
    let class = class.unwrap_or_default();
    rsx! {
        crate::rust_ui::ui::dialog::DialogContent {
            class: "{size_class} {class}", show_close_button, close_on_backdrop_click, {children}
        }
    }
}

/// A controlled native modal. Use a unique DOM ID and set `open` to false
/// after handling cancellation or completing the dialog's action. The optional
/// `class` styles the native panel.
#[component]
pub fn ModalDialog(
    id: &'static str,
    label: &'static str,
    open: bool,
    #[props(into, optional)] class: Option<String>,
    #[props(default)] busy: bool,
    on_cancel: EventHandler<()>,
    children: Element,
) -> Element {
    let mut mounted = use_signal(|| false);
    use_effect(use_reactive(&open, move |open| {
        if mounted() {
            let eval = document::eval(
                r#"
                const [id, open] = await dioxus.recv();
                const dialog = document.getElementById(id);
                if (!dialog?.isConnected || dialog.open === open) return;
                if (open) dialog.showModal();
                else dialog.close();
                "#,
            );
            let _ = eval.send((id, open));
        }
    }));

    let class = tw_merge::tw_merge!(
        "cn-dialog-md m-auto max-h-[calc(100dvh-2rem)] max-w-none rounded-xl border border-border bg-card p-4 text-card-foreground shadow-lg backdrop:bg-(--cn-scrim) sm:p-6",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        dialog {
            id,
            aria_label: label,
            "data-name": "DialogContent",
            class: "{class}",
            onmounted: move |_| mounted.set(true),
            oncancel: move |event| {
                event.prevent_default();
                if !busy {
                    on_cancel.call(());
                }
            },
            {children}
        }
    }
}

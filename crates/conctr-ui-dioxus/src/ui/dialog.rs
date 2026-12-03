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

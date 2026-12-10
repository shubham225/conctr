//! Conctr facade for Rust UI `sheet`.
pub use crate::rust_ui::ui::sheet::*;

use dioxus::prelude::*;

#[css_module("/src/ui/sheet/style.css")]
struct Styles;
const CSS: Asset = asset!("/src/ui/sheet/style.css", AssetOptions::css_module());

/// A viewport-edge modal with native focus containment and restoration.
#[component]
pub fn SheetContent(
    #[props(into, optional)] class: Option<String>,
    #[props(default)] direction: SheetDirection,
    #[props(default = true)] close_on_backdrop_click: bool,
    #[props(default = true)] show_close_button: bool,
    children: Element,
) -> Element {
    let id = use_context::<SheetContext>().target_id;
    let edge = match direction {
        SheetDirection::Top => "top",
        SheetDirection::Bottom => "bottom",
        SheetDirection::Left => "left",
        SheetDirection::Right => "right",
    };
    let class = class.unwrap_or_default();
    rsx! {
        document::Stylesheet { href: CSS }
        dialog {
            id,
            class: "{Styles::panel} {class}",
            "data-name": "SheetContent",
            "data-state": "closed",
            "data-edge": edge,
            "data-cn-modal": "sheet",
            "data-cn-backdrop": close_on_backdrop_click.to_string(),
            onmounted: move |_| super::native_modal::bind(),
            if show_close_button {
                button {
                    r#type: "button", class: Styles::dismiss,
                    "data-sheet-close": "",
                    aria_label: "Close sheet",
                    span { aria_hidden: "true", icons::X { class: "size-4" } }
                }
            }
            {children}
        }
    }
}

//! Conctr facade for Rust UI `popover`.
pub use crate::rust_ui::ui::popover::*;

use dioxus::prelude::*;

/// The kit popover trigger with spacing for an optional icon and label.
#[allow(non_snake_case)]
pub fn PopoverTrigger(mut props: PopoverTriggerProps) -> Element {
    props.class = Some(tw_merge::tw_merge!(
        "gap-2",
        props.class.as_deref().unwrap_or("")
    ));
    crate::rust_ui::ui::popover::PopoverTrigger(props)
}

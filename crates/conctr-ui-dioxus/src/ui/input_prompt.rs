//! Conctr facade for Rust UI `input_prompt`.
pub use crate::rust_ui::ui::input_prompt::*;

use dioxus::prelude::*;

/// Multiline prompt with room for a draft above its action row.
#[allow(non_snake_case)]
pub fn InputPrompt(mut props: InputPromptProps) -> Element {
    props.class = Some(format!(
        "cn-input-prompt {}",
        props.class.unwrap_or_default()
    ));
    crate::rust_ui::ui::input_prompt::InputPrompt(props)
}

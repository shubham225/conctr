//! Composable framing and controlled filters for tables and editable grids.
use crate::ui::input::{Input, InputType};
use crate::ui::select::{Select, SelectContent, SelectOption, SelectTrigger};
use dioxus::prelude::*;

/// Frames a data view. Children can include a toolbar, scrollable table and footer.
#[component]
pub fn TablePanel(title: String, description: String, children: Element) -> Element {
    rsx! {
        section { class: "cn-data-panel", aria_label: title.clone(),
            header { class: "cn-data-heading",
                h2 { "{title}" }
                p { "{description}" }
            }
            {children}
        }
    }
}

/// Groups arbitrary search, facet and action controls under an accessible label.
#[component]
pub fn TableToolbar(label: String, children: Element) -> Element {
    rsx! { div { class: "cn-data-toolbar", role: "group", aria_label: label, {children} } }
}

/// A controlled search field. Supply a unique id and update the query on input.
#[component]
pub fn TableSearch(
    id: String,
    label: String,
    value: String,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        label { class: "cn-data-search",
            span { class: "sr-only", "{label}" }
            icons::Search { class: "size-4" }
            Input { id, class: "ps-9", r#type: InputType::Search, value, placeholder: label,
                oninput: move |event: FormEvent| on_change.call(event.value()) }
        }
    }
}

/// A table facet built from the kit Select. An empty value selects all records.
#[component]
pub fn TableFilter(
    label: String,
    placeholder: String,
    value: String,
    on_change: EventHandler<String>,
    children: Element,
) -> Element {
    let mut selected = use_signal(|| value.clone());
    let mut revision = use_signal(|| 0_u32);
    // The base Select owns its selection. Reset it when the caller changes the
    // value independently, for example when clearing all filters.
    if *selected.peek() != value {
        selected.set(value.clone());
        let next_revision = *revision.peek() + 1;
        revision.set(next_revision);
    }
    let display = if value.is_empty() {
        &placeholder
    } else {
        &value
    };
    let revision = *revision.peek();
    rsx! {
        Select {
            key: "{revision}",
            default_value: (!value.is_empty()).then_some(value.clone()),
            on_change: move |next: Option<String>| {
                let next = next.unwrap_or_default();
                selected.set(next.clone());
                on_change.call(next);
            },
            SelectTrigger { class: "cn-data-filter",
                span { class: "sr-only", "{label}: " }
                "{display}"
            }
            SelectContent {
                SelectOption { "{placeholder}" }
                {children}
            }
        }
    }
}

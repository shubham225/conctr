//! Conctr data-table surfaces over the immutable table primitives.
pub use crate::rust_ui::ui::table::*;
use dioxus::prelude::*;

/// A branded semantic table. Use `TableWrapper` for a scrollable rounded frame.
#[allow(non_snake_case)]
pub fn Table(mut props: TableProps) -> Element {
    props.class = Some(tw_merge::tw_merge!(
        "cn-table",
        props.class.as_deref().unwrap_or("")
    ));
    crate::rust_ui::ui::table::Table(props)
}

/// A sortable column header. Pass the current ordering and handle the sort request.
#[component]
pub fn TableSortHead(
    #[props(default)] descending: Option<bool>,
    on_sort: EventHandler<()>,
    children: Element,
) -> Element {
    let order = match descending {
        Some(true) => "descending",
        Some(false) => "ascending",
        None => "none",
    };
    rsx! {
        th { scope: "col", aria_sort: order,
            button { r#type: "button", class: "cn-data-sort", onclick: move |_| on_sort.call(()),
                {children}
                span { aria_hidden: "true",
                    match descending {
                        Some(true) => "↓",
                        Some(false) => "↑",
                        None => "↕",
                    }
                }
            }
        }
    }
}

use crate::composed::loading::ConctrLoader;
use dioxus::prelude::*;
#[component]
pub fn LoaderDemo() -> Element {
    rsx! { div { class: "grid gap-3",
            ConctrLoader { size: 80, progress_bar: true }
            ConctrLoader { size: 80, text: "Importing connections", value: 42.0 }
    } }
}

use conctr_ui_dioxus::ui::direction_provider::{Direction, DirectionProvider};
use dioxus::prelude::*;

/// Use the native direction attribute to lay out a connector and its status.
#[component]
pub fn DirectionDemo() -> Element {
    let mut direction = use_signal(|| Direction::Ltr);
    let rtl = direction() == Direction::Rtl;
    rsx! {
        div { class: "grid gap-4",
            label { "Text direction "
                select {
                    onchange: move |e| direction.set(if e.value() == "rtl" { Direction::Rtl } else { Direction::Ltr }),
                    option { value: "ltr", "Left to right" }
                    option { value: "rtl", "Right to left" }
                }
            }
            DirectionProvider { dir: direction(), class: "max-w-sm rounded-lg border p-4",
                div { class: "flex items-center justify-between gap-4", lang: if rtl { "ar" } else { "en" },
                    strong { if rtl { "موصل الطلبات" } else { "Orders connector" } }
                    span { if rtl { "متصل" } else { "Connected" } }
                }
            }
        }
    }
}

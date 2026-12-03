use conctr_ui_dioxus::ui::command::*;
use dioxus::prelude::*;

#[component]
pub fn DocumentationSearch() -> Element {
    rsx! {
        CommandDialogProvider { id: "documentation-search",
            CommandDialogTrigger { icons::Search {} "Search documentation…" }
            CommandDialog {
                Command {
                    CommandInput { placeholder: "Search component documentation" }
                    CommandList { id: "documentation-results",
                        CommandGroup {
                            CommandGroupLabel { "Components" }
                            for slug in ["calendar", "conctr-loader", "data-grid", "dialog", "input-prompt", "visual-field-mapping"] {
                                CommandItemLink { href: "/components/{slug}", {slug.replace('-', " ")} }
                            }
                        }
                    }
                }
            }
        }
    }
}

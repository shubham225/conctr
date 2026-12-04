use conctr_ui_dioxus::ui::{button::*, command::*, kbd::Kbd};
use dioxus::prelude::*;

#[component]
pub fn DocumentationSearch() -> Element {
    rsx! {
        CommandDialog {
            Command { class: "cn-documentation-command",
                CommandHeader { CommandTitle { "Search the design kit" } }
                div { class: "cn-command__input",
                    span { aria_hidden: "true", icons::Search { class: "size-5" } }
                    CommandInput { placeholder: "Search components and pages…" }
                }
                CommandList { id: "documentation-results",
                    CommandGroup {
                        CommandGroupLabel { "Pages" }
                        CommandItemLink { href: "/", icons::BookOpen {} "Overview" }
                        CommandItemLink { href: "/icons", icons::Shapes {} "Icons" }
                    }
                    for (label, entries) in crate::catalog::navigation_groups() {
                        CommandGroup { key: "{label}",
                            CommandGroupLabel { "{label}" }
                            for entry in entries {
                                CommandItemLink { key: "{entry.slug}", href: "/components/{entry.slug}",
                                    icons::Shapes {}
                                    span { {entry.slug.replace('-', " ")} }
                                }
                            }
                        }
                    }
                    CommandEmpty { class: "cn-documentation-empty", "No matching components or pages." }
                }
                CommandFooter {
                    span { Kbd { "↑" } Kbd { "↓" } " Navigate" }
                    span { Kbd { "Enter" } " Open" }
                    span { Kbd { "Esc" } " Close" }
                }
            }
        }
    }
}

#[component]
pub fn DocumentationSearchExample() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            onclick: move |_| {
                document::eval("document.getElementById('command__trigger__documentation-search')?.click()");
            },
            icons::Search {}
            "Open documentation search"
        }
    }
}

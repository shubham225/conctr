mod catalog;
mod demo;
mod examples;
mod icon_library;
use conctr_ui_dioxus::{
    assets::images,
    prelude::*,
    ui::{
        breadcrumb::*,
        command::{CommandDialogProvider, CommandDialogTrigger},
        empty::{Empty, EmptyDescription, EmptyHeader},
        input::Input,
        kbd::Kbd,
        sidebar::*,
    },
};
use dioxus::prelude::*;
#[derive(Clone, PartialEq, Routable)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/icons")]
    Icons {},
    #[route("/components/:slug")]
    ComponentPage { slug: String },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
fn main() {
    dioxus::launch(App);
}
#[component]
fn App() -> Element {
    let dark = use_signal(|| false);
    use_context_provider(|| dark);
    rsx! {
        document::Stylesheet { href: asset!("/src/style.css") }
        document::Title { "Conctr Design Kit" }
        document::Link { rel: "icon", href: images::FAVICON }
        ThemeProvider { theme: if dark() { Theme::Dark } else { Theme::Light }, Router::<Route> {} }
    }
}
#[component]
fn Shell() -> Element {
    let mut dark = use_context::<Signal<bool>>();
    let route = use_route::<Route>();
    use_effect(use_reactive(&route, |_| {
        document::eval("document.getElementById('gallery-main')?.scrollTo(0, 0)");
    }));
    rsx! {
        SidebarProvider {
            div { "data-gallery-theme": if dark() { "dark" } else { "light" },
                a { class: "cn-gallery-skip", href: "#gallery-main", "Skip to content" }
                header { class: "cn-gallery-header",
                    div { class: "cn-gallery-header-inner",
                        div { class: "cn-gallery-header-start",
                            SidebarTrigger {}
                            Link { to: Route::Home {}, class: "cn-gallery-brand", aria_label: "Conctr Design Kit",
                                img {
                                    src: if dark() { images::HORIZONTAL_COLOR_DARK_SVG } else { images::HORIZONTAL_COLOR_SVG },
                                    alt: "",
                                    width: 112,
                                    height: 28,
                                }
                                span { "Design Kit" }
                            }
                        }
                        div { class: "cn-gallery-header-actions",
                            CommandDialogProvider { id: "documentation-search",
                                CommandDialogTrigger { class: "cn-gallery-search-trigger",
                                    span { class: "cn-gallery-search-icon", aria_hidden: "true", icons::Search {} }
                                    span { class: "cn-gallery-search-label", "Search components" }
                                    span { class: "cn-gallery-search-shortcut", aria_hidden: "true", Kbd { "Ctrl K" } }
                                }
                            }
                            BrandThemeToggle { dark: dark(), on_change: move |value| dark.set(value) }
                        }
                    }
                }
                div { class: "cn-gallery-frame",
                    ComponentExplorer {}
                    main { id: "gallery-main", tabindex: "-1", class: "cn-gallery-main min-w-0",
                        Outlet::<Route> {}
                    }
                }
                CommandDialogProvider { id: "documentation-search",
                    demo::command_dialog::DocumentationSearch {}
                }
            }
        }
    }
}

#[component]
fn ComponentExplorer() -> Element {
    rsx! {
        Sidebar { class: "cn-component-explorer", label: "Component explorer",
            header: rsx! { span { class: "cn-gallery-navigation-title", "Design Kit" } },
            Link { to: Route::Home {}, class: "cn-sidebar-item",
                icons::BookOpen {} span { "Overview" }
            }
            Link { to: Route::Icons {}, class: "cn-sidebar-item",
                icons::Shapes {} span { "Icons" }
            }
            for (label, entries) in catalog::navigation_groups() {
                SidebarGroup { key: "{label}", title: label,
                    for entry in entries {
                        Link {
                            key: "{entry.slug}",
                            to: Route::ComponentPage { slug: entry.slug.into() },
                            class: "cn-sidebar-item cn-gallery-catalog-link",
                            span { {entry.slug.replace('-', " ")} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn GalleryBreadcrumb(page: String) -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    Link { to: Route::Home {}, class: "cn-gallery-back", "Overview" }
                }
                BreadcrumbSeparator {}
                BreadcrumbItem { BreadcrumbPage { class: "cn-gallery-crumb-current", "{page}" } }
            }
        }
    }
}
#[component]
fn Icons() -> Element {
    rsx! {
        div { class: "grid gap-4",
            header { class: "cn-gallery-page-heading",
                GalleryBreadcrumb { page: "Icons" }
                h1 { "Icons" }
                p { "Browse Conctr brand marks and integration icons in color or monochrome." }
            }
            icon_library::IconPalette {}
        }
    }
}
#[component]
fn Home() -> Element {
    rsx! {
        div { class: "cn-gallery-home",
            section { class: "cn-gallery-hero",
                div { class: "cn-gallery-hero-copy",
                    h1 { "Conctr Design Kit" }
                    p { "Explore the components, icons, and patterns used to build Conctr." }
                    Button { href: "/components/button", "Explore components" }
                }
                conctr_ui_dioxus::composed::demos::connection_flow::ConnectionFlowDemo {}
            }
            section { class: "cn-gallery-section", aria_label: "Popular examples",
                h2 { "Popular examples" }
                div { class: "cn-gallery-shortcuts",
                    GalleryShortcut { slug: "data-grid", title: "Data grid", description: "Edit cells and explore spreadsheet interactions.", icon: rsx! { icons::Table2 { class: "cn-gallery-icon-20" } } }
                    GalleryShortcut { slug: "visual-field-mapping", title: "Visual field mapping", description: "Connect fields across source and target schemas.", icon: rsx! { icons::GitBranch { class: "cn-gallery-icon-20" } } }
                    GalleryShortcut { slug: "conctr-workflow", title: "Workflow canvas", description: "Arrange and connect nodes in an interactive canvas.", icon: rsx! { icons::Workflow { class: "cn-gallery-icon-20" } } }
                }
            }
            div { class: "cn-gallery-foundations",
                section { class: "cn-gallery-section", aria_label: "Brand foundations",
                    h2 { "Brand foundations" }
                    div { class: "cn-gallery-swatches",
                        for (name, color) in [
                            ("Indigo", "var(--cn-primary)"),
                            ("Teal", "var(--cn-teal)"),
                            ("Coral", "var(--cn-coral)"),
                            ("Amber", "var(--cn-amber)"),
                            ("Surface", "var(--cn-surface)"),
                            ("Text", "var(--cn-text)"),
                        ] {
                            div { class: "cn-gallery-swatch",
                                span { style: "background:{color}" }
                                strong { "{name}" }
                            }
                        }
                    }
                    p { class: "cn-gallery-type", "Sora for headings, Inter for interface text, and JetBrains Mono for code." }
                }
                section { class: "cn-gallery-section", aria_label: "Control preview",
                    h2 { "Controls" }
                    div { class: "cn-gallery-preview cn-gallery-controls",
                        div { class: "flex flex-wrap gap-3",
                            Button { "Test connection" }
                            Button { variant: ButtonVariant::Outline, "View source" }
                            Button { disabled: true, "Unavailable" }
                        }
                        label { class: "sr-only", r#for: "preview-connection-name", "Connection name" }
                        Input { id: "preview-connection-name", placeholder: "Connection name" }
                    }
                }
            }
        }
    }
}

#[component]
fn GalleryShortcut(
    slug: &'static str,
    title: &'static str,
    description: &'static str,
    icon: Element,
) -> Element {
    rsx! {
        Link { to: Route::ComponentPage { slug: slug.into() }, class: "cn-gallery-shortcut",
            span { class: "cn-gallery-shortcut-icon", aria_hidden: "true", {icon} }
            h3 { "{title}" }
            p { "{description}" }
        }
    }
}

#[component]
fn ComponentPage(slug: String) -> Element {
    let entry = catalog::COMPOSED
        .iter()
        .chain(catalog::ENTRIES.iter())
        .find(|entry| entry.slug == slug);
    let Some(entry) = entry else {
        return rsx! {
            MissingPage { title: "Example not found" }
        };
    };
    let standalone = [
        "table",
        "data-table",
        "data-grid",
        "toast",
        "visual-field-mapping",
    ];
    let popup_examples = [
        "date-picker",
        "composed-date-picker",
        "date-time-picker",
        "multi-select",
        "popover",
        "dropdown-menu",
        "select",
        "combobox",
    ];
    let preview_class = if popup_examples.contains(&slug.as_str()) {
        "cn-gallery-preview cn-gallery-preview--popup"
    } else if slug == "toast" {
        "min-w-0"
    } else if standalone.contains(&slug.as_str()) {
        "min-w-0 overflow-auto"
    } else {
        "cn-gallery-preview overflow-auto"
    };
    let variant_class =
        if ["visual-field-mapping", "data-grid", "date-picker"].contains(&slug.as_str()) {
            "min-w-0"
        } else {
            "cn-gallery-preview overflow-auto"
        };
    rsx! {
        div { class: "cn-gallery-component", "data-component": slug.as_str(), key: "{slug}",
            header { class: "cn-gallery-page-heading",
                GalleryBreadcrumb { page: slug.replace('-', " ") }
                h1 { class: "cn-demo-title", {slug.replace('-', " ")} }
            }
            div { class: "cn-gallery-specimen",
                div { class: preview_class, {(entry.preview)()} }
                UsageCode { source: entry.source.to_string() }
            }
            for variant in catalog::variants(&slug) {
                section { class: "cn-gallery-variant", key: "{variant.slug}",
                    h2 { class: "cn-gallery-variant-title", {variant.slug.replace('-', " ")} }
                    div { class: "cn-gallery-specimen",
                        div { class: variant_class, {(variant.preview)()} }
                        UsageCode { source: variant.source.to_string() }
                    }
                }
            }
        }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        MissingPage { title: "Page not found" }
    }
}

#[component]
fn MissingPage(title: String) -> Element {
    rsx! {
        Empty { class: "cn-gallery-missing",
            EmptyHeader {
                h1 { "{title}" }
                EmptyDescription { "Use component search or return to the overview." }
            }
            Link { to: Route::Home {}, class: "cn-gallery-back cn-gallery-recovery", "Back to overview" }
        }
    }
}
/// All examples show public consumer imports, never internal registry paths.
#[component]
fn UsageCode(source: String) -> Element {
    let source = source
        .replace("crate::ui::", "conctr_ui_dioxus::ui::")
        .replace("crate::composed::", "conctr_ui_dioxus::composed::")
        .replace("crate::{", "conctr_ui_dioxus::{")
        .replace("crate::hooks::", "conctr_ui_dioxus::hooks::")
        .replace("use super::", "use conctr_ui_dioxus::composed::");
    rsx! {
        details { class: "cn-gallery-code",
            summary { "Usage code" }
            pre { tabindex: "0", aria_label: "Rust usage example",
                code { class: "language-rust", "{source}" }
            }
        }
    }
}

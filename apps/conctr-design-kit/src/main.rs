mod catalog;
mod demo;
mod examples;
mod icon_library;
use conctr_ui_dioxus::{
    assets::images,
    prelude::*,
    ui::input::{Input, InputType},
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
    let mut explorer_open = use_signal(|| false);
    rsx! {
        div { class: "min-h-screen", "data-gallery-theme": if dark() { "dark" } else { "light" },
            a { class: "cn-gallery-skip", href: "#gallery-main", "Skip to content" }
            header { class: "cn-gallery-header",
                div { class: "cn-gallery-header-inner",
                    Link { to: Route::Home {}, class: "cn-gallery-brand",
                        img {
                            src: if dark() { images::HUB_DARK } else { images::HUB },
                            alt: "",
                            width: 32,
                            height: 32,
                        }
                        span { "Conctr " span { "Design Kit" } }
                    }
                    div { class: "cn-gallery-header-actions",
                        button {
                            r#type: "button",
                            class: "cn-gallery-menu",
                            aria_controls: "gallery-explorer",
                            aria_expanded: explorer_open().to_string(),
                            onclick: move |_| explorer_open.toggle(),
                            icons::Menu { class: "cn-gallery-icon-18" }
                            "Browse"
                        }
                        BrandThemeToggle { dark: dark(), on_change: move |value| dark.set(value) }
                    }
                }
            }
            div { class: "cn-gallery-frame",
                ComponentExplorer { open: explorer_open }
                main { id: "gallery-main", tabindex: "-1", class: "cn-gallery-main min-w-0",
                    Outlet::<Route> {}
                }
            }
        }
    }
}

#[component]
fn ComponentExplorer(mut open: Signal<bool>) -> Element {
    let mut query = use_signal(String::new);
    let filter = query.read().trim().to_ascii_lowercase().replace('-', " ");
    let groups = [
        ("Compositions", catalog::COMPOSED),
        ("Components", catalog::ENTRIES),
    ]
    .map(|(label, catalog)| {
        let mut entries = catalog
            .iter()
            .filter(|entry| entry.slug.replace('-', " ").contains(&filter))
            .collect::<Vec<_>>();
        entries.sort_unstable_by_key(|entry| entry.slug);
        (label, entries)
    });
    let no_matches = groups.iter().all(|(_, entries)| entries.is_empty());

    rsx! {
        nav { id: "gallery-explorer", class: "cn-component-explorer", aria_label: "Component explorer", "data-open": open().to_string(),
            div { class: "cn-explorer-search",
                icons::Search { class: "cn-gallery-icon-16" }
                label { class: "sr-only", r#for: "component-filter", "Filter components" }
                Input {
                    id: "component-filter",
                    r#type: InputType::Search,
                    placeholder: "Filter components",
                    value: query(),
                    oninput: move |event: FormEvent| query.set(event.value()),
                }
            }
            Link { to: Route::Home {}, class: "cn-explorer-link", onclick: move |_| open.set(false), "Overview" }
            Link { to: Route::Icons {}, class: "cn-explorer-link", onclick: move |_| open.set(false), "Icons" }
            if no_matches {
                p { class: "cn-explorer-group", role: "status", "No matching components." }
            }
            for (label, entries) in groups {
                if !entries.is_empty() {
                    h2 { class: "cn-explorer-group", "{label}" }
                    for entry in entries {
                        Link {
                            key: "{entry.slug}",
                            to: Route::ComponentPage { slug: entry.slug.into() },
                            class: "cn-explorer-link",
                            onclick: move |_| open.set(false),
                            {entry.slug.replace('-', " ")}
                        }
                    }
                }
            }
        }
    }
}
#[component]
fn Icons() -> Element {
    rsx! {
        div { class: "grid gap-4",
            header { class: "cn-gallery-page-heading",
                Link { to: Route::Home {}, class: "cn-gallery-back", "Overview" }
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
                    Link { to: Route::ComponentPage { slug: "button".into() }, class: "cn-gallery-primary",
                        "Explore components"
                        icons::ArrowRight { class: "cn-gallery-icon-16" }
                    }
                }
                div { class: "cn-gallery-hero-art", aria_hidden: "true",
                    span { class: "cn-gallery-node cn-gallery-node-source", icons::Database { class: "cn-gallery-icon-25" } }
                    span { class: "cn-gallery-node cn-gallery-node-main", img { src: images::HUB, alt: "", width: 44, height: 44 } }
                    span { class: "cn-gallery-node cn-gallery-node-target", icons::Cloud { class: "cn-gallery-icon-25" } }
                }
            }
            section { class: "cn-gallery-section", aria_label: "Popular examples",
                h2 { "Popular examples" }
                div { class: "cn-gallery-shortcuts",
                    GalleryShortcut { slug: "data-grid", title: "Data grid", description: "Edit cells and explore spreadsheet interactions.", icon: rsx! { icons::Table2 { class: "cn-gallery-icon-20" } } }
                    GalleryShortcut { slug: "visual-field-mapping", title: "Visual field mapping", description: "Connect fields across source and target schemas.", icon: rsx! { icons::GitBranch { class: "cn-gallery-icon-20" } } }
                    GalleryShortcut { slug: "conctr-workflow", title: "Workflow canvas", description: "Arrange and connect nodes in an interactive canvas.", icon: rsx! { icons::Workflow { class: "cn-gallery-icon-20" } } }
                }
            }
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
                    Input { placeholder: "Connection name" }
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
            div {
                h3 { "{title}" }
                p { "{description}" }
            }
            icons::ArrowUpRight { class: "cn-gallery-icon-16" }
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
            EmptyState {
                title: "Example not found",
                description: "Choose a component from the catalog.",
            }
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
                Link { to: Route::Home {}, class: "cn-gallery-back", "Overview" }
                h1 { class: "cn-demo-title", {slug.replace('-', " ")} }
            }
            div { class: preview_class, {(entry.preview)()} }
            UsageCode { source: entry.source.to_string() }
            for variant in catalog::variants(&slug) {
                section { class: "cn-gallery-variant", key: "{variant.slug}",
                    h2 { class: "cn-gallery-variant-title", {variant.slug.replace('-', " ")} }
                    div { class: variant_class, {(variant.preview)()} }
                    UsageCode { source: variant.source.to_string() }
                }
            }
        }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        EmptyState {
            title: "Page not found",
            description: "Choose a component from the catalog.",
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
            pre {

                code { class: "language-rust", "{source}" }
            }
        }
    }
}

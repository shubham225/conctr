mod user_control;
use crate::Route;
use conctr_ui_dioxus::{
    assets::images,
    ui::{breadcrumb::*, sidebar::*, theme::*, theme_toggle::BrandThemeToggle},
};
use dioxus::prelude::*;
use user_control::UserControl;

#[component]
pub(crate) fn Shell() -> Element {
    let window_titlebar = use_context::<Option<Element>>();
    let mut dark = use_signal(|| false);
    let route = use_route::<Route>();
    let page = route.label();
    rsx! {
        document::Title { "{page} · Conctr" }
        document::Link { rel: "icon", href: images::FAVICON }
        ThemeProvider { theme: if dark() { Theme::Dark } else { Theme::Light },
            div { class: "flex h-svh flex-col overflow-x-clip bg-background text-foreground [scrollbar-color:var(--scrollbar-thumb)_var(--cn-surface)]",
                a { class: "sr-only focus:not-sr-only focus:absolute focus:start-2 focus:top-2 focus:z-(--cn-z-sticky) focus:rounded-md focus:bg-card focus:px-4 focus:py-2 focus:text-primary", href: "#workspace-content", "Skip to main content" }
                if let Some(titlebar) = window_titlebar { {titlebar} }
                SidebarProvider { class: "flex min-h-0 flex-1",
                    Sidebar {
                        class: "[&_.cn-sidebar-content]:[scrollbar-width:thin] [&_.cn-sidebar-group]:pt-2! [&_.cn-sidebar-group-label]:min-h-8 [&_.cn-sidebar-group-label]:py-1! pointer-coarse:[&_.cn-sidebar-group-label]:min-h-11",
                        footer: rsx! {
                            div { class: "grid gap-2",
                                nav { class: "grid gap-1", aria_label: "Administration",
                                    NavigationItem { to: Route::Settings {}, icon: rsx! { icons::Settings {} } }
                                    NavigationItem { to: Route::Help {}, icon: rsx! { icons::CircleHelp {} } }
                                }
                                UserControl {}
                            }
                        },
                        collapsed_header: rsx! { SidebarHeader { dark: dark(), compact: true } },
                        header: rsx! { SidebarHeader { dark: dark() } },
                        SidebarGroup { title: "Workspace",
                            NavigationItem { to: Route::Dashboard {}, icon: rsx! { icons::LayoutDashboard {} } }
                        }
                        SidebarGroup { title: "Connectivity",
                            NavigationItem { to: Route::Credentials {}, icon: rsx! { icons::KeyRound {} } }
                            NavigationItem { to: Route::Connections {}, icon: rsx! { icons::Network {} } }
                            NavigationItem { to: Route::Endpoints {}, icon: rsx! { icons::Plug {} } }
                        }
                        SidebarGroup { title: "Message transformation",
                            NavigationItem { to: Route::FieldMappings {}, icon: rsx! { icons::GitMerge {} } }
                            NavigationItem { to: Route::Transformers {}, icon: rsx! { icons::Braces {} } }
                        }
                        SidebarGroup { title: "Channels and routing",
                            NavigationItem { to: Route::ChannelsQueues {}, icon: rsx! { icons::Layers {} } }
                            NavigationItem { to: Route::WorkflowPipeline {}, icon: rsx! { icons::Workflow {} } }
                        }
                        SidebarGroup { title: "Operations",
                            NavigationItem { to: Route::History {}, icon: rsx! { icons::History {} } }
                        }
                    }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        header { class: "flex h-16 shrink-0 items-center gap-3 border-b border-border bg-card px-4 sm:px-6 lg:px-8",
                            SidebarTrigger {}
                            WorkspaceBreadcrumb { page, at_dashboard: route == Route::Dashboard {} }
                            div { class: "ml-auto",
                                BrandThemeToggle { compact: true, dark: dark(), on_change: move |value| dark.set(value) }
                            }
                        }
                        main {
                            id: "workspace-content",
                            tabindex: "-1",
                            class: "min-h-0 flex-1 overflow-y-auto px-4 py-6 sm:px-6 lg:px-8 lg:py-8",
                            div { class: if route == (Route::Credentials {}) { "w-full" } else { "mx-auto w-full max-w-[90rem]" },
                                Outlet::<Route> {}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkspaceBreadcrumb(page: &'static str, at_dashboard: bool) -> Element {
    rsx! {
        Breadcrumb { class: "min-w-0",
            BreadcrumbList { class: "flex-nowrap",
                if !at_dashboard {
                    BreadcrumbItem { class: "hidden sm:inline-flex",
                        Link { to: Route::Dashboard {}, class: "hover:text-foreground", "Dashboard" }
                    }
                    BreadcrumbSeparator { class: "hidden sm:block" }
                }
                BreadcrumbItem { class: "min-w-0",
                    BreadcrumbPage { class: "truncate font-medium", "{page}" }
                }
            }
        }
    }
}

#[component]
fn NavigationItem(to: Route, icon: Element) -> Element {
    let label = to.label();
    let active = use_route::<Route>() == to;
    rsx! {
        Link { to, class: "cn-sidebar-item [&:hover:not([aria-current=page])]:bg-muted! [&:hover:not([aria-current=page])]:text-foreground!", title: label,
            "aria-label": label, "aria-current": if active { Some("page") } else { None },
            {icon}
            span { "{label}" }
        }
    }
}

#[component]
fn SidebarHeader(dark: bool, #[props(default)] compact: bool) -> Element {
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    let (hub, wordmark) = if dark {
        (images::HUB_DARK, images::WORDMARK_COLOR_DARK_SVG)
    } else {
        (images::HUB, images::WORDMARK_COLOR_SVG)
    };

    rsx! {
        Link {
            to: Route::Dashboard {},
            class: if compact {
                "grid size-10 shrink-0 place-items-center rounded hover:bg-muted pointer-coarse:size-11"
            } else {
                "group flex min-w-0 flex-1 items-center gap-2.5 rounded p-1.5 transition-colors hover:bg-muted focus-visible:-outline-offset-2!"
            },
            "aria-label": "Conctr Dashboard, version {VERSION}",
            title: "Conctr Dashboard, v{VERSION}",
            span { class: "grid size-9 shrink-0 place-items-center rounded-md border border-primary/30 bg-primary/10",
                img { src: hub, alt: "", class: "size-[30px] motion-safe:transition-transform motion-safe:group-hover:scale-110" }
            }
            if !compact {
                div { class: "flex min-w-0 flex-col items-start gap-1.5",
                    img { src: wordmark, alt: "", class: "block h-[15px] w-auto" }
                    span { class: "block pl-px font-mono text-[11px] leading-none tabular-nums text-muted-foreground",
                        "v{VERSION}"
                    }
                }
            }
        }
    }
}

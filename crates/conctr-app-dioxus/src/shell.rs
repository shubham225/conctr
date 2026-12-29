mod user_control;
mod workspace_switcher;
use crate::{
    Route,
    routes::PageNotFound,
    workspaces::{
        CreateWorkspaceDialog, WorkspaceNavigation, can_open_credentials, workspace_result,
    },
};
use conctr_ui_dioxus::{
    assets::images,
    ui::{breadcrumb::*, sidebar::*, theme::*, theme_toggle::BrandThemeToggle},
};
use dioxus::prelude::*;
use user_control::UserControl;
use workspace_switcher::WorkspaceSwitcher;

#[component]
pub(crate) fn Shell() -> Element {
    let window_titlebar = use_context::<Option<Element>>();
    let route = use_route::<Route>();
    let navigator = use_navigator();
    let WorkspaceNavigation {
        mut dark,
        mut creating,
        mut current,
        ..
    } = use_context::<WorkspaceNavigation>();
    let session = use_context::<crate::sign_in::SessionState>();
    let id = route.workspace_id();

    use_effect(use_reactive(&id, move |id| {
        if id.is_some() {
            current.set(id);
        }
    }));

    let details = use_resource(use_reactive(&id, |id| async move {
        let id = id?;
        Some((id, conctr_api_dioxus::workspace(id).await))
    }));
    use_context_provider(|| details);

    let state = details.read();
    let data = id.and_then(|id| workspace_result(&state, id));
    let summary = data.and_then(|r| r.as_ref().ok()).map(|d| &d.workspace);
    let admin = session
        .read()
        .as_ref()
        .is_some_and(|u| u.installation_admin);

    let missing = matches!(
        data,
        Some(Err(ServerFnError::ServerError { code: 404, .. }))
    );

    let forbidden = match &route {
        Route::Credentials { .. } => {
            matches!(data, Some(Ok(d)) if !can_open_credentials(&d.permissions))
        }
        Route::WorkspaceAdministration { .. } | Route::WorkspaceTeams { .. } => !admin,
        _ => false,
    };

    let unavailable = missing || forbidden;
    // Don't mount Credentials until permissions are known
    let checking = matches!(route, Route::Credentials { .. }) && data.is_none();

    let page = if unavailable {
        "Page not found"
    } else {
        route.label()
    };

    let create_route = route == Route::NewWorkspace {};
    let in_settings = route.is_settings();

    rsx! {
        document::Title { "{page} | Conctr" }
        document::Link { rel: "icon", href: images::FAVICON }
        ThemeProvider { theme: if dark() { Theme::Dark } else { Theme::Light },
            div { class: "cn-workspace flex h-svh flex-col overflow-x-clip bg-background text-foreground [scrollbar-color:var(--scrollbar-thumb)_var(--cn-surface)]",
                a { class: "sr-only focus:not-sr-only focus:absolute focus:start-2 focus:top-2 focus:z-(--cn-z-sticky) focus:rounded-md focus:bg-card focus:px-4 focus:py-2 focus:text-primary", href: "#workspace-content", "Skip to main content" }
                {window_titlebar}
                SidebarProvider { class: "flex min-h-0 flex-1",
                    WorkspaceSidebar { in_settings, dark: dark() }
                    CreateWorkspaceDialog {
                        open: creating() || create_route,
                        on_cancel: move |_| {
                            creating.set(false);
                            if create_route { navigator.replace(Route::Workspaces {}); }
                        },
                        on_created: move |id| {
                            creating.set(false);
                            let to = Route::WorkspaceHome { id };
                            if create_route { navigator.replace(to); }
                            else { navigator.push(to); }
                        },
                    }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        header { class: "flex h-14 shrink-0 items-center gap-3 border-b border-border bg-card px-[clamp(1rem,2.5vw,2rem)]",
                            SidebarTrigger {}
                            WorkspaceBreadcrumb { page, id, settings: in_settings,
                                name: summary.map(|w| w.name.clone()),
                                color: summary.map(|w| w.color).unwrap_or_default(),
                            }
                            div { class: "ml-auto",
                                BrandThemeToggle { compact: true, dark: dark(), on_change: move |v| dark.set(v) }
                            }
                        }
                        main {
                            id: "workspace-content",
                            tabindex: "-1",
                            class: "min-h-0 flex-1 overflow-y-auto scrollbar-gutter-stable",
                            class: if in_settings { "flex flex-col" } else { "p-[clamp(1rem,2.5vw,2rem)]" },
                            div { class: if in_settings { "flex w-full flex-1 flex-col" } else { "mx-auto w-full max-w-[100rem] h-full" },
                                if checking { p { role: "status", "Loading…" } }
                                // TODO: if unavailable Not Found page should have link to switch workplace
                                else if unavailable { PageNotFound { id } }
                                else { Outlet::<Route> {} }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkspaceSidebar(in_settings: bool, dark: bool) -> Element {
    let id = use_route::<Route>().workspace_id();
    let dashboard = id.map_or(Route::Workspaces {}, |id| Route::WorkspaceHome { id });

    let header = |compact: bool| {
        rsx! {
            SidebarHeader { dark, compact, dashboard: dashboard.clone() }
        }
    };

    rsx! {
        Sidebar {
            class: "[&_.cn-sidebar-content]:[scrollbar-width:thin] [&_.cn-sidebar-group]:pt-2! [&_.cn-sidebar-group-label]:min-h-8 [&_.cn-sidebar-group-label]:py-1! pointer-coarse:[&_.cn-sidebar-group-label]:min-h-11",
            header: header(false),
            collapsed_header: header(true),
            footer: rsx! {
                div { class: "grid gap-2",
                    if let Some(id) = id {
                        nav { class: "grid gap-1", aria_label: "Support and settings",
                            NavigationItem { to: Route::Settings { id }, label: "Settings", active: Some(in_settings), icon: rsx! { icons::Settings {} } }
                            NavigationItem { to: Route::WorkspaceHelp { id }, icon: rsx! { icons::CircleHelp {} } }
                        }
                        UserControl { id }
                    }
                }
            },
            div { class: "pt-2",
                NavigationItem { to: dashboard.clone(), icon: rsx! { icons::LayoutDashboard {} } }
            }
            if let Some(id) = id {
                SidebarGroup { title: "Connectivity",
                    NavigationItem { to: Route::Credentials { id }, icon: rsx! { icons::KeyRound {} } }
                    NavigationItem { to: Route::Connections { id }, icon: rsx! { icons::Network {} } }
                    NavigationItem { to: Route::Endpoints { id }, icon: rsx! { icons::Plug {} } }
                }
                SidebarGroup { title: "Message transformation",
                    NavigationItem { to: Route::FieldMappings { id }, icon: rsx! { icons::GitMerge {} } }
                    NavigationItem { to: Route::Transformers { id }, icon: rsx! { icons::Braces {} } }
                }
                SidebarGroup { title: "Channels and routing",
                    NavigationItem { to: Route::ChannelsQueues { id }, icon: rsx! { icons::Layers {} } }
                    NavigationItem { to: Route::WorkflowPipeline { id }, icon: rsx! { icons::Workflow {} } }
                }
                SidebarGroup { title: "Operations",
                    NavigationItem { to: Route::History { id }, icon: rsx! { icons::History {} } }
                }
            }
        }
    }
}

#[component]
fn WorkspaceBreadcrumb(
    page: &'static str,
    settings: bool,
    id: Option<conctr_api_dioxus::WorkspaceId>,
    name: Option<String>,
    color: conctr_api_dioxus::WorkspaceColor,
) -> Element {
    rsx! {
        Breadcrumb { class: "min-w-0",
            BreadcrumbList { class: "flex-nowrap",
                BreadcrumbItem { class: "min-w-0",
                    WorkspaceSwitcher { id, name, color }
                }
                BreadcrumbSeparator { class: "shrink-0" }
                if settings {
                    BreadcrumbItem { class: "hidden shrink-0 sm:inline-flex", "Settings" }
                    BreadcrumbSeparator { class: "hidden shrink-0 sm:block" }
                }
                BreadcrumbItem { class: "min-w-0 max-w-[40%] shrink-0",
                    BreadcrumbPage { class: "truncate font-medium", "{page}" }
                }
            }
        }
    }
}

#[component]
fn NavigationItem(
    to: Route,
    icon: Element,
    #[props(optional)] active: Option<bool>,
    #[props(optional)] label: Option<&'static str>,
) -> Element {
    let label = label.unwrap_or_else(|| to.label());
    let current = use_route::<Route>();
    let active = active.unwrap_or(current == to);
    rsx! {
        Link { to, class: "cn-sidebar-item [&:hover:not([aria-current=page])]:bg-muted! [&:hover:not([aria-current=page])]:text-foreground!", title: label,
            "aria-label": label, "aria-current": if active { Some("page") } else { None },
            {icon}
            span { "{label}" }
        }
    }
}

#[component]
fn SidebarHeader(dark: bool, dashboard: Route, #[props(default)] compact: bool) -> Element {
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    let (hub, wordmark) = if dark {
        (images::HUB_DARK, images::WORDMARK_COLOR_DARK_SVG)
    } else {
        (images::HUB, images::WORDMARK_COLOR_SVG)
    };

    rsx! {
        Link {
            to: dashboard,
            class: if compact {
                "grid size-10 shrink-0 place-items-center rounded hover:bg-muted pointer-coarse:size-11"
            } else {
                "group flex min-w-0 flex-1 items-center gap-2.5 rounded p-1.5 transition-colors hover:bg-muted focus-visible:-outline-offset-2!"
            },
            "aria-label": "Conctr Dashboard, version {VERSION}",
            title: "Conctr Dashboard, v{VERSION}",
            span { class: "grid size-8 shrink-0 place-items-center",
                img { src: hub, alt: "", class: "size-8 motion-safe:transition-transform motion-safe:group-hover:scale-110" }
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

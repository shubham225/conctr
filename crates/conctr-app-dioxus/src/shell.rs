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
    let workspace = use_context::<WorkspaceNavigation>();

    let mut dark = workspace.dark;
    let mut creating = workspace.creating;
    let mut current = workspace.current;
    let scoped_workspace = route.workspace_id();
    let id = scoped_workspace;
    use_effect(use_reactive(&id, move |id| {
        if let Some(id) = id {
            current.set(Some(id));
        }
    }));
    let create_route = route == Route::NewWorkspace {};

    let details = use_resource(use_reactive(&id, |id| async move {
        let workspace = id?;
        Some((workspace, conctr_api_dioxus::workspace(workspace).await))
    }));
    use_context_provider(|| details);
    let state = details.read();
    let workspace = id.and_then(|id| workspace_result(&state, id));
    let workspace_summary = workspace
        .and_then(|result| result.as_ref().ok())
        .map(|details| (details.workspace.name.clone(), details.workspace.color));
    let session = use_context::<crate::sign_in::SessionState>();
    let admin = session
        .read()
        .as_ref()
        .is_some_and(|user| user.installation_admin);
    let unavailable = match (&route, workspace) {
        (_, Some(Err(ServerFnError::ServerError { code: 404, .. }))) => scoped_workspace.is_some(),
        (Route::Credentials { .. }, Some(Ok(data))) => !can_open_credentials(&data.permissions),
        (Route::WorkspaceAdministration { .. } | Route::WorkspaceTeams { .. }, _) => !admin,
        _ => false,
    };
    let page = if unavailable {
        "Page not found"
    } else {
        route.label()
    };

    // TODO: Update the logic settings can be only accesed when workspace is selected, temp NotFound route added
    let help = id.map_or(Route::NotFound { segments: vec![] }, |id| {
        Route::WorkspaceHelp { id }
    });
    let dashboard = id.map_or(Route::NotFound { segments: vec![] }, |id| {
        Route::WorkspaceHome { id }
    });
    let settings = id.map_or(Route::NotFound { segments: vec![] }, |id| Route::Settings {
        id,
    });
    let in_settings = route.is_settings();

    rsx! {
        document::Title { "{page} · Conctr" }
        document::Link { rel: "icon", href: images::FAVICON }
        ThemeProvider { theme: if dark() { Theme::Dark } else { Theme::Light },
            div { class: "cn-workspace flex h-svh flex-col overflow-x-clip bg-background text-foreground [scrollbar-color:var(--scrollbar-thumb)_var(--cn-surface)]",
                a { class: "sr-only focus:not-sr-only focus:absolute focus:start-2 focus:top-2 focus:z-(--cn-z-sticky) focus:rounded-md focus:bg-card focus:px-4 focus:py-2 focus:text-primary", href: "#workspace-content", "Skip to main content" }
                if let Some(titlebar) = window_titlebar { {titlebar} }
                SidebarProvider { class: "flex min-h-0 flex-1",
                    Sidebar {
                        class: "[&_.cn-sidebar-content]:[scrollbar-width:thin] [&_.cn-sidebar-group]:pt-2! [&_.cn-sidebar-group-label]:min-h-8 [&_.cn-sidebar-group-label]:py-1! pointer-coarse:[&_.cn-sidebar-group-label]:min-h-11",
                        footer: rsx! {
                            div { class: "grid gap-2",
                                if id.is_some() {
                                nav { class: "grid gap-1", aria_label: "Support and settings",
                                    NavigationItem { to: settings, label: "Settings", active: Some(in_settings), icon: rsx! { icons::Settings {} } }
                                    NavigationItem { to: help, icon: rsx! { icons::CircleHelp {} } }
                                }

                                // UserControl menu option, only visible when workspace is selected
                                if let Some(workspace_id) = id {
                                  UserControl { id: workspace_id }
                                }
                                }
                            }
                        },
                        collapsed_header: rsx! { SidebarHeader { dark: dark(), compact: true, dashboard: dashboard.clone() } },
                        header: rsx! { SidebarHeader { dark: dark(), dashboard: dashboard.clone() } },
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
                    CreateWorkspaceDialog {
                        open: creating() || create_route,
                        on_cancel: move |_| {
                            creating.set(false);
                            if create_route { navigator.replace(Route::Workspaces {}); }
                        },
                        on_created: move |id| {
                            creating.set(false);
                            if create_route { navigator.replace(Route::WorkspaceHome { id }); }
                            else { navigator.push(Route::WorkspaceHome { id }); }
                        },
                    }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        header { class: "flex h-14 shrink-0 items-center gap-3 border-b border-border bg-card px-[clamp(1rem,2.5vw,2rem)]",
                            SidebarTrigger {}
                            WorkspaceBreadcrumb { page, id, settings: in_settings,
                                name: workspace_summary.as_ref().map(|(name, _)| name.clone()),
                                color: workspace_summary.as_ref().map(|(_, color)| *color).unwrap_or_default(),
                            }
                            div { class: "ml-auto",
                                BrandThemeToggle { compact: true, dark: dark(), on_change: move |value| dark.set(value) }
                            }
                        }
                        main {
                            id: "workspace-content",
                            tabindex: "-1",
                            class: "min-h-0 flex-1 overflow-y-auto scrollbar-gutter-stable",
                            class: if in_settings { "flex flex-col" } else { "p-[clamp(1rem,2.5vw,2rem)]" },
                            div { class: if in_settings { "flex w-full flex-1 flex-col" } else { "mx-auto w-full max-w-[100rem]" },
                                if unavailable { PageNotFound { id } }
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

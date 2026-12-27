use crate::{Shell, dashboard::Dashboard};
use conctr_api_dioxus::WorkspaceId;
use conctr_ui_dioxus::composed::NotFoundAnimation;
use dioxus::prelude::*;

/// Workspace destinations shared by all launchers.
#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    // Outside Shell
    #[redirect("/login", || Route::Workspaces {})]
    #[redirect("/", || Route::Workspaces {})]
    #[route("/workspaces")]
    Workspaces {},
    #[route("/workspaces/new")]
    NewWorkspace {},

    // Inside Shell
    #[layout(Shell)]
        #[nest("/workspaces/:id")]
            #[route("/")]
            WorkspaceHome { id: WorkspaceId },
            #[route("/credentials")]
            Credentials { id: WorkspaceId },
            #[route("/connections")]
            Connections { id: WorkspaceId },
            #[route("/endpoints")]
            Endpoints { id: WorkspaceId },
            #[route("/mappings")]
            FieldMappings { id: WorkspaceId },
            #[route("/transformers")]
            Transformers { id: WorkspaceId },
            #[route("/queues")]
            ChannelsQueues { id: WorkspaceId },
            #[route("/pipelines")]
            WorkflowPipeline { id: WorkspaceId },
            #[route("/runs")]
            History { id: WorkspaceId },

            #[nest("/settings")]
                #[route("/")]
                Settings { id: WorkspaceId },
                #[route("/users")]
                WorkspaceAdministration { id: WorkspaceId },
                #[route("/teams")]
                WorkspaceTeams { id: WorkspaceId },
            #[end_nest]

            #[route("/profile")]
            WorkspaceProfile { id: WorkspaceId },
            #[route("/notifications")]
            WorkspaceNotifications { id: WorkspaceId },
            #[route("/help")]
            WorkspaceHelp { id: WorkspaceId },
        #[end_nest]
    #[end_layout]

    // Outside Shell
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

impl Route {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Workspaces {} => "Choose a workspace",
            Self::NewWorkspace {} => "Create workspace",
            Self::WorkspaceHome { .. } => "Dashboard",
            Self::Credentials { .. } => "Credentials",
            Self::Connections { .. } => "Connections",
            Self::Endpoints { .. } => "Endpoints",
            Self::FieldMappings { .. } => "Field mappings",
            Self::Transformers { .. } => "Transformers",
            Self::ChannelsQueues { .. } => "Channels and queues",
            Self::WorkflowPipeline { .. } => "Workflow pipeline",
            Self::History { .. } => "History",
            Self::Settings { .. } => "General",
            Self::WorkspaceAdministration { .. } => "Users",
            Self::WorkspaceTeams { .. } => "Teams",
            Self::WorkspaceProfile { .. } => "Profile",
            Self::WorkspaceNotifications { .. } => "Notifications",
            Self::WorkspaceHelp { .. } => "Help",
            Self::NotFound { .. } => "Page not found",
        }
    }
    pub(crate) fn is_settings(&self) -> bool {
        matches!(
            self,
            Self::Settings { .. }
                | Self::WorkspaceAdministration { .. }
                | Self::WorkspaceTeams { .. }
        )
    }

    pub(crate) fn workspace_id(&self) -> Option<WorkspaceId> {
        match *self {
            Self::WorkspaceHome { id }
            | Self::Credentials { id }
            | Self::Connections { id }
            | Self::Endpoints { id }
            | Self::FieldMappings { id }
            | Self::Transformers { id }
            | Self::ChannelsQueues { id }
            | Self::WorkflowPipeline { id }
            | Self::History { id }
            | Self::Settings { id }
            | Self::WorkspaceAdministration { id }
            | Self::WorkspaceTeams { id }
            | Self::WorkspaceProfile { id }
            | Self::WorkspaceNotifications { id }
            | Self::WorkspaceHelp { id } => Some(id),
            Self::NotFound { ref segments } => match segments.as_slice() {
                [section, workspace, ..] if section == "workspaces" => workspace.parse().ok(),
                _ => None,
            },
            _ => None,
        }
    }

    pub(crate) fn in_workspace(&self, id: WorkspaceId) -> Self {
        match self {
            Self::Credentials { .. } => Self::Credentials { id },
            Self::Connections { .. } => Self::Connections { id },
            Self::Endpoints { .. } => Self::Endpoints { id },
            Self::FieldMappings { .. } => Self::FieldMappings { id },
            Self::Transformers { .. } => Self::Transformers { id },
            Self::ChannelsQueues { .. } => Self::ChannelsQueues { id },
            Self::WorkflowPipeline { .. } => Self::WorkflowPipeline { id },
            Self::History { .. } => Self::History { id },
            Self::Settings { .. } => Self::Settings { id },
            Self::WorkspaceAdministration { .. } => Self::WorkspaceAdministration { id },
            Self::WorkspaceTeams { .. } => Self::WorkspaceTeams { id },
            Self::WorkspaceProfile { .. } => Self::WorkspaceProfile { id },
            Self::WorkspaceNotifications { .. } => Self::WorkspaceNotifications { id },
            Self::WorkspaceHelp { .. } => Self::WorkspaceHelp { id },
            Self::NotFound { segments } => {
                let suffix = if self.workspace_id().is_some() {
                    &segments[2..]
                } else {
                    segments.as_slice()
                };
                let mut segments = vec!["workspaces".into(), id.to_string()];
                segments.extend_from_slice(suffix);
                Self::NotFound { segments }
            }
            Self::WorkspaceHome { .. } | Self::Workspaces {} | Self::NewWorkspace {} => {
                Self::WorkspaceHome { id }
            }
        }
    }
}

#[component]
fn Credentials(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::Credentials { id } } }
}

#[component]
fn Connections(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::Connections { id } } }
}

#[component]
fn Endpoints(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::Endpoints { id } } }
}

#[component]
fn FieldMappings(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::FieldMappings { id } } }
}

#[component]
fn Transformers(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::Transformers { id } } }
}

#[component]
fn ChannelsQueues(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::ChannelsQueues { id } } }
}

#[component]
fn WorkflowPipeline(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::WorkflowPipeline { id } } }
}

#[component]
fn History(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::WorkspacePage { key: "{id}", id, page: Route::History { id } } }
}

#[component]
fn Settings(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::SettingsPage { key: "{id}", id } }
}

#[component]
fn WorkspaceProfile(id: WorkspaceId) -> Element {
    rsx! { UnavailablePage { route: Route::WorkspaceProfile { id } } }
}

#[component]
fn WorkspaceNotifications(id: WorkspaceId) -> Element {
    rsx! { UnavailablePage { route: Route::WorkspaceNotifications { id } } }
}

#[component]
fn WorkspaceHelp(id: WorkspaceId) -> Element {
    rsx! { UnavailablePage { route: Route::WorkspaceHelp { id } } }
}

#[component]
fn UnavailablePage(route: Route) -> Element {
    rsx! {
        div { class: "grid gap-2",
            h1 { class: "text-balance text-3xl font-semibold", "{route.label()}" }
            p { class: "text-sm text-muted-foreground", "This page is under development" }
        }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let id = (Route::NotFound { segments }).workspace_id();
    rsx! {
        document::Title { "Not Found | Conctr" }
        PageNotFound { id, full_screen: true }
    }
}

#[component]
pub fn PageNotFound(id: Option<WorkspaceId>, #[props(default)] full_screen: bool) -> Element {
    let home = id.map_or(Route::Workspaces {}, |id| Route::WorkspaceHome { id });
    // Full page takes the viewport; in the shell it takes only the space left over
    let height = if full_screen {
        "h-dvh"
    } else {
        "h-full min-h-0 flex-1"
    };

    rsx! {
        main { class: "flex w-full flex-col overflow-y-auto overflow-x-hidden bg-background px-6 text-center text-foreground {height}",
            // m-auto centres the content without cutting off the top on short screens
            div { class: "m-auto flex flex-col items-center py-4",
                div { class: "pointer-events-none flex w-full select-none justify-center",
                    NotFoundAnimation {}
                }
                div { class: "flex flex-col items-center gap-1",
                    h1 { class: "text-xl font-semibold text-foreground", "Page not found" }
                    p { class: "text-sm text-muted-foreground",
                        "The page you’re looking for doesn’t exist."
                    }
                    Link {
                        to: home,
                        class: "mt-2 cursor-pointer text-sm font-medium text-blue-600 underline underline-offset-4 transition-colors hover:text-blue-800 dark:text-blue-400 dark:hover:text-blue-300",
                        "Go back home"
                    }
                }
            }
        }
    }
}

#[component]
fn Workspaces() -> Element {
    rsx! {
      document::Title { "Workspaces | Conctr" }
      crate::workspaces::WorkspaceDirectory {}
    }
}

#[component]
fn NewWorkspace() -> Element {
    rsx! {
      document::Title { "Workspaces | Conctr" }
      crate::workspaces::WorkspaceDirectory {}
    }
}

#[component]
fn WorkspaceHome(id: WorkspaceId) -> Element {
    rsx! { Dashboard { key: "{id}" } }
}

#[component]
fn WorkspaceAdministration(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::SettingsPage { key: "{id}", id, people: Some(crate::workspaces::People::Users) } }
}

#[component]
fn WorkspaceTeams(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::SettingsPage { key: "{id}", id, people: Some(crate::workspaces::People::Teams) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_preserves_workspace_page_and_unknown_path() {
        let old = "00000000-0000-0000-0000-000000000001".parse().unwrap();
        let new = "00000000-0000-0000-0000-000000000002".parse().unwrap();
        for (page, target) in [
            (
                Route::Credentials { id: old },
                Route::Credentials { id: new },
            ),
            (
                Route::WorkspaceTeams { id: old },
                Route::WorkspaceTeams { id: new },
            ),
            (
                Route::WorkspaceProfile { id: old },
                Route::WorkspaceProfile { id: new },
            ),
            (
                Route::WorkspaceNotifications { id: old },
                Route::WorkspaceNotifications { id: new },
            ),
        ] {
            assert_eq!(page.in_workspace(new), target);
            assert_eq!(target.to_string().parse::<Route>().unwrap(), target);
        }
        let unavailable = Route::NotFound {
            segments: vec!["workspaces".into(), old.to_string(), "missing".into()],
        };
        let target = unavailable.in_workspace(new);
        assert_eq!(target.workspace_id(), Some(new));
        assert_eq!(target.to_string(), format!("/workspaces/{new}/missing"));
    }
}

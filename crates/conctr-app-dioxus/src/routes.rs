use crate::{Shell, dashboard::Dashboard};
use conctr_api_dioxus::WorkspaceId;
use dioxus::prelude::*;

/// Workspace destinations shared by all launchers.
#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[redirect("/login", || Route::Workspaces {})]
    #[redirect("/", || Route::Workspaces {})]
    #[layout(Shell)]
    #[route("/dashboard")]
    Dashboard {},
    #[route("/workspaces")]
    Workspaces {},
    #[route("/workspaces/new")]
    NewWorkspace {},
    #[route("/workspaces/:id")]
    WorkspaceHome { id: WorkspaceId },
    #[redirect("/administration", || Route::Administration {})]
    #[route("/settings")]
    Administration {},
    #[route("/settings/teams")]
    TeamsAdministration {},
    #[route("/settings/workspace")]
    SelectWorkspaceSettings {},
    #[route("/workspaces/:id/credentials")]
    Credentials { id: WorkspaceId },
    #[route("/workspaces/:id/connections")]
    Connections { id: WorkspaceId },
    #[route("/workspaces/:id/endpoints")]
    Endpoints { id: WorkspaceId },
    #[route("/workspaces/:id/mappings")]
    FieldMappings { id: WorkspaceId },
    #[route("/workspaces/:id/transformers")]
    Transformers { id: WorkspaceId },
    #[route("/workspaces/:id/queues")]
    ChannelsQueues { id: WorkspaceId },
    #[route("/workspaces/:id/pipelines")]
    WorkflowPipeline { id: WorkspaceId },
    #[route("/workspaces/:id/runs")]
    History { id: WorkspaceId },
    #[route("/workspaces/:id/settings")]
    Settings { id: WorkspaceId },
    #[route("/workspaces/:id/settings/users")]
    WorkspaceAdministration { id: WorkspaceId },
    #[route("/workspaces/:id/settings/teams")]
    WorkspaceTeams { id: WorkspaceId },
    #[route("/profile")]
    Profile {},
    #[route("/notifications")]
    Notifications {},
    #[route("/help")]
    Help {},
    #[route("/workspaces/:id/profile")]
    WorkspaceProfile { id: WorkspaceId },
    #[route("/workspaces/:id/notifications")]
    WorkspaceNotifications { id: WorkspaceId },
    #[route("/workspaces/:id/help")]
    WorkspaceHelp { id: WorkspaceId },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

impl Route {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Workspaces {} => "Choose a workspace",
            Self::NewWorkspace {} => "Create workspace",
            Self::WorkspaceHome { .. } | Self::Dashboard {} => "Dashboard",
            Self::Credentials { .. } => "Credentials",
            Self::Connections { .. } => "Connections",
            Self::Endpoints { .. } => "Endpoints",
            Self::FieldMappings { .. } => "Field mappings",
            Self::Transformers { .. } => "Transformers",
            Self::ChannelsQueues { .. } => "Channels and queues",
            Self::WorkflowPipeline { .. } => "Workflow pipeline",
            Self::History { .. } => "History",
            Self::Settings { .. } | Self::SelectWorkspaceSettings {} => "General",
            Self::Administration {} | Self::WorkspaceAdministration { .. } => "Users",
            Self::TeamsAdministration {} | Self::WorkspaceTeams { .. } => "Teams",
            Self::Profile {} | Self::WorkspaceProfile { .. } => "Profile",
            Self::Notifications {} | Self::WorkspaceNotifications { .. } => "Notifications",
            Self::Help {} | Self::WorkspaceHelp { .. } => "Help",
            Self::NotFound { .. } => "Page not found",
        }
    }
    pub(crate) fn is_settings(&self) -> bool {
        matches!(
            self,
            Self::Administration {}
                | Self::TeamsAdministration {}
                | Self::SelectWorkspaceSettings {}
                | Self::Settings { .. }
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

    pub(crate) fn retains_workspace(&self) -> bool {
        matches!(
            self,
            Self::Profile {} | Self::Notifications {} | Self::Help {}
        )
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
            Self::Settings { .. } | Self::SelectWorkspaceSettings {} => Self::Settings { id },
            Self::Administration {} | Self::WorkspaceAdministration { .. } => {
                Self::WorkspaceAdministration { id }
            }
            Self::TeamsAdministration {} | Self::WorkspaceTeams { .. } => {
                Self::WorkspaceTeams { id }
            }
            Self::Profile {} | Self::WorkspaceProfile { .. } => Self::WorkspaceProfile { id },
            Self::Notifications {} | Self::WorkspaceNotifications { .. } => {
                Self::WorkspaceNotifications { id }
            }
            Self::Help {} | Self::WorkspaceHelp { .. } => Self::WorkspaceHelp { id },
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
            Self::Dashboard {}
            | Self::WorkspaceHome { .. }
            | Self::Workspaces {}
            | Self::NewWorkspace {} => Self::WorkspaceHome { id },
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
fn Profile() -> Element {
    rsx! { UnavailablePage { route: Route::Profile {} } }
}

#[component]
fn Notifications() -> Element {
    rsx! { UnavailablePage { route: Route::Notifications {} } }
}

#[component]
fn Help() -> Element {
    rsx! { UnavailablePage { route: Route::Help {} } }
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
    rsx! { PageNotFound { id } }
}

#[component]
pub(crate) fn PageNotFound(id: Option<WorkspaceId>) -> Element {
    let dashboard = id.map_or(Route::Dashboard {}, |id| Route::WorkspaceHome { id });
    rsx! {
        div { class: "grid gap-2",
            h1 { class: "text-balance text-3xl font-semibold", "Page not found" }
            p { class: "text-sm text-muted-foreground", "Check the address or return to Dashboard." }
            Link {
                to: dashboard,
                class: "w-fit rounded-sm text-sm font-medium text-primary underline",
                "Go to Dashboard"
            }
        }
    }
}

#[component]
fn Workspaces() -> Element {
    rsx! { crate::workspaces::WorkspaceDirectory {} }
}

#[component]
fn NewWorkspace() -> Element {
    rsx! { crate::workspaces::WorkspaceDirectory {} }
}

#[component]
fn WorkspaceHome(id: WorkspaceId) -> Element {
    rsx! { Dashboard { key: "{id}", id } }
}

#[component]
fn Administration() -> Element {
    rsx! { crate::workspaces::SettingsPage { people: Some(crate::workspaces::People::Users) } }
}

#[component]
fn WorkspaceAdministration(id: WorkspaceId) -> Element {
    rsx! { crate::workspaces::SettingsPage { key: "{id}", id, people: Some(crate::workspaces::People::Users) } }
}

#[component]
fn SelectWorkspaceSettings() -> Element {
    rsx! { crate::workspaces::SettingsPage {} }
}

#[component]
fn TeamsAdministration() -> Element {
    rsx! { crate::workspaces::SettingsPage { people: Some(crate::workspaces::People::Teams) } }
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
            (Route::Help {}, Route::WorkspaceHelp { id: new }),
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

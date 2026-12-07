mod access;
mod administration;
mod appearance;
mod create;
mod picker;
mod settings;

use crate::Route;
use conctr_api_dioxus::{Permission, UpdateWorkspace, WorkspaceDetails, WorkspaceId};
use conctr_ui_dioxus::ui::{
    alert::{Alert, AlertVariant},
    button::{Button, ButtonVariant},
    card::{Card, CardContent, CardHeader, CardSize},
    checkbox::Checkbox,
    input::Input,
    label::Label,
};
use dioxus::prelude::*;

pub(crate) use administration::People;
use appearance::WorkspaceColorOptions;
pub(crate) use appearance::WorkspaceMark;
pub(crate) use create::CreateWorkspaceDialog;
pub(crate) use picker::{WorkspaceDirectory, WorkspacePicker};
pub(crate) use settings::SettingsPage;

#[derive(Clone, Copy)]
pub(crate) struct WorkspaceNavigation {
    pub current: Signal<Option<WorkspaceId>>,
    pub creating: Signal<bool>,
    pub dark: Signal<bool>,
}

pub(crate) type WorkspaceDetailsResource =
    Resource<Option<(WorkspaceId, Result<WorkspaceDetails, ServerFnError>)>>;

#[component]
pub(crate) fn WorkspacePage(id: WorkspaceId, page: Route) -> Element {
    let details = use_context::<WorkspaceDetailsResource>();
    let state = details.read();
    match workspace_result(&state, id) {
        None => rsx! { p { role: "status", "Loading workspace…" } },
        Some(Err(error)) => rsx! {
            Alert { variant: AlertVariant::Destructive, "{error}" }
            Link { to: Route::Workspaces {}, class: "mt-4 inline-block text-primary underline", "Switch workspace" }
        },
        Some(Ok(details_value)) => {
            let permissions = &details_value.permissions;
            let name = &details_value.workspace.name;
            rsx! {
                div { class: "grid gap-6",
                    if matches!(page, Route::Credentials { .. }) {
                        crate::credentials::CredentialCatalog { workspace: id, permissions: permissions.clone() }
                    } else {
                        h1 { class: "text-balance font-heading text-3xl font-semibold", "{page.label()}" }
                        p { class: "text-muted-foreground", "This feature is under development for {name}." }
                    }
                }
            }
        }
    }
}

#[component]
pub(crate) fn WorkspaceOverview(id: WorkspaceId) -> Element {
    let details = use_context::<WorkspaceDetailsResource>();
    let state = details.read();
    match workspace_result(&state, id) {
        None => rsx! { p { role: "status", "Loading workspace…" } },
        Some(Err(error)) => rsx! { Alert { variant: AlertVariant::Destructive, "{error}" } },
        Some(Ok(details)) => rsx! {
            Card { size: CardSize::Sm, class: "shadow-none",
                CardHeader {
                    h2 { class: "wrap-anywhere text-lg font-semibold", "{details.workspace.name}" }
                }
                CardContent { class: "grid gap-3",
                    if !details.workspace.description.is_empty() {
                        p { class: "wrap-anywhere text-muted-foreground", "{details.workspace.description}" }
                    }
                    if can_open_credentials(&details.permissions) {
                        Link { to: Route::Credentials { id }, class: "w-fit text-primary underline", "Credentials" }
                    }
                }
            }
        },
    }
}

pub(crate) fn can_open_credentials(permissions: &[Permission]) -> bool {
    permissions.iter().any(|permission| {
        matches!(
            permission,
            Permission::ReadCredentials | Permission::UseCredentials | Permission::ShareCredentials
        )
    })
}

pub(crate) fn workspace_result(
    state: &Option<Option<(WorkspaceId, Result<WorkspaceDetails, ServerFnError>)>>,
    id: WorkspaceId,
) -> Option<&Result<WorkspaceDetails, ServerFnError>> {
    state
        .as_ref()
        .and_then(Option::as_ref)
        .filter(|(workspace, _)| *workspace == id)
        .map(|(_, result)| result)
}

fn form_text(values: &[(String, dioxus::html::FormValue)], key: &str) -> String {
    values
        .iter()
        .find_map(|(name, value)| match value {
            dioxus::html::FormValue::Text(text) if name == key => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

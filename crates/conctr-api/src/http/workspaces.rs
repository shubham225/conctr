mod directory;
mod sharing;

use std::sync::Arc;

use super::{Kind, Problem, credentials, sessions, state::ConctrState};
use crate::{
    response::{ApiResponse, PageMeta},
    workspaces::*,
};
use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::get,
};
use conctr_auth::SessionPrincipal;
use conctr_core::{NewWorkspace, Workspace, WorkspaceChanges, workspaces};
use conctr_storage::{WorkspaceAccess, WorkspacesRepository};
use serde::Deserialize;

pub(super) use directory::directory_router;

pub(super) fn router() -> Router<ConctrState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(details).patch(update).delete(remove))
        .route("/{id}/access", get(directory::access).put(directory::grant))
        .route("/{id}/owner", axum::routing::put(directory::transfer))
        .route(
            "/{id}/credential-shares",
            get(sharing::list).put(sharing::change),
        )
        .layer(DefaultBodyLimit::max(16 * 1024))
        .nest("/{id}/credentials", credentials::router())
}

pub(super) fn store(state: &ConctrState) -> Result<&WorkspacesRepository, Problem> {
    Ok(&state.storage()?.workspaces)
}

pub(super) fn unavailable() -> Problem {
    Problem::new(Kind::Unavailable, "Workspace storage is unavailable.")
}

fn missing() -> Problem {
    Problem::new(Kind::Missing, "Workspace not found.")
}

fn forbidden() -> Problem {
    Problem::new(
        Kind::Forbidden,
        "This action requires additional workspace access.",
    )
}

pub(super) async fn authorize(
    state: &ConctrState,
    principal: &SessionPrincipal,
    id: WorkspaceId,
    action: Permission,
) -> Result<WorkspaceAccess, Problem> {
    let access = store(state)?
        .access(id, &principal.account_id)
        .await
        .map_err(|_| unavailable())?
        .ok_or_else(missing)?;
    if !access.allows(Permission::Read) {
        return Err(missing());
    }
    if !access.allows(action) {
        return Err(forbidden());
    }

    Ok(access)
}

fn summary(item: Workspace) -> WorkspaceSummary {
    WorkspaceSummary {
        id: item.id,
        name: item.name,
        description: item.description,
        public: item.public,
        can_open: item.can_open,
        owner: item.owner,
        owner_name: item.owner_name,
        color: item.color,
    }
}

#[derive(Deserialize)]
struct Filters {
    after: Option<WorkspaceId>,
    #[serde(default)]
    search: String,
}

async fn list(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Query(filter): Query<Filters>,
) -> Result<Json<ApiResponse<Vec<WorkspaceSummary>>>, Problem> {
    let rows = workspaces::list(
        store(&state)?,
        &principal.account_id,
        filter.after,
        &filter.search,
    )
    .await?;

    let more = rows.len() > 50;
    let mut response = ApiResponse::new(rows.into_iter().take(50).map(summary).collect::<Vec<_>>());
    response.meta.page = Some(PageMeta {
        has_more: more,
        next_cursor: response
            .data
            .last()
            .filter(|_| more)
            .map(|item| item.id.to_string()),
    });
    Ok(Json(response))
}

pub(super) fn name(value: &str) -> Result<&str, Problem> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 100 || value.contains('\0') {
        return Err(Problem::new(
            Kind::Validation,
            "Enter a name of 1–100 characters.",
        ));
    }
    Ok(value)
}

pub(super) fn avatar(url: Option<&str>) -> Result<(), Problem> {
    if url.is_some_and(|url| !AVATAR_URLS.contains(&url)) {
        return Err(Problem::new(
            Kind::Validation,
            "Choose one of the available avatars.",
        ));
    }
    Ok(())
}

async fn create(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Json(input): Json<CreateWorkspace>,
) -> Result<(StatusCode, Json<ApiResponse<WorkspaceSummary>>), Problem> {
    let input = NewWorkspace {
        name: input.name,
        description: input.description,
        public: input.public,
        color: input.color,
    };
    let item = workspaces::create(store(&state)?, &principal.account_id, input).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(summary(item)))))
}

async fn details(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
) -> Result<Json<ApiResponse<WorkspaceDetails>>, Problem> {
    let access = authorize(&state, &principal, id, Permission::Read).await?;
    let item = workspaces::get(store(&state)?, &principal.account_id, id).await?;

    Ok(Json(ApiResponse::new(WorkspaceDetails {
        workspace: summary(item),
        permissions: Permission::ALL
            .iter()
            .copied()
            .filter(|p| access.allows(*p))
            .collect(),
        can_transfer: access.can_transfer_ownership(),
    })))
}

async fn update(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
    Json(input): Json<UpdateWorkspace>,
) -> Result<Json<ApiResponse<WorkspaceSummary>>, Problem> {
    authorize(&state, &principal, id, Permission::Update).await?;
    let changes = WorkspaceChanges {
        name: input.name,
        description: input.description,
        public: input.public,
        color: input.color,
    };
    let item = workspaces::update(store(&state)?, &principal.account_id, id, changes).await?;
    Ok(Json(ApiResponse::new(summary(item))))
}

async fn remove(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
) -> Result<StatusCode, Problem> {
    // Update is reserved for installation administrators.
    authorize(&state, &principal, id, Permission::Update).await?;
    workspaces::delete(store(&state)?, id).await?;
    tracing::info!(principal_id = principal.account_id, workspace_id = %id, "workspace.deleted");
    Ok(StatusCode::NO_CONTENT)
}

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
use conctr_storage::{WorkspaceAccess, WorkspaceRow, WorkspacesRepository};
use serde::Deserialize;

pub(super) use directory::directory_router;

pub(super) fn router() -> Router<ConctrState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(details).patch(update))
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

fn summary((id, name, description, public, can_open, color): WorkspaceRow) -> WorkspaceSummary {
    WorkspaceSummary {
        id: id.into(),
        name,
        description,
        public,
        can_open,
        color: WorkspaceColor::ALL
            .into_iter()
            .find(|choice| choice.key() == color)
            .unwrap_or_default(),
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
    if filter.search.chars().count() > 100 || filter.search.contains('\0') {
        return Err(Problem::new(
            Kind::Validation,
            "Search must be at most 100 characters.",
        ));
    }

    let rows = store(&state)?
        .list(&principal.account_id, filter.after, filter.search.trim())
        .await
        .map_err(|_| unavailable())?;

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

fn description(value: &str) -> Result<&str, Problem> {
    let value = value.trim();
    if value.chars().count() > 500 || value.contains('\0') {
        return Err(Problem::new(
            Kind::Validation,
            "Enter a description of at most 500 characters.",
        ));
    }
    Ok(value)
}

async fn create(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Json(input): Json<CreateWorkspace>,
) -> Result<(StatusCode, Json<ApiResponse<WorkspaceSummary>>), Problem> {
    let row = store(&state)?
        .create(
            &principal.account_id,
            name(&input.name)?,
            description(&input.description)?,
            input.public,
            input.color,
        )
        .await
        .map_err(|_| unavailable())?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(summary(row)))))
}

async fn details(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
) -> Result<Json<ApiResponse<WorkspaceDetails>>, Problem> {
    let access = authorize(&state, &principal, id, Permission::Read).await?;

    let row = store(&state)?
        .overview(id)
        .await
        .map_err(|_| unavailable())?
        .ok_or_else(missing)?;

    Ok(Json(ApiResponse::new(WorkspaceDetails {
        workspace: summary(row),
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

    let row = store(&state)?
        .update(
            id,
            input.name.as_deref().map(name).transpose()?,
            input.description.as_deref().map(description).transpose()?,
            input.public,
            input.color,
        )
        .await
        .map_err(|_| unavailable())?
        .ok_or_else(missing)?;

    Ok(Json(ApiResponse::new(summary(row))))
}

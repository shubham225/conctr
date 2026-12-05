use super::{Kind, Problem, sessions, workspace::Workspace};
use crate::{
    credentials::{CreateCredential, UpdateCredential},
    response::{ApiResponse, PageMeta},
};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, put},
};
use conctr_auth::Role;
use conctr_core::{CredentialId, CredentialMaterial, CredentialSummary, credential_name};
use conctr_storage::SqlCredentials;
use serde::Deserialize;

#[derive(Default, Deserialize)]
struct ListQuery {
    after: Option<CredentialId>,
    #[serde(default)]
    search: String,
}

pub(super) fn router() -> Router<Workspace> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", put(update).delete(delete))
        .layer(DefaultBodyLimit::max(96 * 1024))
}

async fn repository<'a>(
    workspace: &'a Workspace,
    headers: &HeaderMap,
) -> Result<&'a SqlCredentials, Problem> {
    if sessions::role(workspace, headers).await? != Role::Admin {
        return Err(Problem::new(
            Kind::Forbidden,
            "Only workspace administrators can manage credentials.",
        ));
    }
    workspace.credentials.as_deref().ok_or_else(storage_problem)
}

fn storage_problem() -> Problem {
    Problem::new(Kind::Unavailable, "Credential storage is unavailable.")
}

fn missing() -> Problem {
    Problem::new(Kind::Missing, "Credential not found.")
}

fn validate<'a>(name: &'a str, material: Option<&CredentialMaterial>) -> Result<&'a str, Problem> {
    let field_error =
        |error: conctr_core::InvalidCredential| Problem::new(Kind::Validation, error.message());
    let name = credential_name(name).map_err(field_error)?;
    if let Some(material) = material {
        material.validate().map_err(field_error)?;
    }
    Ok(name)
}

async fn list(
    State(workspace): State<Workspace>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<ApiResponse<Vec<CredentialSummary>>>, Problem> {
    let repository = repository(&workspace, &headers).await?;
    if query.search.len() > 400 {
        return Err(Problem::new(Kind::Validation, "Search is too long."));
    }
    let (items, next) = repository
        .list(query.after, query.search.trim())
        .await
        .map_err(|_| storage_problem())?;
    let mut response = ApiResponse::new(items);
    response.meta.page = Some(PageMeta {
        next_cursor: next.map(|cursor| cursor.to_string()),
        has_more: next.is_some(),
    });
    Ok(Json(response))
}

async fn create(
    State(workspace): State<Workspace>,
    headers: HeaderMap,
    Json(input): Json<CreateCredential>,
) -> Result<(StatusCode, Json<ApiResponse<CredentialSummary>>), Problem> {
    let repository = repository(&workspace, &headers).await?;
    let name = validate(&input.name, Some(&input.material))?;
    let entry = repository
        .create(name, &input.material)
        .await
        .map_err(|_| storage_problem())?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(entry))))
}

async fn update(
    State(workspace): State<Workspace>,
    headers: HeaderMap,
    Path(id): Path<CredentialId>,
    Json(input): Json<UpdateCredential>,
) -> Result<Json<ApiResponse<CredentialSummary>>, Problem> {
    let repository = repository(&workspace, &headers).await?;
    let material = input.material.as_ref();
    let name = validate(&input.name, material)?;
    let entry = repository
        .update(id, name, material)
        .await
        .map_err(|_| storage_problem())?
        .ok_or_else(missing)?;
    Ok(Json(ApiResponse::new(entry)))
}

async fn delete(
    State(workspace): State<Workspace>,
    headers: HeaderMap,
    Path(id): Path<CredentialId>,
) -> Result<StatusCode, Problem> {
    let repository = repository(&workspace, &headers).await?;
    if !repository.delete(id).await.map_err(|_| storage_problem())? {
        return Err(missing());
    }
    Ok(StatusCode::NO_CONTENT)
}

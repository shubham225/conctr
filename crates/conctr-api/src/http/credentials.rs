use super::workspaces::authorize;
use super::{Kind, Problem, installation::Installation};
use crate::{
    credentials::{
        CreateCredential, CredentialCatalogEntry, CredentialRecipient, UpdateCredential,
    },
    response::{ApiResponse, PageMeta},
};
use axum::Extension;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, put},
};
use conctr_auth::SessionPrincipal;
use conctr_core::{CredentialId, CredentialMaterial, CredentialSummary, credential_name};
use conctr_core::{Permission, WorkspaceId};
use conctr_storage::SqlCredentials;
use serde::Deserialize;
use std::io;
use std::sync::Arc;

#[derive(Default, Deserialize)]
struct ListQuery {
    after: Option<CredentialId>,
    #[serde(default)]
    search: String,
}

pub(super) fn router() -> Router<Installation> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/catalog", get(catalog))
        .route("/{id}", put(update).delete(delete))
        .layer(DefaultBodyLimit::max(96 * 1024))
}

async fn repository<'a>(
    workspace: &'a Installation,
    principal: &SessionPrincipal,
    id: WorkspaceId,
    permission: Permission,
) -> Result<&'a SqlCredentials, Problem> {
    authorize(workspace, principal, id, permission).await?;
    workspace.credentials.as_deref().ok_or_else(storage_problem)
}

fn storage_problem() -> Problem {
    Problem::new(Kind::Unavailable, "Credential storage is unavailable.")
}

pub(super) fn write_problem(error: io::Error) -> Problem {
    if error.kind() == io::ErrorKind::AlreadyExists {
        Problem::new(
            Kind::CredentialNameConflict,
            "This name is already used by a credential in one of the affected workspaces. Choose a different name.",
        )
    } else {
        storage_problem()
    }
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
    State(workspace): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(workspace_id): Path<WorkspaceId>,
    Query(query): Query<ListQuery>,
) -> Result<Json<ApiResponse<Vec<CredentialSummary>>>, Problem> {
    let repository = repository(
        &workspace,
        &principal,
        workspace_id,
        Permission::ReadCredentials,
    )
    .await?;
    if query.search.len() > 400 {
        return Err(Problem::new(Kind::Validation, "Search is too long."));
    }
    let (items, next) = repository
        .list(workspace_id, query.after, query.search.trim())
        .await
        .map_err(|_| storage_problem())?;
    let mut response = ApiResponse::new(items);
    response.meta.page = Some(PageMeta {
        next_cursor: next.map(|cursor| cursor.to_string()),
        has_more: next.is_some(),
    });
    Ok(Json(response))
}

async fn catalog(
    State(state): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
    Query(query): Query<ListQuery>,
) -> Result<Json<ApiResponse<Vec<CredentialCatalogEntry>>>, Problem> {
    let access = authorize(&state, &principal, id, Permission::Read).await?;
    if ![
        Permission::ReadCredentials,
        Permission::UseCredentials,
        Permission::ShareCredentials,
    ]
    .into_iter()
    .any(|permission| access.allows(permission))
    {
        return Err(Problem::new(
            Kind::Forbidden,
            "Credential access is required.",
        ));
    }
    if query.search.len() > 400 {
        return Err(Problem::new(Kind::Validation, "Search is too long."));
    }
    let repository = state.credentials.as_deref().ok_or_else(storage_problem)?;
    let (items, next) = repository
        .catalog(id, query.after, query.search.trim(), |permission| {
            access.allows(permission)
        })
        .await
        .map_err(|_| storage_problem())?;
    let mut response = ApiResponse::new(
        items
            .into_iter()
            .map(|row| CredentialCatalogEntry {
                credential: row.credential,
                source: row.source,
                source_name: row.source_name,
                shared_with: row
                    .shared_with
                    .into_iter()
                    .map(|(id, name)| CredentialRecipient { id, name })
                    .collect(),
            })
            .collect(),
    );
    response.meta.page = Some(PageMeta {
        next_cursor: next.map(|cursor| cursor.to_string()),
        has_more: next.is_some(),
    });
    Ok(Json(response))
}

fn validate_metadata(description: &str, identifier: &str) -> Result<(), Problem> {
    if description.chars().count() > 500
        || identifier.chars().count() > 512
        || identifier.chars().any(char::is_control)
    {
        return Err(Problem::new(
            Kind::Validation,
            "Use up to 500 characters for the description and 512 for the single-line identifier.",
        ));
    }
    Ok(())
}

async fn create(
    State(workspace): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(workspace_id): Path<WorkspaceId>,
    Json(input): Json<CreateCredential>,
) -> Result<(StatusCode, Json<ApiResponse<CredentialSummary>>), Problem> {
    let repository = repository(
        &workspace,
        &principal,
        workspace_id,
        Permission::CreateCredentials,
    )
    .await?;
    validate_metadata(&input.description, &input.identifier)?;
    let name = validate(&input.name, Some(&input.material))?;
    let entry = repository
        .create(
            workspace_id,
            name,
            &input.description,
            &input.identifier,
            &input.material,
        )
        .await
        .map_err(write_problem)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::new(entry))))
}

async fn update(
    State(workspace): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path((workspace_id, id)): Path<(WorkspaceId, CredentialId)>,
    Json(input): Json<UpdateCredential>,
) -> Result<Json<ApiResponse<CredentialSummary>>, Problem> {
    let repository = repository(
        &workspace,
        &principal,
        workspace_id,
        Permission::UpdateCredentials,
    )
    .await?;
    validate_metadata(
        input.description.as_deref().unwrap_or_default(),
        input.identifier.as_deref().unwrap_or_default(),
    )?;
    let material = input.material.as_ref();
    let name = validate(&input.name, material)?;
    let entry = repository
        .update(
            workspace_id,
            id,
            name,
            input.description.as_deref(),
            input.identifier.as_deref(),
            material,
        )
        .await
        .map_err(write_problem)?
        .ok_or_else(missing)?;
    Ok(Json(ApiResponse::new(entry)))
}

async fn delete(
    State(workspace): State<Installation>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path((workspace_id, id)): Path<(WorkspaceId, CredentialId)>,
) -> Result<StatusCode, Problem> {
    let repository = repository(
        &workspace,
        &principal,
        workspace_id,
        Permission::DeleteCredentials,
    )
    .await?;
    if !repository
        .delete(workspace_id, id)
        .await
        .map_err(|_| storage_problem())?
    {
        return Err(missing());
    }
    Ok(StatusCode::NO_CONTENT)
}

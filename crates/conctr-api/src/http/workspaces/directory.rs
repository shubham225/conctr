use super::*;
use conctr_auth::{Role, account_provisioner::SetupError};
use conctr_core::{Team, TeamInput, teams};
use uuid::Uuid;

pub(in crate::http) fn directory_router() -> Router<ConctrState> {
    Router::new()
        .route("/users", get(users).post(create_user))
        .route("/users/{id}/active", axum::routing::put(set_active))
        .route("/teams", get(teams).post(create_team))
        .route(
            "/teams/{id}",
            axum::routing::put(update_team).delete(delete_team),
        )
        .route("/teams/{id}/members", get(members).put(member))
        .layer(DefaultBodyLimit::max(16 * 1024))
}

async fn admin(state: &ConctrState, headers: &HeaderMap) -> Result<SessionPrincipal, Problem> {
    let principal = sessions::principal(state, headers).await?;

    if principal.role != Role::Admin {
        return Err(Problem::new(
            Kind::Forbidden,
            "Installation administrator access is required.",
        ));
    }
    Ok(principal)
}

fn entry(id: impl ToString, name: String) -> DirectoryEntry {
    DirectoryEntry {
        id: id.to_string(),
        display_name: name.clone(),
        description: String::new(),
        members: Vec::new(),
        name,
        avatar_url: None,
        active: true,
        installation_admin: false,
    }
}

fn account(row: conctr_storage::UserRow) -> DirectoryEntry {
    let (id, name, installation_admin, display_name, avatar_url, active) = row;
    DirectoryEntry {
        id,
        name,
        display_name,
        description: String::new(),
        members: Vec::new(),
        avatar_url,
        active,
        installation_admin,
    }
}

async fn users(
    State(state): State<ConctrState>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<Vec<DirectoryEntry>>>, Problem> {
    admin(&state, &headers).await?;
    let rows = store(&state)?.users().await.map_err(|_| unavailable())?;
    Ok(Json(ApiResponse::new(
        rows.into_iter().map(account).collect(),
    )))
}

async fn create_user(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Json(input): Json<CreateUser>,
) -> Result<(StatusCode, Json<ApiResponse<DirectoryEntry>>), Problem> {
    let principal = admin(&state, &headers).await?;
    let auth = state.auth()?.clone();
    let token = super::super::request::token(&headers)
        .ok_or_else(forbidden)?
        .to_owned();
    let username = name(&input.username)?.to_owned();
    super::avatar(input.avatar_url.as_deref())?;
    let avatar_url = input.avatar_url.clone();
    let display_name = super::name(&input.display_name)?.to_owned();
    let created = DirectoryEntry {
        display_name: display_name.clone(),
        avatar_url: avatar_url.clone(),
        ..entry("", username.clone())
    };
    let handle = username.clone();
    let permit = super::super::throttle::acquire_password_worker()?;
    let id = super::super::run_blocking(move || {
        let _permit = permit;
        auth.create_member(&token, handle, &input.password, avatar_url, display_name)
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(|error| match error {
        SetupError::Invalid(detail) => Problem::new(Kind::Validation, detail),
        SetupError::Denied => forbidden(),
        _ => unavailable(),
    })?;
    tracing::info!(
        principal_id = principal.account_id,
        account_id = id,
        "directory.account.created"
    );
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(DirectoryEntry { id, ..created })),
    ))
}

async fn set_active(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<SetUserActive>,
) -> Result<StatusCode, Problem> {
    let principal = admin(&state, &headers).await?;
    let auth = state.auth()?.clone();
    let token = super::super::request::token(&headers)
        .ok_or_else(forbidden)?
        .to_owned();
    let account_id = id.clone();
    super::super::run_blocking(move || auth.set_active(&token, &account_id, input.active))
        .await
        .map_err(|_| unavailable())?
        .map_err(|error| match error {
            SetupError::Denied => forbidden(),
            _ => unavailable(),
        })?;
    tracing::info!(
        principal_id = principal.account_id,
        account_id = id,
        active = input.active,
        "directory.account.status_changed"
    );
    Ok(StatusCode::NO_CONTENT)
}

fn team_entry(team: Team) -> DirectoryEntry {
    DirectoryEntry {
        description: team.description,
        members: team.members,
        ..entry(team.id, team.name)
    }
}

async fn teams(
    State(state): State<ConctrState>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<Vec<DirectoryEntry>>>, Problem> {
    admin(&state, &headers).await?;
    let teams = teams::list(store(&state)?).await?;
    Ok(Json(ApiResponse::new(
        teams.into_iter().map(team_entry).collect(),
    )))
}

async fn create_team(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Json(input): Json<CreateTeam>,
) -> Result<(StatusCode, Json<ApiResponse<DirectoryEntry>>), Problem> {
    let principal = admin(&state, &headers).await?;
    let input = TeamInput {
        name: input.name,
        description: input.description,
    };
    let team = teams::create(store(&state)?, &principal.account_id, input).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(team_entry(team))),
    ))
}

async fn update_team(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateTeam>,
) -> Result<Json<ApiResponse<DirectoryEntry>>, Problem> {
    let principal = admin(&state, &headers).await?;
    let input = TeamInput {
        name: input.name,
        description: input.description,
    };
    let team = teams::update(store(&state)?, &principal.account_id, id, input).await?;
    Ok(Json(ApiResponse::new(team_entry(team))))
}

async fn delete_team(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, Problem> {
    let principal = admin(&state, &headers).await?;
    teams::delete(store(&state)?, id).await?;
    tracing::info!(principal_id = principal.account_id, team_id = %id, "team.deleted");
    Ok(StatusCode::NO_CONTENT)
}

async fn members(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<String>>>, Problem> {
    admin(&state, &headers).await?;
    Ok(Json(ApiResponse::new(
        store(&state)?
            .team_members(id)
            .await
            .map_err(|_| unavailable())?,
    )))
}

async fn member(
    State(state): State<ConctrState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<TeamMembership>,
) -> Result<StatusCode, Problem> {
    let principal = admin(&state, &headers).await?;
    store(&state)?
        .set_member(&principal.account_id, id, &input.account_id, input.enabled)
        .await
        .map_err(|_| unavailable())?;
    tracing::info!(principal_id = principal.account_id, team_id = %id, account_id = input.account_id, enabled = input.enabled, "team.membership.changed");
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn access(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
) -> Result<Json<ApiResponse<AccessDirectory>>, Problem> {
    authorize(&state, &principal, id, Permission::ManageAccess).await?;
    let repo = store(&state)?;
    let (users, teams, user_grants, team_grants) = tokio::try_join!(
        repo.users(),
        async { teams::list(repo).await.map_err(std::io::Error::other) },
        repo.user_grants(id),
        repo.team_grants(id)
    )
    .map_err(|_| unavailable())?;
    let grants = user_grants
        .into_iter()
        .map(|(id, key)| (RecipientKind::User, id, key))
        .chain(
            team_grants
                .into_iter()
                .map(|(id, key)| (RecipientKind::Team, id.to_string(), key)),
        )
        .filter_map(|(recipient, recipient_id, key)| {
            let permission = Permission::ALL.iter().copied().find(|p| p.key() == key)?;
            Some(GrantChange {
                recipient,
                recipient_id,
                permission,
                enabled: true,
            })
        })
        .collect();
    Ok(Json(ApiResponse::new(AccessDirectory {
        users: users.into_iter().map(account).collect(),
        teams: teams.into_iter().map(team_entry).collect(),
        grants,
    })))
}

pub(super) async fn grant(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
    Json(input): Json<GrantChange>,
) -> Result<StatusCode, Problem> {
    let _access = authorize(&state, &principal, id, Permission::ManageAccess).await?;
    if input.enabled && input.permission.administrator_only() {
        return Err(Problem::new(
            Kind::Validation,
            "Installation administrator permissions cannot be delegated.",
        ));
    }
    let repo = store(&state)?;
    match input.recipient {
        RecipientKind::User => {
            let editable = repo
                .set_user_grant(
                    &principal.account_id,
                    id,
                    &input.recipient_id,
                    input.permission,
                    input.enabled,
                )
                .await
                .map_err(|_| unavailable())?;
            if !editable {
                return Err(Problem::new(
                    Kind::Forbidden,
                    "Only member accounts have editable workspace grants.",
                ));
            }
        }
        RecipientKind::Team => {
            let team = input
                .recipient_id
                .parse()
                .map_err(|_| Problem::new(Kind::Validation, "Invalid team identifier."))?;
            repo.set_team_grant(
                &principal.account_id,
                id,
                team,
                input.permission,
                input.enabled,
            )
            .await
            .map_err(|_| unavailable())?;
        }
    }
    tracing::info!(principal_id = principal.account_id, workspace_id = %id, recipient_id = input.recipient_id,
        permission = input.permission.key(), enabled = input.enabled, "workspace.access.changed");
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn transfer(
    State(state): State<ConctrState>,
    Extension(principal): Extension<Arc<SessionPrincipal>>,
    Path(id): Path<WorkspaceId>,
    Json(input): Json<TransferOwnership>,
) -> Result<StatusCode, Problem> {
    let access = authorize(&state, &principal, id, Permission::Read).await?;
    if !access.can_transfer_ownership() {
        return Err(forbidden());
    }
    if !store(&state)?
        .transfer(id, &principal.account_id, &input.account_id)
        .await
        .map_err(|_| unavailable())?
    {
        return Err(Problem::new(
            Kind::Missing,
            "Workspace or account not found.",
        ));
    }
    tracing::info!(principal_id = principal.account_id, workspace_id = %id, new_owner_id = input.account_id, "workspace.owner.changed");
    Ok(StatusCode::NO_CONTENT)
}

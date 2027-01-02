use super::*;

pub use conctr_api::workspaces::*;

/// One searchable workspace discovery page.
pub struct WorkspacePage {
    pub items: Vec<WorkspaceSummary>,
    pub next: Option<WorkspaceId>,
}

async fn get<T: DeserializeOwned>(path: &str) -> Result<ApiResponse<T>, ServerFnError> {
    let response = ClientRequest::new(http::Method::GET, api_path(path), &())
        .send_empty_body()
        .await?;
    Ok(checked(response).await?.json::<ApiResponse<T>>().await?)
}

async fn write(
    method: http::Method,
    path: &str,
    input: impl Serialize,
) -> Result<ClientResponse, ServerFnError> {
    checked(
        ClientRequest::new(method, api_path(path), &())
            .send_json(&input)
            .await?,
    )
    .await
}

/// Discover workspaces visible to the current account.
pub async fn workspaces(
    search: &str,
    after: Option<WorkspaceId>,
) -> Result<WorkspacePage, ServerFnError> {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    query.append_pair("search", search);
    if let Some(after) = after {
        query.append_pair("after", &after.to_string());
    }
    let query = query.finish();
    let result = get(&format!("/workspaces?{query}")).await?;
    let next = result
        .meta
        .page
        .and_then(|page| page.next_cursor)
        .map(|cursor| cursor.parse())
        .transpose()
        .map_err(|_| ServerFnError::new("Invalid workspace cursor."))?;
    Ok(WorkspacePage {
        items: result.data,
        next,
    })
}

/// Create a workspace owned by the current account.
pub async fn create_workspace(input: CreateWorkspace) -> Result<WorkspaceSummary, ServerFnError> {
    data("/workspaces", input).await
}

/// Fetch a workspace and the caller's permissions.
pub async fn workspace(id: WorkspaceId) -> Result<WorkspaceDetails, ServerFnError> {
    Ok(get(&format!("/workspaces/{id}")).await?.data)
}

/// Update the supplied workspace settings.
pub async fn update_workspace(
    id: WorkspaceId,
    input: UpdateWorkspace,
) -> Result<WorkspaceSummary, ServerFnError> {
    Ok(
        write(http::Method::PATCH, &format!("/workspaces/{id}"), input)
            .await?
            .json::<ApiResponse<WorkspaceSummary>>()
            .await?
            .data,
    )
}

/// List grant recipients and grants in a workspace.
pub async fn workspace_access(id: WorkspaceId) -> Result<AccessDirectory, ServerFnError> {
    Ok(get(&format!("/workspaces/{id}/access")).await?.data)
}

/// Change a direct user or team grant.
pub async fn set_workspace_grant(id: WorkspaceId, input: GrantChange) -> Result<(), ServerFnError> {
    write(
        http::Method::PUT,
        &format!("/workspaces/{id}/access"),
        input,
    )
    .await
    .map(drop)
}

/// Transfer workspace ownership.
pub async fn transfer_workspace(
    id: WorkspaceId,
    input: TransferOwnership,
) -> Result<(), ServerFnError> {
    write(http::Method::PUT, &format!("/workspaces/{id}/owner"), input)
        .await
        .map(drop)
}

/// Read incoming and outgoing credential share summaries.
pub async fn credential_shares(id: WorkspaceId) -> Result<CredentialShares, ServerFnError> {
    Ok(get(&format!("/workspaces/{id}/credential-shares"))
        .await?
        .data)
}

/// Grant or revoke cross-workspace credential use.
pub async fn set_credential_share(
    id: WorkspaceId,
    input: CredentialShareChange,
) -> Result<(), ServerFnError> {
    write(
        http::Method::PUT,
        &format!("/workspaces/{id}/credential-shares"),
        input,
    )
    .await
    .map(drop)
}

/// List installation accounts.
pub async fn users() -> Result<Vec<DirectoryEntry>, ServerFnError> {
    Ok(get("/directory/users").await?.data)
}

/// Provision a local user.
pub async fn create_user(input: CreateUser) -> Result<DirectoryEntry, ServerFnError> {
    data("/directory/users", input).await
}

/// Enable or disable a member account.
pub async fn set_user_active(id: &str, active: bool) -> Result<(), ServerFnError> {
    write(
        http::Method::PUT,
        &format!("/directory/users/{id}/active"),
        SetUserActive { active },
    )
    .await
    .map(drop)
}

/// List installation teams.
pub async fn teams() -> Result<Vec<DirectoryEntry>, ServerFnError> {
    Ok(get("/directory/teams").await?.data)
}

/// Create an installation team.
pub async fn create_team(input: CreateTeam) -> Result<DirectoryEntry, ServerFnError> {
    data("/directory/teams", input).await
}

/// Replace a team's name and description.
pub async fn update_team(id: &str, input: CreateTeam) -> Result<(), ServerFnError> {
    write(http::Method::PUT, &format!("/directory/teams/{id}"), input)
        .await
        .map(drop)
}

/// Delete a team, its memberships and its grants.
pub async fn delete_team(id: &str) -> Result<(), ServerFnError> {
    write(http::Method::DELETE, &format!("/directory/teams/{id}"), ())
        .await
        .map(drop)
}

/// List account IDs in a team.
pub async fn team_members(team: &str) -> Result<Vec<String>, ServerFnError> {
    Ok(get(&format!("/directory/teams/{team}/members")).await?.data)
}

/// Change team membership for a user.
pub async fn set_team_member(team: &str, input: TeamMembership) -> Result<(), ServerFnError> {
    write(
        http::Method::PUT,
        &format!("/directory/teams/{team}/members"),
        input,
    )
    .await
    .map(drop)
}

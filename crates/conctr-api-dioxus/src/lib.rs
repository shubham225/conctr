//! Dioxus HTTP client for the shared Conctr management API.
use conctr_api::response::{ApiResponse, ProblemDetails};
use conctr_api::{
    api_path,
    session::{FirstPassword, Login},
};
pub use conctr_api::{
    session::{LoginOutcome, SessionInfo, UpdateProfile},
    system::SystemDetails,
};
use dioxus::{
    fullstack::{ClientRequest, ClientResponse},
    prelude::ServerFnError,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

#[cfg(feature = "server")]
pub use conctr_api::http::{initialize, router};

async fn post(path: &str, body: impl Serialize) -> Result<ClientResponse, ServerFnError> {
    let response = ClientRequest::new(http::Method::POST, api_path(path), &())
        .send_json(&body)
        .await?;
    checked(response).await
}

async fn checked(response: ClientResponse) -> Result<ClientResponse, ServerFnError> {
    let code = response.status().as_u16();
    if response.status().is_success() {
        return Ok(response);
    }
    let is_problem = response
        .headers()
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value.split(';').next().is_some_and(|media_type| {
                media_type
                    .trim()
                    .eq_ignore_ascii_case("application/problem+json")
            })
        });
    let problem = if is_problem {
        response.json::<ProblemDetails>().await.ok()
    } else {
        None
    };
    let message = problem
        .filter(|problem| problem.status == code)
        .map_or_else(
            || "The management request failed.".into(),
            |problem| problem.detail,
        );
    Err(ServerFnError::ServerError {
        code,
        message,
        details: None,
    })
}

async fn data<T: DeserializeOwned>(path: &str, body: impl Serialize) -> Result<T, ServerFnError> {
    Ok(post(path, body).await?.json::<ApiResponse<T>>().await?.data)
}
/// Exchange a local password for a session or a first-login challenge.
pub async fn login(username: String, password: String) -> Result<LoginOutcome, ServerFnError> {
    data("/auth/login", Login { username, password }).await
}
/// Redeem a temporary password and start a session for the named account.
pub async fn first_password(
    username: String,
    temporary: String,
    password: String,
) -> Result<(), ServerFnError> {
    post(
        "/auth/first-password",
        FirstPassword {
            username,
            temporary,
            password,
        },
    )
    .await
    .map(drop)
}
/// Look up the current cookie-backed session.
pub async fn current_session() -> Result<Option<SessionInfo>, ServerFnError> {
    data("/auth/session", ()).await
}
/// Renew the current cookie-backed session after application activity.
pub async fn renew_session() -> Result<SessionInfo, ServerFnError> {
    data("/auth/session/renew", ()).await
}
/// Change the signed-in account's display name and picture.
pub async fn update_profile(input: UpdateProfile) -> Result<(), ServerFnError> {
    post("/auth/profile", input).await.map(drop)
}
/// Revoke the active session and clear its cookie.
pub async fn logout() -> Result<(), ServerFnError> {
    post("/auth/logout", ()).await.map(drop)
}
/// Retrieve build details from the signed-in workspace server.
pub async fn system_details() -> Result<SystemDetails, ServerFnError> {
    let response = ClientRequest::new(http::Method::GET, api_path("/system/details"), &())
        .send_empty_body()
        .await?;
    Ok(checked(response)
        .await?
        .json::<ApiResponse<SystemDetails>>()
        .await?
        .data)
}

/// Request private temporary credentials from the workspace operator.
pub async fn forgot_password(username: String) -> Result<(), ServerFnError> {
    post(
        "/auth/forgot-password",
        conctr_api::session::RecoveryRequest { username },
    )
    .await
    .map(drop)
}

pub use conctr_api::credentials::{
    ApiKeyPlacement, CreateCredential, CredentialCatalogEntry, CredentialId, CredentialKind,
    CredentialMaterial, CredentialSummary, Secret, UpdateCredential,
};

/// Credential summaries and the continuation cursor.
pub struct CredentialPage<T = CredentialSummary> {
    pub items: Vec<T>,
    pub next: Option<CredentialId>,
}

/// Fetch a page of credential summaries, optionally filtered by name.
pub async fn credentials(
    workspace: WorkspaceId,
    search: &str,
    after: Option<CredentialId>,
) -> Result<CredentialPage, ServerFnError> {
    credential_page(
        &format!("/workspaces/{workspace}/credentials"),
        search,
        after,
    )
    .await
}

/// Fetch a page containing both owned and shared credentials.
pub async fn credential_catalog(
    workspace: WorkspaceId,
    search: &str,
    after: Option<CredentialId>,
) -> Result<CredentialPage<CredentialCatalogEntry>, ServerFnError> {
    credential_page(
        &format!("/workspaces/{workspace}/credentials/catalog"),
        search,
        after,
    )
    .await
}

async fn credential_page<T: DeserializeOwned>(
    path: &str,
    search: &str,
    after: Option<CredentialId>,
) -> Result<CredentialPage<T>, ServerFnError> {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    if !search.is_empty() {
        query.append_pair("search", search);
    }
    if let Some(after) = after {
        query.append_pair("after", &after.to_string());
    }
    let query = query.finish();
    let path = if query.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{query}")
    };
    let response = ClientRequest::new(http::Method::GET, api_path(&path), &())
        .send_empty_body()
        .await?;
    let response = checked(response)
        .await?
        .json::<ApiResponse<Vec<T>>>()
        .await?;
    let next = response
        .meta
        .page
        .and_then(|page| page.next_cursor)
        .map(|cursor| cursor.parse())
        .transpose()
        .map_err(|_| ServerFnError::new("Invalid credential cursor."))?;
    Ok(CredentialPage {
        items: response.data,
        next,
    })
}

/// Create a credential and return its public summary.
pub async fn create_credential(
    workspace: WorkspaceId,
    input: CreateCredential,
) -> Result<CredentialSummary, ServerFnError> {
    data(&format!("/workspaces/{workspace}/credentials"), input).await
}

/// Rename or replace a credential and return its public summary.
pub async fn update_credential(
    workspace: WorkspaceId,
    id: CredentialId,
    input: UpdateCredential,
) -> Result<CredentialSummary, ServerFnError> {
    let response = ClientRequest::new(
        http::Method::PUT,
        api_path(&format!("/workspaces/{workspace}/credentials/{id}")),
        &(),
    )
    .send_json(&input)
    .await?;
    Ok(checked(response)
        .await?
        .json::<ApiResponse<CredentialSummary>>()
        .await?
        .data)
}

/// Remove a credential from the catalog.
pub async fn delete_credential(
    workspace: WorkspaceId,
    id: CredentialId,
) -> Result<(), ServerFnError> {
    let response = ClientRequest::new(
        http::Method::DELETE,
        api_path(&format!("/workspaces/{workspace}/credentials/{id}")),
        &(),
    )
    .send_empty_body()
    .await?;
    checked(response).await.map(drop)
}

mod workspaces;
pub use workspaces::*;

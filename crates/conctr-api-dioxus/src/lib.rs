//! Dioxus HTTP client for the shared Conctr management API.
use conctr_api::response::{ApiResponse, ProblemDetails};
use conctr_api::{
    api_path,
    session::{FirstPassword, Login},
};
pub use conctr_api::{
    session::{LoginOutcome, SessionInfo},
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
/// Redeem the installation invitation and start the admin session.
pub async fn first_password(
    username: String,
    temporary: String,
    password: String,
) -> Result<(), ServerFnError> {
    post(
        "/auth/first-password",
        FirstPassword {
            username: Some(username),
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
    CreateCredential, CredentialId, CredentialKind, CredentialMaterial, CredentialSummary, Secret,
    UpdateCredential,
};

/// Credential summaries and the continuation cursor.
pub struct CredentialPage {
    pub items: Vec<CredentialSummary>,
    pub next: Option<CredentialId>,
}

/// Fetch a page of credential summaries, optionally filtered by name.
pub async fn credentials(
    search: &str,
    after: Option<CredentialId>,
) -> Result<CredentialPage, ServerFnError> {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    if !search.is_empty() {
        query.append_pair("search", search);
    }
    if let Some(after) = after {
        query.append_pair("after", &after.to_string());
    }
    let query = query.finish();
    let path = if query.is_empty() {
        "/credentials".into()
    } else {
        format!("/credentials?{query}")
    };
    let response = ClientRequest::new(http::Method::GET, api_path(&path), &())
        .send_empty_body()
        .await?;
    let response = checked(response)
        .await?
        .json::<ApiResponse<Vec<CredentialSummary>>>()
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
    input: CreateCredential,
) -> Result<CredentialSummary, ServerFnError> {
    data("/credentials", input).await
}

/// Rename or replace a credential and return its public summary.
pub async fn update_credential(
    id: CredentialId,
    input: UpdateCredential,
) -> Result<CredentialSummary, ServerFnError> {
    let response = ClientRequest::new(
        http::Method::PUT,
        api_path(&format!("/credentials/{id}")),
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
pub async fn delete_credential(id: CredentialId) -> Result<(), ServerFnError> {
    let response = ClientRequest::new(
        http::Method::DELETE,
        api_path(&format!("/credentials/{id}")),
        &(),
    )
    .send_empty_body()
    .await?;
    checked(response).await.map(drop)
}

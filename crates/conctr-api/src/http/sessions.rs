use super::{
    Kind, Problem,
    installation::Installation,
    request::{cookie, token},
    throttle,
};
use crate::session::{FirstPassword, Login};
use crate::{
    response::ApiResponse,
    session::{LoginOutcome, SessionInfo},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use conctr_auth::{
    AuthError, PasswordLogin, SESSION_SECONDS, SessionPrincipal, WorkspaceAuth,
    local_accounts::SetupError,
};

pub(super) async fn principal(
    workspace: &Installation,
    headers: &HeaderMap,
) -> Result<(), Problem> {
    actor(workspace, headers).await.map(drop)
}

pub(super) async fn actor(
    workspace: &Installation,
    headers: &HeaderMap,
) -> Result<SessionPrincipal, Problem> {
    let token = token(headers).ok_or(AuthError::InvalidSession)?;
    Ok(with_session(workspace, token, WorkspaceAuth::session_principal).await?)
}

// Session reads can wait for a password change holding the authority write lock.
async fn with_session<T: Send + 'static>(
    workspace: &Installation,
    token: &str,
    operation: impl FnOnce(&WorkspaceAuth, &str) -> Result<T, AuthError> + Send + 'static,
) -> Result<T, AuthError> {
    let auth = workspace.auth()?.clone();
    let token = token.to_owned();
    super::run_blocking(move || operation(&auth, &token))
        .await
        .map_err(|_| AuthError::Unavailable)?
}

#[tracing::instrument(skip_all, level = "debug")]
async fn login(
    State(workspace): State<Installation>,
    Json(input): Json<Login>,
) -> Result<Response, Problem> {
    if input.username.len() > 128 {
        return Err(AuthError::InvalidCredentials.into());
    }
    let workspace = workspace.auth()?.clone();
    let permit = throttle::acquire(&input.username)?;
    let outcome = super::run_blocking(move || {
        let _permit = permit;
        workspace.login(&input.username, &input.password)
    })
    .await
    .map_err(|_| AuthError::Unavailable)??;
    Ok(match outcome {
        PasswordLogin::SetPassword => {
            Json(ApiResponse::new(LoginOutcome::SetPassword)).into_response()
        }
        PasswordLogin::Session(token) => (
            [(header::SET_COOKIE, cookie(&token, SESSION_SECONDS))],
            Json(ApiResponse::new(LoginOutcome::SignedIn)),
        )
            .into_response(),
    })
}

#[tracing::instrument(skip_all, level = "debug")]
async fn first_password(
    State(workspace): State<Installation>,
    Json(input): Json<FirstPassword>,
) -> Result<Response, Problem> {
    let workspace = workspace.auth()?.clone();
    if input.username.len() > 128 {
        return Err(AuthError::InvalidCredentials.into());
    }
    let permit = throttle::acquire(&input.username)?;
    let token = super::run_blocking(move || {
        let _permit = permit;
        workspace.set_password(&input.username, &input.temporary, &input.password)
    })
    .await
    .map_err(|_| AuthError::Unavailable)?
    .map_err(|e| match e {
        SetupError::Invalid(message) => Problem::new(Kind::Validation, message),
        SetupError::Denied => AuthError::InvalidCredentials.into(),
        SetupError::Storage => AuthError::Unavailable.into(),
    })?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie(&token, SESSION_SECONDS))],
    )
        .into_response())
}
async fn current(
    State(workspace): State<Installation>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<Option<SessionInfo>>>, Problem> {
    let info = if let Some(token) = token(&headers) {
        match with_session(&workspace, token, WorkspaceAuth::session_principal).await {
            Ok(p) => Some(SessionInfo {
                installation_admin: p.role == conctr_auth::Role::Admin,
                username: p.username,
                remaining_seconds: p.remaining_seconds,
            }),
            Err(AuthError::InvalidSession) => None,
            Err(e) => return Err(e.into()),
        }
    } else {
        None
    };
    Ok(Json(ApiResponse::new(info)))
}
async fn renew(
    State(workspace): State<Installation>,
    headers: HeaderMap,
) -> Result<Response, Problem> {
    let token = token(&headers).ok_or(AuthError::InvalidSession)?;
    let renewed = with_session(&workspace, token, WorkspaceAuth::renew_session).await?;
    let remaining_seconds = renewed.principal.remaining_seconds;
    Ok((
        [(
            header::SET_COOKIE,
            cookie(&renewed.token, remaining_seconds),
        )],
        Json(ApiResponse::new(SessionInfo {
            installation_admin: renewed.principal.role == conctr_auth::Role::Admin,
            username: renewed.principal.username,
            remaining_seconds,
        })),
    )
        .into_response())
}

async fn logout(
    State(workspace): State<Installation>,
    headers: HeaderMap,
) -> Result<Response, Problem> {
    if let Some(token) = token(&headers) {
        match with_session(&workspace, token, WorkspaceAuth::logout).await {
            Ok(()) | Err(AuthError::InvalidSession) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie("", 0))],
    )
        .into_response())
}

#[tracing::instrument(skip_all, level = "debug")]
async fn forgot_password(
    State(workspace): State<Installation>,
    Json(input): Json<crate::session::RecoveryRequest>,
) -> Result<StatusCode, Problem> {
    if input.username.len() <= 128 {
        let workspace = workspace.auth()?.clone();
        let permit = throttle::acquire_recovery(&input.username)?;
        super::run_blocking(move || {
            let _permit = permit;
            if let Some(path) = workspace.request_recovery(&input.username)? {
                use std::io::Write;
                // Operators need the path even when informational logs are disabled.
                if let Err(error) = writeln!(
                    std::io::stderr().lock(),
                    "Conctr password recovery — private operator handoff: {}",
                    path.display()
                ) {
                    tracing::warn!(error.kind = ?error.kind(), "auth.recovery_handoff.notice_failed");
                }
            }
            Ok::<_, AuthError>(())
        })
        .await
        .map_err(|_| AuthError::Unavailable)??;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(super) fn router() -> axum::Router<Installation> {
    use axum::routing::post;
    axum::Router::new()
        .route("/login", post(login))
        .route("/forgot-password", post(forgot_password))
        .route("/first-password", post(first_password))
        .route("/session", post(current))
        .route("/session/renew", post(renew))
        .route("/logout", post(logout))
}

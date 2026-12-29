//! Mountable management API. All routes run the same origin and correlation checks.
mod credentials;
mod installation;
mod problem;
mod request;
mod sessions;
mod system;
mod throttle;
mod workspaces;
use std::sync::Arc;

use axum::{
    Router,
    extract::{MatchedPath, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use installation::ConctrState;
use problem::{Kind, Problem};
use tracing::Instrument;

/// Build an unconfigured management router for contract checks without a database.
/// Requests that require workspace storage return service unavailable.
pub fn router() -> Router {
    routes(ConctrState::default())
}

/// Prepare the workspace and mount management endpoints under the shared API prefix.
///
/// # Errors
///
/// Returns a startup error when workspace storage or accounts cannot be prepared.
#[tracing::instrument(skip_all, level = "debug")]
pub fn initialize(settings: &conctr_config::WorkspaceConfig) -> Result<Router, String> {
    Ok(routes(ConctrState::open(settings)?))
}

fn routes(workspace: ConctrState) -> Router {
    let protected = Router::new()
        .nest("/system", system::router())
        .nest("/workspaces", workspaces::router())
        .nest("/directory", workspaces::directory_router())
        .route_layer(middleware::from_fn_with_state(
            workspace.clone(),
            require_session,
        ));

    let routes = Router::new()
        .nest("/auth", sessions::router())
        .merge(protected)
        .fallback(|| async { Problem::new(Kind::Missing, "Unknown API endpoint.") })
        .layer(middleware::from_fn_with_state(
            workspace.clone(),
            handle_request,
        ))
        .with_state(workspace);

    Router::new().nest(&crate::api_path(""), routes)
}

async fn handle_request(
    State(workspace): State<ConctrState>,
    req: Request,
    next: Next,
) -> Response {
    let id = req
        .headers()
        .get("x-request-id")
        .filter(|v| {
            !v.is_empty()
                && v.len() <= 128
                && v.as_bytes()
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(b))
        })
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_str(&uuid::Uuid::new_v4().to_string()).unwrap());

    // Log start of the request
    let started = std::time::Instant::now();
    let route = req.extensions().get::<MatchedPath>().cloned();
    let method = req.method().clone();
    let span = tracing::info_span!("management_request",
        request_id = id.to_str().unwrap_or_default(),
        http.request.method = %method,
        http.route = route.as_ref().map_or("unmatched", MatchedPath::as_str),
        http.response.status_code = tracing::field::Empty,
        duration_ms = tracing::field::Empty,
    );

    let mut response = async move {
        let mut response = if request::allowed(req.headers(), workspace.public_origin.as_deref()) {
            // If request is allowed then process the request
            next.run(req).await
        } else {
            Problem::new(Kind::Origin, "Request origin denied.").into_response()
        };

        // Normalize framework rejections without exposing parser diagnostics.
        // This if statement executes for problem requests which do not have content-type
        // application/problem+json
        if (response.status().is_client_error() || response.status().is_server_error())
            && !response
                .headers()
                .get(header::CONTENT_TYPE)
                .is_some_and(|v| v == "application/problem+json")
        {
            let kind = match response.status() {
                StatusCode::METHOD_NOT_ALLOWED => Kind::Method,
                StatusCode::PAYLOAD_TOO_LARGE => Kind::TooLarge,
                StatusCode::UNSUPPORTED_MEDIA_TYPE => Kind::MediaType,
                s if s.is_client_error() => Kind::BadRequest,
                _ => Kind::Internal,
            };
            let allow = response.headers().get(header::ALLOW).cloned();
            response =
                Problem::new(kind, "The server could not process this request.").into_response();
            if let Some(allow) = allow {
                response.headers_mut().insert(header::ALLOW, allow);
            }
        }

        response
    }
    .instrument(span.clone())
    .await;

    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    let status = response.status().as_u16();
    let duration_ms = (started.elapsed().as_secs_f64() * 1_000_000.0).round() / 1_000.0;
    span.record("http.response.status_code", status);
    span.record("duration_ms", duration_ms);

    // The summary carries its own fields for log formatters.
    let request_id = id.to_str().unwrap_or_default();
    let route = route.as_ref().map_or("unmatched", MatchedPath::as_str);

    if response.status().is_server_error() {
        tracing::error!(request_id, http.request.method = %method, http.route = route,
            http.response.status_code = status, duration_ms, "management.request.failed");
    } else if response.status().is_client_error() {
        tracing::warn!(request_id, http.request.method = %method, http.route = route,
            http.response.status_code = status, duration_ms, "management.request.rejected");
    } else {
        tracing::info!(request_id, http.request.method = %method, http.route = route,
            http.response.status_code = status, duration_ms, "management.request.completed");
    }
    response.headers_mut().insert("x-request-id", id);

    response
}

// Authentication middleware - adds principal extension
async fn require_session(
    State(workspace): State<ConctrState>,
    mut req: Request,
    next: Next,
) -> Result<Response, Problem> {
    let principal = sessions::principal(&workspace, req.headers()).await?;
    req.extensions_mut().insert(Arc::new(principal)); // save it for the handler
    Ok(next.run(req).await)
}

// Password hashing and file operations run off the async executor. Carry the
// request span across the thread boundary so their events share its request ID.
fn run_blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> tokio::task::JoinHandle<T> {
    let span = tracing::Span::current();
    tokio::task::spawn_blocking(move || span.in_scope(work))
}

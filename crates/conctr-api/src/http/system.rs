use super::{Problem, installation::Installation, sessions::principal};
use crate::{response::ApiResponse, system::SystemDetails};
use axum::{Json, Router, extract::State, http::HeaderMap, routing::get};

pub(super) fn router() -> Router<Installation> {
    Router::new().route("/details", get(details))
}

async fn details(
    State(workspace): State<Installation>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<SystemDetails>>, Problem> {
    principal(&workspace, &headers).await?;
    Ok(Json(ApiResponse::new(SystemDetails {
        version: env!("CARGO_PKG_VERSION").into(),
        os: std::env::consts::OS.into(),
        architecture: std::env::consts::ARCH.into(),
    })))
}

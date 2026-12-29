use super::{Problem, installation::ConctrState};
use crate::{response::ApiResponse, system::SystemDetails};
use axum::{Json, Router, routing::get};

pub(super) fn router() -> Router<ConctrState> {
    Router::new().route("/details", get(details))
}

async fn details() -> Result<Json<ApiResponse<SystemDetails>>, Problem> {
    Ok(Json(ApiResponse::new(SystemDetails {
        version: env!("CARGO_PKG_VERSION").into(),
        os: std::env::consts::OS.into(),
        architecture: std::env::consts::ARCH.into(),
    })))
}

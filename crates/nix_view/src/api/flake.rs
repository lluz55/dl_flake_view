use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};

use crate::state::AppState;

pub async fn handler(State(state): State<AppState>) -> impl IntoResponse {
    match state.flake_cache.get().await {
        Ok(info) => Json(info).into_response(),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("nix unavailable: {e}"),
        )
            .into_response(),
    }
}

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};

use crate::{state::AppState, systemd};

pub async fn handler(State(state): State<AppState>) -> impl IntoResponse {
    let result = match &state.systemd_conn {
        Some(conn) => systemd::list_services(conn).await,
        None => systemd::list_services_fallback().await,
    };
    match result {
        Ok(services) => Json(services).into_response(),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("systemd unavailable: {e}"),
        )
            .into_response(),
    }
}

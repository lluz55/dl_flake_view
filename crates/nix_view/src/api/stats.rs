use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};

use crate::{models::ServiceStats, state::AppState, systemd};

pub async fn handler(State(state): State<AppState>) -> impl IntoResponse {
    let result = match &state.systemd_conn {
        Some(conn) => systemd::list_services(conn).await,
        None => systemd::list_services_fallback().await,
    };

    match result {
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("systemd unavailable: {e}"),
        )
            .into_response(),
        Ok(svcs) => {
            let active = svcs.iter().filter(|s| s.active_state == "active").count();
            let failed = svcs.iter().filter(|s| s.active_state == "failed").count();
            let inactive = svcs.iter().filter(|s| s.active_state == "inactive").count();
            Json(ServiceStats {
                active,
                failed,
                inactive,
                total: svcs.len(),
            })
            .into_response()
        }
    }
}

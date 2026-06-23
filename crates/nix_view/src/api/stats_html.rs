use axum::{extract::State, response::Html};

use crate::{state::AppState, systemd};

pub async fn handler(State(state): State<AppState>) -> Html<String> {
    let result = match &state.systemd_conn {
        Some(conn) => systemd::list_services(conn).await,
        None => systemd::list_services_fallback().await,
    };

    match result {
        Err(_) => Html(String::new()),
        Ok(svcs) => {
            let active = svcs.iter().filter(|s| s.active_state == "active").count();
            let failed = svcs.iter().filter(|s| s.active_state == "failed").count();
            let inactive = svcs.iter().filter(|s| s.active_state == "inactive").count();
            let html = format!(
                "<span class='badge badge-active'>● {active} active</span>\
<span class='badge badge-failed'>✗ {failed} failed</span>\
<span class='badge badge-inactive'>○ {inactive} inactive</span>"
            );
            Html(html)
        }
    }
}

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::{Html, IntoResponse},
};
use serde::Deserialize;

use crate::systemd;

#[derive(Deserialize)]
pub struct DetailParams {
    only_content: Option<bool>,
}

pub async fn handler(
    Path(name): Path<String>,
    Query(params): Query<DetailParams>,
) -> impl IntoResponse {
    match systemd::get_service_detail(&name).await {
        Err(e) => (
            StatusCode::OK,
            Html(format!(
                "<div class='error-container'><p class='error-msg'>Failed to load service info: {e}</p></div>"
            )),
        )
            .into_response(),
        Ok(d) => {
            let badge_class = match d.active_state.as_str() {
                "active" => "badge-active",
                "failed" => "badge-failed",
                "activating" | "deactivating" => "badge-pending",
                _ => "badge-inactive",
            };
            
            let only_content = params.only_content.unwrap_or(false);
            let info_content = render_info_tab(&d, badge_class);
            
            if only_content {
                Html(info_content).into_response()
            } else {
                let shell = render_sidebar_shell(&d.name, &d.description, "info", &info_content);
                Html(shell).into_response()
            }
        }
    }
}

fn render_info_tab(d: &crate::models::ServiceDetail, bc: &str) -> String {
    let pid_row = d.main_pid
        .map(|p| format!("<dt>PID</dt><dd><code>{p}</code></dd>"))
        .unwrap_or_default();
    let user_row = d.user
        .as_deref()
        .map(|u| format!("<dt>User</dt><dd><code>{}</code></dd>", esc(u)))
        .unwrap_or_default();
    let started_row = d.started_at
        .as_deref()
        .map(|s| format!("<dt>Started</dt><dd>{}</dd>", esc(s)))
        .unwrap_or_default();
    let exec_row = d.exec_start
        .as_deref()
        .map(|e| format!("<dt>ExecStart</dt><dd><code>{}</code></dd>", esc(e)))
        .unwrap_or_default();

    format!(
        "<dl class='detail-dl'>\
<dt>State</dt><dd><span class='badge {bc}'>{state} ({sub})</span></dd>\
<dt>Load</dt><dd>{load}</dd>\
{pid_row}\
{user_row}\
{started_row}\
<dt>Restarts</dt><dd>{restarts}</dd>\
{exec_row}\
</dl>",
        bc = bc,
        state = esc(&d.active_state),
        sub = esc(&d.sub_state),
        load = esc(&d.load_state),
        pid_row = pid_row,
        user_row = user_row,
        started_row = started_row,
        restarts = d.n_restarts,
        exec_row = exec_row,
    )
}

pub fn render_sidebar_shell(name: &str, description: &str, active_tab: &str, tab_content: &str) -> String {
    let info_active = if active_tab == "info" { "active" } else { "" };
    let logs_active = if active_tab == "logs" { "active" } else { "" };
    
    let desc_html = if description.is_empty() {
        "".to_string()
    } else {
        format!("<p class='service-sidebar-desc'>{}</p>", esc(description))
    };

    format!(
        "<div class='service-sidebar-layout'>\
<div class='service-sidebar-header'>\
<h3 class='service-sidebar-title'>{name}</h3>\
{desc_html}\
</div>\
<div class='service-sidebar-tabs tab-bar'>\
<button class='tab-btn {info_active}' \
  hx-get='/api/services/{name_raw}?only_content=true' \
  hx-target='#service-tab-content' \
  hx-swap='innerHTML'>Info</button>\
<button class='tab-btn {logs_active}' \
  hx-get='/api/services/{name_raw}/logs?only_content=true&lines=50' \
  hx-target='#service-tab-content' \
  hx-swap='innerHTML'>Logs</button>\
</div>\
<div id='service-tab-content' class='service-tab-body'>\
{tab_content}\
</div>\
</div>",
        name = esc(name),
        name_raw = name,
        desc_html = desc_html,
        info_active = info_active,
        logs_active = logs_active,
        tab_content = tab_content,
    )
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

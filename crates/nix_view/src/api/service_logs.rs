use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::{Html, IntoResponse},
};
use serde::Deserialize;

use crate::systemd;
use crate::api::service_detail::{render_sidebar_shell, esc};

#[derive(Deserialize)]
pub struct Params {
    #[serde(default = "default_lines")]
    lines: u32,
    only_content: Option<bool>,
}

fn default_lines() -> u32 {
    50
}

pub async fn handler(Path(name): Path<String>, Query(q): Query<Params>) -> impl IntoResponse {
    let lines = q.lines.clamp(1, 500);
    let only_content = q.only_content.unwrap_or(false);

    match systemd::get_service_logs(&name, lines).await {
        Err(e) => {
            let error_content = format!(
                "<div class='error-container'><p class='error-msg'>Failed to load logs: {e}</p></div>"
            );
            if only_content {
                (StatusCode::OK, Html(error_content)).into_response()
            } else {
                let description = match systemd::get_service_detail(&name).await {
                    Ok(d) => d.description,
                    Err(_) => String::new(),
                };
                let shell = render_sidebar_shell(&name, &description, "logs", &error_content);
                (StatusCode::OK, Html(shell)).into_response()
            }
        }
        Ok(log_lines) => {
            let logs_content = render_logs_tab(&name, &log_lines, lines);
            if only_content {
                Html(logs_content).into_response()
            } else {
                let description = match systemd::get_service_detail(&name).await {
                    Ok(d) => d.description,
                    Err(_) => String::new(),
                };
                let shell = render_sidebar_shell(&name, &description, "logs", &logs_content);
                Html(shell).into_response()
            }
        }
    }
}

fn render_logs_tab(name: &str, log_lines: &[String], lines: u32) -> String {
    let select_50 = if lines == 50 { "selected" } else { "" };
    let select_100 = if lines == 100 { "selected" } else { "" };
    let select_200 = if lines == 200 { "selected" } else { "" };
    let select_500 = if lines == 500 { "selected" } else { "" };

    let logs_output = if log_lines.is_empty() {
        "<p class='text-muted'>No log entries found.</p>".to_owned()
    } else {
        let mut out = String::from("<pre class='log-output'>");
        for line in log_lines {
            out.push_str(&esc(line));
            out.push('\n');
        }
        out.push_str("</pre>");
        out
    };

    format!(
        "<div class='logs-toolbar'>\
<div class='lines-select'>\
<label>Lines: \
<select name='lines' \
        hx-get='/api/services/{name_raw}/logs?only_content=true' \
        hx-target='#service-tab-content' \
        hx-swap='innerHTML' \
        hx-trigger='change'>\
<option value='50' {s50}>50</option>\
<option value='100' {s100}>100</option>\
<option value='200' {s200}>200</option>\
<option value='500' {s500}>500</option>\
</select>\
</label>\
</div>\
<button class='btn-refresh' \
        hx-get='/api/services/{name_raw}/logs?only_content=true&lines={lines}' \
        hx-target='#service-tab-content' \
        hx-swap='innerHTML'>Refresh</button>\
</div>\
{logs_output}",
        name_raw = name,
        s50 = select_50,
        s100 = select_100,
        s200 = select_200,
        s500 = select_500,
        lines = lines,
        logs_output = logs_output,
    )
}

use axum::{
    extract::{Query, State},
    response::Html,
};
use serde::Deserialize;

use crate::{state::AppState, systemd};

#[derive(Deserialize)]
pub struct Params {
    inactive: Option<String>,
    state: Option<String>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub async fn handler(State(state): State<AppState>, Query(q): Query<Params>) -> Html<String> {
    let show_inactive = q.inactive.is_some();
    let state_filter = q.state.as_deref().unwrap_or("").to_owned();

    let result = match &state.systemd_conn {
        Some(conn) => systemd::list_services(conn).await,
        None => systemd::list_services_fallback().await,
    };

    match result {
        Err(e) => Html(format!(
            "<tr><td colspan='5' class='error'>Error: {e}</td></tr>"
        )),
        Ok(mut svcs) => {
            if !show_inactive && state_filter.is_empty() {
                svcs.retain(|s| s.active_state != "inactive");
            }
            if !state_filter.is_empty() {
                svcs.retain(|s| s.active_state == state_filter);
            }
            svcs.sort_by(|a, b| a.name.cmp(&b.name));

            if svcs.is_empty() {
                return Html(
                    "<tr><td colspan='5' class='text-muted'>No services found.</td></tr>"
                        .to_string(),
                );
            }

            let rows: String = svcs
                .iter()
                .map(|s| {
                    let (badge_class, dot) = match s.active_state.as_str() {
                        "active" => ("badge-active", "●"),
                        "failed" => ("badge-failed", "✗"),
                        "activating" | "deactivating" => ("badge-pending", "◌"),
                        _ => ("badge-inactive", "○"),
                    };
                    let name_esc = esc(&s.name);
                    format!(
                        "<tr class='svc-row' data-name='{name_lower}'>\
<td class='svc-name'>{name}</td>\
<td><span class='badge {bc}'>{dot} {state}</span></td>\
<td>{sub}</td>\
<td class='svc-desc'>{desc}</td>\
<td class='svc-actions'>\
<button class='btn-detail' \
  hx-get='/api/services/{name_raw}/logs' \
  hx-target='#sidebar-content' \
  hx-swap='innerHTML' \
  onclick='openSidebar(\"{name}\")'>logs</button>\
<button class='btn-detail' \
  hx-get='/api/services/{name_raw}' \
  hx-target='#sidebar-content' \
  hx-swap='innerHTML' \
  onclick='openSidebar(\"{name}\")'>info</button>\
</td>\
</tr>",
                        name_lower = s.name.to_lowercase(),
                        name = name_esc,
                        name_raw = name_esc,
                        bc = badge_class,
                        dot = dot,
                        state = esc(&s.active_state),
                        sub = esc(&s.sub_state),
                        desc = esc(&s.description),
                    )
                })
                .collect();

            Html(rows)
        }
    }
}

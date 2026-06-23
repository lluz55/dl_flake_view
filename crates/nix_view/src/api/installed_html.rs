use axum::response::Html;

use crate::installed;

pub async fn handler() -> Html<String> {
    let pkgs = installed::list_installed().await;

    if pkgs.is_empty() {
        return Html(
            "<p class='text-muted'>No packages found (is /run/current-system available?)</p>"
                .to_owned(),
        );
    }

    let count = pkgs.len();
    let items: String = pkgs
        .iter()
        .map(|p| {
            let ver = p
                .version
                .as_deref()
                .map(|v| format!("<span class='pkg-ver'>{}</span>", esc(v)))
                .unwrap_or_default();
            format!(
                "<span class='pkg-pill' data-name='{name_lower}'>\
<span class='pkg-name'>{name}</span>{ver}\
</span>",
                name = esc(&p.name),
                name_lower = esc(&p.name.to_lowercase()),
                ver = ver,
            )
        })
        .collect();

    Html(format!(
        "<div class='pkg-toolbar'>\
<input type='search' class='pkg-search' placeholder='filter packages…' \
oninput='filterPkgs(this)' autocomplete='off'>\
<span class='text-muted pkg-count' id='pkg-count'>{count} packages</span>\
</div>\
<div class='pkg-grid' id='pkg-grid'>{items}</div>",
    ))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

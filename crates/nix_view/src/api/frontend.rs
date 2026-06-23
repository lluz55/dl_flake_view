use axum::{
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
};

const INDEX_HTML: &str = include_str!("../../../../frontend/index.html");
const ALTERNATIVE_HTML: &str = include_str!("../../../../frontend/alternative.html");
const STYLE_CSS: &str = include_str!("../../../../frontend/style.css");
const ALTERNATIVE_CSS: &str = include_str!("../../../../frontend/alternative.css");
const HTMX_JS: &[u8] = include_bytes!("../../../../frontend/htmx.min.js");

pub async fn serve_index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

pub async fn serve_alternative() -> Html<&'static str> {
    Html(ALTERNATIVE_HTML)
}

pub async fn serve_css() -> impl IntoResponse {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .body(axum::body::Body::from(STYLE_CSS))
        .unwrap()
}

pub async fn serve_alternative_css() -> impl IntoResponse {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .body(axum::body::Body::from(ALTERNATIVE_CSS))
        .unwrap()
}

pub async fn serve_htmx() -> impl IntoResponse {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/javascript")
        .body(axum::body::Body::from(HTMX_JS))
        .unwrap()
}

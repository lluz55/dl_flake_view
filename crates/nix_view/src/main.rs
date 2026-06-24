mod api;
mod installed;
mod models;
mod nix;
mod state;
mod systemd;

use axum::{routing::get, Router};
use std::{net::SocketAddr, path::Path};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use state::AppState;

fn normalize_flake_path(raw: String) -> String {
    let path = raw.trim().to_owned();
    if Path::new(&path).exists() {
        return path;
    }

    let trimmed = path
        .trim_end_matches(|c| matches!(c, ']' | ')' | '}' | ',' | ';'))
        .to_owned();
    if trimmed != path && Path::new(&trimmed).exists() {
        tracing::warn!("Normalized flake path from '{path}' to '{trimmed}'");
        return trimmed;
    }

    path
}

fn parse_args() -> (u16, String) {
    let mut port: u16 = std::env::var("NIX_VIEW_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8177);
    let mut flake = std::env::var("NIX_VIEW_FLAKE").unwrap_or_else(|_| ".".to_string());

    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" | "-p" => {
                if let Some(v) = args.get(i + 1) {
                    if let Ok(p) = v.parse() {
                        port = p;
                    }
                    i += 1;
                }
            }
            "--flake" | "-f" => {
                if let Some(v) = args.get(i + 1) {
                    flake = v.clone();
                    i += 1;
                }
            }
            arg if arg.starts_with("--port=") => {
                if let Ok(p) = arg.trim_start_matches("--port=").parse() {
                    port = p;
                }
            }
            arg if arg.starts_with("--flake=") => {
                flake = arg.trim_start_matches("--flake=").to_owned();
            }
            "--help" | "-h" => {
                eprintln!("nix_view — NixOS services web dashboard");
                eprintln!();
                eprintln!("Usage: nix_view [OPTIONS]");
                eprintln!();
                eprintln!("Options:");
                eprintln!(
                    "  -p, --port <PORT>    Port to listen on [env: NIX_VIEW_PORT] [default: 8177]"
                );
                eprintln!("  -f, --flake <PATH>   Flake directory to introspect [env: NIX_VIEW_FLAKE] [default: .]");
                eprintln!("  -h, --help           Print this help");
                std::process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }
    (port, normalize_flake_path(flake))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "nix_view=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let (port, flake_path) = parse_args();

    let systemd_conn = match zbus::Connection::system().await {
        Ok(conn) => {
            tracing::info!("Connected to system D-Bus");
            Some(conn)
        }
        Err(e) => {
            tracing::warn!("D-Bus unavailable, using systemctl fallback: {e}");
            None
        }
    };

    let state = AppState {
        systemd_conn,
        flake_cache: nix::FlakeCache::new(flake_path),
    };

    let app = Router::new()
        .route("/", get(api::frontend::serve_index))
        .route("/alternative", get(api::frontend::serve_alternative))
        .route("/style.css", get(api::frontend::serve_css))
        .route(
            "/alternative.css",
            get(api::frontend::serve_alternative_css),
        )
        .route("/htmx.min.js", get(api::frontend::serve_htmx))
        .route("/api/health", get(api::health::handler))
        .route("/api/host", get(api::host::handler))
        .route("/api/services", get(api::services::handler))
        .route("/api/services/html", get(api::services_html::handler))
        .route("/api/services/{name}", get(api::service_detail::handler))
        .route("/api/services/{name}/logs", get(api::service_logs::handler))
        .route("/api/stats", get(api::stats::handler))
        .route("/api/stats/html", get(api::stats_html::handler))
        .route("/api/flake", get(api::flake::handler))
        .route("/api/flake/html", get(api::flake_html::handler))
        .route("/api/installed/html", get(api::installed_html::handler))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    tracing::info!("nix_view listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::normalize_flake_path;

    #[test]
    fn keeps_existing_path() {
        assert_eq!(normalize_flake_path(".".to_string()), ".");
    }

    #[test]
    fn repairs_trailing_delimiter_when_candidate_exists() {
        assert_eq!(normalize_flake_path("./]".to_string()), "./");
    }

    #[test]
    fn keeps_invalid_path_for_clear_nix_error() {
        assert_eq!(
            normalize_flake_path("/definitely/missing/path]".to_string()),
            "/definitely/missing/path]"
        );
    }
}

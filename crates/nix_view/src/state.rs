use std::sync::Arc;

use crate::nix::FlakeCache;

#[derive(Clone)]
pub struct AppState {
    pub systemd_conn: Option<zbus::Connection>,
    pub flake_cache: Arc<FlakeCache>,
}

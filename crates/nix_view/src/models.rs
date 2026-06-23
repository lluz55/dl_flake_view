use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServiceInfo {
    pub name: String,
    pub description: String,
    pub load_state: String,
    pub active_state: String,
    pub sub_state: String,
    pub unit_file_state: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServiceDetail {
    pub name: String,
    pub description: String,
    pub active_state: String,
    pub sub_state: String,
    pub load_state: String,
    pub main_pid: Option<u32>,
    pub user: Option<String>,
    pub started_at: Option<String>,
    pub n_restarts: u32,
    pub exec_start: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InputInfo {
    pub name: String,
    pub url: String,
    pub rev: Option<String>,
    pub nar_hash: Option<String>,
    pub last_modified: Option<DateTime<Utc>>,
    pub input_type: Option<String>,
    pub follows: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct NixosConfigDetail {
    pub name: String,
    pub hostname: Option<String>,
    pub state_version: Option<String>,
    pub system: Option<String>,
    pub label: Option<String>,
    pub packages: Vec<String>,
    pub env_vars: BTreeMap<String, String>,
    pub session_vars: BTreeMap<String, String>,
    pub enabled_services: Vec<String>,
    pub users: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstalledPackage {
    pub name: String,
    pub version: Option<String>,
    pub store_path: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct HomeConfigDetail {
    pub name: String,
    pub username: Option<String>,
    pub home_directory: Option<String>,
    pub state_version: Option<String>,
    pub packages: Vec<String>,
    pub session_vars: BTreeMap<String, String>,
    pub enabled_programs: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FlakeInfo {
    pub path: String,
    pub description: Option<String>,
    pub revision: Option<String>,
    pub rev_count: Option<u64>,
    pub last_modified: Option<DateTime<Utc>>,
    pub inputs: Vec<InputInfo>,
    pub nixos_configurations: Vec<String>,
    pub packages: Vec<String>,
    pub dev_shells: Vec<String>,
    pub nixos_modules: Vec<String>,
    pub checks: Vec<String>,
    pub apps: Vec<String>,
    pub overlays: Vec<String>,
    pub templates: Vec<String>,
    pub home_configurations: Vec<String>,
    pub home_modules: Vec<String>,
    pub darwin_configurations: Vec<String>,
    pub nixos_config_details: Vec<NixosConfigDetail>,
    pub home_config_details: Vec<HomeConfigDetail>,
    pub cached_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServiceStats {
    pub active: usize,
    pub failed: usize,
    pub inactive: usize,
    pub total: usize,
}

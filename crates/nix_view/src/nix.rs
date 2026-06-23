use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;

use crate::models::{FlakeInfo, HomeConfigDetail, InputInfo, NixosConfigDetail};

const CACHE_TTL: Duration = Duration::from_secs(300);
const NIX_TIMEOUT: Duration = Duration::from_secs(30);
// Deep eval of all configs at once — covers systemPackages, env vars, services
const DEEP_EVAL_TIMEOUT: Duration = Duration::from_secs(120);

// Single --apply expression that extracts all NixOS config details in one nix eval call.
// Uses builtins.tryEval liberally so one failing attribute never aborts the whole result.
const NIXOS_APPLY: &str = r#"
configs:
  let
    pkgNames = pkgs:
      let items = if builtins.isList pkgs then pkgs else [];
      in builtins.filter (x: x != null)
         (map (p: if builtins.isAttrs p then (p.pname or (p.name or null)) else null) items);
    safe  = e: let r = builtins.tryEval e; in if r.success then r.value else null;
    safeL = e: let r = builtins.tryEval e; in if r.success then r.value else [];
    safeM = e: let r = builtins.tryEval e; in if r.success then r.value else {};
    toStr = attrs: builtins.mapAttrs (_: v: builtins.toString v) attrs;
  in
  builtins.mapAttrs (_: cfg: {
    hostname        = safe  (cfg.config.networking.hostName or null);
    stateVersion    = safe  (cfg.config.system.stateVersion or null);
    system          = safe  (cfg.config.nixpkgs.hostPlatform.system or null);
    label           = safe  (cfg.config.system.nixos.label or null);
    systemPackages  = safeL (pkgNames (cfg.config.environment.systemPackages or []));
    envVars         = safeM (toStr (cfg.config.environment.variables or {}));
    sessionVars     = safeM (toStr (cfg.config.environment.sessionVariables or {}));
    users           = safeL (builtins.attrNames (cfg.config.users.users or {}));
    enabledServices = safeL (builtins.attrNames (cfg.config.systemd.services or {}));
  }) configs
"#;

// Single --apply expression for homeConfigurations.
const HOME_APPLY: &str = r#"
configs:
  let
    pkgNames = pkgs:
      let items = if builtins.isList pkgs then pkgs else [];
      in builtins.filter (x: x != null)
         (map (p: if builtins.isAttrs p then (p.pname or (p.name or null)) else null) items);
    safe  = e: let r = builtins.tryEval e; in if r.success then r.value else null;
    safeL = e: let r = builtins.tryEval e; in if r.success then r.value else [];
    safeM = e: let r = builtins.tryEval e; in if r.success then r.value else {};
    toStr = attrs: builtins.mapAttrs (_: v: builtins.toString v) attrs;
  in
  builtins.mapAttrs (_: cfg: {
    username        = safe  (cfg.config.home.username or null);
    homeDir         = safe  (cfg.config.home.homeDirectory or null);
    stateVersion    = safe  (cfg.config.home.stateVersion or null);
    packages        = safeL (pkgNames (cfg.config.home.packages or []));
    sessionVars     = safeM (toStr (cfg.config.home.sessionVariables or {}));
    enabledPrograms = safeL (
      builtins.attrNames (
        builtins.filterAttrs (_: v: builtins.isAttrs v && (v.enable or false))
        (cfg.config.programs or {})
      )
    );
  }) configs
"#;

struct CachedFlake {
    info: FlakeInfo,
    fetched_at: Instant,
}

pub struct FlakeCache {
    data: RwLock<Option<CachedFlake>>,
    flake_path: String,
}

impl FlakeCache {
    pub fn new(flake_path: String) -> Arc<Self> {
        Arc::new(Self {
            data: RwLock::new(None),
            flake_path,
        })
    }

    pub async fn get(self: &Arc<Self>) -> Result<FlakeInfo> {
        {
            let guard = self.data.read().await;
            if let Some(cached) = guard.as_ref() {
                if cached.fetched_at.elapsed() < CACHE_TTL {
                    return Ok(cached.info.clone());
                }
            }
        }

        let info = self.fetch().await?;
        let mut guard = self.data.write().await;
        *guard = Some(CachedFlake {
            info: info.clone(),
            fetched_at: Instant::now(),
        });
        Ok(info)
    }

    async fn fetch(&self) -> Result<FlakeInfo> {
        let path = &self.flake_path;

        let show_args = [
            "flake",
            "show",
            "--json",
            "--no-write-lock-file",
            path.as_str(),
        ];
        let meta_args = [
            "flake",
            "metadata",
            "--json",
            "--no-write-lock-file",
            path.as_str(),
        ];
        let (show_result, meta_result) = tokio::join!(run_nix(&show_args), run_nix(&meta_args));

        let show: Value = show_result?;
        let meta: Option<Value> = meta_result.ok();

        let mut info = parse_flake_info(show, meta, path.clone());

        // Two comprehensive evals — one per config type — replace the N individual calls
        let nixos_attr = format!("{path}#nixosConfigurations");
        let home_attr = format!("{path}#homeConfigurations");

        let (nixos_details, home_details) = tokio::join!(
            fetch_nixos_details(&nixos_attr, &info.nixos_configurations),
            fetch_home_details(&home_attr, &info.home_configurations),
        );
        info.nixos_config_details = nixos_details;
        info.home_config_details = home_details;

        Ok(info)
    }
}

async fn run_nix(args: &[&str]) -> Result<Value> {
    let output = tokio::time::timeout(
        NIX_TIMEOUT,
        tokio::process::Command::new("nix").args(args).output(),
    )
    .await
    .context("nix command timed out after 30s")?
    .context("Failed to spawn nix — is it in PATH?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("nix {} failed: {stderr}", args[..2].join(" "));
    }

    serde_json::from_slice(&output.stdout).context("Failed to parse nix JSON output")
}

async fn run_eval_apply(attr: &str, apply: &str) -> Option<Value> {
    let result = tokio::time::timeout(
        DEEP_EVAL_TIMEOUT,
        tokio::process::Command::new("nix")
            .args([
                "eval",
                "--json",
                "--no-write-lock-file",
                "--apply",
                apply,
                attr,
            ])
            .output(),
    )
    .await;

    let output = result.ok()?.ok()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        tracing::warn!("nix eval --apply failed for {attr}: {stderr}");
        return None;
    }

    serde_json::from_slice(&output.stdout).ok()
}

async fn fetch_nixos_details(attr: &str, names: &[String]) -> Vec<NixosConfigDetail> {
    if names.is_empty() {
        return vec![];
    }

    let Some(Value::Object(map)) = run_eval_apply(attr, NIXOS_APPLY).await else {
        // Eval failed — return stubs so at least names are visible
        return names
            .iter()
            .map(|n| NixosConfigDetail {
                name: n.clone(),
                ..Default::default()
            })
            .collect();
    };

    let mut details: Vec<NixosConfigDetail> = map
        .into_iter()
        .map(|(name, v)| NixosConfigDetail {
            name,
            hostname: v["hostname"].as_str().map(str::to_owned),
            state_version: v["stateVersion"].as_str().map(str::to_owned),
            system: v["system"].as_str().map(str::to_owned),
            label: v["label"].as_str().map(str::to_owned),
            packages: str_vec(&v["systemPackages"]),
            env_vars: str_map(&v["envVars"]),
            session_vars: str_map(&v["sessionVars"]),
            users: str_vec(&v["users"]),
            enabled_services: str_vec(&v["enabledServices"]),
        })
        .collect();

    details.sort_by(|a, b| a.name.cmp(&b.name));
    details
}

async fn fetch_home_details(attr: &str, names: &[String]) -> Vec<HomeConfigDetail> {
    if names.is_empty() {
        return vec![];
    }

    let Some(Value::Object(map)) = run_eval_apply(attr, HOME_APPLY).await else {
        return names
            .iter()
            .map(|n| HomeConfigDetail {
                name: n.clone(),
                ..Default::default()
            })
            .collect();
    };

    let mut details: Vec<HomeConfigDetail> = map
        .into_iter()
        .map(|(name, v)| HomeConfigDetail {
            name,
            username: v["username"].as_str().map(str::to_owned),
            home_directory: v["homeDir"].as_str().map(str::to_owned),
            state_version: v["stateVersion"].as_str().map(str::to_owned),
            packages: str_vec(&v["packages"]),
            session_vars: str_map(&v["sessionVars"]),
            enabled_programs: str_vec(&v["enabledPrograms"]),
        })
        .collect();

    details.sort_by(|a, b| a.name.cmp(&b.name));
    details
}

fn str_vec(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn str_map(v: &Value) -> BTreeMap<String, String> {
    v.as_object()
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                .collect()
        })
        .unwrap_or_default()
}

fn collect_keys(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(|x| x.as_object())
        .map(|obj| obj.keys().cloned().collect())
        .unwrap_or_default()
}

fn collect_keys_nested(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(|x| x.as_object())
        .and_then(|by_arch| by_arch.values().next())
        .and_then(|x| x.as_object())
        .map(|obj| obj.keys().cloned().collect())
        .unwrap_or_default()
}

fn parse_inputs(meta: &Value) -> Vec<InputInfo> {
    let nodes = match meta.pointer("/locks/nodes").and_then(|n| n.as_object()) {
        Some(n) => n,
        None => return vec![],
    };

    let root_inputs = meta
        .pointer("/locks/nodes/root/inputs")
        .and_then(|v| v.as_object());

    let mut inputs: Vec<InputInfo> = nodes
        .iter()
        .filter(|(name, _)| *name != "root")
        .map(|(name, node)| {
            let url = reconstruct_url(node.get("original"));
            let rev = node
                .pointer("/locked/rev")
                .and_then(|v| v.as_str())
                .map(|r| r.chars().take(7).collect());
            let nar_hash = node
                .pointer("/locked/narHash")
                .and_then(|v| v.as_str())
                .map(str::to_owned);
            let last_modified = node
                .pointer("/locked/lastModified")
                .and_then(|v| v.as_i64())
                .and_then(|ts| DateTime::from_timestamp(ts, 0));
            let input_type = node
                .pointer("/locked/type")
                .and_then(|v| v.as_str())
                .map(str::to_owned);
            let follows = root_inputs.and_then(|ri| {
                let entry = ri.get(name)?;
                let follows_val = entry.get("follows")?;
                match follows_val {
                    Value::Array(parts) => {
                        let path: Vec<&str> = parts.iter().filter_map(|v| v.as_str()).collect();
                        if path.is_empty() {
                            None
                        } else {
                            Some(path.join("/"))
                        }
                    }
                    Value::String(s) => Some(s.clone()),
                    _ => None,
                }
            });

            InputInfo {
                name: name.clone(),
                url,
                rev,
                nar_hash,
                last_modified,
                input_type,
                follows,
            }
        })
        .collect();

    inputs.sort_by(|a, b| a.name.cmp(&b.name));
    inputs
}

fn reconstruct_url(original: Option<&Value>) -> String {
    let Some(orig) = original else {
        return String::new();
    };
    let t = orig.get("type").and_then(|v| v.as_str()).unwrap_or("");
    match t {
        "github" => {
            let owner = orig.get("owner").and_then(|v| v.as_str()).unwrap_or("?");
            let repo = orig.get("repo").and_then(|v| v.as_str()).unwrap_or("?");
            let r#ref = orig.get("ref").and_then(|v| v.as_str());
            if let Some(branch) = r#ref {
                format!("github:{owner}/{repo}/{branch}")
            } else {
                format!("github:{owner}/{repo}")
            }
        }
        "gitlab" => {
            let owner = orig.get("owner").and_then(|v| v.as_str()).unwrap_or("?");
            let repo = orig.get("repo").and_then(|v| v.as_str()).unwrap_or("?");
            format!("gitlab:{owner}/{repo}")
        }
        "git" | "tarball" | "path" => orig
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or(t)
            .to_owned(),
        _ => orig
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or(t)
            .to_owned(),
    }
}

fn parse_flake_info(show: Value, meta: Option<Value>, path: String) -> FlakeInfo {
    let description = meta
        .as_ref()
        .and_then(|m| m.get("description"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let revision = meta
        .as_ref()
        .and_then(|m| m.get("revision"))
        .and_then(|v| v.as_str())
        .map(|r| r.chars().take(7).collect());

    let rev_count = meta
        .as_ref()
        .and_then(|m| m.get("revCount"))
        .and_then(|v| v.as_u64());

    let last_modified = meta
        .as_ref()
        .and_then(|m| m.get("lastModified"))
        .and_then(|v| v.as_i64())
        .and_then(|ts| DateTime::from_timestamp(ts, 0));

    let inputs = meta.as_ref().map(parse_inputs).unwrap_or_default();

    FlakeInfo {
        path,
        description,
        revision,
        rev_count,
        last_modified,
        inputs,
        nixos_configurations: collect_keys(&show, "nixosConfigurations"),
        packages: collect_keys_nested(&show, "packages"),
        dev_shells: collect_keys_nested(&show, "devShells"),
        nixos_modules: collect_keys(&show, "nixosModules"),
        checks: collect_keys_nested(&show, "checks"),
        apps: collect_keys_nested(&show, "apps"),
        overlays: collect_keys(&show, "overlays"),
        templates: collect_keys(&show, "templates"),
        home_configurations: collect_keys(&show, "homeConfigurations"),
        home_modules: collect_keys(&show, "homeModules"),
        darwin_configurations: collect_keys(&show, "darwinConfigurations"),
        nixos_config_details: vec![],
        home_config_details: vec![],
        cached_at: Utc::now(),
    }
}

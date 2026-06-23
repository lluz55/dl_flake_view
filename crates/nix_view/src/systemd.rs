use anyhow::{Context, Result};
use zbus::Connection;

use crate::models::{ServiceDetail, ServiceInfo};

#[zbus::proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1"
)]
trait SystemdManager {
    async fn list_units(
        &self,
    ) -> zbus::Result<
        Vec<(
            String,
            String,
            String,
            String,
            String,
            String,
            zbus::zvariant::OwnedObjectPath,
            u32,
            String,
            zbus::zvariant::OwnedObjectPath,
        )>,
    >;
}

pub async fn list_services(conn: &Connection) -> Result<Vec<ServiceInfo>> {
    let proxy = SystemdManagerProxy::new(conn)
        .await
        .context("Failed to create systemd D-Bus proxy")?;

    let units = proxy
        .list_units()
        .await
        .context("ListUnits D-Bus call failed")?;

    Ok(units
        .into_iter()
        .filter(|(name, ..)| name.ends_with(".service"))
        .map(
            |(name, description, load_state, active_state, sub_state, ..)| ServiceInfo {
                name,
                description,
                load_state,
                active_state,
                sub_state,
                unit_file_state: String::new(),
            },
        )
        .collect())
}

pub async fn list_services_fallback() -> Result<Vec<ServiceInfo>> {
    #[derive(serde::Deserialize)]
    struct SctlUnit {
        unit: String,
        load: String,
        active: String,
        sub: String,
        description: String,
    }

    let output = tokio::process::Command::new("systemctl")
        .args([
            "list-units",
            "--output=json",
            "--all",
            "--type=service",
            "--no-pager",
        ])
        .output()
        .await
        .context("Failed to run systemctl")?;

    anyhow::ensure!(
        output.status.success(),
        "systemctl exited with {}",
        output.status
    );

    let units: Vec<SctlUnit> =
        serde_json::from_slice(&output.stdout).context("Failed to parse systemctl JSON")?;

    Ok(units
        .into_iter()
        .map(|u| ServiceInfo {
            name: u.unit,
            description: u.description,
            load_state: u.load,
            active_state: u.active,
            sub_state: u.sub,
            unit_file_state: String::new(),
        })
        .collect())
}

pub async fn get_service_detail(name: &str) -> Result<ServiceDetail> {
    let output = tokio::process::Command::new("systemctl")
        .args([
            "show",
            name,
            "--property=MainPID,User,ActiveEnterTimestamp,NRestarts,ExecStart,ActiveState,SubState,Description,LoadState",
            "--no-pager",
        ])
        .output()
        .await
        .context("Failed to run systemctl show")?;

    anyhow::ensure!(
        output.status.success(),
        "systemctl show exited with {}",
        output.status
    );

    let text = String::from_utf8_lossy(&output.stdout);
    let mut map = std::collections::HashMap::<&str, &str>::new();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            map.insert(k, v);
        }
    }

    let main_pid = map
        .get("MainPID")
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|&p| p > 0);

    let n_restarts = map
        .get("NRestarts")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0);

    let user = map
        .get("User")
        .filter(|v| !v.is_empty())
        .map(|v| v.to_string());

    // ExecStart value: "{ path=/foo ; argv[]=/foo --arg ; ... }"
    let exec_start = map.get("ExecStart").and_then(|v| {
        v.split(';')
            .map(|s| s.trim().trim_start_matches('{').trim())
            .find(|s| s.starts_with("path="))
            .map(|s| s.trim_start_matches("path=").trim().to_owned())
    });

    // ActiveEnterTimestamp is human-readable; pass through as-is
    let started_at = map
        .get("ActiveEnterTimestamp")
        .filter(|v| !v.is_empty() && !v.trim().is_empty())
        .map(|v| v.to_string());

    Ok(ServiceDetail {
        name: name.to_owned(),
        description: map.get("Description").unwrap_or(&"").to_string(),
        active_state: map.get("ActiveState").unwrap_or(&"").to_string(),
        sub_state: map.get("SubState").unwrap_or(&"").to_string(),
        load_state: map.get("LoadState").unwrap_or(&"").to_string(),
        main_pid,
        user,
        started_at,
        n_restarts,
        exec_start,
    })
}

pub async fn get_service_logs(name: &str, lines: u32) -> Result<Vec<String>> {
    let output = tokio::process::Command::new("journalctl")
        .args([
            "--unit",
            name,
            "-n",
            &lines.to_string(),
            "--no-pager",
            "--output=short-iso",
        ])
        .output()
        .await
        .context("Failed to run journalctl")?;

    // journalctl exits 1 when no entries found — treat as empty
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().map(str::to_owned).collect())
}

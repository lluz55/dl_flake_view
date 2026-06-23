use std::time::Duration;

use crate::models::InstalledPackage;

pub async fn list_installed() -> Vec<InstalledPackage> {
    let result = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::process::Command::new("nix-store")
            .args(["--query", "--references", "/run/current-system/sw"])
            .output(),
    )
    .await;

    let output = match result {
        Ok(Ok(o)) if o.status.success() => o,
        _ => return vec![],
    };

    let mut pkgs: Vec<InstalledPackage> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(parse_store_path)
        .collect();

    pkgs.sort_by(|a, b| a.store_path.cmp(&b.store_path));
    pkgs.dedup_by(|a, b| a.store_path == b.store_path);
    pkgs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    pkgs
}

fn parse_store_path(path: &str) -> InstalledPackage {
    let store_name = path
        .trim_start_matches("/nix/store/")
        .splitn(2, '-')
        .nth(1)
        .unwrap_or(path);

    let (name, version) = split_name_version(store_name);

    InstalledPackage {
        name: name.to_owned(),
        version: version.map(str::to_owned),
        store_path: path.to_owned(),
    }
}

fn split_name_version(s: &str) -> (&str, Option<&str>) {
    // Find rightmost '-' followed by a digit — that's the version boundary
    let mut split_at = None;
    let bytes = s.as_bytes();
    for i in (1..bytes.len()).rev() {
        if bytes[i - 1] == b'-' && bytes[i].is_ascii_digit() {
            split_at = Some(i);
            break;
        }
    }
    match split_at {
        Some(i) => (&s[..i - 1], Some(&s[i..])),
        None => (s, None),
    }
}

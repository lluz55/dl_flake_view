use axum::{extract::State, response::Html};

use crate::state::AppState;

pub async fn handler(State(state): State<AppState>) -> Html<String> {
    match state.flake_cache.get().await {
        Err(e) => Html(format!("<p class='error'>Error loading flake: {e}</p>")),
        Ok(info) => {
            let desc_row = info
                .description
                .as_deref()
                .map(|d| format!("<dt>Description</dt><dd>{}</dd>", esc(d)))
                .unwrap_or_default();

            let rev_row = info
                .revision
                .as_deref()
                .map(|r| format!("<dt>Revision</dt><dd><code>{r}</code></dd>"))
                .unwrap_or_default();

            let rev_count_row = info
                .rev_count
                .map(|n| format!("<dt>Commits</dt><dd>{n}</dd>"))
                .unwrap_or_default();

            let modified_row = info
                .last_modified
                .map(|dt| {
                    format!(
                        "<dt>Modified</dt><dd>{}</dd>",
                        dt.format("%Y-%m-%d %H:%M UTC")
                    )
                })
                .unwrap_or_default();

            let inputs_html = if info.inputs.is_empty() {
                "<span class='text-muted'>—</span>".to_string()
            } else {
                let pills = info
                    .inputs
                    .iter()
                    .map(|i| {
                        let rev_str = i
                            .rev
                            .as_deref()
                            .map(|r| format!(" <span class='text-muted'>@ {r}</span>"))
                            .unwrap_or_default();
                        let type_str = i
                            .input_type
                            .as_deref()
                            .map(|t| format!(" <span class='badge badge-type'>{}</span>", esc(t)))
                            .unwrap_or_default();
                        let date_str = i
                            .last_modified
                            .map(|dt| {
                                format!(
                                    " <span class='text-muted'>· {}</span>",
                                    dt.format("%Y-%m-%d")
                                )
                            })
                            .unwrap_or_default();
                        let follows_str = i
                            .follows
                            .as_deref()
                            .map(|f| {
                                format!(
                                    " <span class='text-muted'>→ <code>{}</code></span>",
                                    esc(f)
                                )
                            })
                            .unwrap_or_default();
                        format!(
                            "<span class='input-pill'>\
<code>{name}</code> \
<span class='text-muted'>{url}</span>\
{rev_str}{type_str}{date_str}{follows_str}\
</span>",
                            name = esc(&i.name),
                            url = esc(&i.url),
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                format!(
                    "<details class='inputs-details'>\
<summary>{count} inputs</summary>\
<div class='inputs-body'>{pills}</div>\
</details>",
                    count = info.inputs.len(),
                    pills = pills
                )
            };

            // NixOS config detail cards (one per config)
            let nixos_details_html = if info.nixos_config_details.is_empty() {
                String::new()
            } else {
                let all_btn = "<button class='tab-btn active' onclick=\"switchConfigTab('all')\" id='cfg-tab-btn-all'>All</button>".to_string();
                let config_tabs: String = all_btn + &info.nixos_config_details
                    .iter()
                    .map(|d| {
                        format!(
                            "<button class='tab-btn' onclick=\"switchConfigTab('{name}')\" id='cfg-tab-btn-{name}'>\
{name}\
</button>",
                            name = esc(&d.name)
                        )
                    })
                    .collect::<String>();

                let config_panels: String = info.nixos_config_details
                    .iter()
                    .map(|d| {
                        let name_esc = esc(&d.name);
                        let label = d.label.as_deref().unwrap_or("—");

                        let mut pkgs = d.packages.clone();
                        pkgs.sort();
                        pkgs.dedup();
                        let pkg_cell = pkg_details_cell(&pkgs, "system packages", "cfg-pkg", &d.name, "packages");

                        let svc_cell = if d.enabled_services.is_empty() {
                            "<span class='text-muted'>—</span>".into()
                        } else {
                            let mut svcs = d.enabled_services.clone();
                            svcs.sort();
                            svcs.dedup();
                            pkg_details_cell(&svcs, "systemd services", "cfg-svc", &d.name, "services")
                        };

                        let users_html = if d.users.is_empty() {
                            "<span class='text-muted'>—</span>".into()
                        } else {
                            let mut users = d.users.clone();
                            users.sort();
                            users.dedup();
                            let count = users.len();
                            let pills: String = users
                                .iter()
                                .map(|u| format!("<code class='pkg-inline cfg-user'>{}</code>", esc(u)))
                                .collect::<Vec<_>>()
                                .join(" ");
                            format!(
                                "<button class='btn-detail-link' onclick=\"openConfigListSidebar('{name}', 'users', 'users')\">{count} users</button>\
<div id='list-{name}-users' style='display:none'>{pills}</div>",
                                name = name_esc,
                            )
                        };
                        let env_cell = map_details_cell(&d.env_vars, "env vars", "cfg-env", &d.name, "env");
                        let sess_cell = map_details_cell(&d.session_vars, "session vars", "cfg-sess", &d.name, "sess");
                        format!(
                            "<div class='config-panel' id='cfg-panel-{name}'>\
<div class='cfg-details-dd'>\
<table class='config-table'>\
<thead><tr>\
<th>Name</th><th>Hostname</th><th>System</th><th>State Ver.</th>\
<th>NixOS Label</th><th>Packages</th><th>Services</th>\
<th>Env Vars</th><th>Session Vars</th><th>Users</th>\
</tr></thead>\
<tbody>\
<tr>\
<td><code>{name}</code></td>\
<td>{hostname}</td>\
<td>{system}</td>\
<td>{version}</td>\
<td class='text-muted cfg-label'>{label}</td>\
<td>{pkg_cell}</td>\
<td>{svc_cell}</td>\
<td>{env_cell}</td>\
<td>{sess_cell}</td>\
<td>{users_html}</td>\
</tr>\
</tbody>\
</table>\
</div>\
</div>",
                            name     = name_esc,
                            hostname = d.hostname.as_deref().map(esc).unwrap_or_else(|| "—".into()),
                            system   = d.system.as_deref().map(esc).unwrap_or_else(|| "—".into()),
                            version  = d.state_version.as_deref().map(esc).unwrap_or_else(|| "—".into()),
                            label    = esc(label),
                            pkg_cell = pkg_cell,
                            svc_cell = svc_cell,
                            env_cell = env_cell,
                            sess_cell = sess_cell,
                            users_html = users_html,
                        )
                    })
                    .collect();

                format!(
                    "<dt>Config Details</dt><dd class='config-details-dd-wrapper'>\
<div class='config-tab-bar tab-bar'>{config_tabs}</div>\
{config_panels}\
</dd>"
                )
            };

            // Home config detail cards
            let home_details_html = if info.home_config_details.is_empty() {
                String::new()
            } else {
                let all_btn = "<button class='tab-btn active' onclick=\"switchHomeTab('all')\" id='home-tab-btn-all'>All</button>".to_string();
                let home_tabs: String = all_btn + &info.home_config_details
                    .iter()
                    .map(|d| {
                        format!(
                            "<button class='tab-btn' onclick=\"switchHomeTab('{name}')\" id='home-tab-btn-{name}'>\
{name}\
</button>",
                            name = esc(&d.name)
                        )
                    })
                    .collect::<String>();

                let home_panels: String = info
                    .home_config_details
                    .iter()
                    .map(|d| {
                        let name_esc = esc(&d.name);

                        let mut pkgs = d.packages.clone();
                        pkgs.sort();
                        pkgs.dedup();
                        let pkg_cell =
                            pkg_details_cell(&pkgs, "packages", "home-pkg", &d.name, "packages");

                        let prog_cell = if d.enabled_programs.is_empty() {
                            "<span class='text-muted'>—</span>".into()
                        } else {
                            let mut progs = d.enabled_programs.clone();
                            progs.sort();
                            progs.dedup();
                            pkg_details_cell(&progs, "programs", "home-prog", &d.name, "programs")
                        };
                        let sess_cell = map_details_cell(
                            &d.session_vars,
                            "session vars",
                            "home-sess",
                            &d.name,
                            "sess",
                        );
                        format!(
                            "<div class='home-panel' id='home-panel-{name}'>\
<div class='cfg-details-dd'>\
<table class='config-table'>\
<thead><tr>\
<th>Name</th><th>Username</th><th>Home Dir</th><th>State Ver.</th>\
<th>Packages</th><th>Programs</th><th>Session Vars</th>\
</tr></thead>\
<tbody>\
<tr>\
<td><code>{name}</code></td>\
<td>{username}</td>\
<td>{homedir}</td>\
<td>{version}</td>\
<td>{pkg_cell}</td>\
<td>{prog_cell}</td>\
<td>{sess_cell}</td>\
</tr>\
</tbody>\
</table>\
</div>\
</div>",
                            name = name_esc,
                            username = d.username.as_deref().map(esc).unwrap_or_else(|| "—".into()),
                            homedir = d
                                .home_directory
                                .as_deref()
                                .map(esc)
                                .unwrap_or_else(|| "—".into()),
                            version = d
                                .state_version
                                .as_deref()
                                .map(esc)
                                .unwrap_or_else(|| "—".into()),
                            pkg_cell = pkg_cell,
                            prog_cell = prog_cell,
                            sess_cell = sess_cell,
                        )
                    })
                    .collect();

                format!(
                    "<dt>Home Details</dt><dd class='config-details-dd-wrapper'>\
<div class='home-tab-bar tab-bar'>{home_tabs}</div>\
{home_panels}\
</dd>"
                )
            };

            // Tabbed outputs section
            let mut pkgs = info.packages.clone();
            pkgs.sort();
            pkgs.dedup();
            let mut apps = info.apps.clone();
            apps.sort();
            apps.dedup();
            let mut dev_shells = info.dev_shells.clone();
            dev_shells.sort();
            dev_shells.dedup();
            let mut checks = info.checks.clone();
            checks.sort();
            checks.dedup();
            let mut overlays = info.overlays.clone();
            overlays.sort();
            overlays.dedup();
            let mut templates = info.templates.clone();
            templates.sort();
            templates.dedup();

            let tabs = [
                ("packages", "Packages", &pkgs),
                ("apps", "Apps", &apps),
                ("devshells", "Dev Shells", &dev_shells),
                ("checks", "Checks", &checks),
                ("overlays", "Overlays", &overlays),
                ("templates", "Templates", &templates),
            ];

            let non_empty_tabs: Vec<_> = tabs.iter().filter(|(_, _, v)| !v.is_empty()).collect();

            let outputs_html = if non_empty_tabs.is_empty() {
                String::new()
            } else {
                let tab_buttons: String = non_empty_tabs
                    .iter()
                    .enumerate()
                    .map(|(i, (id, label, v))| {
                        let active = if i == 0 { " active" } else { "" };
                        format!(
                            "<button class='tab-btn{active}' \
onclick=\"switchTab('{id}')\" id='tab-btn-{id}'>\
{label} <span class='tab-count'>{n}</span>\
</button>",
                            n = v.len(),
                        )
                    })
                    .collect();

                let tab_panels: String = non_empty_tabs
                    .iter()
                    .enumerate()
                    .map(|(i, (id, _, v))| {
                        let hidden = if i == 0 { "" } else { " hidden" };
                        let items: String = v
                            .iter()
                            .map(|s| {
                                format!(
                                    "<code class='output-item' data-name='{lower}'>{name}</code>",
                                    lower = esc(&s.to_lowercase()),
                                    name = esc(s),
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(" ");
                        format!("<div class='tab-panel{hidden}' id='tab-panel-{id}'>{items}</div>")
                    })
                    .collect();

                format!(
                    "<dt>Outputs</dt><dd class='outputs-dd'>\
<div class='tab-bar'>{tab_buttons}</div>\
<div class='tab-body'>{tab_panels}</div>\
</dd>"
                )
            };

            let home_section = if info.home_configurations.is_empty()
                && home_details_html.is_empty()
                && info.home_modules.is_empty()
            {
                String::new()
            } else {
                format!(
                    "<div class='flake-home-configs'>\
                      <h3>Home Manager Configurations</h3>\
                      <div class='home-configs-list'><strong>Declared Configs:</strong> {}</div>\
                      {}\
                      <div class='home-modules-list'>\
                        <h4>Home Manager Modules</h4>\
                        <div>{}</div>\
                      </div>\
                    </div>",
                    fmt_list(&info.home_configurations),
                    home_details_html,
                    fmt_list(&info.home_modules),
                )
            };

            let darwin_section = if info.darwin_configurations.is_empty() {
                String::new()
            } else {
                format!(
                    "<div class='flake-darwin-configs'>\
                      <h3>Darwin Configurations</h3>\
                      <div>{}</div>\
                    </div>",
                    fmt_list(&info.darwin_configurations),
                )
            };

            let outputs_section = if outputs_html.is_empty() {
                String::new()
            } else {
                format!(
                    "<div class='flake-outputs'>\
                      <h3>Flake Outputs</h3>\
                      {}\
                    </div>",
                    outputs_html,
                )
            };

            Html(format!(
                "<div class='flake-structured-data'>\
                  <div class='flake-metadata'>\
                    <h3>Metadata</h3>\
                    <dl class='meta-dl'>\
                      {desc_row}\
                      <dt>Path</dt><dd><code>{path}</code></dd>\
                      {rev_row}\
                      {rev_count_row}\
                      {modified_row}\
                    </dl>\
                    <div class='flake-inputs'>\
                      <h4>Inputs</h4>\
                      <div class='inputs-dd'>{inputs_html}</div>\
                    </div>\
                  </div>\
                  \
                  <div class='flake-nixos-configs'>\
                    <h3>NixOS Configurations</h3>\
                    <div class='nixos-configs-list'><strong>Declared Configs:</strong> {configs}</div>\
                    {nixos_details_html}\
                    <div class='nixos-modules-list'>\
                      <h4>NixOS Modules</h4>\
                      <div>{modules}</div>\
                    </div>\
                  </div>\
                  \
                  {home_section}\
                  {darwin_section}\
                  {outputs_section}\
                  <div class='flake-cache-ts'>Cached at {ts} UTC</div>\
                </div>",
                path = esc(&info.path),
                configs = fmt_list(&info.nixos_configurations),
                modules = fmt_list(&info.nixos_modules),
                ts = info.cached_at.format("%H:%M:%S"),
            ))
        }
    }
}

fn map_details_cell(
    map: &std::collections::BTreeMap<String, String>,
    label: &str,
    item_class: &str,
    config_name: &str,
    type_id: &str,
) -> String {
    if map.is_empty() {
        return "<span class='text-muted'>—</span>".to_owned();
    }
    let pills: String = map
        .iter()
        .map(|(k, v)| {
            format!(
                "<span class='pkg-inline {}'><span class='env-key'>{}</span>=<span class='env-val'>{}</span></span>",
                item_class,
                esc(k),
                esc(v),
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<button class='btn-detail-link' onclick=\"openConfigListSidebar('{config_name}', '{type_id}', '{label}')\">{n} {label}</button>\
<div id='list-{config_name}-{type_id}' style='display:none'>{pills}</div>",
        n = map.len(),
    )
}

fn pkg_details_cell(
    pkgs: &[String],
    label: &str,
    item_class: &str,
    config_name: &str,
    type_id: &str,
) -> String {
    if pkgs.is_empty() {
        return "<span class='text-muted'>—</span>".to_owned();
    }
    let pills: String = pkgs
        .iter()
        .map(|p| format!("<code class='pkg-inline {}'>{}</code>", item_class, esc(p)))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<button class='btn-detail-link' onclick=\"openConfigListSidebar('{config_name}', '{type_id}', '{label}')\">{n} {label}</button>\
<div id='list-{config_name}-{type_id}' style='display:none'>{pills}</div>",
        n = pkgs.len(),
    )
}

fn fmt_list(v: &[String]) -> String {
    if v.is_empty() {
        "<span class='text-muted'>—</span>".to_string()
    } else {
        v.iter()
            .map(|s| format!("<code>{}</code>", esc(s)))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

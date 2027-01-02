use std::sync::Arc;

use anyhow::{anyhow, Result};
use eggsearch::core::config::AppConfig;
use eggsearch::fetch::browser::{parse_browser_major_version, ProfileManager};

pub(crate) const PERSISTENT_PROFILES_DISABLED_HINT: &str =
    "set [fetch.browser.persistent_profiles].enabled = true in config";

pub async fn run(cfg: &AppConfig, subcmd: &BrowserProfilesCmd) -> Result<()> {
    let bp = &cfg.fetch.browser.persistent_profiles;
    let mgr = ProfileManager::new(
        bp.profiles_dir.as_deref(),
        bp.enabled,
        bp.allowed_profiles.clone(),
    )
    .map(Arc::new)
    .map_err(|e| anyhow!("error: {e}"))?;

    match subcmd {
        BrowserProfilesCmd::List => run_list(&mgr).await,
        BrowserProfilesCmd::Inspect { name } => run_inspect(&mgr, name, cfg).await,
        BrowserProfilesCmd::Remove { name } => run_remove(&mgr, name).await,
    }
}

async fn run_list(mgr: &ProfileManager) -> Result<()> {
    if !mgr.profiles_enabled() {
        println!("persistent browser profiles are disabled");
        println!("{PERSISTENT_PROFILES_DISABLED_HINT}");
        return Ok(());
    }

    let profiles = mgr
        .list_profiles()
        .map_err(|e| anyhow!("error listing profiles: {e}"))?;

    if profiles.is_empty() {
        println!("no browser profiles found");
        println!("create one with: eggsearch browser-login <origin> --profile <name>");
        return Ok(());
    }

    println!(
        "{:<20} {:<30} {:<10} {:<20}",
        "NAME", "ORIGIN", "STATE", "LAST USED"
    );
    println!("{}", "-".repeat(80));
    for p in &profiles {
        let state = if p.browser_family.is_empty() {
            "incomplete"
        } else {
            "ready"
        };
        let last_used = p
            .last_used_at
            .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "never".to_string());
        println!(
            "{:<20} {:<30} {:<10} {:<20}",
            p.display_name, p.allowed_origin, state, last_used
        );
    }
    println!("\n{} profile(s) total", profiles.len());
    Ok(())
}

async fn run_inspect(mgr: &ProfileManager, name: &str, cfg: &AppConfig) -> Result<()> {
    if !mgr.profiles_enabled() {
        return Err(anyhow!("persistent browser profiles are disabled"));
    }

    let meta = mgr
        .resolve_by_name(name)
        .map_err(|e| anyhow!("error: {e}"))?;

    let profile_dir = mgr.profile_dir_for(&meta.id);
    let chrome_data = mgr.chrome_data_dir_for(&meta.id);

    let (dir_size, chrome_size) = {
        let profile_dir = profile_dir.clone();
        let chrome_data = chrome_data.clone();
        tokio::task::spawn_blocking(move || {
            (
                compute_dir_size(&profile_dir),
                compute_dir_size(&chrome_data),
            )
        })
        .await
        .map_err(|e| anyhow!("error computing profile sizes: {e}"))?
    };

    let lock_path = profile_dir.join(".lock");
    let lock_state = if lock_path.exists() {
        "locked"
    } else {
        "unlocked"
    };

    let current_major = inspect_browser_major(cfg);
    let compat_warning = compatibility_warning(meta.browser_major_version, current_major);

    println!("Profile: {}", meta.display_name);
    println!("  ID:               {}", meta.id);
    println!("  Allowed Origin:   {}", meta.allowed_origin);
    println!(
        "  Created:          {}",
        meta.created_at.format("%Y-%m-%d %H:%M:%S UTC")
    );
    println!(
        "  Last Used:        {}",
        meta.last_used_at
            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
            .unwrap_or_else(|| "never".to_string())
    );
    println!(
        "  Browser Family:   {}",
        if meta.browser_family.is_empty() {
            "unknown"
        } else {
            &meta.browser_family
        }
    );
    println!(
        "  Browser Version:  {}",
        meta.browser_major_version
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unknown".to_string())
    );
    println!("  Schema Version:   {}", meta.schema_version);
    println!("  Lock State:       {lock_state}");
    println!("  Profile Dir:      {}", profile_dir.display());
    println!("  Chrome Data Dir:  {}", chrome_data.display());
    println!("  Profile Size:     {}", format_bytes(dir_size));
    println!("  Chrome Data Size: {}", format_bytes(chrome_size));
    println!("  Cache Scope:      {}", meta.id);
    if let Some(warning) = compat_warning {
        println!("  Compatibility:    {warning}");
    }
    Ok(())
}

async fn run_remove(mgr: &ProfileManager, name: &str) -> Result<()> {
    if !mgr.profiles_enabled() {
        return Err(anyhow!("persistent browser profiles are disabled"));
    }

    let removed_id = mgr
        .remove_profile(name)
        .map_err(|e| anyhow!("error: {e}"))?;
    println!("profile '{name}' removed (id: {removed_id})");
    Ok(())
}

fn compute_dir_size(path: &std::path::Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    let mut total = 0u64;
    let mut pending = vec![(path.to_path_buf(), 0usize)];
    while let Some((current, depth)) = pending.pop() {
        if depth > 256 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&p) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                pending.push((p, depth + 1));
            } else if meta.is_file() {
                total += meta.len();
            }
        }
    }
    total
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

fn inspect_browser_major(cfg: &AppConfig) -> Option<u32> {
    let slots = eggsearch::fetch::browser::discover_browser_slots(
        cfg.fetch.browser.executable.as_deref(),
        cfg.fetch.browser.headed_executable.as_deref(),
    );
    slots
        .headed()
        .and_then(|discovery| parse_browser_major_version(&discovery.version))
}

fn compatibility_warning(profile_major: Option<u32>, current_major: Option<u32>) -> Option<String> {
    match (profile_major, current_major) {
        (Some(profile_ver), Some(browser_ver)) if profile_ver > browser_ver => Some(format!(
            "WARNING: profile was created with browser v{profile_ver} \
                 but current browser is v{browser_ver}; profile may be incompatible"
        )),
        (Some(profile_ver), Some(browser_ver)) => Some(format!(
            "compatible (profile v{profile_ver}, browser v{browser_ver})"
        )),
        _ => None,
    }
}

#[derive(Debug, clap::Subcommand)]
pub enum BrowserProfilesCmd {
    /// List all browser profiles.
    List,
    /// Show detailed information about a profile.
    Inspect {
        /// Profile name to inspect.
        name: String,
    },
    /// Remove a browser profile and its data.
    Remove {
        /// Profile name to remove.
        name: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compatibility_warning_reports_supported_and_downgrade_cases() {
        assert_eq!(
            compatibility_warning(Some(123), Some(123)).as_deref(),
            Some("compatible (profile v123, browser v123)")
        );
        let warning = compatibility_warning(Some(130), Some(123)).expect("downgrade warning");
        assert!(warning.starts_with("WARNING: profile was created with browser v130"));
        assert!(warning.contains("current browser is v123"));
        assert_eq!(compatibility_warning(Some(123), None), None);
        assert_eq!(compatibility_warning(None, Some(123)), None);
    }

    #[cfg(unix)]
    #[test]
    fn inspect_browser_major_honours_the_configured_headed_executable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("temp dir");
        let browser = dir.path().join("headed-chrome");
        std::fs::write(
            &browser,
            "#!/bin/sh\necho \"Google Chrome 123.0.4567.89\"\n",
        )
        .expect("fake browser script");
        std::fs::set_permissions(&browser, std::fs::Permissions::from_mode(0o755))
            .expect("executable bit");
        let mut cfg = AppConfig::default();
        cfg.fetch.browser.headed_executable = Some(browser.to_string_lossy().into_owned());

        assert_eq!(
            inspect_browser_major(&cfg),
            Some(123),
            "inspect must resolve the configured headed executable"
        );
    }
}

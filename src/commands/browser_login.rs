use std::sync::Arc;

use anyhow::{anyhow, Result};
use eggsearch::core::config::AppConfig;
use eggsearch::fetch::browser::ProfileManager;

use super::browser_profiles::PERSISTENT_PROFILES_DISABLED_HINT;

pub async fn run(cfg: &AppConfig, origin: &str, profile_name: Option<&str>) -> Result<()> {
    let bp = &cfg.fetch.browser.persistent_profiles;

    if !bp.enabled {
        return Err(anyhow!(
            "persistent browser profiles are disabled; {PERSISTENT_PROFILES_DISABLED_HINT}"
        ));
    }

    let mgr = ProfileManager::new(
        bp.profiles_dir.as_deref(),
        true,
        bp.allowed_profiles.clone(),
    )
    .map(Arc::new)
    .map_err(|e| anyhow!("error initializing profile manager: {e}"))?;

    let display_name = profile_name.unwrap_or("default");

    let parsed_origin =
        url::Url::parse(origin).map_err(|e| anyhow!("invalid origin URL '{origin}': {e}"))?;
    match parsed_origin.scheme() {
        "http" | "https" => {}
        other => {
            return Err(anyhow!(
                "origin scheme must be http or https, got '{other}'"
            ));
        }
    }
    if parsed_origin.host_str().is_none() {
        return Err(anyhow!("origin must have a host: '{origin}'"));
    }
    if !parsed_origin.username().is_empty() || parsed_origin.password().is_some() {
        return Err(anyhow!(
            "origin must not contain embedded credentials: '{origin}'"
        ));
    }

    // Resolve the headed slot before creating any profile state so an
    // invalid or headless-only executable cannot leave an orphaned profile.
    let slots = eggsearch::fetch::browser::discover_browser_slots(
        cfg.fetch.browser.executable.as_deref(),
        cfg.fetch.browser.headed_executable.as_deref(),
    );
    let discovery = slots.headed();
    if discovery.is_none() {
        return Err(anyhow!(
            "browser_unavailable: {}",
            headed_browser_reason(&slots.headed)
        ));
    }

    let meta = mgr
        .create_profile(display_name, origin)
        .map_err(|e| anyhow!("error creating profile: {e}"))?;

    let profile_dir = mgr.profile_dir_for(&meta.id);
    let chrome_data = mgr.chrome_data_dir_for(&meta.id);

    if !chrome_data.exists() {
        tokio::fs::create_dir_all(&chrome_data)
            .await
            .map_err(|e| anyhow!("error creating chrome-data directory: {e}"))?;
    }

    println!("Browser Profile: {}", meta.display_name);
    println!("  Origin:   {}", meta.allowed_origin);
    println!("  Profile:  {}", profile_dir.display());
    println!();

    let discovery = discovery.expect("the headed slot is checked before profile creation");
    println!(
        "Chrome discovered. Launching headed browser at {}...",
        meta.allowed_origin
    );
    println!();

    let result = launch_headed_browser(cfg, discovery, &chrome_data, &meta.allowed_origin).await;

    match result {
        Ok(()) => {
            let mut updated = meta.clone();
            let _ = mgr.update_last_used(&mut updated);

            let _ = mgr.update_browser_info(
                &mut updated,
                &format!("{:?}", discovery.family),
                parse_major_version(&discovery.version),
            );

            println!();
            println!("Session setup complete for '{display_name}'.");
            println!(
                "Use with fetch: {{ \"items\": {{ \"type\": \"web\", \"url\": \"{}\", \"browser_profile\": \"{display_name}\" }} }}",
                meta.allowed_origin
            );
        }
        Err(e) => {
            return Err(anyhow!(
                "browser session ended: {e}; \
                 profile '{display_name}' was created but may need re-login"
            ));
        }
    }

    Ok(())
}

fn headed_browser_reason(state: &eggsearch::fetch::browser::BrowserDiscoveryState) -> String {
    eggsearch::fetch::browser::headed_discovery_reason(state)
        .unwrap_or_else(|| "browser rendering is unavailable".to_string())
}

async fn launch_headed_browser(
    cfg: &AppConfig,
    discovery: &eggsearch::fetch::browser::BrowserDiscovery,
    chrome_data_dir: &std::path::Path,
    origin: &str,
) -> anyhow::Result<()> {
    use tokio::io::AsyncBufReadExt;

    let mut cmd = tokio::process::Command::new(&discovery.path);
    cmd.arg(origin);
    cmd.arg(format!("--user-data-dir={}", chrome_data_dir.display()));
    cmd.arg("--no-first-run");
    cmd.arg("--no-default-browser-check");
    cmd.arg("--disable-extensions");
    cmd.arg("--disable-component-extensions-with-background-pages");
    cmd.arg("--disable-default-apps");
    cmd.arg("--disable-dev-shm-usage");
    cmd.arg("--disable-sync");
    cmd.arg("--disable-background-networking");
    cmd.arg("--password-store=basic");
    cmd.arg("--use-mock-keychain");

    let timeout_ms = cfg
        .fetch
        .browser
        .persistent_profiles
        .profile_process_timeout_ms;
    let timeout = std::time::Duration::from_millis(timeout_ms);

    let mut child = cmd
        .spawn()
        .map_err(|e| anyhow!("failed to launch browser: {e}"))?;

    println!("Browser launched. Complete your login/verification in the browser window.");
    println!(
        "Press Enter here when done (or wait {}s for timeout)...",
        timeout_ms / 1000
    );

    let mut input = String::new();
    let mut stdin = tokio::io::BufReader::new(tokio::io::stdin());
    let result = tokio::time::timeout(timeout, stdin.read_line(&mut input)).await;

    match result {
        Ok(Ok(_)) => {
            let _ = child.kill().await;
            Ok(())
        }
        Ok(Err(e)) => {
            let _ = child.kill().await;
            Err(anyhow!("signal error: {e}"))
        }
        Err(_) => {
            let _ = child.kill().await;
            Err(anyhow!("timeout reached"))
        }
    }
}

fn parse_major_version(version: &str) -> Option<u32> {
    version.split('.').next().and_then(|s| s.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_major_version_works() {
        assert_eq!(parse_major_version("120.0.6099.109"), Some(120));
        assert_eq!(parse_major_version("1"), Some(1));
        assert_eq!(parse_major_version("abc"), None);
    }

    #[test]
    fn browser_absent_login_names_unrecognized_version() {
        let state = eggsearch::fetch::browser::BrowserDiscoveryState::VersionUnrecognized {
            version: "Chromium unknown".to_string(),
        };
        let reason = headed_browser_reason(&state);
        assert!(reason.contains("not recognized as Chrome/Chromium"));
        assert!(reason.contains("Chromium unknown"));
    }

    #[tokio::test]
    async fn disabled_login_hint_names_persistent_profiles_table() {
        let cfg = AppConfig::default();
        let err = run(&cfg, "https://example.com", None)
            .await
            .expect_err("disabled profiles must fail before browser discovery");
        let message = err.to_string();
        assert!(
            message.contains(PERSISTENT_PROFILES_DISABLED_HINT),
            "{message}"
        );
        assert!(
            message.contains("[fetch.browser.persistent_profiles].enabled = true"),
            "{message}"
        );
        assert!(
            !message.contains("persistent_profiles_enabled"),
            "{message}"
        );
    }

    #[test]
    fn headed_absent_login_names_the_headed_requirement() {
        let state = eggsearch::fetch::browser::BrowserDiscoveryState::NotFound;
        let reason = headed_browser_reason(&state);
        assert!(
            reason.contains("no headed Chrome/Chromium executable"),
            "{reason}"
        );
        assert!(
            reason.contains("[fetch.browser].headed_executable"),
            "{reason}"
        );
    }
}

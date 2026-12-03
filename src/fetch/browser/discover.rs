use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::types::{
    BrowserDiscovery, BrowserDiscoveryState, BrowserFamily, BrowserSlot, BrowserSlots,
    BrowserSource,
};

const CHROME_PATH_NAMES: [&str; 4] = [
    "google-chrome-stable",
    "google-chrome",
    "chromium",
    "chromium-browser",
];
const HEADLESS_SHELL_PATH_NAME: &str = "chrome-headless-shell";

/// Render-slot discovery. The render slot accepts a headless-only build.
pub fn discover_browser(configured_path: Option<&str>) -> BrowserDiscoveryState {
    discover_render_browser(configured_path)
}

pub fn discover_browser_slots(
    render_configured: Option<&str>,
    headed_configured: Option<&str>,
) -> BrowserSlots {
    let render = discover_render_browser(render_configured);
    let headed = discover_headed_browser(headed_configured, render.discovery());
    BrowserSlots { render, headed }
}

pub fn discover_render_browser(configured_path: Option<&str>) -> BrowserDiscoveryState {
    if let Some(path) = explicit_path(configured_path) {
        return validate_explicit(path);
    }
    discover_candidates(render_candidates(), false)
}

pub fn discover_headed_browser(
    configured_path: Option<&str>,
    render: Option<&BrowserDiscovery>,
) -> BrowserDiscoveryState {
    if let Some(path) = explicit_path(configured_path) {
        return match validate_explicit(path) {
            BrowserDiscoveryState::Available(discovery) if discovery.headed_capable => {
                BrowserDiscoveryState::Available(discovery)
            }
            BrowserDiscoveryState::Available(_) => BrowserDiscoveryState::NotHeadedCapable {
                path: path.to_string(),
            },
            other => other,
        };
    }
    if let Some(render) = render {
        if render.headed_capable {
            return BrowserDiscoveryState::Available(render.clone());
        }
    }
    discover_candidates(headed_candidates(), true)
}

fn explicit_path(configured_path: Option<&str>) -> Option<&str> {
    configured_path.filter(|path| !path.is_empty())
}

fn validate_explicit(path: &str) -> BrowserDiscoveryState {
    match try_validate(&PathBuf::from(path), BrowserSource::Configured) {
        CandidateValidation::Available(discovery) => BrowserDiscoveryState::Available(discovery),
        CandidateValidation::VersionUnrecognized(version) => {
            BrowserDiscoveryState::VersionUnrecognized { version }
        }
        CandidateValidation::Invalid => BrowserDiscoveryState::ExplicitPathInvalid {
            path: path.to_string(),
        },
    }
}

enum Candidate {
    Fixed(PathBuf),
    Expanded(String),
    PathName(&'static str),
}

fn render_candidates() -> Vec<Candidate> {
    let mut candidates = headed_candidates();
    candidates.extend(headless_shell_candidates());
    candidates
}

fn headed_candidates() -> Vec<Candidate> {
    let mut candidates: Vec<Candidate> = linux_candidates()
        .into_iter()
        .map(Candidate::Fixed)
        .collect();
    candidates.extend(macos_candidates().into_iter().map(Candidate::Expanded));
    candidates.extend(CHROME_PATH_NAMES.into_iter().map(Candidate::PathName));
    candidates
}

fn headless_shell_candidates() -> Vec<Candidate> {
    let mut candidates: Vec<Candidate> = headless_shell_paths()
        .into_iter()
        .map(Candidate::Fixed)
        .collect();
    candidates.push(Candidate::PathName(HEADLESS_SHELL_PATH_NAME));
    candidates
}

fn discover_candidates(candidates: Vec<Candidate>, require_headed: bool) -> BrowserDiscoveryState {
    let mut unrecognized_version = None;
    for candidate in candidates {
        let validation = match candidate {
            Candidate::Fixed(path) => try_validate(&path, BrowserSource::AutoDiscovered),
            Candidate::Expanded(path) => {
                try_validate_expanded(&path, BrowserSource::AutoDiscovered)
            }
            Candidate::PathName(name) => match find_in_path(name) {
                Some(path) => try_validate(&path, BrowserSource::AutoDiscovered),
                None => CandidateValidation::Invalid,
            },
        };
        match validation {
            CandidateValidation::Available(discovery)
                if !require_headed || discovery.headed_capable =>
            {
                return BrowserDiscoveryState::Available(discovery)
            }
            CandidateValidation::Available(_) => {}
            CandidateValidation::VersionUnrecognized(version) => {
                unrecognized_version.get_or_insert(version);
            }
            CandidateValidation::Invalid => {}
        }
    }
    unrecognized_version.map_or(BrowserDiscoveryState::NotFound, |version| {
        BrowserDiscoveryState::VersionUnrecognized { version }
    })
}

pub fn browser_discovery_reason(state: &BrowserDiscoveryState) -> Option<String> {
    discovery_reason(BrowserSlot::Render, state)
}

pub fn headed_discovery_reason(state: &BrowserDiscoveryState) -> Option<String> {
    discovery_reason(BrowserSlot::Headed, state)
}

pub fn discovery_reason(slot: BrowserSlot, state: &BrowserDiscoveryState) -> Option<String> {
    let key = match slot {
        BrowserSlot::Render => "[fetch.browser].executable",
        BrowserSlot::Headed => "[fetch.browser].headed_executable",
    };
    match state {
        BrowserDiscoveryState::Available(_) => None,
        BrowserDiscoveryState::ExplicitPathInvalid { path } => Some(format!(
            "configured browser executable is invalid: {path}; set {key} to a valid executable"
        )),
        BrowserDiscoveryState::NotHeadedCapable { path } => Some(format!(
            "configured browser executable cannot run headed: {path}; a persistent profile requires a headed-capable Chrome/Chromium, set {key}"
        )),
        BrowserDiscoveryState::NotFound if slot == BrowserSlot::Headed => Some(format!(
            "no headed Chrome/Chromium executable was found; install Chrome/Chromium or set {key}"
        )),
        BrowserDiscoveryState::NotFound => Some(
            "no Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].executable".to_string(),
        ),
        BrowserDiscoveryState::VersionUnrecognized { version } => Some(format!(
            "browser version output is not recognized as Chrome/Chromium: {version}; set {key} to a Chrome/Chromium executable that reports its version"
        )),
    }
}

fn linux_candidates() -> Vec<PathBuf> {
    vec![
        PathBuf::from("/usr/bin/google-chrome-stable"),
        PathBuf::from("/usr/bin/google-chrome"),
        PathBuf::from("/usr/bin/chromium"),
        PathBuf::from("/usr/bin/chromium-browser"),
        PathBuf::from("/snap/bin/chromium"),
    ]
}

fn macos_candidates() -> Vec<String> {
    vec![
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(),
        "~/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(),
        "/Applications/Chromium.app/Contents/MacOS/Chromium".into(),
    ]
}

fn headless_shell_paths() -> Vec<PathBuf> {
    vec![
        PathBuf::from("/usr/bin/chrome-headless-shell"),
        PathBuf::from("/usr/local/bin/chrome-headless-shell"),
        PathBuf::from("/opt/homebrew/bin/chrome-headless-shell"),
        PathBuf::from("/opt/chrome-headless-shell/chrome-headless-shell"),
    ]
}

enum CandidateValidation {
    Available(BrowserDiscovery),
    VersionUnrecognized(String),
    Invalid,
}

fn try_validate(path: &Path, source: BrowserSource) -> CandidateValidation {
    if !path.exists() || !path.is_file() || !is_executable(path) {
        return CandidateValidation::Invalid;
    }
    let Some(version) = run_version(path) else {
        return CandidateValidation::Invalid;
    };
    if !has_recognized_version_output(&version) {
        return CandidateValidation::VersionUnrecognized(version);
    }

    let family = detect_family(path);
    CandidateValidation::Available(BrowserDiscovery {
        path: path.to_path_buf(),
        headed_capable: family != BrowserFamily::HeadlessShell,
        family,
        version,
        source,
    })
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

fn try_validate_expanded(path_str: &str, source: BrowserSource) -> CandidateValidation {
    let expanded = if let Some(rest) = path_str.strip_prefix("~/") {
        let Some(home) = dirs::home_dir() else {
            return CandidateValidation::Invalid;
        };
        home.join(rest)
    } else {
        PathBuf::from(path_str)
    };
    try_validate(&expanded, source)
}

fn has_recognized_version_output(version: &str) -> bool {
    let version = version.trim();
    let recognized_product = ["Google Chrome", "Chrome", "Chromium"]
        .iter()
        .any(|product| version.starts_with(product));
    recognized_product && super::profiles::parse_browser_major_version(version).is_some()
}

fn detect_family(path: &Path) -> BrowserFamily {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if is_headless_shell_name(&name) {
        BrowserFamily::HeadlessShell
    } else if name.contains("chrome") && !name.contains("chromium") {
        BrowserFamily::Chrome
    } else if name.contains("chromium") {
        BrowserFamily::Chromium
    } else {
        BrowserFamily::Unknown(name.to_string())
    }
}

fn is_headless_shell_name(name: &str) -> bool {
    name.contains("headless") && name.contains("shell")
}

const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(5);

fn run_version(path: &Path) -> Option<String> {
    let mut command = Command::new(path);
    command.arg("--version");
    let output =
        crate::process::run_bounded_command(&mut command, VERSION_PROBE_TIMEOUT, 8192, 1024);
    if !output.status.is_some_and(|status| status.success())
        || output.timed_out
        || output.stdout_truncated
        || output.stderr_truncated
    {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.lines().next()?.trim().to_string();
    if line.is_empty() {
        return None;
    }
    Some(line)
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(name);
            if candidate.exists() && candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let mut command = Command::new("which");
    command.arg(name);
    let output = crate::process::run_bounded_command(
        &mut command,
        std::time::Duration::from_secs(5),
        4096,
        4096,
    );
    if !output.status.is_some_and(|status| status.success())
        || output.timed_out
        || output.stdout_truncated
        || output.stderr_truncated
    {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let path_str = stdout.trim();
    if path_str.is_empty() {
        return None;
    }
    let path = PathBuf::from(path_str);
    if path.exists() && path.is_file() {
        Some(path)
    } else {
        None
    }
}

pub fn browser_capability_report(
    compiled: bool,
    enabled: bool,
    discovery: Option<&BrowserDiscovery>,
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    map.insert(
        "browser_feature_compiled".into(),
        serde_json::Value::Bool(compiled),
    );
    map.insert(
        "browser_enabled_in_config".into(),
        serde_json::Value::Bool(enabled),
    );
    match discovery {
        Some(disc) => {
            map.insert(
                "executable_discovered".into(),
                serde_json::Value::Bool(true),
            );
            map.insert(
                "path_source".into(),
                serde_json::Value::String(format!("{:?}", disc.source)),
            );
            map.insert(
                "browser_family".into(),
                serde_json::Value::String(format!("{:?}", disc.family)),
            );
            if !disc.version.is_empty() {
                map.insert(
                    "browser_version".into(),
                    serde_json::Value::String(disc.version.clone()),
                );
            }
            map.insert(
                "headless_only".into(),
                serde_json::Value::Bool(disc.is_headless_only()),
            );
            map.insert("usable".into(), serde_json::Value::Bool(true));
        }
        None => {
            map.insert(
                "executable_discovered".into(),
                serde_json::Value::Bool(false),
            );
            map.insert("usable".into(), serde_json::Value::Bool(false));
            map.insert(
                "unavailable_reason".into(),
                serde_json::Value::String("no Chrome/Chromium executable found".into()),
            );
        }
    }
    serde_json::Value::Object(map)
}

pub fn browser_slot_report(discovery: &BrowserDiscovery) -> serde_json::Value {
    serde_json::json!({
        "executable": discovery.path.display().to_string(),
        "path_source": format!("{:?}", discovery.source),
        "family": format!("{:?}", discovery.family),
        "version": if discovery.version.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::Value::String(discovery.version.clone())
        },
        "headless_only": discovery.is_headless_only(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_family_chrome() {
        assert_eq!(
            detect_family(Path::new("/usr/bin/google-chrome-stable")),
            BrowserFamily::Chrome
        );
    }

    #[test]
    fn detect_family_chromium() {
        assert_eq!(
            detect_family(Path::new("/usr/bin/chromium")),
            BrowserFamily::Chromium
        );
    }

    #[test]
    fn detect_family_chromium_browser() {
        assert_eq!(
            detect_family(Path::new("/usr/bin/chromium-browser")),
            BrowserFamily::Chromium
        );
    }

    #[test]
    fn version_output_requires_a_recognized_product_and_version() {
        assert!(has_recognized_version_output("Google Chrome 142.0.7431.0"));
        assert!(has_recognized_version_output("Chromium 120.0.0.0"));
        assert!(!has_recognized_version_output("Chrome unknown"));
        assert!(!has_recognized_version_output("Unknown browser 120.0.0.0"));
    }

    #[test]
    fn capability_report_no_browser() {
        let report = browser_capability_report(true, false, None);
        assert_eq!(report["browser_feature_compiled"], true);
        assert_eq!(report["browser_enabled_in_config"], false);
        assert_eq!(report["executable_discovered"], false);
        assert_eq!(report["usable"], false);
    }

    #[test]
    fn discovery_reasons_cover_every_state() {
        let available = BrowserDiscoveryState::Available(BrowserDiscovery {
            path: PathBuf::from("/synthetic/chrome"),
            family: BrowserFamily::Chrome,
            version: "Chrome 120.0.0.0".to_string(),
            source: BrowserSource::Configured,
            headed_capable: true,
        });
        assert_eq!(browser_discovery_reason(&available), None);
        assert_eq!(
            browser_discovery_reason(&BrowserDiscoveryState::ExplicitPathInvalid {
                path: "/synthetic/missing/chrome".to_string(),
            })
            .as_deref(),
            Some("configured browser executable is invalid: /synthetic/missing/chrome; set [fetch.browser].executable to a valid executable")
        );
        assert_eq!(
            browser_discovery_reason(&BrowserDiscoveryState::NotFound).as_deref(),
            Some("no Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].executable")
        );
        assert_eq!(
            browser_discovery_reason(&BrowserDiscoveryState::VersionUnrecognized {
                version: "Chromium unknown".to_string(),
            })
            .as_deref(),
            Some("browser version output is not recognized as Chrome/Chromium: Chromium unknown; set [fetch.browser].executable to a Chrome/Chromium executable that reports its version")
        );
    }

    #[test]
    fn detect_family_headless_shell_is_distinct_from_chrome() {
        assert_eq!(
            detect_family(Path::new(
                "/opt/chrome-headless-shell/chrome-headless-shell"
            )),
            BrowserFamily::HeadlessShell
        );
        assert_eq!(
            detect_family(Path::new("/usr/bin/chrome-headless-shell.exe")),
            BrowserFamily::HeadlessShell
        );
    }

    #[test]
    fn headed_capability_excludes_the_headless_shell() {
        assert!(is_headless_shell_name("chrome-headless-shell"));
        assert!(is_headless_shell_name("headless_shell"));
        assert!(!is_headless_shell_name("google-chrome"));
        assert!(!is_headless_shell_name("chromium"));
    }

    #[test]
    fn headed_reasons_name_the_headed_key() {
        assert_eq!(
            headed_discovery_reason(&BrowserDiscoveryState::NotFound).as_deref(),
            Some("no headed Chrome/Chromium executable was found; install Chrome/Chromium or set [fetch.browser].headed_executable")
        );
        assert_eq!(
            headed_discovery_reason(&BrowserDiscoveryState::NotHeadedCapable {
                path: "/synthetic/chrome-headless-shell".to_string(),
            })
            .as_deref(),
            Some("configured browser executable cannot run headed: /synthetic/chrome-headless-shell; a persistent profile requires a headed-capable Chrome/Chromium, set [fetch.browser].headed_executable")
        );
        assert_eq!(
            browser_discovery_reason(&BrowserDiscoveryState::NotHeadedCapable {
                path: "/synthetic/chrome-headless-shell".to_string(),
            })
            .as_deref(),
            Some("configured browser executable cannot run headed: /synthetic/chrome-headless-shell; a persistent profile requires a headed-capable Chrome/Chromium, set [fetch.browser].executable")
        );
    }

    #[test]
    fn slot_report_names_headless_only() {
        let shell = BrowserDiscovery {
            path: PathBuf::from("/synthetic/chrome-headless-shell"),
            family: BrowserFamily::HeadlessShell,
            version: "Google Chrome for Testing 158.0.0.0".to_string(),
            source: BrowserSource::AutoDiscovered,
            headed_capable: false,
        };
        let report = browser_slot_report(&shell);
        assert_eq!(report["headless_only"], true);
        assert_eq!(report["family"], "HeadlessShell");
        assert_eq!(report["executable"], "/synthetic/chrome-headless-shell");
    }
}

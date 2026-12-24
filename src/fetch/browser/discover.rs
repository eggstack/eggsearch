use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::types::{
    BrowserDiscovery, BrowserDiscoveryState, BrowserFamily, BrowserSlot, BrowserSlots,
    BrowserSource,
};

const CHROME_PATH_NAMES: [&str; 5] = [
    "google-chrome-stable",
    "google-chrome",
    "chromium",
    "chromium-browser",
    "chrome",
];
const HEADLESS_SHELL_PATH_NAME: &str = "chrome-headless-shell";
const CHROME_FOR_TESTING_ROOT: &str = "/opt";
const PLAYWRIGHT_CACHE_RELATIVE: &str = ".cache/ms-playwright";
const PUPPETEER_CACHE_RELATIVE: &str = ".cache/puppeteer/chrome";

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
    discover_render_browser_in(&default_roots(), configured_path)
}

fn discover_render_browser_in(
    roots: &BrowserSearchRoots,
    configured_path: Option<&str>,
) -> BrowserDiscoveryState {
    if let Some(path) = explicit_path(configured_path) {
        return validate_explicit(path);
    }
    discover_candidates(render_candidates(roots), false)
}

pub fn discover_headed_browser(
    configured_path: Option<&str>,
    render: Option<&BrowserDiscovery>,
) -> BrowserDiscoveryState {
    discover_headed_browser_in(&default_roots(), configured_path, render)
}

fn discover_headed_browser_in(
    roots: &BrowserSearchRoots,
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
    discover_candidates(headed_candidates(roots), true)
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
        CandidateValidation::ProbeFailed { path, reason } => {
            BrowserDiscoveryState::ProbeFailed { path, reason }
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

#[derive(Clone, Debug, Default)]
struct BrowserSearchRoots {
    linux: Vec<PathBuf>,
    macos: Vec<String>,
    shell: Vec<PathBuf>,
    path_names: Vec<&'static str>,
    shell_path_names: Vec<&'static str>,
    versioned_roots: Vec<PathBuf>,
}

fn default_roots() -> BrowserSearchRoots {
    BrowserSearchRoots {
        linux: linux_candidates(),
        macos: macos_candidates(),
        shell: headless_shell_paths(),
        path_names: CHROME_PATH_NAMES.to_vec(),
        shell_path_names: vec![HEADLESS_SHELL_PATH_NAME],
        versioned_roots: versioned_layout_roots(),
    }
}

fn render_candidates(roots: &BrowserSearchRoots) -> Vec<Candidate> {
    let mut candidates = headed_candidates(roots);
    candidates.extend(headless_shell_candidates(roots));
    candidates
}

fn headed_candidates(roots: &BrowserSearchRoots) -> Vec<Candidate> {
    let mut candidates: Vec<Candidate> =
        roots.linux.iter().cloned().map(Candidate::Fixed).collect();
    candidates.extend(roots.macos.iter().cloned().map(Candidate::Expanded));
    candidates.extend(roots.path_names.iter().copied().map(Candidate::PathName));
    candidates.extend(
        versioned_full_chrome_candidates(&roots.versioned_roots)
            .into_iter()
            .map(Candidate::Fixed),
    );
    candidates
}

fn headless_shell_candidates(roots: &BrowserSearchRoots) -> Vec<Candidate> {
    let mut candidates: Vec<Candidate> =
        roots.shell.iter().cloned().map(Candidate::Fixed).collect();
    candidates.extend(
        roots
            .shell_path_names
            .iter()
            .copied()
            .map(Candidate::PathName),
    );
    candidates.extend(
        versioned_headless_shell_candidates(&roots.versioned_roots)
            .into_iter()
            .map(Candidate::Fixed),
    );
    candidates
}

fn versioned_layout_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(PLAYWRIGHT_CACHE_RELATIVE));
        roots.push(home.join(PUPPETEER_CACHE_RELATIVE));
    }
    roots
}

fn versioned_full_chrome_candidates(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in roots {
        for directory in sorted_subdirectories(root) {
            let name = directory_name(&directory);
            if name.starts_with("chromium-") || name.starts_with("linux-") {
                push_if_present(&mut found, directory.join("chrome-linux64").join("chrome"));
            }
        }
    }
    found
}

fn versioned_headless_shell_candidates(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in roots {
        for directory in sorted_subdirectories(root) {
            let name = directory_name(&directory);
            if name.starts_with("chromium_headless_shell-") {
                push_if_present(
                    &mut found,
                    directory
                        .join("chrome-headless-shell-linux64")
                        .join("chrome-headless-shell"),
                );
            }
        }
    }
    found
}

fn sorted_subdirectories(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut directories: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    directories.sort();
    directories
}

fn directory_name(directory: &Path) -> String {
    directory
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}

fn push_if_present(found: &mut Vec<PathBuf>, path: PathBuf) {
    if path.is_file() {
        found.push(path);
    }
}

fn discover_candidates(candidates: Vec<Candidate>, require_headed: bool) -> BrowserDiscoveryState {
    let mut unrecognized_version = None;
    let mut probe_failure: Option<(String, String)> = None;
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
            CandidateValidation::ProbeFailed { path, reason } => {
                if probe_failure.is_none() {
                    probe_failure = Some((path, reason));
                }
            }
            CandidateValidation::Invalid => {}
        }
    }
    if let Some((path, reason)) = probe_failure {
        return BrowserDiscoveryState::ProbeFailed { path, reason };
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
            "no headed Chrome/Chromium executable was found; chrome-headless-shell cannot run headed, so install Chrome/Chromium or set {key}"
        )),
        BrowserDiscoveryState::NotFound => Some(format!(
            "no Chrome/Chromium or chrome-headless-shell executable was found; install Chrome/Chromium, or install chrome-headless-shell to serve the render slot, or set {key}"
        )),
        BrowserDiscoveryState::ProbeFailed { path, reason } => Some(format!(
            "browser version probe failed for {path}: {reason}; the executable is present but could not be interrogated, so it is not used"
        )),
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
        PathBuf::from(CHROME_FOR_TESTING_ROOT)
            .join("chrome-linux64")
            .join("chrome"),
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
        PathBuf::from(CHROME_FOR_TESTING_ROOT)
            .join("chrome-headless-shell-linux64")
            .join("chrome-headless-shell"),
    ]
}

enum CandidateValidation {
    Available(BrowserDiscovery),
    VersionUnrecognized(String),
    ProbeFailed { path: String, reason: String },
    Invalid,
}

fn try_validate(path: &Path, source: BrowserSource) -> CandidateValidation {
    if !path.exists() || !path.is_file() || !is_executable(path) {
        return CandidateValidation::Invalid;
    }
    let version = match run_version(path) {
        VersionProbe::Version(version) => version,
        VersionProbe::Failed(reason) => {
            return CandidateValidation::ProbeFailed {
                path: path.display().to_string(),
                reason,
            }
        }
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
    let original_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let canonical_name = std::fs::canonicalize(path)
        .ok()
        .and_then(|canonical| {
            canonical
                .file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
        })
        .unwrap_or_default();
    classify_by_name(&canonical_name)
        .or_else(|| classify_by_name(&original_name))
        .unwrap_or(BrowserFamily::Unknown(original_name))
}

fn classify_by_name(name: &str) -> Option<BrowserFamily> {
    if is_headless_shell_name(name) {
        Some(BrowserFamily::HeadlessShell)
    } else if name.contains("chrome") && !name.contains("chromium") {
        Some(BrowserFamily::Chrome)
    } else if name.contains("chromium") {
        Some(BrowserFamily::Chromium)
    } else {
        None
    }
}

fn is_headless_shell_name(name: &str) -> bool {
    name.contains("headless") && name.contains("shell")
}

const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const VERSION_PROBE_SPAWN_ATTEMPTS: usize = 3;
const VERSION_PROBE_SPAWN_RETRY_DELAY: Duration = Duration::from_millis(75);
const VERSION_PROBE_STDOUT_CAP: usize = 8192;
const VERSION_PROBE_STDERR_CAP: usize = 1024;
const WHICH_LOOKUP_TIMEOUT: Duration = Duration::from_secs(5);
const WHICH_LOOKUP_STDOUT_CAP: usize = 4096;
const WHICH_LOOKUP_STDERR_CAP: usize = 4096;

enum VersionProbe {
    Version(String),
    Failed(String),
}

fn run_version(path: &Path) -> VersionProbe {
    let mut spawn_error: Option<String> = None;
    for attempt in 0..VERSION_PROBE_SPAWN_ATTEMPTS {
        let mut command = Command::new(path);
        command.arg("--version");
        let output = crate::process::run_bounded_command_without_session(
            &mut command,
            VERSION_PROBE_TIMEOUT,
            VERSION_PROBE_STDOUT_CAP,
            VERSION_PROBE_STDERR_CAP,
        );
        if output.termination != crate::process::CommandTermination::SpawnFailed {
            return classify_version_probe(output);
        }
        spawn_error = output.spawn_error.clone();
        if attempt + 1 < VERSION_PROBE_SPAWN_ATTEMPTS {
            std::thread::sleep(VERSION_PROBE_SPAWN_RETRY_DELAY);
        }
    }
    VersionProbe::Failed(match spawn_error {
        Some(error) => format!("the version probe could not start the browser executable: {error}"),
        None => "the version probe could not start the browser executable".to_string(),
    })
}

fn classify_version_probe(output: crate::process::BoundedCommandResult) -> VersionProbe {
    if output.timed_out {
        return VersionProbe::Failed(format!(
            "the version probe did not finish within {} seconds",
            VERSION_PROBE_TIMEOUT.as_secs()
        ));
    }
    if output.stdout_truncated || output.stderr_truncated {
        return VersionProbe::Failed(
            "the version probe output exceeded the bounded capture caps".to_string(),
        );
    }
    if !output.status.is_some_and(|status| status.success()) {
        return VersionProbe::Failed(
            "the version probe did not report a successful exit status".to_string(),
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let Some(line) = stdout.lines().next() else {
        return VersionProbe::Failed("the version probe produced no output".to_string());
    };
    let line = line.trim();
    if line.is_empty() {
        return VersionProbe::Failed("the version probe produced no output".to_string());
    }
    VersionProbe::Version(line.to_string())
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
    let output = crate::process::run_bounded_command_without_session(
        &mut command,
        WHICH_LOOKUP_TIMEOUT,
        WHICH_LOOKUP_STDOUT_CAP,
        WHICH_LOOKUP_STDERR_CAP,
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
            detect_family(Path::new("/synthetic/google-chrome-stable")),
            BrowserFamily::Chrome
        );
    }

    #[test]
    fn detect_family_chromium() {
        assert_eq!(
            detect_family(Path::new("/synthetic/chromium")),
            BrowserFamily::Chromium
        );
    }

    #[test]
    fn detect_family_chromium_browser() {
        assert_eq!(
            detect_family(Path::new("/synthetic/chromium-browser")),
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
            Some("no Chrome/Chromium or chrome-headless-shell executable was found; install Chrome/Chromium, or install chrome-headless-shell to serve the render slot, or set [fetch.browser].executable")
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
                "/synthetic/chrome-headless-shell/chrome-headless-shell"
            )),
            BrowserFamily::HeadlessShell
        );
        assert_eq!(
            detect_family(Path::new("/synthetic/chrome-headless-shell.exe")),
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
            Some("no headed Chrome/Chromium executable was found; chrome-headless-shell cannot run headed, so install Chrome/Chromium or set [fetch.browser].headed_executable")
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
    #[cfg(unix)]
    fn fake_browser_executable(dir: &Path, name: &str, version: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\necho \"{version}\"\n"))
            .expect("fake browser script");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .expect("executable bit");
        path
    }

    #[cfg(unix)]
    fn unstartable_browser_binary(dir: &Path, name: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        std::fs::write(&path, b"this file is not an executable program\n").expect("fake binary");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
            .expect("non-executable bit");
        path
    }

    #[test]
    #[cfg(unix)]
    fn a_probe_that_cannot_start_the_executable_is_named_and_retried() {
        let dir = tempfile::tempdir().expect("temp dir");
        let binary = unstartable_browser_binary(dir.path(), "google-chrome");
        let started = std::time::Instant::now();
        let probe = run_version(&binary);
        let elapsed = started.elapsed();
        match probe {
            VersionProbe::Failed(reason) => {
                assert!(
                    reason.contains("could not start the browser executable"),
                    "the probe failure must name the spawn failure: {reason}"
                );
                assert!(
                    reason.len() > "the version probe could not start the browser executable".len(),
                    "the probe failure must carry the operating-system error: {reason}"
                );
            }
            VersionProbe::Version(version) => {
                panic!("an unstartable binary must not report a version: {version}")
            }
        }
        assert!(
            elapsed >= VERSION_PROBE_SPAWN_RETRY_DELAY,
            "the probe must retry a failed spawn: {elapsed:?}"
        );
    }

    #[test]
    fn an_absent_environment_reports_a_distinct_reason_for_each_slot() {
        let roots = BrowserSearchRoots::default();
        let render = discover_render_browser_in(&roots, None);
        assert!(matches!(render, BrowserDiscoveryState::NotFound));
        let headed = discover_headed_browser_in(&roots, None, render.discovery());
        assert!(matches!(headed, BrowserDiscoveryState::NotFound));
        let render_reason = discovery_reason(BrowserSlot::Render, &render).expect("render reason");
        let headed_reason = discovery_reason(BrowserSlot::Headed, &headed).expect("headed reason");
        assert_ne!(render_reason, headed_reason);
        assert!(
            render_reason.contains("chrome-headless-shell"),
            "the render reason must name the shell remedy: {render_reason}"
        );
        assert!(
            headed_reason.contains("headed"),
            "the headed reason must stay distinct: {headed_reason}"
        );
    }

    #[test]
    fn an_absent_environment_never_falls_back_from_an_explicit_invalid_path() {
        let roots = BrowserSearchRoots::default();
        assert!(matches!(
            discover_render_browser_in(&roots, Some("/nonexistent/chrome")),
            BrowserDiscoveryState::ExplicitPathInvalid { .. }
        ));
        assert!(matches!(
            discover_headed_browser_in(&roots, Some("/nonexistent/chrome"), None),
            BrowserDiscoveryState::ExplicitPathInvalid { .. }
        ));
    }

    #[cfg(unix)]
    #[test]
    fn an_absent_environment_honours_an_explicit_valid_path() {
        let dir = tempfile::tempdir().expect("temp dir");
        let chrome =
            fake_browser_executable(dir.path(), "google-chrome", "Google Chrome 158.0.8127.91");
        let roots = BrowserSearchRoots::default();
        match discover_render_browser_in(&roots, Some(chrome.to_str().unwrap())) {
            BrowserDiscoveryState::Available(discovery) => {
                assert_eq!(discovery.path, chrome);
                assert!(discovery.headed_capable);
            }
            other => panic!("unexpected discovery: {other:?}"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_renamed_headless_shell_is_never_offered_to_the_headed_slot() {
        let dir = tempfile::tempdir().expect("temp dir");
        let shell = fake_browser_executable(
            dir.path(),
            "chrome-headless-shell",
            "Google Chrome for Testing 160.0.8195.19",
        );
        let link = dir.path().join("chromium");
        std::os::unix::fs::symlink(&shell, &link).expect("symlink");
        let roots = BrowserSearchRoots {
            linux: vec![link],
            ..BrowserSearchRoots::default()
        };
        let render = discover_render_browser_in(&roots, None);
        match &render {
            BrowserDiscoveryState::Available(discovery) => {
                assert_eq!(discovery.family, BrowserFamily::HeadlessShell);
                assert!(!discovery.headed_capable);
            }
            other => panic!("unexpected discovery: {other:?}"),
        }
        assert!(matches!(
            discover_headed_browser_in(&roots, None, render.discovery()),
            BrowserDiscoveryState::NotFound
        ));
    }

    #[cfg(unix)]
    #[test]
    fn a_versioned_chrome_for_testing_layout_resolves_both_families() {
        let full_root = tempfile::tempdir().expect("temp dir");
        let chrome_dir = full_root
            .path()
            .join("chromium-1248")
            .join("chrome-linux64");
        std::fs::create_dir_all(&chrome_dir).expect("chrome dir");
        let chrome = fake_browser_executable(&chrome_dir, "chrome", "Google Chrome 158.0.8127.91");
        let shell_root = tempfile::tempdir().expect("temp dir");
        let shell_dir = shell_root
            .path()
            .join("chromium_headless_shell-1248")
            .join("chrome-headless-shell-linux64");
        std::fs::create_dir_all(&shell_dir).expect("shell dir");
        let shell = fake_browser_executable(
            &shell_dir,
            "chrome-headless-shell",
            "Google Chrome for Testing 160.0.8195.19",
        );
        let full_roots = BrowserSearchRoots {
            versioned_roots: vec![full_root.path().to_path_buf()],
            ..BrowserSearchRoots::default()
        };
        match discover_render_browser_in(&full_roots, None) {
            BrowserDiscoveryState::Available(discovery) => {
                assert_eq!(discovery.path, chrome);
                assert_eq!(discovery.family, BrowserFamily::Chrome);
                assert!(discovery.headed_capable);
            }
            other => panic!("unexpected discovery: {other:?}"),
        }
        let shell_roots = BrowserSearchRoots {
            versioned_roots: vec![shell_root.path().to_path_buf()],
            ..BrowserSearchRoots::default()
        };
        match discover_render_browser_in(&shell_roots, None) {
            BrowserDiscoveryState::Available(discovery) => {
                assert_eq!(discovery.path, shell);
                assert_eq!(discovery.family, BrowserFamily::HeadlessShell);
                assert!(!discovery.headed_capable);
            }
            other => panic!("unexpected discovery: {other:?}"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_probe_failure_is_never_reported_as_an_absent_browser() {
        let dir = tempfile::tempdir().expect("temp dir");
        let broken = dir.path().join("google-chrome");
        std::fs::write(&broken, "#!/bin/sh\nexit 3\n").expect("fake browser script");
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&broken, std::fs::Permissions::from_mode(0o755))
            .expect("executable bit");
        let roots = BrowserSearchRoots {
            linux: vec![broken.clone()],
            ..BrowserSearchRoots::default()
        };
        let render = discover_render_browser_in(&roots, None);
        match &render {
            BrowserDiscoveryState::ProbeFailed { path, reason } => {
                assert_eq!(path, &broken.display().to_string());
                assert!(reason.contains("successful exit status"), "{reason}");
            }
            other => panic!("unexpected discovery: {other:?}"),
        }
        let reason = discovery_reason(BrowserSlot::Render, &render).expect("reason");
        assert!(reason.contains("probe failed"), "{reason}");
        assert!(
            !reason.contains("no Chrome/Chromium"),
            "a probe failure must not read as an absent browser: {reason}"
        );
    }

    #[test]
    fn the_render_slot_prefers_full_chrome_over_the_headless_shell() {
        let candidates = render_candidates(&default_roots());
        let last_full = candidates
            .iter()
            .rposition(candidate_is_full_chrome)
            .expect("a full Chrome candidate");
        let first_shell = candidates
            .iter()
            .position(candidate_is_headless_shell)
            .expect("a headless shell candidate");
        assert!(
            last_full < first_shell,
            "ADR-0030 keeps every full Chrome/Chromium candidate ahead of the headless shell"
        );
    }

    fn candidate_is_headless_shell(candidate: &Candidate) -> bool {
        match candidate {
            Candidate::Fixed(path) => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase()
                .contains("headless-shell"),
            Candidate::Expanded(path) => path.to_lowercase().contains("headless-shell"),
            Candidate::PathName(name) => *name == HEADLESS_SHELL_PATH_NAME,
        }
    }

    fn candidate_is_full_chrome(candidate: &Candidate) -> bool {
        match candidate {
            Candidate::Fixed(path) => {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase();
                name.contains("chrome") && !name.contains("headless-shell")
            }
            Candidate::Expanded(path) => {
                let lower = path.to_lowercase();
                lower.contains("chrome") && !lower.contains("headless-shell")
            }
            Candidate::PathName(name) => *name != HEADLESS_SHELL_PATH_NAME,
        }
    }
}

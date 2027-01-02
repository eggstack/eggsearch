use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Result};

use super::registry::{Adapter, AdapterKind, Scope};

const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

const CAPTURED_ENV_KEYS: &[&str] = &[
    "HOME",
    "USERPROFILE",
    "XDG_CONFIG_HOME",
    "APPDATA",
    "PATH",
    "PATHEXT",
    "KILO_CONFIG_DIR",
    "CLINE_DIR",
    "CLINE_DATA_DIR",
    "CLINE_MCP_SETTINGS_PATH",
    "MINIMAX_DATA_DIR",
    "OPENCLAW_CONFIG_PATH",
    "OPENCLAW_STATE_DIR",
    "OPENCLAW_PROFILE",
    "OPENCLAW_HOME",
    "KIMI_CODE_HOME",
    "JUNIE_HOME",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostPlatform {
    Unix,
    MacOs,
    Windows,
}

impl HostPlatform {
    fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Unix
        }
    }

    fn is_windows(self) -> bool {
        self == Self::Windows
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedCommand {
    pub binary: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug)]
pub struct HostEnv {
    values: BTreeMap<String, String>,
    cwd: PathBuf,
    platform: HostPlatform,
}

impl HostEnv {
    pub fn from_process() -> Self {
        let mut values = BTreeMap::new();
        for key in CAPTURED_ENV_KEYS {
            if let Some(value) = std::env::var_os(key) {
                if let Ok(value) = value.into_string() {
                    if !value.is_empty() {
                        values.insert((*key).to_string(), value);
                    }
                }
            }
        }
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            values,
            cwd,
            platform: HostPlatform::current(),
        }
    }

    #[cfg(test)]
    pub fn for_test(cwd: &Path, vars: &[(&str, &str)]) -> Self {
        Self::for_test_platform(cwd, vars, HostPlatform::current())
    }

    #[cfg(test)]
    pub fn for_test_platform(cwd: &Path, vars: &[(&str, &str)], platform: HostPlatform) -> Self {
        let mut values = BTreeMap::new();
        for (key, value) in vars {
            if !value.is_empty() {
                values.insert((*key).to_string(), (*value).to_string());
            }
        }
        Self {
            values,
            cwd: cwd.to_path_buf(),
            platform,
        }
    }

    pub fn platform(&self) -> HostPlatform {
        self.platform
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn home(&self) -> Result<PathBuf> {
        self.get("HOME")
            .or_else(|| self.get("USERPROFILE"))
            .map(PathBuf::from)
            .ok_or_else(|| {
                anyhow::anyhow!("HOME is not set; cannot resolve user configuration paths")
            })
    }

    fn xdg_config_root(&self) -> Result<PathBuf> {
        if let Some(path) = self.get("XDG_CONFIG_HOME") {
            return Ok(PathBuf::from(path));
        }
        Ok(self.home()?.join(".config"))
    }

    fn windows_app_data(&self) -> Result<PathBuf> {
        if let Some(path) = self.get("APPDATA") {
            return Ok(PathBuf::from(path));
        }
        Ok(self.home()?.join("AppData").join("Roaming"))
    }

    pub fn config_root(&self) -> Result<PathBuf> {
        if self.platform.is_windows() {
            return self.windows_app_data();
        }
        self.xdg_config_root()
    }

    pub fn baseline_config_root(&self) -> Result<PathBuf> {
        match self.platform {
            HostPlatform::MacOs => Ok(self.home()?.join("Library").join("Application Support")),
            HostPlatform::Windows => self.windows_app_data(),
            HostPlatform::Unix => self.xdg_config_root(),
        }
    }

    pub fn app_data(&self) -> Result<PathBuf> {
        if self.platform.is_windows() {
            return self.windows_app_data();
        }
        self.config_root()
    }

    pub fn path_var(&self) -> Option<&str> {
        self.get("PATH")
    }
}

#[derive(Clone, Debug)]
pub struct ResolvedTarget {
    pub path: Option<PathBuf>,
    pub display_path: Option<String>,
    pub warnings: Vec<String>,
}

impl ResolvedTarget {
    fn real(path: PathBuf) -> Self {
        Self {
            display_path: Some(path.display().to_string()),
            path: Some(path),
            warnings: Vec::new(),
        }
    }

    fn virtual_only(display: String, warnings: Vec<String>) -> Self {
        Self {
            path: None,
            display_path: Some(display),
            warnings,
        }
    }
}

pub fn resolve_target(adapter: &Adapter, scope: Scope, env: &HostEnv) -> Result<ResolvedTarget> {
    let home = env.home()?;
    let target = match adapter.kind {
        AdapterKind::Codegg => ResolvedTarget::real(
            env.baseline_config_root()?
                .join("codegg")
                .join("config.json"),
        ),
        AdapterKind::Zed => ResolvedTarget::real(
            env.baseline_config_root()?
                .join("Zed")
                .join("settings.json"),
        ),
        AdapterKind::Codex | AdapterKind::Claude | AdapterKind::Vscode | AdapterKind::Hermes => {
            ResolvedTarget {
                path: None,
                display_path: None,
                warnings: Vec::new(),
            }
        }
        AdapterKind::Cursor => ResolvedTarget::real(match scope {
            Scope::User => home.join(".cursor").join("mcp.json"),
            Scope::Project => env.cwd().join(".cursor").join("mcp.json"),
        }),
        AdapterKind::Opencode => {
            let dir = env.baseline_config_root()?.join("opencode");
            let jsonc = dir.join("opencode.jsonc");
            let json = dir.join("opencode.json");
            ResolvedTarget::real(if jsonc.exists() { jsonc } else { json })
        }
        AdapterKind::Gemini => ResolvedTarget::real(match scope {
            Scope::User => home.join(".gemini").join("settings.json"),
            Scope::Project => env.cwd().join(".gemini").join("settings.json"),
        }),
        AdapterKind::Qwen => ResolvedTarget::real(match scope {
            Scope::User => home.join(".qwen").join("settings.json"),
            Scope::Project => env.cwd().join(".qwen").join("settings.json"),
        }),
        AdapterKind::Kilo => match scope {
            Scope::User => {
                let base = env
                    .get("KILO_CONFIG_DIR")
                    .map(PathBuf::from)
                    .unwrap_or(env.config_root()?.join("kilo"));
                let candidates = [
                    base.join("kilo.jsonc"),
                    base.join("kilo.json"),
                    base.join("opencode.jsonc"),
                    base.join("opencode.json"),
                ];
                let chosen = candidates
                    .iter()
                    .find(|candidate| candidate.exists())
                    .cloned()
                    .unwrap_or_else(|| base.join("kilo.json"));
                ResolvedTarget::real(chosen)
            }
            Scope::Project => ResolvedTarget::real(env.cwd().join("kilo.json")),
        },
        AdapterKind::Cline => {
            let path = if let Some(explicit) = env.get("CLINE_MCP_SETTINGS_PATH") {
                PathBuf::from(explicit)
            } else if let Some(data_dir) = env.get("CLINE_DATA_DIR") {
                PathBuf::from(data_dir)
                    .join("settings")
                    .join("cline_mcp_settings.json")
            } else if let Some(cline_dir) = env.get("CLINE_DIR") {
                PathBuf::from(cline_dir)
                    .join("data")
                    .join("settings")
                    .join("cline_mcp_settings.json")
            } else {
                home.join(".cline")
                    .join("data")
                    .join("settings")
                    .join("cline_mcp_settings.json")
            };
            ResolvedTarget::real(path)
        }
        AdapterKind::Amp => ResolvedTarget::real(match scope {
            Scope::User => home.join(".config").join("amp").join("settings.json"),
            Scope::Project => env.cwd().join(".amp").join("settings.json"),
        }),
        AdapterKind::Copilot => match scope {
            Scope::User => ResolvedTarget::real(home.join(".copilot").join("mcp-config.json")),
            Scope::Project => {
                let root = env.cwd();
                let primary = root.join(".mcp.json");
                let secondary = root.join(".github").join("mcp.json");
                ResolvedTarget {
                    path: Some(primary.clone()),
                    display_path: Some(primary.display().to_string()),
                    warnings: vec![format!(
                        "Copilot project configuration is documented at both {} and {}; project scope is print-only because no single noninteractive target was verified",
                        primary.display(),
                        secondary.display()
                    )],
                }
            }
        },
        AdapterKind::MinimaxCode => {
            let path = env
                .get("MINIMAX_DATA_DIR")
                .map(|dir| PathBuf::from(dir).join("mcp.json"))
                .unwrap_or_else(|| home.join(".minimax").join("mcp.json"));
            ResolvedTarget::real(path)
        }
        AdapterKind::Openclaw => {
            let path = if let Some(explicit) = env.get("OPENCLAW_CONFIG_PATH") {
                PathBuf::from(explicit)
            } else if let Some(state_dir) = env.get("OPENCLAW_STATE_DIR") {
                PathBuf::from(state_dir).join("openclaw.json")
            } else {
                let base = env
                    .get("OPENCLAW_HOME")
                    .map(PathBuf::from)
                    .unwrap_or(home);
                let dir = match env.get("OPENCLAW_PROFILE") {
                    Some(profile) if profile != "default" => {
                        base.join(format!(".openclaw-{profile}"))
                    }
                    _ => base.join(".openclaw"),
                };
                dir.join("openclaw.json")
            };
            ResolvedTarget::real(path)
        }
        AdapterKind::Droid => ResolvedTarget::real(match scope {
            Scope::User => home.join(".factory").join("mcp.json"),
            Scope::Project => env.cwd().join(".factory").join("mcp.json"),
        }),
        AdapterKind::Antigravity => ResolvedTarget::real(match scope {
            Scope::User => home
                .join(".gemini")
                .join("config")
                .join("mcp_config.json"),
            Scope::Project => env.cwd().join(".agents").join("mcp_config.json"),
        }),
        AdapterKind::Kiro => ResolvedTarget::real(match scope {
            Scope::User => home.join(".kiro").join("settings").join("mcp.json"),
            Scope::Project => env
                .cwd()
                .join(".kiro")
                .join("settings")
                .join("mcp.json"),
        }),
        AdapterKind::KimiCode => {
            let path = match scope {
                Scope::User => env
                    .get("KIMI_CODE_HOME")
                    .map(|dir| PathBuf::from(dir).join("mcp.json"))
                    .unwrap_or_else(|| home.join(".kimi-code").join("mcp.json")),
                Scope::Project => env.cwd().join(".kimi-code").join("mcp.json"),
            };
            ResolvedTarget::real(path)
        }
        AdapterKind::Windsurf => {
            let new_path = env.app_data()?.join("devin").join("mcp_config.json");
            let legacy_path = home
                .join(".codeium")
                .join("windsurf")
                .join("mcp_config.json");
            let new_exists = new_path.exists();
            let legacy_exists = legacy_path.exists();
            if new_exists && legacy_exists {
                let mut target = ResolvedTarget::real(new_path);
                target.warnings.push(format!(
                    "legacy Windsurf config {} also exists and was left untouched; only the selected new config is written",
                    legacy_path.display()
                ));
                target
            } else if legacy_exists {
                let mut target = ResolvedTarget::real(legacy_path);
                target.warnings.push(
                    "using existing legacy Windsurf/Devin config; the new devin config path was not created"
                        .to_string(),
                );
                target
            } else {
                ResolvedTarget::real(new_path)
            }
        }
        AdapterKind::Grok => ResolvedTarget::real(match scope {
            Scope::User => home.join(".cursor").join("mcp.json"),
            Scope::Project => env.cwd().join(".cursor").join("mcp.json"),
        }),
        AdapterKind::RooCode => match scope {
            Scope::User => ResolvedTarget::virtual_only(
                "VS Code extension storage: mcp_settings.json (exact path varies by VS Code product)".to_string(),
                vec![
                    "Roo Code global settings live in VS Code extension storage as mcp_settings.json; eggsearch never guesses or edits extension storage".to_string(),
                ],
            ),
            Scope::Project => ResolvedTarget::real(env.cwd().join(".roo").join("mcp.json")),
        },
        AdapterKind::ClineVscode => ResolvedTarget::virtual_only(
            ".../User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json"
                .to_string(),
            vec![
                "Cline VS Code extension state is owned by the extension and its storage path varies by VS Code product; this adapter is print-only and distinct from the cline CLI adapter".to_string(),
            ],
        ),
        AdapterKind::Junie => ResolvedTarget::real(match scope {
            Scope::User => env
                .get("JUNIE_HOME")
                .map(|dir| PathBuf::from(dir).join("mcp").join("mcp.json"))
                .unwrap_or_else(|| home.join(".junie").join("mcp").join("mcp.json")),
            Scope::Project => env.cwd().join(".junie").join("mcp").join("mcp.json"),
        }),
        AdapterKind::Goose => {
            let path = if env.platform().is_windows() {
                env.app_data()?
                    .join("Block")
                    .join("goose")
                    .join("config")
                    .join("config.yaml")
            } else {
                env.config_root()?.join("goose").join("config.yaml")
            };
            ResolvedTarget::real(path)
        }
        AdapterKind::Crush => ResolvedTarget::virtual_only(
            "crushrc".to_string(),
            vec![
                "Crush mcp add is a Bash-style crushrc builtin, not a standalone CLI subcommand; eggsearch never edits crushrc".to_string(),
            ],
        ),
    };
    if !adapter.supports_scope(scope) {
        bail!("internal unsupported scope");
    }
    Ok(target)
}

fn unix_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path)
            .map(|meta| meta.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

fn is_executable_for(platform: HostPlatform, path: &Path) -> bool {
    match platform {
        HostPlatform::Windows => path.is_file(),
        HostPlatform::Unix | HostPlatform::MacOs => unix_executable(path),
    }
}

fn pathext_extensions(env: &HostEnv) -> Vec<String> {
    let raw = env.get("PATHEXT").unwrap_or(DEFAULT_PATHEXT);
    let mut extensions = Vec::new();
    for entry in raw.split(';') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let extension = if entry.starts_with('.') {
            entry.to_string()
        } else {
            format!(".{entry}")
        };
        if !extensions
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&extension))
        {
            extensions.push(extension);
        }
    }
    if extensions.is_empty() {
        return DEFAULT_PATHEXT
            .split(';')
            .map(str::to_string)
            .collect::<Vec<_>>();
    }
    extensions
}

fn find_file_case_insensitive(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => {
            let direct = dir.join(name);
            return direct.is_file().then_some(direct);
        }
    };
    let mut exact = None;
    let mut insensitive = Vec::new();
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();
        if file_name.as_ref() == name {
            let path = entry.path();
            if path.is_file() {
                exact = Some(path);
                break;
            }
        } else if file_name.eq_ignore_ascii_case(name) {
            let path = entry.path();
            if path.is_file() {
                insensitive.push((file_name.into_owned(), path));
            }
        }
    }
    if exact.is_some() {
        return exact;
    }
    insensitive.sort_by(|a, b| a.0.cmp(&b.0));
    insensitive.into_iter().next().map(|(_, path)| path)
}

fn resolve_in_dir(env: &HostEnv, dir: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    if env.platform().is_windows() {
        if Path::new(name).extension().is_some() {
            let candidate = find_file_case_insensitive(dir, name)?;
            return is_executable_for(env.platform(), &candidate).then_some(candidate);
        }
        for extension in pathext_extensions(env) {
            let filename = format!("{name}{extension}");
            if let Some(candidate) = find_file_case_insensitive(dir, &filename) {
                if is_executable_for(env.platform(), &candidate) {
                    return Some(candidate);
                }
            }
        }
        return None;
    }
    let candidate = dir.join(name);
    is_executable_for(env.platform(), &candidate).then_some(candidate)
}

pub fn resolve_command(env: &HostEnv, name: &str) -> Option<ResolvedCommand> {
    let path = env.path_var()?;
    std::env::split_paths(path).find_map(|dir| {
        resolve_in_dir(env, &dir, name).map(|path| ResolvedCommand {
            binary: name.to_string(),
            path,
        })
    })
}

pub fn command_available(env: &HostEnv, name: &str) -> bool {
    resolve_command(env, name).is_some()
}

pub fn adapter_available(adapter: &Adapter, env: &HostEnv) -> bool {
    first_available_binary(adapter, env).is_some()
}

pub fn first_available_command(adapter: &Adapter, env: &HostEnv) -> Option<ResolvedCommand> {
    adapter
        .binaries
        .iter()
        .find_map(|binary| resolve_command(env, binary))
}

pub fn first_available_binary(adapter: &Adapter, env: &HostEnv) -> Option<&'static str> {
    adapter
        .binaries
        .iter()
        .copied()
        .find(|binary| command_available(env, binary))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::registry::find_adapter;
    use tempfile::tempdir;

    fn target_path(env: &HostEnv, id: &str) -> PathBuf {
        let adapter = find_adapter(id).unwrap_or_else(|| panic!("missing adapter {id}"));
        resolve_target(adapter, Scope::User, env)
            .unwrap_or_else(|error| panic!("{id} target: {error}"))
            .path
            .unwrap_or_else(|| panic!("{id} has no target path"))
    }

    fn write_file(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, b"test").unwrap();
    }

    fn windows_env(root: &Path, bin: &Path, pathext: Option<&str>) -> HostEnv {
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        let home = home.to_string_lossy().to_string();
        let path = bin.to_string_lossy().to_string();
        match pathext {
            Some(pathext) => HostEnv::for_test_platform(
                root,
                &[
                    ("HOME", home.as_str()),
                    ("PATH", path.as_str()),
                    ("PATHEXT", pathext),
                ],
                HostPlatform::Windows,
            ),
            None => HostEnv::for_test_platform(
                root,
                &[("HOME", home.as_str()), ("PATH", path.as_str())],
                HostPlatform::Windows,
            ),
        }
    }

    #[test]
    fn config_roots_preserve_existing_three_and_new_adapter_paths() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let xdg = dir.path().join("xdg");
        let appdata = dir.path().join("appdata");
        fs::create_dir_all(&home).unwrap();
        let home_str = home.to_string_lossy().to_string();
        let xdg_str = xdg.to_string_lossy().to_string();
        let appdata_str = appdata.to_string_lossy().to_string();

        let mac = HostEnv::for_test_platform(
            dir.path(),
            &[
                ("HOME", home_str.as_str()),
                ("XDG_CONFIG_HOME", xdg_str.as_str()),
            ],
            HostPlatform::MacOs,
        );
        let mac_baseline = home.join("Library").join("Application Support");
        assert_eq!(
            target_path(&mac, "codegg"),
            mac_baseline.join("codegg").join("config.json")
        );
        assert_eq!(
            target_path(&mac, "zed"),
            mac_baseline.join("Zed").join("settings.json")
        );
        assert_eq!(
            target_path(&mac, "opencode"),
            mac_baseline.join("opencode").join("opencode.json")
        );
        assert_eq!(
            target_path(&mac, "amp"),
            home.join(".config").join("amp").join("settings.json")
        );
        assert_eq!(
            target_path(&mac, "goose"),
            xdg.join("goose").join("config.yaml")
        );

        let mac_no_xdg = HostEnv::for_test_platform(
            dir.path(),
            &[("HOME", home_str.as_str())],
            HostPlatform::MacOs,
        );
        assert_eq!(
            target_path(&mac_no_xdg, "codegg"),
            mac_baseline.join("codegg").join("config.json")
        );
        assert_eq!(
            target_path(&mac_no_xdg, "amp"),
            home.join(".config").join("amp").join("settings.json")
        );

        let linux = HostEnv::for_test_platform(
            dir.path(),
            &[
                ("HOME", home_str.as_str()),
                ("XDG_CONFIG_HOME", xdg_str.as_str()),
            ],
            HostPlatform::Unix,
        );
        assert_eq!(
            target_path(&linux, "codegg"),
            xdg.join("codegg").join("config.json")
        );
        assert_eq!(
            target_path(&linux, "zed"),
            xdg.join("Zed").join("settings.json")
        );
        assert_eq!(
            target_path(&linux, "opencode"),
            xdg.join("opencode").join("opencode.json")
        );
        assert_eq!(
            target_path(&linux, "goose"),
            xdg.join("goose").join("config.yaml")
        );

        let windows = HostEnv::for_test_platform(
            dir.path(),
            &[
                ("HOME", home_str.as_str()),
                ("APPDATA", appdata_str.as_str()),
            ],
            HostPlatform::Windows,
        );
        assert_eq!(
            target_path(&windows, "codegg"),
            appdata.join("codegg").join("config.json")
        );
        assert_eq!(
            target_path(&windows, "zed"),
            appdata.join("Zed").join("settings.json")
        );
        assert_eq!(
            target_path(&windows, "opencode"),
            appdata.join("opencode").join("opencode.json")
        );
        assert_eq!(
            target_path(&windows, "goose"),
            appdata
                .join("Block")
                .join("goose")
                .join("config")
                .join("config.yaml")
        );
        assert_eq!(
            target_path(&windows, "amp"),
            home.join(".config").join("amp").join("settings.json")
        );
    }

    #[test]
    fn windows_pathext_resolution_orders_extensions_and_captures_explicit_names() {
        let dir = tempdir().unwrap();
        let bin = dir.path().join("bin");
        write_file(&bin.join("codex.cmd"));
        write_file(&bin.join("codex.exe"));
        let env = windows_env(dir.path(), &bin, None);
        let resolved = resolve_command(&env, "codex").unwrap();
        assert_eq!(resolved.binary, "codex");
        assert_eq!(resolved.path, bin.join("codex.exe"));

        let env = windows_env(dir.path(), &bin, Some(".CMD;.EXE"));
        let resolved = resolve_command(&env, "codex").unwrap();
        assert_eq!(resolved.path, bin.join("codex.cmd"));

        write_file(&bin.join("tool.cmd"));
        let env = windows_env(dir.path(), &bin, Some(".EXE"));
        let resolved = resolve_command(&env, "tool.cmd").unwrap();
        assert_eq!(resolved.path, bin.join("tool.cmd"));
        assert!(resolve_command(&env, "missing").is_none());

        write_file(&bin.join("onlycmd.cmd"));
        let env = windows_env(dir.path(), &bin, None);
        assert_eq!(
            resolve_command(&env, "onlycmd").unwrap().path,
            bin.join("onlycmd.cmd")
        );
        write_file(&bin.join("batchonly.bat"));
        write_file(&bin.join("batchonly.cmd"));
        let env = windows_env(dir.path(), &bin, None);
        assert_eq!(
            resolve_command(&env, "batchonly").unwrap().path,
            bin.join("batchonly.bat")
        );
        let env = windows_env(dir.path(), &bin, Some(".EXE"));
        assert_eq!(
            resolve_command(&env, "batchonly.bat").unwrap().path,
            bin.join("batchonly.bat")
        );
        assert!(is_executable_for(
            HostPlatform::Windows,
            &bin.join("codex.cmd")
        ));
    }

    #[test]
    fn windows_adapter_selection_reports_first_declared_installed_binary() {
        let dir = tempdir().unwrap();
        let bin = dir.path().join("bin");
        write_file(&bin.join("code-insiders.cmd"));
        let env = windows_env(dir.path(), &bin, None);
        let adapter = find_adapter("vscode").unwrap();
        let resolved = first_available_command(adapter, &env).unwrap();
        assert_eq!(resolved.binary, "code-insiders");
        assert_eq!(resolved.path, bin.join("code-insiders.cmd"));
        assert!(adapter_available(adapter, &env));

        write_file(&bin.join("code.cmd"));
        let resolved = first_available_command(adapter, &env).unwrap();
        assert_eq!(resolved.binary, "code");
        assert_eq!(resolved.path, bin.join("code.cmd"));
        assert_eq!(first_available_binary(adapter, &env), Some("code"));
    }

    #[cfg(unix)]
    #[test]
    fn unix_resolution_requires_executable_bit() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempdir().unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let path = bin.join("opencode");
        fs::write(&path, b"#!/bin/sh\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let home = dir.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let path_var = bin.to_string_lossy().to_string();
        let home_var = home.to_string_lossy().to_string();
        let env = HostEnv::for_test_platform(
            dir.path(),
            &[("HOME", home_var.as_str()), ("PATH", path_var.as_str())],
            HostPlatform::Unix,
        );
        assert!(resolve_command(&env, "opencode").is_none());

        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let resolved = resolve_command(&env, "opencode").unwrap();
        assert_eq!(resolved.binary, "opencode");
        assert_eq!(resolved.path, path);
        let adapter = find_adapter("opencode").unwrap();
        assert_eq!(first_available_command(adapter, &env).unwrap().path, path);
    }
}

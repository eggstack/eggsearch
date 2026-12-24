#![cfg(feature = "mock")]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

const HTTP_ENDPOINT: &str = "http://127.0.0.1:11320/mcp";

struct Env {
    root: TempDir,
    home: PathBuf,
    config: PathBuf,
    project: PathBuf,
    fake_bin: PathBuf,
    eggsearch: PathBuf,
    copied: std::cell::Cell<bool>,
}

impl Env {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let config = root.path().join("config");
        let project = root.path().join("project");
        let fake_bin = root.path().join("fakebin");
        let install = root.path().join("install");
        for dir in [&home, &config, &project, &fake_bin, &install] {
            fs::create_dir_all(dir).unwrap();
        }
        #[cfg(unix)]
        let project = fs::canonicalize(&project).unwrap();
        let eggsearch = install.join(if cfg!(windows) {
            "eggsearch.exe"
        } else {
            "eggsearch"
        });
        Self {
            root,
            home,
            config,
            project,
            fake_bin,
            eggsearch,
            copied: std::cell::Cell::new(false),
        }
    }

    fn ensure_eggsearch(&self) {
        if self.copied.get() {
            return;
        }
        if let Some(parent) = self.eggsearch.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_eggsearch"), &self.eggsearch).unwrap();
        }
        #[cfg(not(unix))]
        {
            fs::copy(env!("CARGO_BIN_EXE_eggsearch"), &self.eggsearch).unwrap();
        }
        make_executable(&self.eggsearch);
        self.copied.set(true);
    }

    fn reset_state(&self) {
        for dir in [&self.home, &self.config, &self.project] {
            if dir.exists() {
                fs::remove_dir_all(dir).unwrap();
            }
            fs::create_dir_all(dir).unwrap();
        }
        for entry in fs::read_dir(self.root.path()).unwrap() {
            let entry = entry.unwrap();
            if entry.path().is_file() {
                fs::remove_file(entry.path()).unwrap();
            }
        }
    }

    fn path_env(&self) -> String {
        self.fake_bin.display().to_string()
    }

    fn baseline_root(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.home.join("Library").join("Application Support")
        } else if cfg!(windows) {
            self.home.join("AppData").join("Roaming")
        } else {
            self.config.clone()
        }
    }

    fn run(&self, args: &[String]) -> Output {
        self.run_env(args, &[])
    }

    fn run_env(&self, args: &[String], envs: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_eggsearch"));
        command.args(args);
        command.current_dir(&self.project);
        command.env_clear();
        command.env("HOME", &self.home);
        command.env("XDG_CONFIG_HOME", &self.config);
        command.env("PATH", self.path_env());
        command.env("RUST_LOG", "off");
        for (key, value) in envs {
            if value.is_empty() {
                command.env_remove(key);
            } else {
                command.env(key, value);
            }
        }
        command.output().unwrap()
    }

    fn preview(&self, id: &str, transport: &str, scope: &str) -> Value {
        self.preview_env(id, transport, scope, &[])
    }

    fn preview_env(&self, id: &str, transport: &str, scope: &str, envs: &[(&str, &str)]) -> Value {
        let args = vec![
            "integrate".to_string(),
            id.to_string(),
            "--transport".to_string(),
            transport.to_string(),
            "--scope".to_string(),
            scope.to_string(),
            "--json".to_string(),
            "--executable".to_string(),
            "/opt/eggsearch".to_string(),
        ];
        let output = self.run_env(&args, envs);
        assert!(
            output.status.success(),
            "preview {id} {transport} {scope} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!(
                "preview JSON parse failed for {id}: {error}; stdout={}",
                String::from_utf8_lossy(&output.stdout)
            )
        })
    }

    fn apply_args(&self, id: &str, transport: &str, scope: &str) -> Vec<String> {
        self.ensure_eggsearch();
        vec![
            "integrate".to_string(),
            id.to_string(),
            "--transport".to_string(),
            transport.to_string(),
            "--scope".to_string(),
            scope.to_string(),
            "--apply".to_string(),
            "--json".to_string(),
            "--executable".to_string(),
            self.eggsearch.display().to_string(),
        ]
    }

    fn apply(&self, id: &str, transport: &str, scope: &str, envs: &[(&str, &str)]) -> Output {
        self.run_env(&self.apply_args(id, transport, scope), envs)
    }

    fn apply_executable(
        &self,
        id: &str,
        transport: &str,
        scope: &str,
        executable: &str,
        envs: &[(&str, &str)],
    ) -> Output {
        let args = vec![
            "integrate".to_string(),
            id.to_string(),
            "--transport".to_string(),
            transport.to_string(),
            "--scope".to_string(),
            scope.to_string(),
            "--apply".to_string(),
            "--json".to_string(),
            "--executable".to_string(),
            executable.to_string(),
        ];
        self.run_env(&args, envs)
    }

    fn parse_json(&self, output: &Output, label: &str) -> Value {
        serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!(
                "{label} JSON parse failed: {error}; stdout={} stderr={}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        })
    }

    fn script(&self, name: &str, body: &str) -> PathBuf {
        self.ensure_eggsearch();
        let path = self.fake_bin.join(name);
        let log = self.root.path().join(format!("{name}.log"));
        let script = format!(
            "#!/bin/sh\nLOG=\"{}\"; EGG=\"{}\"; export LOG EGG\n{}\n",
            log.display(),
            self.eggsearch.display(),
            body
        );
        fs::write(&path, script).unwrap();
        make_executable(&path);
        path
    }

    fn marker(&self, name: &str) {
        self.script(name, "printf '%s\\n' \"$*\" >> \"$LOG\"\nexit 0");
    }

    fn log(&self, name: &str) -> String {
        fs::read_to_string(self.root.path().join(format!("{name}.log"))).unwrap_or_default()
    }

    fn resolve(&self, template: &str) -> String {
        template
            .replace("$HOME", &self.home.display().to_string())
            .replace("$CONFIG", &self.config.display().to_string())
            .replace("$PROJECT", &self.project.display().to_string())
            .replace("$BASELINE", &self.baseline_root().display().to_string())
    }

    fn assert_tree_unmodified_empty(&self) {
        for dir in [&self.home, &self.config, &self.project] {
            assert!(
                fs::read_dir(dir).unwrap().next().is_none(),
                "expected no files written under {}",
                dir.display()
            );
        }
    }
}

fn make_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

struct AdapterExpect {
    id: &'static str,
    aliases: &'static [&'static str],
    scopes: &'static [&'static str],
    user_path: Option<&'static str>,
    project_path: Option<&'static str>,
    user_strategy: &'static str,
    project_strategy: Option<&'static str>,
}

const ADAPTER_EXPECTATIONS: &[AdapterExpect] = &[
    AdapterExpect {
        id: "codegg",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("$BASELINE/codegg/config.json"),
        project_path: None,
        user_strategy: "json-atomic-backup",
        project_strategy: None,
    },
    AdapterExpect {
        id: "zed",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("$BASELINE/Zed/settings.json"),
        project_path: None,
        user_strategy: "print-only",
        project_strategy: None,
    },
    AdapterExpect {
        id: "codex",
        aliases: &[],
        scopes: &["user"],
        user_path: None,
        project_path: None,
        user_strategy: "native-cli",
        project_strategy: None,
    },
    AdapterExpect {
        id: "claude",
        aliases: &[],
        scopes: &["user"],
        user_path: None,
        project_path: None,
        user_strategy: "native-cli",
        project_strategy: None,
    },
    AdapterExpect {
        id: "cursor",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.cursor/mcp.json"),
        project_path: Some("$PROJECT/.cursor/mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "vscode",
        aliases: &[],
        scopes: &["user"],
        user_path: None,
        project_path: None,
        user_strategy: "native-cli",
        project_strategy: None,
    },
    AdapterExpect {
        id: "opencode",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("$BASELINE/opencode/opencode.json"),
        project_path: None,
        user_strategy: "json-atomic-backup",
        project_strategy: None,
    },
    AdapterExpect {
        id: "gemini",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.gemini/settings.json"),
        project_path: Some("$PROJECT/.gemini/settings.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "qwen",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.qwen/settings.json"),
        project_path: Some("$PROJECT/.qwen/settings.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "kilo",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$CONFIG/kilo/kilo.json"),
        project_path: Some("$PROJECT/kilo.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("print-only"),
    },
    AdapterExpect {
        id: "cline",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("$HOME/.cline/data/settings/cline_mcp_settings.json"),
        project_path: None,
        user_strategy: "json-atomic-backup",
        project_strategy: None,
    },
    AdapterExpect {
        id: "amp",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.config/amp/settings.json"),
        project_path: Some("$PROJECT/.amp/settings.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "copilot",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.copilot/mcp-config.json"),
        project_path: Some("$PROJECT/.mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("print-only"),
    },
    AdapterExpect {
        id: "minimax-code",
        aliases: &["mcode"],
        scopes: &["user"],
        user_path: Some("$HOME/.minimax/mcp.json"),
        project_path: None,
        user_strategy: "json-atomic-backup",
        project_strategy: None,
    },
    AdapterExpect {
        id: "openclaw",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("$HOME/.openclaw/openclaw.json"),
        project_path: None,
        user_strategy: "json-atomic-backup",
        project_strategy: None,
    },
    AdapterExpect {
        id: "hermes",
        aliases: &[],
        scopes: &["user"],
        user_path: None,
        project_path: None,
        user_strategy: "native-cli",
        project_strategy: None,
    },
    AdapterExpect {
        id: "droid",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.factory/mcp.json"),
        project_path: Some("$PROJECT/.factory/mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "antigravity",
        aliases: &["agy"],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.gemini/config/mcp_config.json"),
        project_path: Some("$PROJECT/.agents/mcp_config.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "kiro",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.kiro/settings/mcp.json"),
        project_path: Some("$PROJECT/.kiro/settings/mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "kimi-code",
        aliases: &["kimi"],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.kimi-code/mcp.json"),
        project_path: Some("$PROJECT/.kimi-code/mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "windsurf",
        aliases: &["devin"],
        scopes: &["user"],
        user_path: Some("$CONFIG/devin/mcp_config.json"),
        project_path: None,
        user_strategy: "json-atomic-backup",
        project_strategy: None,
    },
    AdapterExpect {
        id: "grok",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.cursor/mcp.json"),
        project_path: Some("$PROJECT/.cursor/mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "roo-code",
        aliases: &["roo"],
        scopes: &["user", "project"],
        user_path: Some("contains:mcp_settings.json"),
        project_path: Some("$PROJECT/.roo/mcp.json"),
        user_strategy: "print-only",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "cline-vscode",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("contains:saoudrizwan.claude-dev/settings/cline_mcp_settings.json"),
        project_path: None,
        user_strategy: "print-only",
        project_strategy: None,
    },
    AdapterExpect {
        id: "junie",
        aliases: &[],
        scopes: &["user", "project"],
        user_path: Some("$HOME/.junie/mcp/mcp.json"),
        project_path: Some("$PROJECT/.junie/mcp/mcp.json"),
        user_strategy: "json-atomic-backup",
        project_strategy: Some("json-atomic-backup"),
    },
    AdapterExpect {
        id: "goose",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("$CONFIG/goose/config.yaml"),
        project_path: None,
        user_strategy: "print-only",
        project_strategy: None,
    },
    AdapterExpect {
        id: "crush",
        aliases: &[],
        scopes: &["user"],
        user_path: Some("crushrc"),
        project_path: None,
        user_strategy: "print-only",
        project_strategy: None,
    },
];

fn assert_path(env: &Env, actual: Option<&str>, expected: Option<&str>, label: &str) {
    match expected {
        None => assert_eq!(actual, None, "{label}"),
        Some(template) => {
            let actual = actual.unwrap_or_else(|| panic!("{label} missing config path"));
            if let Some(fragment) = template.strip_prefix("contains:") {
                assert!(
                    actual.contains(fragment),
                    "{label}: {actual} lacks {fragment}"
                );
            } else {
                assert_eq!(actual, env.resolve(template), "{label}");
            }
        }
    }
}

fn assert_report_preview(
    env: &Env,
    report: &Value,
    item: &AdapterExpect,
    transport: &str,
    scope: &str,
    strategy: &str,
) {
    for field in [
        "client",
        "transport",
        "available",
        "applied",
        "verified",
        "apply_mode",
        "config_path",
        "command",
        "configuration",
        "message",
        "scope",
        "strategy",
        "harness_readback",
        "harness_readback_detail",
        "warnings",
        "manual_command",
        "manual_snippet",
        "backup_path",
    ] {
        assert!(
            report.get(field).is_some(),
            "missing field {field} for {}",
            item.id
        );
    }
    assert_eq!(report["client"], item.id);
    assert_eq!(report["transport"], transport);
    assert_eq!(report["scope"], scope);
    assert_eq!(report["strategy"], strategy);
    assert_eq!(report["applied"], false);
    assert_eq!(report["verified"], false);
    assert_eq!(report["harness_readback"], "not_run");
    assert!(report["harness_readback_detail"]
        .as_str()
        .is_some_and(|s| !s.is_empty()));
    assert_eq!(
        report["message"],
        "rendered only; pass --apply to register and verify"
    );
    assert_eq!(report["backup_path"], Value::Null);
    let expected_path = if scope == "user" {
        item.user_path
    } else {
        item.project_path
    };
    assert_path(
        env,
        report["config_path"].as_str(),
        expected_path,
        &format!("{} {scope}", item.id),
    );
    match strategy {
        "native-cli" => assert!(report["command"]
            .as_array()
            .is_some_and(|args| !args.is_empty())),
        "json-atomic-backup" => assert!(report["configuration"].is_object()),
        _ => assert!(report["configuration"].is_object() || report["manual_snippet"].is_string()),
    }
}

#[test]
fn integrate_list_reports_full_additive_inventory() {
    let env = Env::new();
    let output = env.run(&["integrate".into(), "list".into(), "--json".into()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let list: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(list.len(), 27);
    let expected_ids: Vec<&str> = ADAPTER_EXPECTATIONS.iter().map(|item| item.id).collect();
    let actual_ids: Vec<&str> = list
        .iter()
        .map(|item| item["client"].as_str().unwrap())
        .collect();
    assert_eq!(actual_ids, expected_ids);
    let legacy_apply_modes = [
        ("codegg", "json-atomic-backup"),
        ("zed", "print-only"),
        ("codex", "native-cli"),
        ("claude", "native-cli"),
        ("cursor", "json-atomic-backup"),
        ("vscode", "native-cli"),
        ("opencode", "json-atomic-backup-if-json"),
    ];
    for summary in &list {
        let id = summary["client"].as_str().unwrap();
        for field in [
            "available",
            "stdio",
            "http",
            "apply_mode",
            "aliases",
            "scopes",
            "readback",
            "strategies",
        ] {
            assert!(summary.get(field).is_some(), "summary {id} missing {field}");
        }
        assert_eq!(summary["available"], false);
        assert_eq!(summary["stdio"], true);
        assert_eq!(summary["http"], true);
        let expect = ADAPTER_EXPECTATIONS
            .iter()
            .find(|item| item.id == id)
            .unwrap();
        let aliases: Vec<&str> = summary["aliases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a.as_str().unwrap())
            .collect();
        assert_eq!(aliases, expect.aliases);
        let scopes: Vec<&str> = summary["scopes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect();
        assert_eq!(scopes, expect.scopes);
        assert!(!summary["readback"].as_str().unwrap().is_empty());
        assert!(!summary["strategies"].as_array().unwrap().is_empty());
        if let Some((_, mode)) = legacy_apply_modes.iter().find(|(legacy, _)| *legacy == id) {
            assert_eq!(summary["apply_mode"], *mode);
        }
    }
    let text = env.run(&["integrate".into(), "list".into()]);
    assert!(text.status.success());
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.contains("client\tavailable\tstdio\thttp\tapply-mode"));
    assert!(text.contains("minimax-code"));
    assert!(text.contains("mcode"));
    env.assert_tree_unmodified_empty();
}

#[test]
fn all_adapters_preview_declared_scopes_and_transports() {
    let env = Env::new();
    for item in ADAPTER_EXPECTATIONS {
        for transport in ["stdio", "http"] {
            let report = env.preview(item.id, transport, "user");
            assert_report_preview(&env, &report, item, transport, "user", item.user_strategy);
            if item.scopes.contains(&"project") {
                let strategy = item.project_strategy.unwrap();
                let report = env.preview(item.id, transport, "project");
                assert_report_preview(&env, &report, item, transport, "project", strategy);
            }
        }
        for alias in item.aliases {
            let report = env.preview(alias, "stdio", "user");
            assert_eq!(report["client"], item.id);
        }
    }
    env.assert_tree_unmodified_empty();
}

#[test]
fn unknown_harness_unsupported_scope_and_list_apply_fail_closed() {
    let env = Env::new();
    let unknown = env.run(&["integrate".into(), "not-a-harness".into()]);
    assert!(!unknown.status.success());
    let stderr = String::from_utf8_lossy(&unknown.stderr);
    assert!(stderr.contains("unknown harness"));
    assert!(stderr.contains("minimax-code"));
    for item in ADAPTER_EXPECTATIONS {
        if item.scopes == ["user"] {
            let output = env.run(&[
                "integrate".into(),
                item.id.into(),
                "--scope".into(),
                "project".into(),
            ]);
            assert!(!output.status.success(), "{} project should fail", item.id);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.contains("does not support scope 'project'"),
                "{stderr}"
            );
            assert!(stderr.contains("supported scopes: user"), "{stderr}");
        }
    }
    let read_only = env.run(&["integrate".into(), "list".into(), "--apply".into()]);
    assert!(!read_only.status.success());
    assert!(String::from_utf8_lossy(&read_only.stderr).contains("read-only"));
    env.assert_tree_unmodified_empty();
}

#[test]
fn path_overrides_resolve_per_adapter_precedence() {
    let env = Env::new();
    let cline_explicit = env.resolve("$HOME/custom-cline.json");
    let report = env.preview_env(
        "cline",
        "stdio",
        "user",
        &[("CLINE_MCP_SETTINGS_PATH", &cline_explicit)],
    );
    assert_eq!(report["config_path"], cline_explicit);
    let report = env.preview_env(
        "cline",
        "stdio",
        "user",
        &[("CLINE_DATA_DIR", "/data-root")],
    );
    assert_eq!(
        report["config_path"],
        "/data-root/settings/cline_mcp_settings.json"
    );
    let report = env.preview_env("cline", "stdio", "user", &[("CLINE_DIR", "/cline-root")]);
    assert_eq!(
        report["config_path"],
        "/cline-root/data/settings/cline_mcp_settings.json"
    );
    let report = env.preview_env(
        "cline",
        "stdio",
        "user",
        &[
            ("CLINE_DIR", "/cline-root"),
            ("CLINE_DATA_DIR", "/data-root"),
        ],
    );
    assert_eq!(
        report["config_path"],
        "/data-root/settings/cline_mcp_settings.json"
    );

    let report = env.preview_env(
        "kilo",
        "stdio",
        "user",
        &[("KILO_CONFIG_DIR", "/kilo-root")],
    );
    assert_eq!(report["config_path"], "/kilo-root/kilo.json");
    assert_eq!(report["strategy"], "json-atomic-backup");
    let kilo_root = env.root.path().join("kilo-root");
    fs::create_dir_all(&kilo_root).unwrap();
    fs::write(kilo_root.join("kilo.jsonc"), "{}\n").unwrap();
    let kilo_dir = kilo_root.display().to_string();
    let report = env.preview_env("kilo", "stdio", "user", &[("KILO_CONFIG_DIR", &kilo_dir)]);
    assert_eq!(
        report["config_path"],
        kilo_root.join("kilo.jsonc").display().to_string()
    );
    assert_eq!(report["strategy"], "print-only");
    env.marker("kilo");
    let report = env.preview_env("kilo", "stdio", "user", &[("KILO_CONFIG_DIR", &kilo_dir)]);
    assert_eq!(report["strategy"], "native-cli");

    let report = env.preview_env(
        "minimax-code",
        "stdio",
        "user",
        &[("MINIMAX_DATA_DIR", "/minimax-data")],
    );
    assert_eq!(report["config_path"], "/minimax-data/mcp.json");

    let report = env.preview_env(
        "kimi-code",
        "stdio",
        "user",
        &[("KIMI_CODE_HOME", "/kimi-home")],
    );
    assert_eq!(report["config_path"], "/kimi-home/mcp.json");
    let report = env.preview_env("junie", "stdio", "user", &[("JUNIE_HOME", "/junie-home")]);
    assert_eq!(report["config_path"], "/junie-home/mcp/mcp.json");

    let report = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[("OPENCLAW_CONFIG_PATH", "/openclaw/custom.json")],
    );
    assert_eq!(report["config_path"], "/openclaw/custom.json");
    let report = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[("OPENCLAW_STATE_DIR", "/openclaw/state")],
    );
    assert_eq!(report["config_path"], "/openclaw/state/openclaw.json");
    let report = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[
            ("OPENCLAW_HOME", "/openclaw/home"),
            ("OPENCLAW_PROFILE", "work"),
        ],
    );
    assert_eq!(
        report["config_path"],
        "/openclaw/home/.openclaw-work/openclaw.json"
    );
    let report = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[
            ("OPENCLAW_HOME", "/openclaw/home"),
            ("OPENCLAW_PROFILE", "default"),
        ],
    );
    assert_eq!(
        report["config_path"],
        "/openclaw/home/.openclaw/openclaw.json"
    );
    let report = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[
            ("OPENCLAW_STATE_DIR", "/openclaw/state"),
            ("OPENCLAW_CONFIG_PATH", "/openclaw/file.json"),
        ],
    );
    assert_eq!(report["config_path"], "/openclaw/file.json");

    let opencode_jsonc = env.baseline_root().join("opencode").join("opencode.jsonc");
    fs::create_dir_all(opencode_jsonc.parent().unwrap()).unwrap();
    fs::write(&opencode_jsonc, "{}\n").unwrap();
    let report = env.preview("opencode", "stdio", "user");
    assert_eq!(report["config_path"], opencode_jsonc.display().to_string());
    assert_eq!(report["strategy"], "print-only");

    let legacy = env
        .home
        .join(".codeium")
        .join("windsurf")
        .join("mcp_config.json");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&legacy, "{}\n").unwrap();
    let report = env.preview("windsurf", "stdio", "user");
    assert_eq!(report["config_path"], legacy.display().to_string());
    assert!(!report["warnings"].as_array().unwrap().is_empty());
    let new_path = env.config.join("devin").join("mcp_config.json");
    fs::create_dir_all(new_path.parent().unwrap()).unwrap();
    fs::write(&new_path, "{}\n").unwrap();
    let report = env.preview("windsurf", "stdio", "user");
    assert_eq!(report["config_path"], new_path.display().to_string());
    let warnings = report["warnings"].as_array().unwrap();
    assert!(warnings
        .iter()
        .any(|warning| warning.as_str().unwrap().contains("legacy")));
}

#[test]
fn http_configuration_schemas_are_pinned() {
    let env = Env::new();
    let check = |id: &str, scope: &str, expected: Value| {
        let report = env.preview(id, "http", scope);
        assert_eq!(
            report["configuration"], expected,
            "{id} {scope} HTTP schema"
        );
    };
    check("cursor", "user", serde_json::json!({"url": HTTP_ENDPOINT}));
    check("grok", "user", serde_json::json!({"url": HTTP_ENDPOINT}));
    check(
        "codegg",
        "user",
        serde_json::json!({"search":{"backend":"eggsearch"},"mcp":{"eggsearch":{"type":"remote","url":HTTP_ENDPOINT,"enabled":true}}}),
    );
    check("zed", "user", serde_json::json!({"url": HTTP_ENDPOINT}));
    check(
        "opencode",
        "user",
        serde_json::json!({"type":"remote","url":HTTP_ENDPOINT,"oauth":false}),
    );
    check(
        "kilo",
        "user",
        serde_json::json!({"type":"remote","url":HTTP_ENDPOINT}),
    );
    check(
        "gemini",
        "user",
        serde_json::json!({"url":HTTP_ENDPOINT,"type":"http"}),
    );
    check("qwen", "user", serde_json::json!({"httpUrl":HTTP_ENDPOINT}));
    check(
        "cline",
        "user",
        serde_json::json!({"type":"streamableHttp","url":HTTP_ENDPOINT}),
    );
    check("amp", "user", serde_json::json!({"url":HTTP_ENDPOINT}));
    check(
        "copilot",
        "user",
        serde_json::json!({"type":"http","url":HTTP_ENDPOINT}),
    );
    check(
        "minimax-code",
        "user",
        serde_json::json!({"type":"streamable-http","url":HTTP_ENDPOINT,"enabled":true}),
    );
    check(
        "openclaw",
        "user",
        serde_json::json!({"url":HTTP_ENDPOINT,"transport":"streamable-http"}),
    );
    check("droid", "user", serde_json::json!({"url":HTTP_ENDPOINT}));
    check(
        "antigravity",
        "user",
        serde_json::json!({"serverUrl":HTTP_ENDPOINT}),
    );
    check("kiro", "user", serde_json::json!({"url":HTTP_ENDPOINT}));
    check(
        "kimi-code",
        "user",
        serde_json::json!({"url":HTTP_ENDPOINT}),
    );
    check(
        "windsurf",
        "user",
        serde_json::json!({"serverUrl":HTTP_ENDPOINT}),
    );
    check(
        "roo-code",
        "project",
        serde_json::json!({"type":"streamable-http","url":HTTP_ENDPOINT}),
    );
    check(
        "cline-vscode",
        "user",
        serde_json::json!({"type":"streamableHttp","url":HTTP_ENDPOINT}),
    );
    check("junie", "user", serde_json::json!({"url":HTTP_ENDPOINT}));
    let goose = env.preview("goose", "http", "user");
    assert!(goose["manual_snippet"]
        .as_str()
        .unwrap()
        .contains(&format!("uri: {HTTP_ENDPOINT}")));
    let crush = env.preview("crush", "http", "user");
    assert!(crush["manual_snippet"]
        .as_str()
        .unwrap()
        .contains(&format!("--url {HTTP_ENDPOINT}")));
}

fn install_marker_bins(env: &Env) {
    for name in [
        "codex", "claude", "code", "gemini", "qwen", "kilo", "cline", "amp", "copilot", "opencode",
        "agy", "kiro-cli", "droid", "grok", "hermes",
    ] {
        env.marker(name);
    }
}

#[test]
fn native_commands_are_argv_pinned_for_every_native_adapter() {
    let env = Env::new();
    install_marker_bins(&env);
    let check = |id: &str, transport: &str, scope: &str, expected: &[&str]| {
        let report = env.preview(id, transport, scope);
        assert_eq!(report["strategy"], "native-cli", "{id} {transport} {scope}");
        let command: Vec<&str> = report["command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command, expected, "{id} {transport} {scope}");
    };
    check(
        "codex",
        "stdio",
        "user",
        &[
            "codex",
            "mcp",
            "add",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "codex",
        "http",
        "user",
        &["codex", "mcp", "add", "eggsearch", "--url", HTTP_ENDPOINT],
    );
    check(
        "claude",
        "stdio",
        "user",
        &[
            "claude",
            "mcp",
            "add",
            "--scope",
            "user",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "claude",
        "http",
        "user",
        &[
            "claude",
            "mcp",
            "add",
            "--scope",
            "user",
            "--transport",
            "http",
            "eggsearch",
            HTTP_ENDPOINT,
        ],
    );
    let vscode = env.preview("vscode", "stdio", "user");
    assert_eq!(vscode["command"][0], "code");
    assert_eq!(vscode["command"][1], "--add-mcp");
    let entry: Value = serde_json::from_str(vscode["command"][2].as_str().unwrap()).unwrap();
    assert_eq!(
        entry,
        serde_json::json!({"name":"eggsearch","type":"stdio","command":"/opt/eggsearch","args":["mcp","stdio"]})
    );
    let vscode_http = env.preview("vscode", "http", "user");
    let entry: Value = serde_json::from_str(vscode_http["command"][2].as_str().unwrap()).unwrap();
    assert_eq!(
        entry,
        serde_json::json!({"name":"eggsearch","type":"http","url":HTTP_ENDPOINT})
    );
    check(
        "gemini",
        "stdio",
        "user",
        &[
            "gemini",
            "mcp",
            "add",
            "-s",
            "user",
            "eggsearch",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "gemini",
        "stdio",
        "project",
        &[
            "gemini",
            "mcp",
            "add",
            "-s",
            "project",
            "eggsearch",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "gemini",
        "http",
        "user",
        &[
            "gemini",
            "mcp",
            "add",
            "-s",
            "user",
            "--transport",
            "http",
            "eggsearch",
            HTTP_ENDPOINT,
        ],
    );
    check(
        "qwen",
        "stdio",
        "user",
        &[
            "qwen",
            "mcp",
            "add",
            "--scope",
            "user",
            "eggsearch",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "qwen",
        "stdio",
        "project",
        &[
            "qwen",
            "mcp",
            "add",
            "--scope",
            "project",
            "eggsearch",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "qwen",
        "http",
        "project",
        &[
            "qwen",
            "mcp",
            "add",
            "--scope",
            "project",
            "--transport",
            "http",
            "eggsearch",
            HTTP_ENDPOINT,
        ],
    );
    check(
        "kilo",
        "stdio",
        "user",
        &[
            "kilo",
            "mcp",
            "add",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "kilo",
        "http",
        "user",
        &["kilo", "mcp", "add", "eggsearch", "--url", HTTP_ENDPOINT],
    );
    let kilo_project = env.preview("kilo", "stdio", "project");
    assert_eq!(kilo_project["strategy"], "print-only");
    check(
        "cline",
        "stdio",
        "user",
        &[
            "cline",
            "mcp",
            "add",
            "eggsearch",
            "--yes",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "cline",
        "http",
        "user",
        &[
            "cline",
            "mcp",
            "add",
            "eggsearch",
            HTTP_ENDPOINT,
            "--transport",
            "http",
            "--yes",
        ],
    );
    check(
        "amp",
        "stdio",
        "user",
        &[
            "amp",
            "mcp",
            "add",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "amp",
        "http",
        "user",
        &["amp", "mcp", "add", "eggsearch", HTTP_ENDPOINT],
    );
    let amp_project = env.preview("amp", "stdio", "project");
    assert_eq!(amp_project["strategy"], "json-atomic-backup");
    assert_eq!(amp_project["command"], Value::Null);
    check(
        "copilot",
        "stdio",
        "user",
        &[
            "copilot",
            "mcp",
            "add",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "copilot",
        "http",
        "user",
        &[
            "copilot",
            "mcp",
            "add",
            "--transport",
            "http",
            "eggsearch",
            HTTP_ENDPOINT,
        ],
    );
    let copilot_project = env.preview("copilot", "stdio", "project");
    assert_eq!(copilot_project["strategy"], "print-only");
    check(
        "opencode",
        "stdio",
        "user",
        &[
            "opencode",
            "mcp",
            "add",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "opencode",
        "http",
        "user",
        &[
            "opencode",
            "mcp",
            "add",
            "eggsearch",
            "--url",
            HTTP_ENDPOINT,
        ],
    );
    check(
        "antigravity",
        "stdio",
        "user",
        &[
            "agy",
            "mcp",
            "add",
            "-t",
            "stdio",
            "eggsearch",
            "--",
            "/opt/eggsearch",
            "mcp",
            "stdio",
        ],
    );
    check(
        "antigravity",
        "http",
        "user",
        &[
            "agy",
            "mcp",
            "add",
            "-t",
            "http",
            "eggsearch",
            HTTP_ENDPOINT,
        ],
    );
    let antigravity_project = env.preview("antigravity", "http", "project");
    assert_eq!(antigravity_project["strategy"], "json-atomic-backup");
    assert_eq!(
        antigravity_project["configuration"],
        serde_json::json!({"serverUrl":HTTP_ENDPOINT})
    );
    check(
        "kiro",
        "stdio",
        "user",
        &[
            "kiro-cli",
            "mcp",
            "add",
            "--name",
            "eggsearch",
            "--scope",
            "global",
            "--command",
            "/opt/eggsearch",
            "--args",
            "mcp",
            "--args",
            "stdio",
        ],
    );
    check(
        "kiro",
        "stdio",
        "project",
        &[
            "kiro-cli",
            "mcp",
            "add",
            "--name",
            "eggsearch",
            "--scope",
            "workspace",
            "--command",
            "/opt/eggsearch",
            "--args",
            "mcp",
            "--args",
            "stdio",
        ],
    );
    check(
        "kiro",
        "http",
        "user",
        &[
            "kiro-cli",
            "mcp",
            "add",
            "--name",
            "eggsearch",
            "--scope",
            "global",
            "--url",
            HTTP_ENDPOINT,
        ],
    );
    check(
        "hermes",
        "stdio",
        "user",
        &[
            "hermes",
            "mcp",
            "add",
            "eggsearch",
            "--command",
            "/opt/eggsearch",
            "--args",
            "mcp",
            "stdio",
        ],
    );
    check(
        "hermes",
        "http",
        "user",
        &["hermes", "mcp", "add", "eggsearch", "--url", HTTP_ENDPOINT],
    );

    let droid = env.preview("droid", "stdio", "user");
    assert_eq!(droid["strategy"], "json-atomic-backup");
    assert_eq!(droid["command"], Value::Null);
    assert_eq!(
        droid["manual_command"],
        serde_json::json!([
            "droid",
            "mcp",
            "add",
            "eggsearch",
            "/opt/eggsearch mcp stdio",
            "--type",
            "stdio"
        ])
    );
    let droid_http = env.preview("droid", "http", "user");
    assert_eq!(
        droid_http["manual_command"],
        serde_json::json!([
            "droid",
            "mcp",
            "add",
            "eggsearch",
            HTTP_ENDPOINT,
            "--type",
            "http"
        ])
    );
    let grok = env.preview("grok", "stdio", "user");
    assert_eq!(grok["strategy"], "json-atomic-backup");
    assert_eq!(grok["command"], Value::Null);
    assert_eq!(
        grok["configuration"],
        serde_json::json!({"type":"stdio","command":"/opt/eggsearch","args":["mcp","stdio"]})
    );
    assert!(!env.log("grok").contains("mcp add"));
}

#[test]
fn print_only_preview_and_apply_rejection_cover_manual_surfaces() {
    let env = Env::new();
    let cases = [
        ("zed", "user", "apply is print-only"),
        ("kilo", "project", "apply is print-only"),
        ("copilot", "project", "apply is print-only"),
        ("roo-code", "user", "apply is print-only"),
        ("cline-vscode", "user", "apply is print-only"),
        ("goose", "user", "apply is print-only"),
        ("crush", "user", "apply is print-only"),
    ];
    for (id, scope, needle) in cases {
        let report = env.preview(id, "stdio", scope);
        assert_eq!(report["strategy"], "print-only", "{id}");
        assert_eq!(report["harness_readback"], "not_run");
        let output = env.apply(id, "stdio", scope, &[]);
        assert!(!output.status.success(), "{id} apply must fail");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(needle), "{id}: {stderr}");
    }
    let copilot = env.preview("copilot", "stdio", "project");
    let copilot_stderr = copilot["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(copilot_stderr.contains(".mcp.json"));
    assert!(copilot_stderr.contains(".github/mcp.json"));
    let roo = env.preview("roo-code", "stdio", "user");
    assert!(roo["config_path"]
        .as_str()
        .unwrap()
        .contains("mcp_settings.json"));
    assert!(roo["manual_snippet"]
        .as_str()
        .unwrap()
        .contains("mcpServers"));
    let cline_vscode = env.preview("cline-vscode", "stdio", "user");
    assert!(cline_vscode["config_path"]
        .as_str()
        .unwrap()
        .contains("saoudrizwan.claude-dev"));
    assert_ne!(
        cline_vscode["config_path"],
        env.preview("cline", "stdio", "user")["config_path"]
    );
    let goose = env.preview("goose", "stdio", "user");
    let goose_snippet = goose["manual_snippet"].as_str().unwrap();
    assert!(goose_snippet.contains("extensions:"));
    assert!(goose_snippet.contains("eggsearch"));
    assert!(goose_snippet.contains("cmd: /opt/eggsearch"));
    assert!(goose_snippet.contains("- mcp"));
    let crush = env.preview("crush", "stdio", "user");
    assert_eq!(crush["config_path"], "crushrc");
    let crush_snippet = crush["manual_snippet"].as_str().unwrap();
    assert!(
        crush_snippet
            .contains("mcp add eggsearch --command /opt/eggsearch --args mcp --args stdio"),
        "{crush_snippet}"
    );
    assert!(!env.home.join(".config/goose/config.yaml").exists());
    assert!(!env.home.join("crushrc").exists());
    env.assert_tree_unmodified_empty();
}

fn assert_subset(actual: &Value, expected: &Value, context: &str) {
    match (actual, expected) {
        (Value::Object(actual), Value::Object(expected)) => {
            for (key, expected_value) in expected {
                let actual_value = actual
                    .get(key)
                    .unwrap_or_else(|| panic!("{context}: missing key {key} in {actual:?}"));
                assert_subset(actual_value, expected_value, &format!("{context}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "{context}"),
    }
}

fn replace_executable(value: &Value, executable: &str) -> Value {
    match value {
        Value::String(text) if text == "/opt/eggsearch" => Value::String(executable.to_string()),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| replace_executable(item, executable))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), replace_executable(item, executable)))
                .collect(),
        ),
        _ => value.clone(),
    }
}

fn applied_root(id: &str, preview: &Value, executable: &str) -> Value {
    let entry = replace_executable(&preview["configuration"], executable);
    expected_root_for(id, &entry)
}

fn expected_root_for(id: &str, entry: &Value) -> Value {
    match id {
        "codegg" => entry.clone(),
        "opencode" => serde_json::json!({ "mcp": { "servers": { "eggsearch": entry } } }),
        "kilo" => serde_json::json!({ "mcp": { "eggsearch": entry } }),
        "amp" => serde_json::json!({ "amp.mcpServers": { "eggsearch": entry } }),
        "openclaw" => serde_json::json!({ "mcp": { "servers": { "eggsearch": entry } } }),
        _ => serde_json::json!({ "mcpServers": { "eggsearch": entry } }),
    }
}

#[test]
fn strict_json_apply_is_atomic_backed_up_and_idempotent() {
    let env = Env::new();
    let cases = [
        ("codegg", "user"),
        ("cursor", "user"),
        ("cursor", "project"),
        ("opencode", "user"),
        ("gemini", "user"),
        ("gemini", "project"),
        ("qwen", "user"),
        ("qwen", "project"),
        ("kilo", "user"),
        ("cline", "user"),
        ("amp", "user"),
        ("amp", "project"),
        ("copilot", "user"),
        ("minimax-code", "user"),
        ("openclaw", "user"),
        ("droid", "user"),
        ("droid", "project"),
        ("antigravity", "user"),
        ("antigravity", "project"),
        ("kiro", "user"),
        ("kiro", "project"),
        ("kimi-code", "user"),
        ("kimi-code", "project"),
        ("windsurf", "user"),
        ("grok", "user"),
        ("grok", "project"),
        ("roo-code", "project"),
        ("junie", "user"),
        ("junie", "project"),
    ];
    for (id, scope) in cases {
        env.reset_state();
        let preview = env.preview(id, "stdio", scope);
        assert_eq!(preview["strategy"], "json-atomic-backup", "{id} {scope}");
        let path = PathBuf::from(preview["config_path"].as_str().unwrap());
        let expected_root = applied_root(id, &preview, &env.eggsearch.display().to_string());
        let output = env.apply(id, "stdio", scope, &[]);
        assert!(
            output.status.success(),
            "apply {id} {scope} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report = env.parse_json(&output, &format!("apply {id} {scope}"));
        assert_eq!(report["applied"], true, "{id} {scope}");
        assert_eq!(report["verified"], true, "{id} {scope}");
        assert_eq!(report["scope"], scope, "{id} {scope}");
        assert_eq!(report["strategy"], "json-atomic-backup", "{id} {scope}");
        assert_eq!(
            report["harness_readback"], "confirmed",
            "{id} {scope}: {}",
            report["harness_readback_detail"]
        );
        assert!(report["backup_path"].is_null(), "{id} {scope}");
        let first_bytes = fs::read(&path).unwrap();
        let actual: Value = serde_json::from_slice(&first_bytes).unwrap();
        assert_subset(&actual, &expected_root, &format!("{id} {scope}"));
        let output = env.apply(id, "stdio", scope, &[]);
        assert!(output.status.success(), "re-apply {id} {scope}");
        let report = env.parse_json(&output, &format!("re-apply {id} {scope}"));
        assert!(report["backup_path"].is_null(), "{id} {scope} re-apply");
        assert_eq!(
            fs::read(&path).unwrap(),
            first_bytes,
            "{id} {scope} was not idempotent"
        );
    }
}

#[test]
fn strict_json_preserves_unrelated_keys_permissions_and_records_backup() {
    let env = Env::new();
    let cases = [
        ("codegg", "user"),
        ("cursor", "project"),
        ("opencode", "user"),
        ("kilo", "user"),
        ("amp", "user"),
        ("minimax-code", "user"),
        ("openclaw", "user"),
        ("gemini", "project"),
        ("roo-code", "project"),
        ("junie", "user"),
    ];
    let original = b"{\n  \"unrelated\": {\"keep\": true},\n  \"theme\": \"dark\"\n}\n";
    for (id, scope) in cases {
        env.reset_state();
        let preview = env.preview(id, "stdio", scope);
        let path = PathBuf::from(preview["config_path"].as_str().unwrap());
        let expected_root = applied_root(id, &preview, &env.eggsearch.display().to_string());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, original).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        }
        let output = env.apply(id, "stdio", scope, &[]);
        assert!(
            output.status.success(),
            "apply {id} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report = env.parse_json(&output, &format!("backup {id}"));
        let backup = report["backup_path"]
            .as_str()
            .unwrap_or_else(|| panic!("{id} missing backup_path"));
        assert_eq!(
            fs::read(backup).unwrap(),
            original,
            "{id} backup did not preserve original bytes"
        );
        assert!(
            backup.starts_with(&format!("{}.bak.", path.display())),
            "{id} backup path {backup}"
        );
        let updated: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(updated["unrelated"]["keep"], true, "{id}");
        assert_eq!(updated["theme"], "dark", "{id}");
        assert_subset(&updated, &expected_root, &format!("updated {id}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o640, "{id} permissions");
        }
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("backup:"),
            "{id} stderr backup notice"
        );
    }
}

#[test]
fn strict_json_same_stamp_repeated_apply_keeps_distinct_backups() {
    let env = Env::new();
    env.ensure_eggsearch();
    let path = env.home.join(".cursor").join("mcp.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = b"{\n  \"unrelated\": true\n}\n";
    fs::write(&path, original).unwrap();
    let alt = env.root.path().join("install").join(if cfg!(windows) {
        "eggsearch-alt.exe"
    } else {
        "eggsearch-alt"
    });
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_eggsearch"), &alt).unwrap();
    }
    #[cfg(not(unix))]
    {
        fs::copy(env!("CARGO_BIN_EXE_eggsearch"), &alt).unwrap();
    }
    make_executable(&alt);
    let stamp = "20261219T120000Z";
    let envs = [("EGGSEARCH_TEST_BACKUP_STAMP", stamp)];
    let output = env.apply_executable(
        "cursor",
        "stdio",
        "user",
        &env.eggsearch.display().to_string(),
        &envs,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "first same-stamp apply");
    let first_backup = report["backup_path"].as_str().unwrap().to_string();
    assert_eq!(first_backup, format!("{}.bak.{stamp}", path.display()));
    assert_eq!(fs::read(&first_backup).unwrap(), original);
    let intermediate = fs::read(&path).unwrap();
    let first_config: Value = serde_json::from_slice(&intermediate).unwrap();
    assert_eq!(
        first_config["mcpServers"]["eggsearch"]["command"],
        env.eggsearch.display().to_string()
    );

    let output = env.apply_executable("cursor", "stdio", "user", &alt.display().to_string(), &envs);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "second same-stamp apply");
    let second_backup = report["backup_path"].as_str().unwrap().to_string();
    assert_eq!(second_backup, format!("{}.bak.{stamp}.1", path.display()));
    assert_ne!(first_backup, second_backup);
    assert_eq!(fs::read(&first_backup).unwrap(), original);
    assert_eq!(fs::read(&second_backup).unwrap(), intermediate);
    let final_config: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(final_config["unrelated"], true);
    assert_eq!(
        final_config["mcpServers"]["eggsearch"]["command"],
        alt.display().to_string()
    );
}

#[test]
fn malformed_json_and_non_object_roots_stay_byte_identical_without_backup() {
    let env = Env::new();
    let cases = [
        (
            "cursor",
            "user",
            b"{not json\n".as_slice(),
            "not valid JSON",
        ),
        (
            "cursor",
            "project",
            b"[]\n".as_slice(),
            "JSON object at the root",
        ),
        (
            "minimax-code",
            "user",
            b"\"text\"\n".as_slice(),
            "JSON object at the root",
        ),
        ("openclaw", "user", b"{\n".as_slice(), "not valid JSON"),
    ];
    for (id, scope, original, needle) in cases {
        env.reset_state();
        let preview = env.preview(id, "stdio", scope);
        let path = PathBuf::from(preview["config_path"].as_str().unwrap());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, original).unwrap();
        let output = env.apply(id, "stdio", scope, &[]);
        assert!(!output.status.success(), "{id} must reject malformed JSON");
        assert_eq!(
            fs::read(&path).unwrap(),
            original,
            "{id} changed malformed file"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(needle), "{id} stderr: {stderr}");
        for entry in fs::read_dir(path.parent().unwrap()).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().to_string();
            assert!(
                !name.contains(".bak."),
                "{id} unexpectedly created backup {name}"
            );
        }
        assert!(!output.status.success());
    }
}

#[test]
fn minimax_code_preserves_env_and_applies_through_alias() {
    let env = Env::new();
    let original = serde_json::json!({
        "mcpServers": {
            "eggsearch": {
                "type": "stdio",
                "command": "/old/eggsearch",
                "args": ["mcp", "stdio"],
                "enabled": true,
                "env": { "EGG_TOKEN": "keep-me" }
            },
            "other": { "command": "/bin/other" }
        },
        "unrelated": true
    });
    let path = env.home.join(".minimax").join("mcp.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original_bytes = serde_json::to_vec_pretty(&original).unwrap();
    fs::write(&path, &original_bytes).unwrap();
    let output = env.apply("mcode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "mcode apply failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "mcode");
    assert_eq!(report["client"], "minimax-code");
    assert_eq!(report["harness_readback"], "confirmed");
    assert_eq!(report["applied"], true);
    let updated: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(updated["unrelated"], true);
    assert_eq!(
        updated["mcpServers"]["eggsearch"]["env"]["EGG_TOKEN"],
        "keep-me"
    );
    assert_eq!(updated["mcpServers"]["other"]["command"], "/bin/other");
    assert_eq!(
        updated["mcpServers"]["eggsearch"]["command"],
        env.eggsearch.display().to_string()
    );
    let backup = report["backup_path"].as_str().unwrap();
    assert_eq!(fs::read(backup).unwrap(), original_bytes);
}

#[test]
fn opencode_handles_v1_v2_jsonc_and_native_priority() {
    let env = Env::new();
    let opencode_dir = env.baseline_root().join("opencode");
    let json_path = opencode_dir.join("opencode.json");
    let jsonc_path = opencode_dir.join("opencode.jsonc");
    fs::create_dir_all(&opencode_dir).unwrap();

    let v1_original = serde_json::json!({
        "mcp": { "existing": { "type": "local", "command": ["/bin/existing"] } },
        "theme": "dark"
    });
    let v1_bytes = serde_json::to_vec_pretty(&v1_original).unwrap();
    fs::write(&json_path, &v1_bytes).unwrap();
    let preview_http = env.preview("opencode", "http", "user");
    assert_eq!(preview_http["strategy"], "json-atomic-backup");
    assert_eq!(
        preview_http["configuration"],
        serde_json::json!({ "type": "remote", "url": HTTP_ENDPOINT })
    );
    let preview_stdio = env.preview("opencode", "stdio", "user");
    assert_eq!(
        preview_stdio["configuration"],
        serde_json::json!({ "type": "local", "command": ["/opt/eggsearch", "mcp", "stdio"] })
    );
    let output = env.apply("opencode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "opencode v1");
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(report["backup_path"].is_string());
    let updated: Value = serde_json::from_slice(&fs::read(&json_path).unwrap()).unwrap();
    assert_eq!(updated["theme"], "dark");
    assert_eq!(updated["mcp"]["existing"]["type"], "local");
    assert!(updated["mcp"].get("servers").is_none());
    assert_eq!(updated["mcp"]["eggsearch"]["type"], "local");
    assert_eq!(
        updated["mcp"]["eggsearch"]["command"][0],
        env.eggsearch.display().to_string()
    );
    assert_eq!(
        fs::read(report["backup_path"].as_str().unwrap()).unwrap(),
        v1_bytes
    );

    env.reset_state();
    fs::create_dir_all(&opencode_dir).unwrap();
    let preview_v2 = env.preview("opencode", "http", "user");
    assert_eq!(
        preview_v2["configuration"],
        serde_json::json!({ "type": "remote", "url": HTTP_ENDPOINT, "oauth": false })
    );
    let output = env.apply("opencode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "opencode v2");
    assert_eq!(report["harness_readback"], "confirmed");
    let updated: Value = serde_json::from_slice(&fs::read(&json_path).unwrap()).unwrap();
    assert!(updated["mcp"].get("eggsearch").is_none());
    assert_eq!(updated["mcp"]["servers"]["eggsearch"]["type"], "local");

    env.reset_state();
    fs::create_dir_all(&opencode_dir).unwrap();
    let jsonc_bytes = b"{ // comment\n}\n";
    fs::write(&jsonc_path, jsonc_bytes).unwrap();
    let preview_jsonc = env.preview("opencode", "stdio", "user");
    assert_eq!(preview_jsonc["strategy"], "print-only");
    assert_eq!(
        preview_jsonc["config_path"],
        jsonc_path.display().to_string()
    );
    let output = env.apply("opencode", "stdio", "user", &[]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("apply is print-only"));
    assert_eq!(fs::read(&jsonc_path).unwrap(), jsonc_bytes);

    env.marker("opencode");
    let preview_native = env.preview("opencode", "stdio", "user");
    assert_eq!(preview_native["strategy"], "native-cli");
    let output = env.apply("opencode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "opencode native apply failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "opencode native jsonc");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("JSONC"));
    assert_eq!(fs::read(&jsonc_path).unwrap(), jsonc_bytes);
    assert!(env.log("opencode").contains(&format!(
        "mcp add eggsearch -- {} mcp stdio",
        env.eggsearch.display()
    )));

    env.reset_state();
    let opencode_script = r#"printf '%s\n' "$*" >> "$LOG"
case "$*" in
  "mcp add eggsearch -- "*)
    mkdir -p "$XDG_CONFIG_HOME/opencode"
    case "${FAKE_OPENCODE_WRITE:-v1}" in
      v1) printf '{"mcp":{"eggsearch":{"type":"local","command":["%s","mcp","stdio"]}}}\n' "$EGG" > "$XDG_CONFIG_HOME/opencode/opencode.json" ;;
      v1-theme) printf '{"theme":"dark","mcp":{"eggsearch":{"type":"local","command":["%s","mcp","stdio"]}}}\n' "$EGG" > "$XDG_CONFIG_HOME/opencode/opencode.json" ;;
      wrong) printf '{"mcp":{"eggsearch":{"type":"local","command":["/wrong","mcp","stdio"]}}}\n' > "$XDG_CONFIG_HOME/opencode/opencode.json" ;;
      missing) printf '{"theme":"dark"}\n' > "$XDG_CONFIG_HOME/opencode/opencode.json" ;;
      no-file) : ;;
      malformed) printf 'not json\n' > "$XDG_CONFIG_HOME/opencode/opencode.json" ;;
      *) exit 8 ;;
    esac
    exit 0 ;;
  *) echo "unexpected opencode invocation: $*" >&2; exit 9 ;;
esac"#
        .replace("$XDG_CONFIG_HOME", &env.baseline_root().display().to_string());
    env.script("opencode", &opencode_script);

    env.reset_state();
    fs::create_dir_all(&opencode_dir).unwrap();
    let preview_native_fresh = env.preview_env(
        "opencode",
        "stdio",
        "user",
        &[("FAKE_OPENCODE_WRITE", "v1")],
    );
    assert_eq!(preview_native_fresh["strategy"], "native-cli");
    let output = env.apply(
        "opencode",
        "stdio",
        "user",
        &[("FAKE_OPENCODE_WRITE", "v1")],
    );
    assert!(
        output.status.success(),
        "opencode native fresh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "opencode native fresh");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(report["backup_path"].is_null());
    let updated: Value = serde_json::from_slice(&fs::read(&json_path).unwrap()).unwrap();
    assert_eq!(updated["mcp"]["eggsearch"]["type"], "local");
    assert!(updated["mcp"].get("servers").is_none());
    let after_first = fs::read(&json_path).unwrap();
    let output = env.apply(
        "opencode",
        "stdio",
        "user",
        &[("FAKE_OPENCODE_WRITE", "v1")],
    );
    assert!(output.status.success());
    let report = env.parse_json(&output, "opencode native fresh re-apply");
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(report["backup_path"].is_null());
    assert_eq!(fs::read(&json_path).unwrap(), after_first);

    env.reset_state();
    fs::create_dir_all(&opencode_dir).unwrap();
    fs::write(&json_path, b"{\"theme\":\"dark\"}\n").unwrap();
    let preview_native_strict = env.preview_env(
        "opencode",
        "stdio",
        "user",
        &[("FAKE_OPENCODE_WRITE", "v1-theme")],
    );
    assert_eq!(preview_native_strict["strategy"], "native-cli");
    let output = env.apply(
        "opencode",
        "stdio",
        "user",
        &[("FAKE_OPENCODE_WRITE", "v1-theme")],
    );
    assert!(
        output.status.success(),
        "opencode native strict failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "opencode native strict");
    assert_eq!(report["harness_readback"], "confirmed");
    let updated: Value = serde_json::from_slice(&fs::read(&json_path).unwrap()).unwrap();
    assert_eq!(updated["theme"], "dark");
    assert_eq!(updated["mcp"]["eggsearch"]["type"], "local");
    assert!(updated["mcp"].get("servers").is_none());

    env.reset_state();
    fs::create_dir_all(&opencode_dir).unwrap();
    let output = env.apply(
        "opencode",
        "stdio",
        "user",
        &[("FAKE_OPENCODE_WRITE", "no-file")],
    );
    assert!(
        !output.status.success(),
        "opencode no-file native apply must report mismatch"
    );
    let report = env.parse_json(&output, "opencode native no-file");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "mismatch");
    let detail = report["harness_readback_detail"].as_str().unwrap();
    assert!(
        detail.contains("configuration file is missing after apply"),
        "{detail}"
    );
    assert!(
        detail.contains(&json_path.display().to_string()),
        "{detail}"
    );
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("harness readback mismatch"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("harness readback mismatch for opencode"),
        "{stderr}"
    );
    assert!(!json_path.exists(), "missing target must remain absent");

    for mode in ["wrong", "missing", "malformed"] {
        env.reset_state();
        fs::create_dir_all(&opencode_dir).unwrap();
        fs::write(&json_path, b"{\"theme\":\"dark\"}\n").unwrap();
        let output = env.apply(
            "opencode",
            "stdio",
            "user",
            &[("FAKE_OPENCODE_WRITE", mode)],
        );
        assert!(
            !output.status.success(),
            "opencode {mode} native write must report mismatch"
        );
        let report = env.parse_json(&output, &format!("opencode native {mode}"));
        assert_eq!(report["applied"], true);
        assert_eq!(report["verified"], true);
        assert_eq!(report["harness_readback"], "mismatch");
        assert!(!report["harness_readback_detail"]
            .as_str()
            .unwrap()
            .is_empty());
    }

    env.reset_state();
    fs::create_dir_all(&opencode_dir).unwrap();
    let strict_bytes = b"{\"theme\":\"dark\"}\n";
    fs::write(&json_path, strict_bytes).unwrap();
    env.script(
        "opencode",
        "printf '%s\\n' \"$*\" >> \"$LOG\"\necho 'opencode boom' >&2\nexit 3",
    );
    let preview_fail = env.preview("opencode", "stdio", "user");
    assert_eq!(preview_fail["strategy"], "native-cli");
    let output = env.apply("opencode", "stdio", "user", &[]);
    assert!(!output.status.success(), "native failure must fail closed");
    assert_eq!(fs::read(&json_path).unwrap(), strict_bytes);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("failed to native-cli apply for opencode"),
        "{stderr}"
    );
    assert!(
        stderr.contains("manual recovery: opencode mcp add eggsearch --"),
        "{stderr}"
    );
    assert!(env.log("opencode").contains("mcp add eggsearch --"));
}

#[test]
fn opencode_native_apply_follows_cli_created_jsonc_target() {
    let env = Env::new();
    let opencode_dir = env.baseline_root().join("opencode");
    let json_path = opencode_dir.join("opencode.json");
    let jsonc_path = opencode_dir.join("opencode.jsonc");
    fs::create_dir_all(&opencode_dir).unwrap();
    let opencode_script = r#"printf '%s\n' "$*" >> "$LOG"
case "$*" in
  "mcp add eggsearch -- "*)
    mkdir -p "$XDG_CONFIG_HOME/opencode"
    printf '{"mcp":{"eggsearch":{"type":"local","command":["%s","mcp","stdio"]}}}\n' "$EGG" > "$XDG_CONFIG_HOME/opencode/opencode.jsonc"
    exit 0 ;;
  *) echo "unexpected opencode invocation: $*" >&2; exit 9 ;;
esac"#
        .replace("$XDG_CONFIG_HOME", &env.baseline_root().display().to_string());
    env.script("opencode", &opencode_script);
    let preview = env.preview("opencode", "stdio", "user");
    assert_eq!(preview["strategy"], "native-cli");
    assert_eq!(preview["config_path"], json_path.display().to_string());
    let output = env.apply("opencode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "opencode native jsonc target failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "opencode native jsonc created");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    assert_eq!(report["config_path"], jsonc_path.display().to_string());
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("JSONC"));
    assert!(jsonc_path.is_file());
    assert!(!json_path.exists());
    let content = fs::read_to_string(&jsonc_path).unwrap();
    assert!(content.contains("\"eggsearch\""));
    assert!(env.log("opencode").contains("mcp add eggsearch --"));
}

#[test]
fn executable_safety_cli_validation_and_legacy_text_output() {
    let env = Env::new();
    let default_preview = env.run(&["integrate".into(), "cursor".into(), "--json".into()]);
    assert!(
        default_preview.status.success(),
        "{}",
        String::from_utf8_lossy(&default_preview.stderr)
    );
    let preview: Value = env.parse_json(&default_preview, "default executable preview");
    assert_eq!(preview["scope"], "user");
    assert_eq!(preview["transport"], "stdio");
    assert_eq!(preview["configuration"]["command"], "eggsearch");
    assert_eq!(preview["configuration"]["type"], "stdio");
    assert_eq!(preview["harness_readback"], "not_run");

    let apply_no_exe = env.run(&[
        "integrate".into(),
        "cursor".into(),
        "--apply".into(),
        "--json".into(),
    ]);
    assert!(!apply_no_exe.status.success());
    let stderr = String::from_utf8_lossy(&apply_no_exe.stderr);
    assert!(stderr.contains("development/test path"), "{stderr}");
    assert!(stderr.contains("--executable"), "{stderr}");
    env.assert_tree_unmodified_empty();

    for bad in [
        "/tmp/eggsearch/target/debug/eggsearch",
        "/tmp/eggsearch/target/deps/eggsearch-abc",
    ] {
        let output = env.run(&[
            "integrate".into(),
            "cursor".into(),
            "--json".into(),
            "--executable".into(),
            bad.into(),
        ]);
        assert!(!output.status.success(), "{bad} must be rejected");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("ephemeral build artifact"),
            "{bad}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let empty = env.run(&[
        "integrate".into(),
        "cursor".into(),
        "--json".into(),
        "--executable".into(),
        String::new(),
    ]);
    assert!(!empty.status.success());
    let empty_stderr = String::from_utf8_lossy(&empty.stderr);
    assert!(
        empty_stderr.contains("must not be empty") || empty_stderr.contains("value is required"),
        "{empty_stderr}"
    );

    for args in [
        vec!["integrate", "cursor", "--transport", "sse"],
        vec!["integrate", "cursor", "--scope", "global"],
    ] {
        let args: Vec<String> = args.into_iter().map(str::to_string).collect();
        let output = env.run(&args);
        assert!(!output.status.success(), "{args:?}");
        assert!(!output.stderr.is_empty());
    }

    let text = env.run(&["integrate".into(), "cursor".into()]);
    assert!(text.status.success());
    let stdout = String::from_utf8_lossy(&text.stdout);
    for expected in [
        "client: cursor",
        "transport: stdio",
        "scope: user",
        "available: false",
        "apply mode: json-atomic-backup",
        "strategy: json-atomic-backup",
        "config path:",
        "configuration:",
        "\"type\": \"stdio\"",
        "harness readback: not_run",
        "harness readback detail: not run",
        "status: rendered only; pass --apply to register and verify",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in {stdout}"
        );
    }
    env.assert_tree_unmodified_empty();
}

#[test]
fn preview_capability_probes_only_bounded_help_and_never_mutates() {
    let env = Env::new();
    env.script(
        "openclaw",
        r#"printf '%s\n' "$*" >> "$LOG"
case "$*" in
  "mcp add --help") echo "Usage: openclaw mcp add <name> --command <exe> --no-probe"; exit 0 ;;
  *) echo "unexpected openclaw preview invocation: $*" >&2; exit 9 ;;
esac"#,
    );
    env.script(
        "hermes",
        r#"printf '%s\n' "$*" >> "$LOG"
case "$*" in
  "mcp add --help") echo "Usage: hermes mcp add <name> --command <exe> --args ..."; exit 0 ;;
  *) echo "unexpected hermes preview invocation: $*" >&2; exit 9 ;;
esac"#,
    );

    let openclaw = env.preview("openclaw", "stdio", "user");
    assert_eq!(openclaw["strategy"], "native-cli");
    assert_eq!(openclaw["harness_readback"], "not_run");
    assert_eq!(
        env.log("openclaw").lines().collect::<Vec<_>>(),
        vec!["mcp add --help"]
    );
    let openclaw_log = env.log("openclaw");
    for forbidden in ["mcp show", "mcp list", "mcp set", "mcp add eggsearch"] {
        assert!(!openclaw_log.contains(forbidden), "{openclaw_log}");
    }

    let hermes = env.preview("hermes", "stdio", "user");
    assert_eq!(hermes["strategy"], "native-cli");
    assert!(warning_text(&hermes).contains("bounded stdin"));
    assert_eq!(hermes["harness_readback"], "not_run");
    assert_eq!(
        env.log("hermes").lines().collect::<Vec<_>>(),
        vec!["mcp add --help"]
    );

    env.assert_tree_unmodified_empty();
}

#[test]
fn ephemeral_executable_override_is_rejected_for_http_preview_and_apply() {
    let env = Env::new();
    let bad = "/tmp/eggsearch/target/debug/eggsearch";
    let cases = [
        vec![
            "integrate",
            "cursor",
            "--transport",
            "http",
            "--json",
            "--executable",
            bad,
        ],
        vec![
            "integrate",
            "cursor",
            "--transport",
            "http",
            "--apply",
            "--json",
            "--executable",
            bad,
        ],
    ];
    for case in cases {
        let args = case.into_iter().map(str::to_string).collect::<Vec<_>>();
        let output = env.run(&args);
        assert!(!output.status.success(), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("ephemeral build artifact"), "{stderr}");
        env.assert_tree_unmodified_empty();
    }
}

#[test]
fn server_verification_failure_reports_mutation_path_and_backup() {
    let env = Env::new();
    let path = env.home.join(".cursor").join("mcp.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = b"{\"unrelated\":true}\n";
    fs::write(&path, original).unwrap();
    let output = env.apply_executable("cursor", "stdio", "user", "/bin/false", &[]);
    assert!(
        !output.status.success(),
        "verification must fail with /bin/false"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("server verification failed after mutating cursor configuration"),
        "{stderr}"
    );
    assert!(stderr.contains(&path.display().to_string()), "{stderr}");
    assert!(stderr.contains("backup: "), "{stderr}");
    let mut backups = Vec::new();
    for entry in fs::read_dir(path.parent().unwrap()).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.contains(".bak.") {
            backups.push(entry.path());
        }
    }
    assert_eq!(backups.len(), 1, "expected one backup: {backups:?}");
    assert_eq!(fs::read(&backups[0]).unwrap(), original);
    assert!(
        stderr.contains(&backups[0].display().to_string()),
        "{stderr}"
    );
    let mutated: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(mutated["mcpServers"]["eggsearch"]["command"], "/bin/false");
    assert!(output.stdout.is_empty());
}

fn warning_text(value: &Value) -> String {
    value["warnings"]
        .as_array()
        .map(|warnings| {
            warnings
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

#[test]
fn grok_shares_cursor_config_and_reports_readback_truthfully() {
    let env = Env::new();
    let preview = env.preview("grok", "stdio", "user");
    assert_eq!(preview["strategy"], "json-atomic-backup");
    assert_eq!(
        preview["config_path"],
        env.home.join(".cursor/mcp.json").display().to_string()
    );
    assert_eq!(
        preview["configuration"],
        serde_json::json!({"type":"stdio","command":"/opt/eggsearch","args":["mcp","stdio"]})
    );
    assert!(warning_text(&preview).contains("grok CLI unavailable"));

    let output = env.apply("grok", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "grok no cli");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(warning_text(&report).contains("grok CLI unavailable"));
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("shadowing is unverified"));
    let file: Value =
        serde_json::from_slice(&fs::read(env.home.join(".cursor/mcp.json")).unwrap()).unwrap();
    assert_eq!(
        file["mcpServers"]["eggsearch"],
        serde_json::json!({
            "type": "stdio",
            "command": env.eggsearch.display().to_string(),
            "args": ["mcp", "stdio"]
        })
    );

    env.script("grok", r#"printf '%s
' "$*" >> "$LOG"
case "$*" in
  "mcp list --json")
    case "${FAKE_GROK_MODE:-shared}" in
      missing) printf '{"servers":{}}
' ;;
      wrong) printf '{"servers":{"eggsearch":{"command":"/wrong","args":["mcp","stdio"]}}}
' ;;
      malformed) printf 'not json
' ;;
      fail) echo "grok list boom" >&2; exit 3 ;;
      shadow) printf '{"servers":{"eggsearch":{"command":"%s","args":["mcp","stdio"],"source":"%s/.grok/config.toml"}}}
' "$EGG" "$HOME" ;;
      nosource) printf '{"name":"eggsearch","command":"%s","args":["mcp","stdio"]}
' "$EGG" ;;
      *) printf '{"servers":{"eggsearch":{"command":"%s","args":["mcp","stdio"],"source":"%s/.cursor/mcp.json"}}}
' "$EGG" "$HOME" ;;
    esac ;;
  *) echo "unexpected grok invocation: $*" >&2; exit 9 ;;
esac"#);

    env.reset_state();
    let path = env.home.join(".cursor").join("mcp.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = b"{\"unrelated\":true}\n";
    fs::write(&path, original).unwrap();
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "shared")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "grok shared");
    assert_eq!(report["harness_readback"], "confirmed");
    assert_eq!(report["warnings"], serde_json::json!([]));
    let detail = report["harness_readback_detail"].as_str().unwrap();
    assert!(detail.contains("source="), "{detail}");
    assert!(detail.contains(".cursor/mcp.json"), "{detail}");
    assert!(report["backup_path"].is_string());
    assert_eq!(
        fs::read(report["backup_path"].as_str().unwrap()).unwrap(),
        original
    );
    assert!(!env.log("grok").contains("mcp add"));

    env.reset_state();
    let toml_path = env.home.join(".grok").join("config.toml");
    fs::create_dir_all(toml_path.parent().unwrap()).unwrap();
    fs::write(&toml_path, "x = 1\n").unwrap();
    let preview_shadow = env.preview_env("grok", "stdio", "user", &[("FAKE_GROK_MODE", "shadow")]);
    assert!(warning_text(&preview_shadow).contains("may shadow"));
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "shadow")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "grok shadow");
    assert_eq!(report["harness_readback"], "confirmed");
    let warnings = warning_text(&report);
    assert!(warnings.contains("may shadow"), "{warnings}");
    assert!(warnings.contains("TOML file present"), "{warnings}");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("shadow"));

    env.reset_state();
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "nosource")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "grok nosource");
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(
        warning_text(&report).contains("no source reported"),
        "{report}"
    );
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("may shadow"));

    env.reset_state();
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "malformed")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "grok malformed");
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(
        warning_text(&report).contains("could not be parsed"),
        "{report}"
    );
    assert!(warning_text(&report).contains("unverified"), "{report}");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("shadowing unverified"));

    env.reset_state();
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "fail")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "grok fail");
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(warning_text(&report).contains("failed"), "{report}");
    assert!(warning_text(&report).contains("unverified"), "{report}");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("shadowing unverified"));

    env.reset_state();
    let path = env.home.join(".cursor").join("mcp.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, original).unwrap();
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "missing")]);
    assert!(!output.status.success(), "missing readback entry must fail");
    let report = env.parse_json(&output, "grok missing");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("did not report eggsearch"));
    let backup = report["backup_path"].as_str().unwrap();
    assert!(Path::new(backup).exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("harness readback mismatch for grok"),
        "{stderr}"
    );
    assert!(stderr.contains(&path.display().to_string()), "{stderr}");
    assert!(stderr.contains(&format!("backup: {backup}")), "{stderr}");

    env.reset_state();
    let output = env.apply("grok", "stdio", "user", &[("FAKE_GROK_MODE", "wrong")]);
    assert!(!output.status.success(), "wrong readback entry must fail");
    let report = env.parse_json(&output, "grok wrong");
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("entry mismatch"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("harness readback mismatch for grok"),
        "{stderr}"
    );
    assert!(stderr.contains("backup: none"), "{stderr}");
    assert!(!env.log("grok").contains("mcp add"));
}

#[test]
fn openclaw_capability_drift_json_fallback_and_readback() {
    let env = Env::new();
    env.script("openclaw", r#"printf '%s
' "$*" >> "$LOG"
case "${FAKE_OPENCLAW_MODE:-add}" in
  add)
    case "$*" in
      "mcp add --help") echo "Usage: openclaw mcp add <name> --command <exe> --arg <v> --no-probe"; exit 0 ;;
      "mcp show eggsearch --json") printf '{"name":"eggsearch","command":"%s","args":["mcp","stdio"]}
' "$EGG"; exit 0 ;;
      "mcp add "*) exit 0 ;;
      *) exit 0 ;;
    esac ;;
  set)
    case "$*" in
      "mcp add --help") echo "no add here" >&2; exit 2 ;;
      "mcp set --help") echo "Usage: openclaw mcp set <name> <json>"; exit 0 ;;
      "mcp show eggsearch --json") exit 1 ;;
      "mcp list --json") printf '[{"name":"eggsearch","command":"%s","args":["mcp","stdio"]}]
' "$EGG"; exit 0 ;;
      *) exit 0 ;;
    esac ;;
  none)
    case "$*" in
      *"--help") echo "unrecognized command" >&2; exit 2 ;;
      *) echo "unexpected openclaw invocation: $*" >&2; exit 9 ;;
    esac ;;
  malformed-readback)
    case "$*" in
      "mcp add --help") echo "Usage: openclaw mcp add --no-probe"; exit 0 ;;
      "mcp show eggsearch --json") printf 'nope
'; exit 0 ;;
      "mcp list --json") printf 'still nope
'; exit 0 ;;
      *) exit 0 ;;
    esac ;;
  fallback-readback)
    case "$*" in
      "mcp add --help") echo "Usage: openclaw mcp add --no-probe"; exit 0 ;;
      "mcp show eggsearch --json") exit 1 ;;
      "mcp list --json") printf 'READBACK_SECRET_PAYLOAD still nope\n'; exit 0 ;;
      *) exit 0 ;;
    esac ;;
  fail)
    case "$*" in
      "mcp add --help") echo "Usage: openclaw mcp add --no-probe"; exit 0 ;;
      "mcp add "*) echo "openclaw boom" >&2; exit 4 ;;
      *) exit 0 ;;
    esac ;;
esac"#);

    let preview = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "add")],
    );
    assert_eq!(preview["strategy"], "native-cli");
    assert_eq!(
        preview["command"],
        serde_json::json!([
            "openclaw",
            "mcp",
            "add",
            "eggsearch",
            "--command",
            "/opt/eggsearch",
            "--arg",
            "mcp",
            "--arg",
            "stdio",
            "--no-probe"
        ])
    );
    let preview_http =
        env.preview_env("openclaw", "http", "user", &[("FAKE_OPENCLAW_MODE", "add")]);
    assert_eq!(
        preview_http["command"],
        serde_json::json!([
            "openclaw",
            "mcp",
            "add",
            "eggsearch",
            "--url",
            HTTP_ENDPOINT,
            "--transport",
            "streamable-http",
            "--no-probe"
        ])
    );
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "add")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "openclaw add");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("openclaw mcp show eggsearch --json reported"));
    let log = env.log("openclaw");
    assert!(
        log.contains(&format!(
            "mcp add eggsearch --command {} --arg mcp --arg stdio --no-probe",
            env.eggsearch.display()
        )),
        "{log}"
    );
    assert!(log.contains("mcp show eggsearch --json"), "{log}");

    env.reset_state();
    let preview_set = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "set")],
    );
    assert_eq!(preview_set["strategy"], "native-cli");
    assert_eq!(preview_set["command"][0], "openclaw");
    assert_eq!(preview_set["command"][1], "mcp");
    assert_eq!(preview_set["command"][2], "set");
    assert_eq!(preview_set["command"][3], "eggsearch");
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "set")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "openclaw set");
    assert_eq!(report["harness_readback"], "confirmed");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("mcp list --json reported"));
    let log = env.log("openclaw");
    let set_line = log
        .lines()
        .find(|line| line.starts_with("mcp set eggsearch "))
        .unwrap_or_else(|| panic!("missing set invocation: {log}"));
    let payload: Value =
        serde_json::from_str(set_line.trim_start_matches("mcp set eggsearch ")).unwrap();
    assert_eq!(
        payload,
        serde_json::json!({"command": env.eggsearch.display().to_string(), "args": ["mcp","stdio"]})
    );
    assert!(log.contains("mcp list --json"), "{log}");

    env.reset_state();
    let preview_none = env.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "none")],
    );
    assert_eq!(preview_none["strategy"], "json-atomic-backup");
    assert!(warning_text(&preview_none).contains("strict JSON fallback"));
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "none")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "openclaw none");
    assert_eq!(report["strategy"], "json-atomic-backup");
    assert_eq!(report["harness_readback"], "confirmed");
    let path = env.home.join(".openclaw").join("openclaw.json");
    let file: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        file["mcp"]["servers"]["eggsearch"]["command"],
        env.eggsearch.display().to_string()
    );
    let log = env.log("openclaw");
    assert!(!log.contains("mcp set eggsearch"), "{log}");
    assert!(!log.contains("mcp add eggsearch"), "{log}");

    env.reset_state();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let malformed = b"{broken\n";
    fs::write(&path, malformed).unwrap();
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "none")],
    );
    assert!(!output.status.success());
    assert_eq!(fs::read(&path).unwrap(), malformed);
    assert!(String::from_utf8_lossy(&output.stderr).contains("not valid JSON"));
    for entry in fs::read_dir(path.parent().unwrap()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().to_string();
        assert!(!name.contains(".bak."), "unexpected backup {name}");
    }

    env.reset_state();
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "malformed-readback")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "openclaw malformed readback");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    let detail = report["harness_readback_detail"].as_str().unwrap();
    assert!(detail.contains("could not be parsed"));
    assert!(!detail.contains("still nope"), "{detail}");
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("harness readback unavailable"));
    assert!(!path.exists());

    env.reset_state();
    env.ensure_eggsearch();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let strict_fallback = serde_json::json!({
        "mcp": {
            "servers": {
                "eggsearch": {
                    "command": env.eggsearch.display().to_string(),
                    "args": ["mcp", "stdio"]
                }
            }
        }
    });
    fs::write(&path, serde_json::to_vec_pretty(&strict_fallback).unwrap()).unwrap();
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "fallback-readback")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "openclaw fallback readback");
    assert_eq!(report["harness_readback"], "confirmed");
    let detail = report["harness_readback_detail"].as_str().unwrap();
    let warnings = warning_text(&report);
    assert!(detail.contains("strict JSON readback matched"), "{detail}");
    assert!(detail.contains("could not be parsed"), "{detail}");
    assert!(warnings.contains("could not be parsed"), "{warnings}");
    assert!(
        warnings.contains("strict JSON readback confirmed"),
        "{warnings}"
    );
    assert!(!detail.contains("READBACK_SECRET_PAYLOAD"), "{detail}");
    assert!(!warnings.contains("READBACK_SECRET_PAYLOAD"), "{warnings}");

    env.reset_state();
    let output = env.apply(
        "openclaw",
        "stdio",
        "user",
        &[("FAKE_OPENCLAW_MODE", "fail")],
    );
    assert!(!output.status.success(), "native failure must fail closed");
    assert!(
        !path.exists(),
        "native failure must not fall through to JSON"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("failed to native-cli apply for openclaw"),
        "{stderr}"
    );
    assert!(
        stderr.contains("manual recovery: openclaw mcp add eggsearch --command"),
        "{stderr}"
    );
    assert!(stderr.contains("--no-probe"), "{stderr}");

    let bare = Env::new();
    let toml_target = bare.home.join(".openclaw").join("openclaw.toml");
    let toml_text = toml_target.display().to_string();
    let preview_toml = bare.preview_env(
        "openclaw",
        "stdio",
        "user",
        &[("OPENCLAW_CONFIG_PATH", &toml_text)],
    );
    assert_eq!(preview_toml["config_path"], toml_text);
    assert_eq!(preview_toml["strategy"], "print-only");
    let output = bare.apply(
        "openclaw",
        "stdio",
        "user",
        &[("OPENCLAW_CONFIG_PATH", &toml_text)],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("apply is print-only"));
    assert!(!toml_target.exists());
    bare.assert_tree_unmodified_empty();
}

#[test]
fn hermes_bounded_prompt_yes_detection_and_readback_truth() {
    let env = Env::new();
    env.script(
        "hermes",
        r#"printf '%s
' "$*" >> "$LOG"
case "${FAKE_HERMES_MODE:-prompt}" in
  prompt|yes)
    case "$*" in
      "mcp add --help")
        if [ "${FAKE_HERMES_MODE:-prompt}" = "yes" ]; then
          echo "Usage: hermes mcp add [--yes] <name> --command <exe> --args ..."
        else
          echo "Usage: hermes mcp add <name> --command <exe> --args ..."
        fi
        exit 0 ;;
      "mcp list --json") printf '{"servers":[{"name":"eggsearch"}]}
'; exit 0 ;;
      mcp\ add\ *)
        if [ "${FAKE_HERMES_MODE:-prompt}" = "prompt" ]; then
          IFS= read -r first || exit 1
          IFS= read -r second || exit 1
          printf '%s\n%s\n' "$first" "$second" > "$LOG.stdin"
        fi
        exit 0 ;;
      *) exit 0 ;;
    esac ;;
  cancel)
    case "$*" in
      "mcp add --help") echo "Usage: hermes mcp add <name>"; exit 0 ;;
      mcp\ add\ *) if ! IFS= read -r answer; then exit 1; fi; echo "cancelled" >&2; exit 1 ;;
      *) exit 0 ;;
    esac ;;
  missing)
    case "$*" in
      "mcp add --help") echo "Usage: hermes mcp add <name>"; exit 0 ;;
      "mcp list --json") printf '{"servers":[]}
'; exit 0 ;;
      *) exit 0 ;;
    esac ;;
  listfail)
    case "$*" in
      "mcp add --help") echo "Usage: hermes mcp add <name>"; exit 0 ;;
      "mcp list --json") echo "list boom" >&2; exit 2 ;;
      *) exit 0 ;;
    esac ;;
  invalid)
    case "$*" in
      "mcp add --help") echo "Usage: hermes mcp add <name>"; exit 0 ;;
      "mcp list --json") printf 'not json
'; exit 0 ;;
      *) exit 0 ;;
    esac ;;
esac"#,
    );

    let preview = env.preview_env("hermes", "stdio", "user", &[("FAKE_HERMES_MODE", "prompt")]);
    assert_eq!(preview["strategy"], "native-cli");
    assert_eq!(
        preview["command"],
        serde_json::json!([
            "hermes",
            "mcp",
            "add",
            "eggsearch",
            "--command",
            "/opt/eggsearch",
            "--args",
            "mcp",
            "stdio"
        ])
    );
    assert!(warning_text(&preview).contains("bounded stdin"));
    let output = env.apply("hermes", "stdio", "user", &[("FAKE_HERMES_MODE", "prompt")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "hermes prompt");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "confirmed");
    assert_eq!(
        report["message"],
        "registered and verified minimum MCP tool set"
    );
    assert!(warning_text(&report).contains("bounded stdin"));
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("hermes mcp list --json reported"));
    assert_eq!(
        fs::read(env.root.path().join("hermes.log.stdin")).unwrap(),
        b"y\ny\n"
    );
    assert!(env.log("hermes").contains(&format!(
        "mcp add eggsearch --command {} --args mcp stdio",
        env.eggsearch.display()
    )));

    env.reset_state();
    let preview_yes = env.preview_env("hermes", "stdio", "user", &[("FAKE_HERMES_MODE", "yes")]);
    assert_eq!(
        preview_yes["command"],
        serde_json::json!([
            "hermes",
            "mcp",
            "add",
            "--yes",
            "eggsearch",
            "--command",
            "/opt/eggsearch",
            "--args",
            "mcp",
            "stdio"
        ])
    );
    assert_eq!(preview_yes["warnings"], serde_json::json!([]));
    let output = env.apply("hermes", "stdio", "user", &[("FAKE_HERMES_MODE", "yes")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "hermes yes");
    assert_eq!(report["harness_readback"], "confirmed");
    assert_eq!(report["warnings"], serde_json::json!([]));
    assert!(!env.root.path().join("hermes.log.stdin").exists());
    assert!(env.log("hermes").contains("mcp add --yes eggsearch"));

    env.reset_state();
    let output = env.apply("hermes", "stdio", "user", &[("FAKE_HERMES_MODE", "cancel")]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("hermes prompt acknowledgement was not accepted"),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "manual command: hermes mcp add eggsearch --command {} --args mcp stdio",
            env.eggsearch.display()
        )),
        "{stderr}"
    );
    env.assert_tree_unmodified_empty();

    env.reset_state();
    let output = env.apply(
        "hermes",
        "stdio",
        "user",
        &[("FAKE_HERMES_MODE", "missing")],
    );
    assert!(!output.status.success());
    let report = env.parse_json(&output, "hermes missing");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("did not report eggsearch"));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("harness readback mismatch for hermes"),
        "{stderr}"
    );
    assert!(stderr.contains("backup: none"), "{stderr}");

    env.reset_state();
    let output = env.apply(
        "hermes",
        "stdio",
        "user",
        &[("FAKE_HERMES_MODE", "listfail")],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "hermes listfail");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("mcp list --json failed"));
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("list boom"));
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("harness readback unavailable"));

    env.reset_state();
    let output = env.apply(
        "hermes",
        "stdio",
        "user",
        &[("FAKE_HERMES_MODE", "invalid")],
    );
    assert!(!output.status.success());
    let report = env.parse_json(&output, "hermes invalid");
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("invalid JSON"));

    let bare = Env::new();
    let output = bare.apply("hermes", "stdio", "user", &[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("is not available on PATH"), "{stderr}");
    assert!(
        stderr.contains("manual command: hermes mcp add eggsearch --command"),
        "{stderr}"
    );
    bare.assert_tree_unmodified_empty();
}

#[test]
fn native_failures_do_not_fall_through_and_readback_states_are_truthful() {
    let env = Env::new();
    env.script(
        "gemini",
        "printf '%s\\n' \"$*\" >> \"$LOG\"\necho 'gemini boom' >&2\nexit 3",
    );
    let preview = env.preview("gemini", "stdio", "user");
    assert_eq!(preview["strategy"], "native-cli");
    let output = env.apply("gemini", "stdio", "user", &[]);
    assert!(!output.status.success());
    assert!(!env.home.join(".gemini/settings.json").exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("failed to native-cli apply for gemini"),
        "{stderr}"
    );
    assert!(
        stderr.contains("manual recovery: gemini mcp add -s user eggsearch"),
        "{stderr}"
    );

    env.reset_state();
    env.marker("gemini");
    let output = env.apply("gemini", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "gemini missing file");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("configuration file was not found"));
    assert!(report["message"]
        .as_str()
        .unwrap()
        .contains("harness readback unavailable"));
    assert!(env.log("gemini").contains(&format!(
        "mcp add -s user eggsearch {} mcp stdio",
        env.eggsearch.display()
    )));

    env.reset_state();
    fs::create_dir_all(env.home.join(".gemini")).unwrap();
    env.script(
        "gemini",
        r#"printf '%s
' "$*" >> "$LOG"
printf '{"mcpServers":{"eggsearch":{"command":"/wrong","args":["mcp","stdio"]}}}
' > "$HOME/.gemini/settings.json"
exit 0"#,
    );
    let output = env.apply("gemini", "stdio", "user", &[]);
    assert!(!output.status.success(), "wrong native write must mismatch");
    let report = env.parse_json(&output, "gemini mismatch");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("expected"));
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("actual"));
    let settings = env.home.join(".gemini/settings.json");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("harness readback mismatch for gemini"),
        "{stderr}"
    );
    assert!(stderr.contains(&settings.display().to_string()), "{stderr}");
    assert!(stderr.contains("backup: none"), "{stderr}");

    let bare = Env::new();
    for id in ["codex", "claude", "vscode", "hermes"] {
        let output = bare.apply(id, "stdio", "user", &[]);
        assert!(!output.status.success(), "{id} missing binary must fail");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("is not available on PATH"),
            "{id}: {stderr}"
        );
        assert!(stderr.contains("manual command:"), "{id}: {stderr}");
    }
    bare.assert_tree_unmodified_empty();
}

#[test]
fn codex_claude_and_vscode_native_flows_and_unavailable_readback() {
    let env = Env::new();
    env.script(
        "codex",
        r#"printf '%s
' "$*" >> "$LOG"
case "$*" in
  "mcp get eggsearch")
    if [ "${FAKE_CODEX_EXISTS:-1}" = "0" ]; then exit 1; fi
    echo "eggsearch configured"; exit 0 ;;
  "mcp get eggsearch --json")
    case "${FAKE_CODEX_READBACK:-valid}" in
      valid) printf '{"name":"eggsearch"}\n' ;;
      malformed) printf '{"name":"eggsearch"\n' ;;
      unrelated) printf '{"name":"other"}\n' ;;
      fail) echo "codex readback boom" >&2; exit 2 ;;
      *) exit 8 ;;
    esac
    exit 0 ;;
  "mcp remove eggsearch") exit 0 ;;
  "mcp add "*) exit 0 ;;
  *) echo "unexpected codex: $*" >&2; exit 7 ;;
esac"#,
    );
    let output = env.apply("codex", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "codex existing");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "confirmed");
    assert_eq!(
        report["message"],
        "registered and verified minimum MCP tool set"
    );
    let log = env.log("codex");
    assert_eq!(
        log.lines().collect::<Vec<_>>(),
        vec![
            "mcp get eggsearch".to_string(),
            "mcp remove eggsearch".to_string(),
            format!("mcp add eggsearch -- {} mcp stdio", env.eggsearch.display()),
            "mcp get eggsearch --json".to_string(),
        ]
    );

    env.reset_state();
    let output = env.apply("codex", "stdio", "user", &[("FAKE_CODEX_EXISTS", "0")]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "codex fresh");
    assert_eq!(report["harness_readback"], "confirmed");
    let log = env.log("codex");
    assert!(!log.contains("mcp remove eggsearch"), "{log}");
    assert_eq!(log.lines().count(), 3, "{log}");

    env.reset_state();
    let output = env.apply(
        "codex",
        "stdio",
        "user",
        &[("FAKE_CODEX_READBACK", "malformed")],
    );
    assert!(
        !output.status.success(),
        "malformed codex JSON must not confirm"
    );
    let report = env.parse_json(&output, "codex malformed readback");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("invalid JSON"));

    env.reset_state();
    let output = env.apply(
        "codex",
        "stdio",
        "user",
        &[("FAKE_CODEX_READBACK", "unrelated")],
    );
    assert!(
        !output.status.success(),
        "codex JSON without eggsearch must mismatch"
    );
    let report = env.parse_json(&output, "codex unrelated readback");
    assert_eq!(report["harness_readback"], "mismatch");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("without an eggsearch entry"));

    env.reset_state();
    let output = env.apply("codex", "stdio", "user", &[("FAKE_CODEX_READBACK", "fail")]);
    assert!(
        output.status.success(),
        "failed codex readback degrades to unavailable"
    );
    let report = env.parse_json(&output, "codex failed readback");
    assert_eq!(report["harness_readback"], "unavailable");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("codex readback boom"));

    env.reset_state();
    env.script(
        "claude",
        r#"printf '%s
' "$*" >> "$LOG"
case "$*" in
  "mcp get eggsearch")
    case "${FAKE_CLAUDE_READBACK:-valid}" in
      valid) echo "eggsearch configured" ;;
      unrelated) echo "eggsearch configured extra" ;;
      bare) echo "eggsearch" ;;
      fail) echo "claude readback boom" >&2; exit 2 ;;
      *) exit 8 ;;
    esac
    exit 0 ;;
  "mcp remove --scope user eggsearch") exit 0 ;;
  "mcp add "*) exit 0 ;;
  *) echo "unexpected claude: $*" >&2; exit 7 ;;
esac"#,
    );
    env.ensure_eggsearch();
    let legacy_args = vec![
        "integrate".to_string(),
        "claude".to_string(),
        "--transport".to_string(),
        "stdio".to_string(),
        "--apply".to_string(),
        "--json".to_string(),
        "--executable".to_string(),
        env.eggsearch.display().to_string(),
    ];
    let output = env.run_env(&legacy_args, &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "claude legacy");
    assert_eq!(report["scope"], "user");
    assert_eq!(report["applied"], true);
    assert_eq!(report["harness_readback"], "confirmed");
    let log = env.log("claude");
    assert_eq!(
        log.lines().collect::<Vec<_>>(),
        vec![
            "mcp get eggsearch".to_string(),
            "mcp remove --scope user eggsearch".to_string(),
            format!(
                "mcp add --scope user eggsearch -- {} mcp stdio",
                env.eggsearch.display()
            ),
            "mcp get eggsearch".to_string(),
        ]
    );

    for (mode, expected_stdout) in [
        ("unrelated", "eggsearch configured extra"),
        ("bare", "eggsearch"),
    ] {
        env.reset_state();
        let output = env.apply("claude", "stdio", "user", &[("FAKE_CLAUDE_READBACK", mode)]);
        assert!(
            !output.status.success(),
            "claude {mode} output must not confirm"
        );
        let report = env.parse_json(&output, &format!("claude {mode} readback"));
        assert_eq!(report["applied"], true);
        assert_eq!(report["verified"], true);
        assert_eq!(report["harness_readback"], "mismatch");
        let detail = report["harness_readback_detail"].as_str().unwrap();
        assert!(
            detail.contains("did not match the documented shape"),
            "{detail}"
        );
        assert!(detail.contains(expected_stdout), "{detail}");
    }

    env.reset_state();
    let output = env.apply(
        "claude",
        "stdio",
        "user",
        &[("FAKE_CLAUDE_READBACK", "fail")],
    );
    assert!(
        output.status.success(),
        "failed claude readback degrades to unavailable: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "claude failed readback");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    let detail = report["harness_readback_detail"].as_str().unwrap();
    assert!(detail.contains("claude readback boom"), "{detail}");

    env.reset_state();
    env.marker("code");
    let output = env.apply("vscode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "vscode");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["harness_readback"], "unavailable");
    assert!(report["harness_readback_detail"]
        .as_str()
        .unwrap()
        .contains("no automatic harness readback"));
    let message = report["message"].as_str().unwrap();
    assert!(
        message.contains("harness readback unavailable"),
        "{message}"
    );
    assert!(!message.contains("loaded"), "{message}");
    let log = env.log("code");
    assert!(log.contains("--add-mcp "), "{log}");
    assert!(log.contains("\"name\":\"eggsearch\""), "{log}");
    assert!(log.contains("\"type\":\"stdio\""), "{log}");
}

#[test]
fn vscode_invokes_selected_binary_and_prefers_code_when_both_are_available() {
    let env = Env::new();
    env.marker("code-insiders");
    let preview = env.preview("vscode", "stdio", "user");
    assert_eq!(preview["available"], true);
    assert_eq!(preview["strategy"], "native-cli");
    assert_eq!(preview["command"][0], "code-insiders");
    let list_output = env.run(&["integrate".into(), "list".into(), "--json".into()]);
    assert!(
        list_output.status.success(),
        "{}",
        String::from_utf8_lossy(&list_output.stderr)
    );
    let list: Vec<Value> = serde_json::from_slice(&list_output.stdout).unwrap();
    let vscode = list
        .iter()
        .find(|item| item["client"] == "vscode")
        .expect("vscode summary");
    assert_eq!(vscode["available"], true);
    assert_eq!(vscode["apply_mode"], "native-cli");
    assert_eq!(vscode["readback"], "unavailable");
    assert!(vscode["strategies"]
        .as_array()
        .unwrap()
        .iter()
        .any(|strategy| strategy == "native-cli"));
    assert_eq!(env.log("code-insiders"), "");
    let output = env.apply("vscode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "vscode code-insiders");
    assert_eq!(report["applied"], true);
    assert_eq!(report["verified"], true);
    assert_eq!(report["command"][0], "code-insiders");
    assert_eq!(report["harness_readback"], "unavailable");
    let log = env.log("code-insiders");
    assert!(log.contains("--add-mcp "), "{log}");
    assert!(log.contains("\"name\":\"eggsearch\""), "{log}");
    assert!(log.contains("\"type\":\"stdio\""), "{log}");
    assert_eq!(env.log("code"), "");

    env.reset_state();
    env.marker("code");
    env.marker("code-insiders");
    let preview = env.preview("vscode", "stdio", "user");
    assert_eq!(preview["command"][0], "code");
    let output = env.apply("vscode", "stdio", "user", &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = env.parse_json(&output, "vscode preferred code");
    assert_eq!(report["applied"], true);
    assert_eq!(report["command"][0], "code");
    let log = env.log("code");
    assert!(log.contains("--add-mcp "), "{log}");
    assert_eq!(env.log("code-insiders"), "");
}

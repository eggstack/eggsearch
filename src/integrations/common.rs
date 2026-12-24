pub use super::execute::{run, IntegrationReport};
pub use super::plan::{render, summaries, IntegrationSummary, RenderedForTest, HTTP_ENDPOINT};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::json_store::{write_json_root, JsonRootStyle};
    use crate::integrations::paths::HostEnv;
    use crate::integrations::plan::{
        is_ephemeral_build_path_for_test, plan_with_env, resolve_executable,
    };
    use crate::integrations::registry::{
        find_adapter, valid_harness_list, AdapterKind, Scope, Strategy, ADAPTERS,
    };
    use crate::integrations::Transport;
    use serde_json::{json, Value};
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::tempdir;

    fn test_env(root: &Path) -> HostEnv {
        let home = root.join("home");
        let config = root.join("config");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&config).unwrap();
        let home_str = home.to_string_lossy().to_string();
        let config_str = config.to_string_lossy().to_string();
        HostEnv::for_test(
            root,
            &[
                ("HOME", home_str.as_str()),
                ("XDG_CONFIG_HOME", config_str.as_str()),
            ],
        )
    }

    #[test]
    fn explicit_executable_rejects_target_debug_paths() {
        for path in [
            "/repo/target/debug/eggsearch",
            "/repo/target/deps/eggsearch-abc123",
            "target/debug/eggsearch",
        ] {
            let err = resolve_executable(Some(Path::new(path)))
                .expect_err("target/debug override must be rejected");
            assert!(err.to_string().contains("ephemeral"), "{err}");
        }
    }

    #[test]
    fn explicit_executable_accepts_installed_paths() {
        for path in [
            "/opt/homebrew/bin/eggsearch",
            "/usr/local/bin/eggsearch",
            "/home/u/.cargo/bin/eggsearch",
        ] {
            let (resolved, ephemeral) =
                resolve_executable(Some(Path::new(path))).expect("installed path");
            assert_eq!(resolved, path);
            assert!(!ephemeral);
        }
    }

    #[test]
    fn is_ephemeral_build_path_requires_adjacent_target_and_debug() {
        assert!(is_ephemeral_build_path_for_test(Path::new(
            "/repo/target/debug/eggsearch"
        )));
        assert!(!is_ephemeral_build_path_for_test(Path::new(
            "/repo/target/release/eggsearch"
        )));
        assert!(!is_ephemeral_build_path_for_test(Path::new(
            "/repo/debug/target/eggsearch"
        )));
        assert!(!is_ephemeral_build_path_for_test(Path::new(
            "/opt/targeted/debugtools/eggsearch"
        )));
    }

    #[test]
    fn native_commands_use_argv_boundaries() {
        let dir = tempdir().unwrap();
        let env = test_env(dir.path());
        let spec = plan_with_env(
            "codex",
            Transport::Stdio,
            Scope::User,
            Some(Path::new("/opt/eggsearch")),
            &env,
        )
        .unwrap();
        assert_eq!(spec.strategy, Strategy::NativeCli);
        assert_eq!(
            spec.command.unwrap(),
            vec![
                "codex",
                "mcp",
                "add",
                "eggsearch",
                "--",
                "/opt/eggsearch",
                "mcp",
                "stdio"
            ]
        );
    }

    #[test]
    fn vscode_native_command_uses_the_selected_binary() {
        let argv = crate::integrations::native::native_command(
            AdapterKind::Vscode,
            Scope::User,
            Transport::Stdio,
            "code-insiders",
            "/opt/eggsearch",
            HTTP_ENDPOINT,
            false,
        );
        assert_eq!(argv[0], "code-insiders");

        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let config = dir.path().join("config");
        let bin = dir.path().join("bin");
        for path in [&home, &config, &bin] {
            fs::create_dir_all(path).unwrap();
        }
        let binary_name = if cfg!(windows) {
            "code-insiders.cmd"
        } else {
            "code-insiders"
        };
        let binary = bin.join(binary_name);
        fs::write(&binary, b"test").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let home = home.to_string_lossy().to_string();
        let config = config.to_string_lossy().to_string();
        let path = bin.to_string_lossy().to_string();
        let env = HostEnv::for_test(
            dir.path(),
            &[
                ("HOME", home.as_str()),
                ("XDG_CONFIG_HOME", config.as_str()),
                ("PATH", path.as_str()),
            ],
        );
        let spec = plan_with_env(
            "vscode",
            Transport::Stdio,
            Scope::User,
            Some(Path::new("/opt/eggsearch")),
            &env,
        )
        .unwrap();
        assert_eq!(spec.strategy, Strategy::NativeCli);
        assert!(spec.available);
        assert_eq!(spec.command.unwrap()[0], "code-insiders");
        assert_eq!(PathBuf::from(spec.native_program.unwrap()), binary);
    }

    #[test]
    fn codegg_stdio_is_minimal_and_http_is_explicit_remote() {
        let dir = tempdir().unwrap();
        let env = test_env(dir.path());
        let stdio = plan_with_env(
            "codegg",
            Transport::Stdio,
            Scope::User,
            Some(Path::new("eggsearch")),
            &env,
        )
        .unwrap();
        assert_eq!(
            stdio.configuration.unwrap()["search"]["backend"],
            "eggsearch"
        );
        let http = plan_with_env(
            "codegg",
            Transport::Http,
            Scope::User,
            Some(Path::new("eggsearch")),
            &env,
        )
        .unwrap();
        assert_eq!(
            http.configuration.unwrap()["mcp"]["eggsearch"]["type"],
            "remote"
        );
    }

    #[test]
    fn malformed_json_is_not_mutated() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        fs::write(&path, b"{broken").unwrap();
        let before = fs::read(&path).unwrap();
        let result = write_json_root(
            &path,
            JsonRootStyle::McpServers,
            Transport::Stdio,
            &json!({"command": "eggsearch", "args": ["mcp", "stdio"]}),
        );
        assert!(result.is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn json_update_preserves_unrelated_servers_and_creates_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        fs::write(&path, r#"{"mcpServers":{"other":{"command":"keep"}}}"#).unwrap();
        let backup = write_json_root(
            &path,
            JsonRootStyle::McpServers,
            Transport::Stdio,
            &json!({"command": "eggsearch", "args": ["mcp", "stdio"]}),
        )
        .unwrap();
        assert!(backup.is_some());
        let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(value["mcpServers"]["other"]["command"], "keep");
        assert_eq!(value["mcpServers"]["eggsearch"]["command"], "eggsearch");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn json_update_is_idempotent_after_formatting() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        fs::write(
            &path,
            "{\n  \"mcpServers\": {\n    \"eggsearch\": {\"command\": \"eggsearch\"}\n  }\n}\n",
        )
        .unwrap();
        let before = fs::read(&path).unwrap();
        let backup = write_json_root(
            &path,
            JsonRootStyle::McpServers,
            Transport::Stdio,
            &json!({"command": "eggsearch"}),
        )
        .unwrap();
        assert!(backup.is_none());
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn every_adapter_renders_both_transports() {
        for adapter in ADAPTERS {
            for transport in [Transport::Stdio, Transport::Http] {
                let dir = tempdir().unwrap();
                let env = test_env(dir.path());
                let spec = plan_with_env(
                    adapter.id,
                    transport,
                    Scope::User,
                    Some(Path::new("/opt/eggsearch")),
                    &env,
                )
                .unwrap();
                assert!(
                    spec.command.is_some()
                        || spec.configuration.is_some()
                        || spec.manual_snippet.is_some(),
                    "{} {:?} rendered nothing",
                    adapter.id,
                    transport
                );
            }
        }
    }

    #[test]
    fn registry_ids_and_aliases_are_unique() {
        let mut seen = BTreeSet::new();
        for adapter in ADAPTERS {
            assert!(
                seen.insert(adapter.id.to_string()),
                "duplicate {}",
                adapter.id
            );
            for alias in adapter.aliases {
                assert!(
                    seen.insert((*alias).to_string()),
                    "duplicate alias {}",
                    alias
                );
            }
            assert_eq!(find_adapter(adapter.id).map(|a| a.id), Some(adapter.id));
        }
        assert!(valid_harness_list().contains("minimax-code"));
        let mut kinds = Vec::new();
        for adapter in ADAPTERS {
            if !kinds.contains(&adapter.kind) {
                kinds.push(adapter.kind);
            }
        }
        assert_eq!(kinds.len(), ADAPTERS.len());
        let _ = (HTTP_ENDPOINT, AdapterKind::Codegg);
    }
}

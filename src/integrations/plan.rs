use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::Value;

use super::bounded::shell_join;
use super::entries;
use super::json_store::{expected_root, read_json_root_strict, JsonRootStyle};
use super::native::{self, OpenclawCapability};
use super::paths::{self, HostEnv, ResolvedTarget};
use super::registry::{
    find_adapter, unsupported_scope_message, valid_harness_list, Adapter, AdapterKind, Scope,
    Strategy,
};
use super::{opencode, zed, Transport};

pub const HTTP_ENDPOINT: &str = "http://127.0.0.1:11320/mcp";

#[derive(Clone, Debug, Serialize)]
pub struct IntegrationSummary {
    pub client: String,
    pub available: bool,
    pub stdio: bool,
    pub http: bool,
    pub apply_mode: &'static str,
    pub aliases: Vec<String>,
    pub scopes: Vec<String>,
    pub readback: &'static str,
    pub strategies: Vec<&'static str>,
}

#[derive(Clone, Debug)]
pub struct RenderedForTest {
    pub command: Option<Vec<String>>,
    pub configuration: Option<Value>,
    pub config_path: Option<PathBuf>,
    pub apply_mode: &'static str,
    pub available: bool,
    pub scope: Scope,
    pub strategy: Strategy,
    pub warnings: Vec<String>,
    pub manual_command: Option<Vec<String>>,
    pub manual_snippet: Option<String>,
    pub harness_readback: &'static str,
    pub harness_readback_detail: String,
}

#[derive(Clone, Debug)]
pub(crate) struct RenderSpec {
    pub adapter: &'static Adapter,
    pub scope: Scope,
    pub transport: Transport,
    pub strategy: Strategy,
    pub available: bool,
    pub executable: String,
    pub ephemeral_executable: bool,
    pub native_program: Option<String>,
    pub config_path: Option<PathBuf>,
    pub display_path: Option<String>,
    pub warnings: Vec<String>,
    pub command: Option<Vec<String>>,
    pub configuration: Option<Value>,
    pub manual_command: Option<Vec<String>>,
    pub manual_snippet: Option<String>,
    pub json_style: Option<JsonRootStyle>,
    pub expected_entry: Option<Value>,
    pub hermes_yes: bool,
    pub print_only_reason: Option<String>,
}

impl RenderSpec {
    pub fn into_preview(mut self) -> RenderedForTest {
        let detail = if self.adapter.readback == "unavailable" {
            "not run; harness readback is unavailable for this adapter".to_string()
        } else {
            "not run; pass --apply to run harness readback".to_string()
        };
        RenderedForTest {
            command: self.command.take(),
            configuration: self.configuration.take(),
            config_path: self.config_path.take(),
            apply_mode: self.adapter.apply_mode,
            available: self.available,
            scope: self.scope,
            strategy: self.strategy,
            warnings: std::mem::take(&mut self.warnings),
            manual_command: self.manual_command.take(),
            manual_snippet: self.manual_snippet.take(),
            harness_readback: "not_run",
            harness_readback_detail: detail,
        }
    }
}

pub fn summaries() -> Vec<IntegrationSummary> {
    summaries_with_env(&HostEnv::from_process())
}

pub(crate) fn summaries_with_env(env: &HostEnv) -> Vec<IntegrationSummary> {
    super::registry::ADAPTERS
        .iter()
        .map(|adapter| IntegrationSummary {
            client: adapter.id.to_string(),
            available: paths::adapter_available(adapter, env),
            stdio: adapter.transport_supported(Transport::Stdio),
            http: adapter.transport_supported(Transport::Http),
            apply_mode: adapter.apply_mode,
            aliases: adapter.aliases.iter().map(|id| (*id).to_string()).collect(),
            scopes: adapter
                .scopes
                .iter()
                .map(|scope| scope.as_str().to_string())
                .collect(),
            readback: adapter.readback,
            strategies: adapter.strategy_names(),
        })
        .collect()
}

pub fn render(
    harness: &str,
    transport: Transport,
    scope: Scope,
    override_executable: Option<&Path>,
) -> Result<RenderedForTest> {
    let env = HostEnv::from_process();
    let spec = plan_with_env(harness, transport, scope, override_executable, &env)?;
    Ok(spec.into_preview())
}

pub(crate) fn plan_with_env(
    harness: &str,
    transport: Transport,
    scope: Scope,
    override_executable: Option<&Path>,
    env: &HostEnv,
) -> Result<RenderSpec> {
    let adapter = find_adapter(harness).ok_or_else(|| {
        anyhow::anyhow!(
            "unknown harness '{}'; valid harnesses: {}",
            harness,
            valid_harness_list()
        )
    })?;
    if !adapter.supports_scope(scope) {
        bail!("{}", unsupported_scope_message(adapter, scope));
    }
    if !adapter.transport_supported(transport) {
        bail!(
            "{} does not support transport '{}'; supported transports: stdio, http",
            adapter.id,
            transport
        );
    }
    let target = paths::resolve_target(adapter, scope, env)?;
    let (executable, ephemeral_executable) = resolve_executable(override_executable)?;
    let selected_binary = paths::first_available_command(adapter, env);
    let available = selected_binary.is_some();
    let mut warnings = target.warnings.clone();
    let (strategy, openclaw_capability, hermes_yes) = select_strategy(
        adapter,
        scope,
        &target,
        selected_binary.as_ref(),
        &mut warnings,
    );
    let native_program = selected_binary
        .as_ref()
        .map(|resolved| resolved.path.display().to_string());
    let json_style = json_style_for(adapter, &target);
    let expected_entry = build_entry(adapter, transport, json_style, &executable);
    let mut command = None;
    let mut configuration = None;
    let mut manual_command = None;
    let mut manual_snippet = None;
    let mut print_only_message = None;

    match strategy {
        Strategy::NativeCli => {
            let binary = selected_binary
                .as_ref()
                .map(|resolved| resolved.binary.as_str())
                .unwrap_or_else(|| adapter.binaries.first().copied().unwrap_or(adapter.id));
            let argv = match adapter.kind {
                AdapterKind::Openclaw => native::openclaw_command(
                    binary,
                    transport,
                    &executable,
                    HTTP_ENDPOINT,
                    openclaw_capability.unwrap_or(OpenclawCapability::None),
                ),
                _ => native::native_command(
                    adapter.kind,
                    scope,
                    transport,
                    binary,
                    &executable,
                    HTTP_ENDPOINT,
                    hermes_yes,
                ),
            };
            if argv.is_empty() {
                bail!("{} has no native-cli command template", adapter.id);
            }
            command = Some(argv);
        }
        Strategy::JsonAtomicBackup => {
            configuration = expected_entry.clone();
            if adapter.kind == AdapterKind::Droid {
                manual_command = Some(native::droid_manual_command(
                    transport,
                    &executable,
                    HTTP_ENDPOINT,
                ));
            }
        }
        Strategy::PrintOnly => {
            configuration = build_print_only_configuration(
                adapter,
                transport,
                &executable,
                json_style,
                &expected_entry,
            );
            manual_snippet = build_manual_snippet(
                adapter,
                scope,
                transport,
                json_style,
                &expected_entry,
                &executable,
            );
            print_only_message = Some(print_only_reason(adapter, scope, &target, transport));
        }
    }

    if adapter.kind == AdapterKind::Openclaw && strategy == Strategy::JsonAtomicBackup && available
    {
        warnings.push(
            "openclaw CLI did not advertise a supported noninteractive mcp add/set capability; using strict JSON fallback"
                .to_string(),
        );
    }
    if adapter.kind == AdapterKind::Hermes
        && strategy == Strategy::NativeCli
        && available
        && !hermes_yes
    {
        warnings.push(
            "hermes mcp add --help does not advertise --yes; apply sends bounded stdin acknowledgements to prompts"
                .to_string(),
        );
    }
    if adapter.kind == AdapterKind::Grok {
        if !available {
            warnings.push(
                "grok CLI unavailable; .grok/config.toml shadowing is unverified (shared .cursor/mcp.json strict JSON readback still applies)"
                    .to_string(),
            );
        }
        if let Ok(home) = env.home() {
            for path in [
                home.join(".grok").join("config.toml"),
                env.cwd().join(".grok").join("config.toml"),
            ] {
                if path.exists() {
                    warnings.push(format!(
                        "{} exists and may shadow the shared .cursor/mcp.json for Grok terminal sessions",
                        path.display()
                    ));
                }
            }
        }
    }

    Ok(RenderSpec {
        adapter,
        scope,
        transport,
        strategy,
        available,
        executable,
        ephemeral_executable,
        native_program,
        config_path: target.path,
        display_path: target.display_path,
        warnings,
        command,
        configuration,
        manual_command,
        manual_snippet,
        json_style,
        expected_entry,
        hermes_yes,
        print_only_reason: print_only_message,
    })
}

fn select_strategy(
    adapter: &Adapter,
    scope: Scope,
    target: &ResolvedTarget,
    binary: Option<&paths::ResolvedCommand>,
    warnings: &mut Vec<String>,
) -> (Strategy, Option<OpenclawCapability>, bool) {
    let available = binary.is_some();
    let ext = target
        .path
        .as_deref()
        .and_then(|path| path.extension())
        .and_then(|ext| ext.to_str());
    match adapter.kind {
        AdapterKind::Codegg
        | AdapterKind::Cursor
        | AdapterKind::MinimaxCode
        | AdapterKind::Droid
        | AdapterKind::KimiCode
        | AdapterKind::Windsurf
        | AdapterKind::Grok
        | AdapterKind::Junie => (Strategy::JsonAtomicBackup, None, false),
        AdapterKind::Zed => (Strategy::PrintOnly, None, false),
        AdapterKind::Codex | AdapterKind::Claude | AdapterKind::Vscode | AdapterKind::Hermes => {
            let hermes_yes = if adapter.kind == AdapterKind::Hermes {
                if let Some(binary) = binary {
                    native::hermes_supports_yes(&binary.path.display().to_string())
                } else {
                    false
                }
            } else {
                false
            };
            (Strategy::NativeCli, None, hermes_yes)
        }
        AdapterKind::Opencode => {
            if available {
                (Strategy::NativeCli, None, false)
            } else if ext == Some("jsonc") {
                (Strategy::PrintOnly, None, false)
            } else {
                (Strategy::JsonAtomicBackup, None, false)
            }
        }
        AdapterKind::Gemini | AdapterKind::Qwen | AdapterKind::Cline | AdapterKind::Kiro => {
            if available {
                (Strategy::NativeCli, None, false)
            } else {
                (Strategy::JsonAtomicBackup, None, false)
            }
        }
        AdapterKind::Kilo => {
            if scope == Scope::Project {
                warnings.push(
                    "kilo has no verified project-scope native flag or strict JSON project target; project scope is print-only manual configuration"
                        .to_string(),
                );
                (Strategy::PrintOnly, None, false)
            } else if available {
                (Strategy::NativeCli, None, false)
            } else if ext == Some("jsonc") {
                (Strategy::PrintOnly, None, false)
            } else {
                (Strategy::JsonAtomicBackup, None, false)
            }
        }
        AdapterKind::Amp => {
            if scope == Scope::User && available {
                (Strategy::NativeCli, None, false)
            } else {
                (Strategy::JsonAtomicBackup, None, false)
            }
        }
        AdapterKind::Copilot => {
            if scope == Scope::Project {
                (Strategy::PrintOnly, None, false)
            } else if available {
                (Strategy::NativeCli, None, false)
            } else {
                (Strategy::JsonAtomicBackup, None, false)
            }
        }
        AdapterKind::Openclaw => {
            if let Some(binary) = binary {
                let capability =
                    native::detect_openclaw_capability(&binary.path.display().to_string());
                if capability != OpenclawCapability::None {
                    return (Strategy::NativeCli, Some(capability), false);
                }
            }
            if ext == Some("json") || target.path.is_none() {
                (Strategy::JsonAtomicBackup, None, false)
            } else {
                (Strategy::PrintOnly, None, false)
            }
        }
        AdapterKind::RooCode => {
            if scope == Scope::Project {
                (Strategy::JsonAtomicBackup, None, false)
            } else {
                (Strategy::PrintOnly, None, false)
            }
        }
        AdapterKind::ClineVscode | AdapterKind::Goose | AdapterKind::Crush => {
            (Strategy::PrintOnly, None, false)
        }
        AdapterKind::Antigravity => {
            if scope == Scope::User && available {
                (Strategy::NativeCli, None, false)
            } else {
                (Strategy::JsonAtomicBackup, None, false)
            }
        }
    }
}

fn json_style_for(adapter: &Adapter, target: &ResolvedTarget) -> Option<JsonRootStyle> {
    match adapter.kind {
        AdapterKind::Codegg => Some(JsonRootStyle::Codegg),
        AdapterKind::Cursor | AdapterKind::Grok => Some(JsonRootStyle::McpServers),
        AdapterKind::Opencode => Some(opencode_style(target.path.as_deref())),
        AdapterKind::Kilo => Some(JsonRootStyle::KiloV1),
        AdapterKind::Gemini
        | AdapterKind::Qwen
        | AdapterKind::Cline
        | AdapterKind::Copilot
        | AdapterKind::Droid
        | AdapterKind::Antigravity
        | AdapterKind::Kiro
        | AdapterKind::KimiCode
        | AdapterKind::Windsurf
        | AdapterKind::RooCode
        | AdapterKind::ClineVscode
        | AdapterKind::Junie => Some(JsonRootStyle::McpServers),
        AdapterKind::Amp => Some(JsonRootStyle::Amp),
        AdapterKind::MinimaxCode => Some(JsonRootStyle::McpServersPreserveEnv),
        AdapterKind::Openclaw => Some(JsonRootStyle::OpenClaw),
        AdapterKind::Zed
        | AdapterKind::Codex
        | AdapterKind::Claude
        | AdapterKind::Vscode
        | AdapterKind::Hermes
        | AdapterKind::Goose
        | AdapterKind::Crush => None,
    }
}

pub(crate) fn opencode_style(path: Option<&Path>) -> JsonRootStyle {
    let Some(root) = path.and_then(read_json_root_strict) else {
        return JsonRootStyle::OpenCodeV2;
    };
    let mcp = root.get("mcp");
    if mcp
        .and_then(|value| value.get("servers"))
        .is_some_and(Value::is_object)
    {
        JsonRootStyle::OpenCodeV2
    } else if mcp.is_some_and(Value::is_object) {
        JsonRootStyle::OpenCodeV1
    } else {
        JsonRootStyle::OpenCodeV2
    }
}

fn build_entry(
    adapter: &Adapter,
    transport: Transport,
    style: Option<JsonRootStyle>,
    executable: &str,
) -> Option<Value> {
    match adapter.kind {
        AdapterKind::Zed => Some(zed::entry(transport, executable, HTTP_ENDPOINT)),
        AdapterKind::Opencode if style == Some(JsonRootStyle::OpenCodeV1) => {
            Some(opencode::v1_entry(transport, executable, HTTP_ENDPOINT))
        }
        _ => Some(entries::entry(
            adapter.kind,
            transport,
            executable,
            HTTP_ENDPOINT,
        )),
    }
}

fn build_print_only_configuration(
    adapter: &Adapter,
    transport: Transport,
    executable: &str,
    _style: Option<JsonRootStyle>,
    expected_entry: &Option<Value>,
) -> Option<Value> {
    match adapter.kind {
        AdapterKind::Goose | AdapterKind::Crush => None,
        AdapterKind::Zed => Some(zed::entry(transport, executable, HTTP_ENDPOINT)),
        _ => expected_entry.clone(),
    }
}

fn build_manual_snippet(
    adapter: &Adapter,
    _scope: Scope,
    transport: Transport,
    style: Option<JsonRootStyle>,
    expected_entry: &Option<Value>,
    executable: &str,
) -> Option<String> {
    match adapter.kind {
        AdapterKind::Zed => None,
        AdapterKind::Goose => Some(goose_snippet(transport, executable)),
        AdapterKind::Crush => Some(crush_snippet(transport, executable)),
        _ => {
            let entry = expected_entry.as_ref()?;
            let style = style?;
            let mut root = expected_root(style, entry);
            if adapter.kind == AdapterKind::Codegg {
                root = entry.clone();
            }
            serde_json::to_string_pretty(&root).ok()
        }
    }
}

fn goose_snippet(transport: Transport, executable: &str) -> String {
    match transport {
        Transport::Stdio => format!(
            "extensions:\n  eggsearch:\n    enabled: true\n    type: stdio\n    name: eggsearch\n    cmd: {executable}\n    args:\n      - mcp\n      - stdio\n"
        ),
        Transport::Http => format!(
            "extensions:\n  eggsearch:\n    enabled: true\n    type: streamable_http\n    name: eggsearch\n    uri: {HTTP_ENDPOINT}\n"
        ),
    }
}

fn crush_snippet(transport: Transport, executable: &str) -> String {
    match transport {
        Transport::Stdio => {
            let argv = vec![
                "mcp".to_string(),
                "add".to_string(),
                "eggsearch".to_string(),
                "--command".to_string(),
                executable.to_string(),
                "--args".to_string(),
                "mcp".to_string(),
                "--args".to_string(),
                "stdio".to_string(),
            ];
            shell_join(&argv)
        }
        Transport::Http => {
            let argv = vec![
                "mcp".to_string(),
                "add".to_string(),
                "eggsearch".to_string(),
                "--url".to_string(),
                HTTP_ENDPOINT.to_string(),
            ];
            shell_join(&argv)
        }
    }
}

fn print_only_reason(
    adapter: &Adapter,
    scope: Scope,
    target: &ResolvedTarget,
    _transport: Transport,
) -> String {
    match adapter.kind {
        AdapterKind::Zed => {
            "zed apply is print-only because its settings format cannot be edited safely; review the rendered configuration and add it in the client".to_string()
        }
        AdapterKind::Kilo if scope == Scope::Project => {
            "kilo apply is print-only for project scope because no project-scope Kilo configuration path or native flag is verified; review the rendered manual configuration".to_string()
        }
        AdapterKind::Kilo => {
            "kilo apply is print-only because the target is JSONC and no kilo CLI is available to preserve comments; use kilo mcp add or edit it in the client".to_string()
        }
        AdapterKind::Copilot => {
            "copilot apply is print-only for project scope because both .mcp.json and .github/mcp.json are documented; review the rendered manual configuration and add it in the client".to_string()
        }
        AdapterKind::Opencode => {
            "opencode apply is print-only because the target is JSONC and no opencode CLI is available to preserve comments; use opencode mcp add or edit it in the client".to_string()
        }
        AdapterKind::RooCode => {
            "roo-code apply is print-only for user scope because global settings live in VS Code extension storage (mcp_settings.json); review the rendered configuration and add it in the client".to_string()
        }
        AdapterKind::ClineVscode => {
            "cline-vscode apply is print-only because settings live in VS Code extension global storage owned by the extension; review the rendered configuration and add it in the client".to_string()
        }
        AdapterKind::Goose => {
            "goose apply is print-only because config.yaml is YAML and goose configure is interactive; review the rendered snippet and add it in goose".to_string()
        }
        AdapterKind::Crush => {
            "crush apply is print-only because mcp add is a crushrc Bash builtin rather than a standalone CLI subcommand; review the rendered snippet and add it to crushrc".to_string()
        }
        _ => {
            let location = target
                .display_path
                .clone()
                .unwrap_or_else(|| "the documented configuration".to_string());
            format!(
                "{} apply is print-only for the selected target ({}); review the rendered configuration and apply it manually",
                adapter.id, location
            )
        }
    }
}

fn is_ephemeral_build_path(path: &Path) -> bool {
    let components = path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .collect::<Vec<_>>();
    components
        .windows(2)
        .any(|pair| pair[0] == "target" && matches!(pair[1], "debug" | "deps"))
}

pub(crate) fn resolve_executable(override_executable: Option<&Path>) -> Result<(String, bool)> {
    if let Some(path) = override_executable {
        if path.as_os_str().is_empty() {
            bail!("--executable must not be empty");
        }
        if is_ephemeral_build_path(path) {
            bail!(
                "--executable points at an ephemeral build artifact ({}); pass an installed eggsearch path instead",
                path.display()
            );
        }
        return Ok((path.display().to_string(), false));
    }
    let path = std::env::current_exe().context("failed to resolve the current executable")?;
    let ephemeral = is_ephemeral_build_path(&path);
    if ephemeral {
        Ok(("eggsearch".to_string(), true))
    } else {
        Ok((path.display().to_string(), false))
    }
}

#[cfg(test)]
pub(crate) fn is_ephemeral_build_path_for_test(path: &Path) -> bool {
    is_ephemeral_build_path(path)
}

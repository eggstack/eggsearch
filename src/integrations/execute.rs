use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::Value;

use super::bounded::{self, sanitize_message, shell_join, MAX_OUTPUT_BYTES, PROBE_OUTPUT_BYTES};
use super::json_store;
use super::paths::{self, HostEnv};
use super::plan::{plan_with_env, RenderSpec, HTTP_ENDPOINT};
use super::readback;
use super::registry::{AdapterKind, ReadbackState, Scope, Strategy};
use super::{claude, codex, Transport};

const REQUIRED_TOOLS: [&str; 2] = ["web_search", "fetch"];
const RECOMMENDED_TOOLS: [&str; 6] = [
    "repo_search",
    "repo_map",
    "security_search",
    "research_search",
    "build_evidence_bundle",
    "provider_status",
];

#[derive(Clone, Debug, Serialize)]
pub struct IntegrationReport {
    pub client: String,
    pub transport: Transport,
    pub available: bool,
    pub applied: bool,
    pub verified: bool,
    pub apply_mode: &'static str,
    pub config_path: Option<String>,
    pub command: Option<Vec<String>>,
    pub configuration: Option<Value>,
    pub message: String,
    pub scope: Scope,
    pub strategy: Strategy,
    pub harness_readback: ReadbackState,
    pub harness_readback_detail: String,
    pub warnings: Vec<String>,
    pub manual_command: Option<Vec<String>>,
    pub manual_snippet: Option<String>,
    pub backup_path: Option<String>,
}

struct MutationOutcome {
    backup_path: Option<PathBuf>,
}

pub async fn run(
    harness: &str,
    transport: Transport,
    scope: Scope,
    apply: bool,
    json_output: bool,
    executable: Option<PathBuf>,
) -> Result<()> {
    let env = HostEnv::from_process();
    let mut spec = plan_with_env(harness, transport, scope, executable.as_deref(), &env)?;
    let mut report = report_from_spec(&spec, apply);

    if apply {
        if spec.strategy == Strategy::PrintOnly {
            bail!(
                "{}",
                spec.print_only_reason
                    .clone()
                    .unwrap_or_else(|| format!("{} apply is print-only", spec.adapter.id))
            );
        }
        if transport == Transport::Stdio && spec.ephemeral_executable && executable.is_none() {
            bail!(
                "the current eggsearch executable is a development/test path; install eggsearch or pass --executable /path/to/eggsearch before using --apply"
            );
        }
        if spec.strategy == Strategy::NativeCli && !spec.available {
            bail!("{}", native_missing_message(&spec));
        }
        let mutation = apply_mutation(&spec, &env)?;
        report.backup_path = mutation
            .backup_path
            .as_ref()
            .map(|path| path.display().to_string());
        refresh_target_after_native_apply(&mut spec, &env);
        report.config_path = config_path_for_spec(&spec);
        verify(transport, &spec.executable)
            .await
            .map_err(|error| verification_failure(&spec, &report, &error))?;
        report.applied = true;
        report.verified = true;
        let outcome = readback::run(&spec, &env);
        report.harness_readback = outcome.state;
        report.harness_readback_detail = outcome.detail.clone();
        report.warnings.extend(outcome.warnings);
        match outcome.state {
            ReadbackState::Confirmed => {
                report.message = "registered and verified minimum MCP tool set".to_string();
            }
            ReadbackState::Unavailable => {
                report.message = format!(
                    "registered and verified minimum MCP tool set; harness readback unavailable: {}",
                    outcome.detail
                );
            }
            ReadbackState::Mismatch => {
                report.message = format!(
                    "registered and verified minimum MCP tool set; harness readback mismatch: {}",
                    outcome.detail
                );
                report.harness_readback = ReadbackState::Mismatch;
                emit_report(&report, json_output)?;
                bail!("{}", mismatch_message(&spec, &report, &outcome.detail));
            }
            ReadbackState::NotRun => {
                report.message = "registered and verified minimum MCP tool set".to_string();
            }
        }
    }

    emit_report(&report, json_output)?;
    Ok(())
}

fn config_path_for_spec(spec: &RenderSpec) -> Option<String> {
    spec.display_path.clone().or_else(|| {
        spec.config_path
            .as_ref()
            .map(|path| path.display().to_string())
    })
}

fn refresh_target_after_native_apply(spec: &mut RenderSpec, env: &HostEnv) {
    if spec.strategy != Strategy::NativeCli {
        return;
    }
    if let Ok(target) = paths::resolve_target(spec.adapter, spec.scope, env) {
        if target.path.is_some() || target.display_path.is_some() {
            spec.config_path = target.path;
            spec.display_path = target.display_path;
        }
    }
}

fn report_from_spec(spec: &RenderSpec, apply: bool) -> IntegrationReport {
    let detail = if spec.adapter.readback == "unavailable" {
        "not run; harness readback is unavailable for this adapter".to_string()
    } else {
        "not run; pass --apply to run harness readback".to_string()
    };
    IntegrationReport {
        client: spec.adapter.id.to_string(),
        transport: spec.transport,
        available: spec.available,
        applied: false,
        verified: false,
        apply_mode: spec.adapter.apply_mode,
        config_path: config_path_for_spec(spec),
        command: spec.command.clone(),
        configuration: spec.configuration.clone(),
        message: if apply {
            "not applied".to_string()
        } else {
            "rendered only; pass --apply to register and verify".to_string()
        },
        scope: spec.scope,
        strategy: spec.strategy,
        harness_readback: ReadbackState::NotRun,
        harness_readback_detail: detail,
        warnings: spec.warnings.clone(),
        manual_command: spec.manual_command.clone(),
        manual_snippet: spec.manual_snippet.clone(),
        backup_path: None,
    }
}

fn native_missing_message(spec: &RenderSpec) -> String {
    let binaries = spec.adapter.binaries.join(" or ");
    let manual = spec
        .command
        .as_ref()
        .map(|argv| shell_join(argv))
        .filter(|command| !command.is_empty());
    match manual {
        Some(command) => format!(
            "{} is not available on PATH; native-cli strategy requires {}; manual command: {}",
            spec.adapter.id, binaries, command
        ),
        None => format!(
            "{} is not available on PATH; native-cli strategy requires {}",
            spec.adapter.id, binaries
        ),
    }
}

fn verification_failure(
    spec: &RenderSpec,
    report: &IntegrationReport,
    error: &anyhow::Error,
) -> anyhow::Error {
    let location = report
        .config_path
        .clone()
        .unwrap_or_else(|| "adapter-managed state".to_string());
    let backup = report
        .backup_path
        .as_deref()
        .map(|path| format!("; backup: {path}"))
        .unwrap_or_else(|| "; backup: none".to_string());
    anyhow::anyhow!(
        "server verification failed after mutating {} configuration ({}{}): {:#}",
        spec.adapter.id,
        location,
        backup,
        error
    )
}

fn mismatch_message(spec: &RenderSpec, report: &IntegrationReport, detail: &str) -> String {
    let location = report
        .config_path
        .clone()
        .unwrap_or_else(|| "adapter-managed state".to_string());
    let backup = report
        .backup_path
        .as_deref()
        .map(|path| format!("backup: {path}"))
        .unwrap_or_else(|| "backup: none (no existing file or no change required)".to_string());
    format!(
        "harness readback mismatch for {} at {}; {}; {}",
        spec.adapter.id, location, backup, detail
    )
}

fn emit_report(report: &IntegrationReport, json_output: bool) -> Result<()> {
    if json_output {
        println!("{}", serde_json::to_string_pretty(report)?);
        return Ok(());
    }
    println!("client: {}", report.client);
    println!("transport: {}", report.transport);
    println!("scope: {}", report.scope);
    println!("available: {}", report.available);
    println!("apply mode: {}", report.apply_mode);
    println!("strategy: {}", report.strategy.as_str());
    if let Some(path) = &report.config_path {
        println!("config path: {path}");
    }
    if let Some(command) = &report.manual_command {
        println!("manual command: {}", shell_join(command));
    }
    if let Some(command) = &report.command {
        println!("command: {}", shell_join(command));
    }
    if let Some(configuration) = &report.configuration {
        println!("configuration:");
        println!("{}", serde_json::to_string_pretty(configuration)?);
    }
    if let Some(snippet) = &report.manual_snippet {
        println!("manual snippet:");
        println!("{snippet}");
    }
    println!("harness readback: {}", report.harness_readback.as_str());
    if !report.harness_readback_detail.is_empty() {
        println!(
            "harness readback detail: {}",
            report.harness_readback_detail
        );
    }
    if let Some(backup) = &report.backup_path {
        println!("backup path: {backup}");
    }
    for warning in &report.warnings {
        println!("warning: {warning}");
    }
    println!("status: {}", report.message);
    Ok(())
}

fn apply_mutation(spec: &RenderSpec, env: &HostEnv) -> Result<MutationOutcome> {
    match spec.strategy {
        Strategy::PrintOnly => bail!(
            "{}",
            spec.print_only_reason
                .clone()
                .unwrap_or_else(|| format!("{} apply is print-only", spec.adapter.id))
        ),
        Strategy::JsonAtomicBackup => {
            let path = spec
                .config_path
                .as_deref()
                .context("configuration path is unavailable")?;
            let style = spec
                .json_style
                .context("strict JSON root style is unavailable")?;
            let entry = spec
                .expected_entry
                .as_ref()
                .context("expected configuration entry is unavailable")?;
            let backup = json_store::write_json_root(path, style, spec.transport, entry)?;
            Ok(MutationOutcome {
                backup_path: backup,
            })
        }
        Strategy::NativeCli => {
            apply_native(spec, env)?;
            Ok(MutationOutcome { backup_path: None })
        }
    }
}

fn apply_native(spec: &RenderSpec, _env: &HostEnv) -> Result<()> {
    let argv = spec
        .command
        .as_ref()
        .context("native command is unavailable")?;
    let token = argv.first().context("native command is unavailable")?;
    let program = spec.native_program.as_deref().unwrap_or(token);
    match spec.adapter.kind {
        AdapterKind::Codex => apply_native_remove_add(
            spec.adapter.id,
            program,
            token,
            argv,
            &codex::remove_command(token),
        ),
        AdapterKind::Claude => apply_native_remove_add(
            spec.adapter.id,
            program,
            token,
            argv,
            &claude::remove_command(token),
        ),
        AdapterKind::Hermes if !spec.hermes_yes => {
            apply_hermes_with_stdin(spec.adapter.id, program, argv)
        }
        _ => run_native_command(spec.adapter.id, program, argv, "native-cli apply"),
    }
}

fn apply_native_remove_add(
    id: &str,
    program: &str,
    token: &str,
    add_argv: &[String],
    remove_argv: &[String],
) -> Result<()> {
    let check_args = vec![
        "mcp".to_string(),
        "get".to_string(),
        "eggsearch".to_string(),
    ];
    let check = bounded::run_process(program, &check_args, PROBE_OUTPUT_BYTES).map_err(|error| {
        anyhow::anyhow!(
            "failed to check existing {} registration with {} mcp get eggsearch: {}; manual recovery: {}",
            id,
            token,
            sanitize_message(&error.to_string()),
            shell_join(add_argv)
        )
    })?;
    if bounded::command_succeeded(&check) {
        run_native_command(
            id,
            program,
            remove_argv,
            "remove existing eggsearch registration",
        )?;
    }
    run_native_command(id, program, add_argv, "register eggsearch")
}

fn run_native_command(id: &str, program: &str, argv: &[String], step: &str) -> Result<()> {
    match bounded::run_command(program, argv) {
        Ok(()) => Ok(()),
        Err(error) => bail!(
            "failed to {} for {}: {}; manual recovery: {}",
            step,
            id,
            sanitize_message(&error.to_string()),
            shell_join(argv)
        ),
    }
}

fn apply_hermes_with_stdin(id: &str, program: &str, argv: &[String]) -> Result<()> {
    let (_, args) = argv
        .split_first()
        .context("native add command is unavailable")?;
    let manual = shell_join(argv);
    match bounded::run_process_with_input(program, args, b"y\ny\n", MAX_OUTPUT_BYTES) {
        Ok(output) if bounded::command_succeeded(&output) => Ok(()),
        Ok(output) => bail!(
            "failed to register eggsearch for {}: hermes prompt acknowledgement was not accepted ({}); manual command: {}",
            id,
            bounded::command_failure(&output),
            manual
        ),
        Err(error) => bail!(
            "failed to register eggsearch for {}: {}; manual command: {}",
            id,
            sanitize_message(&error.to_string()),
            manual
        ),
    }
}

async fn verify(transport: Transport, executable: &str) -> Result<()> {
    match transport {
        Transport::Stdio => verify_stdio(executable).await,
        Transport::Http => verify_http().await,
    }
}

async fn verify_stdio(executable: &str) -> Result<()> {
    use rmcp::{transport::TokioChildProcess, ServiceExt};

    let transport = TokioChildProcess::new({
        let mut command = tokio::process::Command::new(executable);
        command.args(["mcp", "stdio"]);
        command
    })?;
    let client = ().serve(transport).await.context("MCP stdio initialize failed")?;
    let tools = client
        .list_all_tools()
        .await
        .context("MCP stdio tools/list failed")?;
    check_tools(
        &tools
            .iter()
            .map(|tool| tool.name.to_string())
            .collect::<Vec<_>>(),
    )?;
    client.cancel().await?;
    Ok(())
}

async fn verify_http() -> Result<()> {
    super::http_verification::verify(HTTP_ENDPOINT, &REQUIRED_TOOLS).await
}

fn check_tools(tools: &[String]) -> Result<()> {
    let missing: Vec<_> = REQUIRED_TOOLS
        .iter()
        .filter(|name| !tools.iter().any(|tool| tool == **name))
        .copied()
        .collect();
    if !missing.is_empty() {
        bail!(
            "MCP server is missing required tools: {}",
            missing.join(", ")
        );
    }
    let missing_recommended: Vec<_> = RECOMMENDED_TOOLS
        .iter()
        .filter(|name| !tools.iter().any(|tool| tool == **name))
        .copied()
        .collect();
    if !missing_recommended.is_empty() {
        eprintln!(
            "warning: recommended tools unavailable: {}",
            missing_recommended.join(", ")
        );
    }
    Ok(())
}

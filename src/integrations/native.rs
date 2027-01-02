use serde_json::Value;

use super::bounded::probe_help;
use super::entries;
use super::registry::{AdapterKind, Scope};
use super::{claude, codex, vscode, Transport};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenclawCapability {
    Add,
    Set,
    None,
}

pub fn native_command(
    kind: AdapterKind,
    scope: Scope,
    transport: Transport,
    binary: &str,
    executable: &str,
    url: &str,
    hermes_yes: bool,
) -> Vec<String> {
    let scope_arg = scope.as_str();
    match kind {
        AdapterKind::Codex => codex::command(binary, transport, executable, url),
        AdapterKind::Claude => claude::command(binary, transport, executable, url),
        AdapterKind::Vscode => vscode::command(binary, transport, executable, url),
        AdapterKind::Opencode => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--url".into(),
                url.into(),
            ],
        },
        AdapterKind::Gemini => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "-s".into(),
                scope_arg.into(),
                "eggsearch".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "-s".into(),
                scope_arg.into(),
                "--transport".into(),
                "http".into(),
                "eggsearch".into(),
                url.into(),
            ],
        },
        AdapterKind::Qwen => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "--scope".into(),
                scope_arg.into(),
                "eggsearch".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "--scope".into(),
                scope_arg.into(),
                "--transport".into(),
                "http".into(),
                "eggsearch".into(),
                url.into(),
            ],
        },
        AdapterKind::Kilo => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--url".into(),
                url.into(),
            ],
        },
        AdapterKind::Cline => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--yes".into(),
                "--".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                url.into(),
                "--transport".into(),
                "http".into(),
                "--yes".into(),
            ],
        },
        AdapterKind::Amp => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                url.into(),
            ],
        },
        AdapterKind::Copilot => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "--transport".into(),
                "http".into(),
                "eggsearch".into(),
                url.into(),
            ],
        },
        AdapterKind::Openclaw => {
            openclaw_command(binary, transport, executable, url, OpenclawCapability::Add)
        }
        AdapterKind::Hermes => {
            let mut argv: Vec<String> = vec![binary.into(), "mcp".into(), "add".into()];
            if hermes_yes {
                argv.push("--yes".into());
            }
            argv.push("eggsearch".into());
            match transport {
                Transport::Stdio => {
                    argv.push("--command".into());
                    argv.push(executable.into());
                    argv.push("--args".into());
                    argv.push("mcp".into());
                    argv.push("stdio".into());
                }
                Transport::Http => {
                    argv.push("--url".into());
                    argv.push(url.into());
                }
            }
            argv
        }
        AdapterKind::Antigravity => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "-t".into(),
                "stdio".into(),
                "eggsearch".into(),
                "--".into(),
                executable.into(),
                "mcp".into(),
                "stdio".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "-t".into(),
                "http".into(),
                "eggsearch".into(),
                url.into(),
            ],
        },
        AdapterKind::Kiro => {
            let native_scope = match scope {
                Scope::User => "global",
                Scope::Project => "workspace",
            };
            match transport {
                Transport::Stdio => vec![
                    binary.into(),
                    "mcp".into(),
                    "add".into(),
                    "--name".into(),
                    "eggsearch".into(),
                    "--scope".into(),
                    native_scope.into(),
                    "--command".into(),
                    executable.into(),
                    "--args".into(),
                    "mcp".into(),
                    "--args".into(),
                    "stdio".into(),
                ],
                Transport::Http => vec![
                    binary.into(),
                    "mcp".into(),
                    "add".into(),
                    "--name".into(),
                    "eggsearch".into(),
                    "--scope".into(),
                    native_scope.into(),
                    "--url".into(),
                    url.into(),
                ],
            }
        }
        _ => Vec::new(),
    }
}

pub fn openclaw_command(
    binary: &str,
    transport: Transport,
    executable: &str,
    url: &str,
    capability: OpenclawCapability,
) -> Vec<String> {
    let entry: Value = entries::entry(AdapterKind::Openclaw, transport, executable, url);
    match capability {
        OpenclawCapability::Add => match transport {
            Transport::Stdio => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--command".into(),
                executable.into(),
                "--arg".into(),
                "mcp".into(),
                "--arg".into(),
                "stdio".into(),
                "--no-probe".into(),
            ],
            Transport::Http => vec![
                binary.into(),
                "mcp".into(),
                "add".into(),
                "eggsearch".into(),
                "--url".into(),
                url.into(),
                "--transport".into(),
                "streamable-http".into(),
                "--no-probe".into(),
            ],
        },
        OpenclawCapability::Set | OpenclawCapability::None => vec![
            binary.into(),
            "mcp".into(),
            "set".into(),
            "eggsearch".into(),
            serde_json::to_string(&entry).unwrap_or_else(|_| "{}".to_string()),
        ],
    }
}

pub fn droid_manual_command(transport: Transport, executable: &str, url: &str) -> Vec<String> {
    match transport {
        Transport::Stdio => vec![
            "droid".into(),
            "mcp".into(),
            "add".into(),
            "eggsearch".into(),
            format!("{executable} mcp stdio"),
            "--type".into(),
            "stdio".into(),
        ],
        Transport::Http => vec![
            "droid".into(),
            "mcp".into(),
            "add".into(),
            "eggsearch".into(),
            url.into(),
            "--type".into(),
            "http".into(),
        ],
    }
}

pub fn detect_openclaw_capability(binary: &str) -> OpenclawCapability {
    if let Some(help) = probe_help(binary, &["mcp", "add", "--help"]) {
        let lower = help.to_lowercase();
        if lower.contains("--no-probe") && lower.contains("add") {
            return OpenclawCapability::Add;
        }
    }
    if let Some(help) = probe_help(binary, &["mcp", "set", "--help"]) {
        let lower = help.to_lowercase();
        if lower.contains("mcp set") || (lower.contains("set") && lower.contains("json")) {
            return OpenclawCapability::Set;
        }
    }
    if let Some(help) = probe_help(binary, &["mcp", "--help"]) {
        let lower = help.to_lowercase();
        if lower.contains("--no-probe") && lower.contains("add") {
            return OpenclawCapability::Add;
        }
        if lower.contains("set") && (lower.contains("server") || lower.contains("json")) {
            return OpenclawCapability::Set;
        }
    }
    OpenclawCapability::None
}

pub fn hermes_supports_yes(binary: &str) -> bool {
    probe_help(binary, &["mcp", "add", "--help"])
        .is_some_and(|help| help.to_lowercase().contains("--yes"))
}

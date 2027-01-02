use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    Stdio,
    Http,
}

impl std::fmt::Display for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Stdio => "stdio",
            Self::Http => "http",
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    User,
    Project,
}

impl Scope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Project => "project",
        }
    }
}

impl std::fmt::Display for Scope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strategy {
    NativeCli,
    JsonAtomicBackup,
    PrintOnly,
}

impl Strategy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NativeCli => "native-cli",
            Self::JsonAtomicBackup => "json-atomic-backup",
            Self::PrintOnly => "print-only",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadbackState {
    Confirmed,
    Unavailable,
    NotRun,
    Mismatch,
}

impl ReadbackState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Unavailable => "unavailable",
            Self::NotRun => "not_run",
            Self::Mismatch => "mismatch",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterKind {
    Codegg,
    Zed,
    Codex,
    Claude,
    Cursor,
    Vscode,
    Opencode,
    Gemini,
    Qwen,
    Kilo,
    Cline,
    Amp,
    Copilot,
    MinimaxCode,
    Openclaw,
    Hermes,
    Droid,
    Antigravity,
    Kiro,
    KimiCode,
    Windsurf,
    Grok,
    RooCode,
    ClineVscode,
    Junie,
    Goose,
    Crush,
}

#[derive(Clone, Copy, Debug)]
pub struct Adapter {
    pub id: &'static str,
    pub aliases: &'static [&'static str],
    pub display_name: &'static str,
    pub binaries: &'static [&'static str],
    pub scopes: &'static [Scope],
    pub apply_mode: &'static str,
    pub readback: &'static str,
    pub strategies: &'static [Strategy],
    pub kind: AdapterKind,
}

impl Adapter {
    pub fn supports_scope(&self, scope: Scope) -> bool {
        self.scopes.contains(&scope)
    }

    pub fn transport_supported(&self, _transport: Transport) -> bool {
        true
    }

    pub fn strategy_names(&self) -> Vec<&'static str> {
        self.strategies
            .iter()
            .map(|strategy| strategy.as_str())
            .collect()
    }
}

const USER: &[Scope] = &[Scope::User];
const USER_PROJECT: &[Scope] = &[Scope::User, Scope::Project];

const JSON_ONLY: &[Strategy] = &[Strategy::JsonAtomicBackup];
const NATIVE_ONLY: &[Strategy] = &[Strategy::NativeCli];
const NATIVE_OR_JSON: &[Strategy] = &[Strategy::NativeCli, Strategy::JsonAtomicBackup];
const PRINT_ONLY: &[Strategy] = &[Strategy::PrintOnly];
const NATIVE_OR_JSON_OR_PRINT: &[Strategy] = &[
    Strategy::NativeCli,
    Strategy::JsonAtomicBackup,
    Strategy::PrintOnly,
];
const JSON_OR_PRINT: &[Strategy] = &[Strategy::JsonAtomicBackup, Strategy::PrintOnly];

pub static ADAPTERS: &[Adapter] = &[
    Adapter {
        id: "codegg",
        aliases: &[],
        display_name: "CodeGG",
        binaries: &["codegg"],
        scopes: USER,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::Codegg,
    },
    Adapter {
        id: "zed",
        aliases: &[],
        display_name: "Zed",
        binaries: &["zed"],
        scopes: USER,
        apply_mode: "print-only",
        readback: "unavailable",
        strategies: PRINT_ONLY,
        kind: AdapterKind::Zed,
    },
    Adapter {
        id: "codex",
        aliases: &[],
        display_name: "Codex",
        binaries: &["codex"],
        scopes: USER,
        apply_mode: "native-cli",
        readback: "native-cli",
        strategies: NATIVE_ONLY,
        kind: AdapterKind::Codex,
    },
    Adapter {
        id: "claude",
        aliases: &[],
        display_name: "Claude Code",
        binaries: &["claude"],
        scopes: USER,
        apply_mode: "native-cli",
        readback: "native-cli",
        strategies: NATIVE_ONLY,
        kind: AdapterKind::Claude,
    },
    Adapter {
        id: "cursor",
        aliases: &[],
        display_name: "Cursor",
        binaries: &["cursor", "cursor-agent"],
        scopes: USER_PROJECT,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::Cursor,
    },
    Adapter {
        id: "vscode",
        aliases: &[],
        display_name: "VS Code",
        binaries: &["code", "code-insiders"],
        scopes: USER,
        apply_mode: "native-cli",
        readback: "unavailable",
        strategies: NATIVE_ONLY,
        kind: AdapterKind::Vscode,
    },
    Adapter {
        id: "opencode",
        aliases: &[],
        display_name: "OpenCode",
        binaries: &["opencode"],
        scopes: USER,
        apply_mode: "json-atomic-backup-if-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON_OR_PRINT,
        kind: AdapterKind::Opencode,
    },
    Adapter {
        id: "gemini",
        aliases: &[],
        display_name: "Gemini CLI",
        binaries: &["gemini"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON,
        kind: AdapterKind::Gemini,
    },
    Adapter {
        id: "qwen",
        aliases: &[],
        display_name: "Qwen Code",
        binaries: &["qwen"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON,
        kind: AdapterKind::Qwen,
    },
    Adapter {
        id: "kilo",
        aliases: &[],
        display_name: "Kilo Code",
        binaries: &["kilo"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON_OR_PRINT,
        kind: AdapterKind::Kilo,
    },
    Adapter {
        id: "cline",
        aliases: &[],
        display_name: "Cline CLI",
        binaries: &["cline"],
        scopes: USER,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON,
        kind: AdapterKind::Cline,
    },
    Adapter {
        id: "amp",
        aliases: &[],
        display_name: "Amp",
        binaries: &["amp"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON,
        kind: AdapterKind::Amp,
    },
    Adapter {
        id: "copilot",
        aliases: &[],
        display_name: "GitHub Copilot CLI",
        binaries: &["copilot"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON_OR_PRINT,
        kind: AdapterKind::Copilot,
    },
    Adapter {
        id: "minimax-code",
        aliases: &["mcode"],
        display_name: "MiniMax Code",
        binaries: &["mcode"],
        scopes: USER,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::MinimaxCode,
    },
    Adapter {
        id: "openclaw",
        aliases: &[],
        display_name: "OpenClaw",
        binaries: &["openclaw"],
        scopes: USER,
        apply_mode: "native-cli-or-json",
        readback: "strict-json+native-cli",
        strategies: NATIVE_OR_JSON_OR_PRINT,
        kind: AdapterKind::Openclaw,
    },
    Adapter {
        id: "hermes",
        aliases: &[],
        display_name: "Hermes Agent",
        binaries: &["hermes"],
        scopes: USER,
        apply_mode: "native-cli",
        readback: "native-cli",
        strategies: NATIVE_ONLY,
        kind: AdapterKind::Hermes,
    },
    Adapter {
        id: "droid",
        aliases: &[],
        display_name: "Factory Droid",
        binaries: &["droid"],
        scopes: USER_PROJECT,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::Droid,
    },
    Adapter {
        id: "antigravity",
        aliases: &["agy"],
        display_name: "Antigravity",
        binaries: &["agy"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON,
        kind: AdapterKind::Antigravity,
    },
    Adapter {
        id: "kiro",
        aliases: &[],
        display_name: "Kiro CLI",
        binaries: &["kiro-cli"],
        scopes: USER_PROJECT,
        apply_mode: "native-cli-or-json",
        readback: "strict-json",
        strategies: NATIVE_OR_JSON,
        kind: AdapterKind::Kiro,
    },
    Adapter {
        id: "kimi-code",
        aliases: &["kimi"],
        display_name: "Kimi Code",
        binaries: &["kimi"],
        scopes: USER_PROJECT,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::KimiCode,
    },
    Adapter {
        id: "windsurf",
        aliases: &["devin"],
        display_name: "Windsurf / Devin Cascade",
        binaries: &["windsurf", "devin"],
        scopes: USER,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::Windsurf,
    },
    Adapter {
        id: "grok",
        aliases: &[],
        display_name: "Grok Build",
        binaries: &["grok"],
        scopes: USER_PROJECT,
        apply_mode: "json-atomic-backup",
        readback: "strict-json+native-cli",
        strategies: JSON_ONLY,
        kind: AdapterKind::Grok,
    },
    Adapter {
        id: "roo-code",
        aliases: &["roo"],
        display_name: "Roo Code",
        binaries: &[],
        scopes: USER_PROJECT,
        apply_mode: "json-atomic-backup-or-print-only",
        readback: "strict-json",
        strategies: JSON_OR_PRINT,
        kind: AdapterKind::RooCode,
    },
    Adapter {
        id: "cline-vscode",
        aliases: &[],
        display_name: "Cline VS Code extension",
        binaries: &[],
        scopes: USER,
        apply_mode: "print-only",
        readback: "unavailable",
        strategies: PRINT_ONLY,
        kind: AdapterKind::ClineVscode,
    },
    Adapter {
        id: "junie",
        aliases: &[],
        display_name: "JetBrains Junie",
        binaries: &["junie"],
        scopes: USER_PROJECT,
        apply_mode: "json-atomic-backup",
        readback: "strict-json",
        strategies: JSON_ONLY,
        kind: AdapterKind::Junie,
    },
    Adapter {
        id: "goose",
        aliases: &[],
        display_name: "Block Goose",
        binaries: &["goose"],
        scopes: USER,
        apply_mode: "print-only",
        readback: "unavailable",
        strategies: PRINT_ONLY,
        kind: AdapterKind::Goose,
    },
    Adapter {
        id: "crush",
        aliases: &[],
        display_name: "Charm Crush",
        binaries: &["crush"],
        scopes: USER,
        apply_mode: "print-only",
        readback: "unavailable",
        strategies: PRINT_ONLY,
        kind: AdapterKind::Crush,
    },
];

pub fn find_adapter(name: &str) -> Option<&'static Adapter> {
    ADAPTERS
        .iter()
        .find(|adapter| adapter.id == name || adapter.aliases.contains(&name))
}

pub fn valid_harness_list() -> String {
    let mut entries = Vec::new();
    for adapter in ADAPTERS {
        if adapter.aliases.is_empty() {
            entries.push(adapter.id.to_string());
        } else {
            entries.push(format!(
                "{} (aliases: {})",
                adapter.id,
                adapter.aliases.join(", ")
            ));
        }
    }
    entries.join(", ")
}

pub fn unsupported_scope_message(adapter: &Adapter, scope: Scope) -> String {
    let supported = adapter
        .scopes
        .iter()
        .map(|scope| scope.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{} does not support scope '{}'; supported scopes: {}",
        adapter.id, scope, supported
    )
}

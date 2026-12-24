use serde_json::{json, Value};

use super::registry::AdapterKind;
use super::Transport;
use super::{codegg, cursor, opencode, zed};

pub(crate) fn standard_entry(transport: Transport, executable: &str, url: &str) -> Value {
    match transport {
        Transport::Stdio => json!({
            "command": executable,
            "args": ["mcp", "stdio"]
        }),
        Transport::Http => json!({ "url": url }),
    }
}

pub(crate) fn entry(kind: AdapterKind, transport: Transport, executable: &str, url: &str) -> Value {
    match kind {
        AdapterKind::Codegg => codegg::entry(transport, executable, url),
        AdapterKind::Zed => zed::entry(transport, executable, url),
        AdapterKind::Cursor | AdapterKind::Grok => cursor::entry(transport, executable, url),
        AdapterKind::Opencode => opencode::entry(transport, executable, url),
        AdapterKind::Kilo => opencode::v1_entry(transport, executable, url),
        AdapterKind::Gemini => match transport {
            Transport::Stdio => standard_entry(transport, executable, url),
            Transport::Http => json!({ "url": url, "type": "http" }),
        },
        AdapterKind::Qwen => match transport {
            Transport::Stdio => standard_entry(transport, executable, url),
            Transport::Http => json!({ "httpUrl": url }),
        },
        AdapterKind::Cline | AdapterKind::ClineVscode => match transport {
            Transport::Stdio => standard_entry(transport, executable, url),
            Transport::Http => json!({ "type": "streamableHttp", "url": url }),
        },
        AdapterKind::Amp
        | AdapterKind::Droid
        | AdapterKind::Kiro
        | AdapterKind::KimiCode
        | AdapterKind::Junie => standard_entry(transport, executable, url),
        AdapterKind::Copilot => match transport {
            Transport::Stdio => json!({
                "type": "stdio",
                "command": executable,
                "args": ["mcp", "stdio"]
            }),
            Transport::Http => json!({ "type": "http", "url": url }),
        },
        AdapterKind::MinimaxCode => match transport {
            Transport::Stdio => json!({
                "type": "stdio",
                "command": executable,
                "args": ["mcp", "stdio"],
                "enabled": true
            }),
            Transport::Http => json!({
                "type": "streamable-http",
                "url": url,
                "enabled": true
            }),
        },
        AdapterKind::Openclaw => match transport {
            Transport::Stdio => standard_entry(transport, executable, url),
            Transport::Http => json!({ "url": url, "transport": "streamable-http" }),
        },
        AdapterKind::Antigravity | AdapterKind::Windsurf => match transport {
            Transport::Stdio => standard_entry(transport, executable, url),
            Transport::Http => json!({ "serverUrl": url }),
        },
        AdapterKind::RooCode => match transport {
            Transport::Stdio => standard_entry(transport, executable, url),
            Transport::Http => json!({ "type": "streamable-http", "url": url }),
        },
        AdapterKind::Codex
        | AdapterKind::Claude
        | AdapterKind::Vscode
        | AdapterKind::Hermes
        | AdapterKind::Goose
        | AdapterKind::Crush => standard_entry(transport, executable, url),
    }
}

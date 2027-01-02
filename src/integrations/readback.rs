use serde_json::Value;

use super::bounded::{self, command_failure, sanitize_excerpt, sanitize_message};
use super::json_store::{
    compare_json_file, expected_root, matches_expected, summarize_value, JsonReadback,
    JsonRootStyle,
};
use super::opencode;
use super::paths::{self, HostEnv};
use super::plan::{opencode_style, RenderSpec, HTTP_ENDPOINT};
use super::registry::{AdapterKind, ReadbackState, Strategy};

pub(crate) struct ReadbackOutcome {
    pub state: ReadbackState,
    pub detail: String,
    pub warnings: Vec<String>,
}

impl ReadbackOutcome {
    fn confirmed(detail: String) -> Self {
        Self {
            state: ReadbackState::Confirmed,
            detail,
            warnings: Vec::new(),
        }
    }

    fn unavailable(detail: String) -> Self {
        Self {
            state: ReadbackState::Unavailable,
            detail,
            warnings: Vec::new(),
        }
    }

    fn mismatch(detail: String) -> Self {
        Self {
            state: ReadbackState::Mismatch,
            detail,
            warnings: Vec::new(),
        }
    }
}

pub(crate) fn run(spec: &RenderSpec, env: &HostEnv) -> ReadbackOutcome {
    match spec.adapter.kind {
        AdapterKind::Zed
        | AdapterKind::Vscode
        | AdapterKind::ClineVscode
        | AdapterKind::Goose
        | AdapterKind::Crush => ReadbackOutcome::unavailable(format!(
            "{} has no automatic harness readback; review the rendered configuration manually",
            spec.adapter.id
        )),
        AdapterKind::Codex => codex_readback(env),
        AdapterKind::Claude => claude_readback(env),
        AdapterKind::Hermes => hermes_readback(env),
        AdapterKind::Openclaw => openclaw_readback(spec, env),
        AdapterKind::Grok => grok_readback(spec, env),
        AdapterKind::Opencode => opencode_readback(spec),
        _ => strict_readback(spec, spec.strategy == Strategy::JsonAtomicBackup),
    }
}

fn strict_readback(spec: &RenderSpec, missing_is_mismatch: bool) -> ReadbackOutcome {
    let Some(path) = spec.config_path.as_deref() else {
        return ReadbackOutcome::unavailable(
            "no configuration file path is available for readback".to_string(),
        );
    };
    let display = spec
        .display_path
        .clone()
        .unwrap_or_else(|| path.display().to_string());
    if is_jsonc(path) {
        return ReadbackOutcome::unavailable(format!(
            "{display} is JSONC; eggsearch does not parse JSONC for strict JSON readback"
        ));
    }
    let Some(style) = spec.json_style else {
        return ReadbackOutcome::unavailable(format!(
            "{display} is not an adapter-owned strict JSON target"
        ));
    };
    let Some(entry) = spec.expected_entry.as_ref() else {
        return ReadbackOutcome::unavailable(format!(
            "{display} has no expected entry for strict JSON readback"
        ));
    };
    compare_strict_readback(path, &display, style, entry, missing_is_mismatch)
}

fn opencode_readback(spec: &RenderSpec) -> ReadbackOutcome {
    let Some(path) = spec.config_path.as_deref() else {
        return ReadbackOutcome::unavailable(
            "no configuration file path is available for readback".to_string(),
        );
    };
    let display = spec
        .display_path
        .clone()
        .unwrap_or_else(|| path.display().to_string());
    if is_jsonc(path) {
        return ReadbackOutcome::unavailable(format!(
            "{display} is JSONC; eggsearch does not parse JSONC for strict JSON readback"
        ));
    }
    let style = opencode_style(Some(path));
    let entry = match style {
        JsonRootStyle::OpenCodeV1 => {
            opencode::v1_entry(spec.transport, &spec.executable, HTTP_ENDPOINT)
        }
        _ => opencode::entry(spec.transport, &spec.executable, HTTP_ENDPOINT),
    };
    compare_strict_readback(path, &display, style, &entry, true)
}

fn is_jsonc(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext == "jsonc")
}

fn compare_strict_readback(
    path: &std::path::Path,
    display: &str,
    style: JsonRootStyle,
    entry: &Value,
    missing_is_mismatch: bool,
) -> ReadbackOutcome {
    let expected = expected_root(style, entry);
    match compare_json_file(path, &expected) {
        JsonReadback::Matched => {
            ReadbackOutcome::confirmed(format!("strict JSON readback matched {display}"))
        }
        JsonReadback::Missing => {
            if missing_is_mismatch {
                ReadbackOutcome::mismatch(format!(
                    "configuration file is missing after apply: {display}"
                ))
            } else {
                ReadbackOutcome::unavailable(format!(
                    "configuration file was not found at {display}; native CLI may have written a different target"
                ))
            }
        }
        JsonReadback::Mismatch { actual } => ReadbackOutcome::mismatch(format!(
            "expected {} at {display}; actual {actual}",
            summarize_value(&expected)
        )),
        JsonReadback::Invalid(reason) => {
            ReadbackOutcome::mismatch(format!("readback failed at {display}: {reason}"))
        }
    }
}

fn codex_readback(env: &HostEnv) -> ReadbackOutcome {
    let label = "codex mcp get eggsearch --json";
    let Some(resolved) = paths::resolve_command(env, "codex") else {
        return ReadbackOutcome::unavailable(format!("{label} unavailable: codex is not on PATH"));
    };
    let argv = vec![
        "mcp".to_string(),
        "get".to_string(),
        "eggsearch".to_string(),
        "--json".to_string(),
    ];
    match bounded::run_readback(&resolved.path.display().to_string(), &argv) {
        Ok(output) if bounded::command_succeeded(&output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            match serde_json::from_str::<Value>(text.trim()) {
                Ok(value) => {
                    if find_named_entry(&value, "eggsearch").is_some() {
                        ReadbackOutcome::confirmed(format!(
                            "{label} returned structured JSON for eggsearch"
                        ))
                    } else {
                        ReadbackOutcome::mismatch(format!(
                            "{label} returned JSON without an eggsearch entry: {}",
                            summarize_value(&value)
                        ))
                    }
                }
                Err(error) => ReadbackOutcome::mismatch(format!(
                    "{label} returned invalid JSON: {}",
                    sanitize_message(&error.to_string())
                )),
            }
        }
        Ok(output) => {
            ReadbackOutcome::unavailable(format!("{label} failed: {}", command_failure(&output)))
        }
        Err(error) => ReadbackOutcome::unavailable(format!(
            "{label} failed: {}",
            sanitize_message(&error.to_string())
        )),
    }
}

fn claude_readback(env: &HostEnv) -> ReadbackOutcome {
    let label = "claude mcp get eggsearch";
    let Some(resolved) = paths::resolve_command(env, "claude") else {
        return ReadbackOutcome::unavailable(format!("{label} unavailable: claude is not on PATH"));
    };
    let argv = vec![
        "mcp".to_string(),
        "get".to_string(),
        "eggsearch".to_string(),
    ];
    match bounded::run_readback(&resolved.path.display().to_string(), &argv) {
        Ok(output) if bounded::command_succeeded(&output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            if text.trim() == "eggsearch configured" {
                ReadbackOutcome::confirmed(format!(
                    "{label} returned the documented eggsearch entry"
                ))
            } else {
                ReadbackOutcome::mismatch(format!(
                    "{label} succeeded but output did not match the documented shape: {}",
                    sanitize_excerpt(&output.stdout)
                ))
            }
        }
        Ok(output) => {
            ReadbackOutcome::unavailable(format!("{label} failed: {}", command_failure(&output)))
        }
        Err(error) => ReadbackOutcome::unavailable(format!(
            "{label} failed: {}",
            sanitize_message(&error.to_string())
        )),
    }
}

fn hermes_readback(env: &HostEnv) -> ReadbackOutcome {
    let Some(resolved) = paths::resolve_command(env, "hermes") else {
        return ReadbackOutcome::unavailable(
            "hermes mcp list --json unavailable: hermes is not on PATH".to_string(),
        );
    };
    let program = resolved.path.display().to_string();
    let argv = vec!["mcp".to_string(), "list".to_string(), "--json".to_string()];
    match bounded::run_readback(&program, &argv) {
        Ok(output) if bounded::command_succeeded(&output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            match serde_json::from_str::<Value>(text.trim()) {
                Ok(value) => {
                    if json_contains_eggsearch(&value) {
                        ReadbackOutcome::confirmed(
                            "hermes mcp list --json reported eggsearch".to_string(),
                        )
                    } else {
                        ReadbackOutcome::mismatch(format!(
                            "hermes mcp list --json did not report eggsearch; actual {}",
                            summarize_value(&value)
                        ))
                    }
                }
                Err(error) => ReadbackOutcome::mismatch(format!(
                    "hermes mcp list --json returned invalid JSON: {}",
                    sanitize_message(&error.to_string())
                )),
            }
        }
        Ok(output) => ReadbackOutcome::unavailable(format!(
            "hermes mcp list --json failed: {}",
            command_failure(&output)
        )),
        Err(error) => ReadbackOutcome::unavailable(format!(
            "hermes mcp list --json failed: {}",
            sanitize_message(&error.to_string())
        )),
    }
}

fn openclaw_readback(spec: &RenderSpec, env: &HostEnv) -> ReadbackOutcome {
    let strict_missing_mismatch = spec.strategy == Strategy::JsonAtomicBackup;
    if spec.strategy != Strategy::NativeCli {
        return strict_readback(spec, strict_missing_mismatch);
    }
    let Some(resolved) = paths::resolve_command(env, "openclaw") else {
        return strict_readback(spec, strict_missing_mismatch);
    };
    let program = resolved.path.display().to_string();
    let Some(expected) = spec.expected_entry.as_ref() else {
        return strict_readback(spec, strict_missing_mismatch);
    };
    let show_argv = vec![
        "mcp".to_string(),
        "show".to_string(),
        "eggsearch".to_string(),
        "--json".to_string(),
    ];
    match bounded::run_readback(&program, &show_argv) {
        Ok(output) if bounded::command_succeeded(&output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Ok(value) = serde_json::from_str::<Value>(text.trim()) {
                let matches = matches_expected(&value, expected)
                    || find_named_entry(&value, "eggsearch")
                        .is_some_and(|entry| matches_expected(entry, expected));
                if matches {
                    return ReadbackOutcome::confirmed(
                        "openclaw mcp show eggsearch --json reported the expected entry"
                            .to_string(),
                    );
                }
                return ReadbackOutcome::mismatch(format!(
                    "openclaw mcp show eggsearch --json mismatch: expected {}; actual {}",
                    summarize_value(expected),
                    summarize_value(&value)
                ));
            }
        }
        _ => {}
    }
    let list_argv = vec!["mcp".to_string(), "list".to_string(), "--json".to_string()];
    let native_detail = match bounded::run_readback(&program, &list_argv) {
        Ok(output) if bounded::command_succeeded(&output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            match serde_json::from_str::<Value>(text.trim()) {
                Ok(value) => {
                    if let Some(entry) = find_named_entry(&value, "eggsearch") {
                        if matches_expected(entry, expected) {
                            return ReadbackOutcome::confirmed(
                                "openclaw mcp list --json reported the expected entry".to_string(),
                            );
                        }
                        return ReadbackOutcome::mismatch(format!(
                            "openclaw mcp list --json mismatch: expected {}; actual {}",
                            summarize_value(expected),
                            summarize_value(entry)
                        ));
                    }
                    return ReadbackOutcome::mismatch(format!(
                        "openclaw mcp list --json did not report eggsearch; actual {}",
                        summarize_value(&value)
                    ));
                }
                Err(error) => format!(
                    "openclaw mcp list --json output could not be parsed: {}",
                    sanitize_message(&error.to_string())
                ),
            }
        }
        Ok(output) => format!(
            "openclaw mcp list --json failed: {}",
            command_failure(&output)
        ),
        Err(error) => format!(
            "openclaw mcp list --json failed: {}",
            sanitize_message(&error.to_string())
        ),
    };
    let mut outcome = strict_readback(spec, strict_missing_mismatch);
    if outcome.state == ReadbackState::Confirmed {
        outcome.detail = format!("{}; {}", outcome.detail, native_detail);
        outcome.warnings.push(format!(
            "{}; strict JSON readback confirmed {}",
            native_detail,
            spec.display_path
                .clone()
                .unwrap_or_else(|| "<unknown>".to_string())
        ));
    } else if outcome.state == ReadbackState::Unavailable {
        outcome.detail = format!("{}; {}", native_detail, outcome.detail);
    }
    outcome
}

fn grok_readback(spec: &RenderSpec, env: &HostEnv) -> ReadbackOutcome {
    let mut outcome = strict_readback(spec, true);
    if outcome.state != ReadbackState::Confirmed {
        return outcome;
    }
    let toml_present = env.home().is_ok_and(|home| {
        home.join(".grok").join("config.toml").exists()
            || env.cwd().join(".grok").join("config.toml").exists()
    });
    let Some(resolved) = paths::resolve_command(env, "grok") else {
        outcome
            .warnings
            .push("grok CLI unavailable; .grok/config.toml shadowing is unverified".to_string());
        outcome.detail = format!(
            "{}; grok CLI unavailable so .grok/config.toml shadowing is unverified",
            outcome.detail
        );
        return outcome;
    };
    let program = resolved.path.display().to_string();
    let argv = vec!["mcp".to_string(), "list".to_string(), "--json".to_string()];
    match bounded::run_readback(&program, &argv) {
        Ok(output) if bounded::command_succeeded(&output) => {
            let text = String::from_utf8_lossy(&output.stdout);
            match serde_json::from_str::<Value>(text.trim()) {
                Ok(value) => {
                    let Some(found) = find_named_entry(&value, "eggsearch") else {
                        return ReadbackOutcome::mismatch(format!(
                            "grok mcp list --json did not report eggsearch; shared strict JSON matched {}; actual {}",
                            spec.display_path
                                .clone()
                                .unwrap_or_else(|| "<unknown>".to_string()),
                            summarize_value(&value)
                        ));
                    };
                    let mut expected_list = spec.expected_entry.clone().unwrap_or(Value::Null);
                    if let Some(object) = expected_list.as_object_mut() {
                        object.remove("type");
                    }
                    if !matches_expected(found, &expected_list) {
                        return ReadbackOutcome::mismatch(format!(
                            "grok mcp list --json entry mismatch: expected {}; actual {}",
                            summarize_value(&expected_list),
                            summarize_value(found)
                        ));
                    }
                    let source = found.get("source").and_then(Value::as_str);
                    let shadowed = source.is_none()
                        || source.is_some_and(|source| source.contains(".grok/config.toml"));
                    if shadowed {
                        let source_label = source.unwrap_or("<no source reported>");
                        let warning = format!(
                            "grok mcp list reports eggsearch entry with source {source_label}; .grok/config.toml may shadow shared .cursor/mcp.json{}",
                            if toml_present { " (TOML file present)" } else { "" }
                        );
                        outcome.warnings.push(warning.clone());
                        outcome.detail = format!("{}; {}", outcome.detail, warning);
                    } else if let Some(source) = source {
                        outcome.detail =
                            format!("{}; grok mcp list source={source}", outcome.detail);
                    }
                    outcome
                }
                Err(error) => {
                    outcome.warnings.push(format!(
                        "grok mcp list --json output could not be parsed ({}); .grok/config.toml shadowing is unverified",
                        sanitize_message(&error.to_string())
                    ));
                    outcome.detail = format!(
                        "{}; grok mcp list output could not be parsed; shadowing unverified",
                        outcome.detail
                    );
                    outcome
                }
            }
        }
        Ok(output) => {
            outcome.warnings.push(format!(
                "grok mcp list --json failed ({}); .grok/config.toml shadowing is unverified",
                command_failure(&output)
            ));
            outcome.detail = format!(
                "{}; grok mcp list failed; shadowing unverified",
                outcome.detail
            );
            outcome
        }
        Err(error) => {
            outcome.warnings.push(format!(
                "grok mcp list --json failed ({}); .grok/config.toml shadowing is unverified",
                sanitize_message(&error.to_string())
            ));
            outcome.detail = format!(
                "{}; grok mcp list failed; shadowing unverified",
                outcome.detail
            );
            outcome
        }
    }
}

fn find_named_entry<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if let Some(entry) = map.get(name) {
                return Some(entry);
            }
            if map.get("name").and_then(Value::as_str) == Some(name) {
                return Some(value);
            }
            map.values().find_map(|child| find_named_entry(child, name))
        }
        Value::Array(items) => items.iter().find_map(|item| find_named_entry(item, name)),
        _ => None,
    }
}

fn json_contains_eggsearch(value: &Value) -> bool {
    match value {
        Value::String(text) => text == "eggsearch",
        Value::Object(map) => {
            map.contains_key("eggsearch")
                || map.get("name").and_then(Value::as_str) == Some("eggsearch")
                || map.values().any(json_contains_eggsearch)
        }
        Value::Array(items) => items.iter().any(json_contains_eggsearch),
        _ => false,
    }
}

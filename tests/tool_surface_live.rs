//! Opt-in live-model tool-surface comparison.
//!
//! Layer 3 of the agentic tool-surface evaluation plan. Excluded from
//! routine CI: the quality comparison is `#[ignore]`d and requires an
//! explicit `-- --ignored` run plus `EGGSEARCH_EVAL_MODEL` identity.
//! The report-contract test below runs in CI and never touches the network.

use std::sync::Arc;

use eggsearch::core::config::AppConfig;
use eggsearch::mcp::state::ServerState;

#[allow(dead_code)]
#[path = "support/advertised_surface.rs"]
mod advertised_surface;

// Baseline re-measured after `repo_map` stopped advertising `providers`:
// -98 definition bytes, -25 estimated tokens. Re-measured again after the
// `pdf_password` schema description began stating that encrypted documents
// are refused: +158 definition bytes, +39 estimated tokens. Re-measured after
// `web_fetch`, `batch_fetch` and `research_search` replaced the `cursor`
// argument with `offset`/`limit`: +1005 definition bytes, +251 estimated tokens.
// Re-measured after every tool began advertising all four behavior hints and
// `web_search` stated that it returns no synthesized answer: +660 definition
// bytes, +165 estimated tokens. Re-measured after `repo_map` began stating its
// omitted-host default: +30 definition bytes, +7 estimated tokens.
// Re-measured after M011 described the request-level knobs and corrected the
// document claim: +1132 definition bytes, +283 estimated tokens. Re-measured
// after M013 described the cutoff override and reworded the fetch and
// knowledge-brief descriptions: -88 definition bytes, -22 estimated tokens.
// Re-measured after M014 described the per-precision cutoff date spelling:
// +145 definition bytes, +37 estimated tokens. Re-measured after M037-M041
// moved the advertised surface: -5 definition bytes, -2 estimated tokens.
// Re-measured after M054 advertised the knowledge-brief index precondition
// and the bundle's prior-result mapping: +348 definition bytes, +87 estimated
// tokens.
const BASELINE_TOTAL_BYTES: i64 = advertised_surface::M029_BASELINE_TOTAL_DEFINITION_BYTES;
const BASELINE_EST_TOKENS: i64 = advertised_surface::M029_BASELINE_ESTIMATED_TOKENS;
const BASELINE_MAX_DESC: i64 = 186;
const BASELINE_INSTRUCTIONS_BYTES: i64 = 1614;

fn fingerprint_and_bytes() -> (String, usize) {
    let state = Arc::new(ServerState::build(AppConfig::default()).expect("default state builds"));
    let server = eggsearch::mcp::EggsearchServer::new(state);
    let tools = server.tool_definitions();
    let mut total = 0usize;
    let mut parts: Vec<String> = Vec::new();
    for tool in &tools {
        let value = serde_json::to_value(tool).expect("tool serializes");
        total += serde_json::to_string(&value)
            .expect("tool stringifies")
            .len();
        parts.push(format!(
            "{}:{}",
            tool.name,
            tool.description.as_deref().unwrap_or("").len()
        ));
    }
    parts.sort();
    (
        format!(
            "eggsearch-{}|tools={}|bytes={total}",
            env!("CARGO_PKG_VERSION"),
            parts.join(",")
        ),
        total,
    )
}

fn live_report(model: &str, surface: &str) -> serde_json::Value {
    let (fingerprint, total_bytes) = fingerprint_and_bytes();
    let est_tokens = total_bytes.div_ceil(4) as i64;
    let summed_bytes_delta = total_bytes as i64 - BASELINE_TOTAL_BYTES;
    let estimated_tokens_delta = est_tokens - BASELINE_EST_TOKENS;
    serde_json::json!({
        "schema_version": 1,
        "commit_sha": std::env::var("EGGSEARCH_EVAL_COMMIT").ok(),
        "tool_contract_fingerprint": fingerprint,
        "configuration": surface,
        "model": model,
        "aggregate": {"cases": 44, "source": "tests/fixtures/tool_surface/cases.json"},
        "per_category_failures": {},
        "byte_metrics": {
            "total_definition_bytes": total_bytes,
            "estimated_tokens": est_tokens,
        },
        "token_byte_deltas_from_baseline": {
            "total_definition_bytes": summed_bytes_delta,
            "estimated_tokens": estimated_tokens_delta,
            "max_description_chars": BASELINE_MAX_DESC,
            "instructions_bytes": BASELINE_INSTRUCTIONS_BYTES,
        },
        "notes": "deterministic offline portion; live first-tool and completion metrics are appended by manual runs",
    })
}

#[test]
fn tool_surface_live_report_contract() {
    let report = live_report("none/deterministic-baseline", "candidate-full");
    for key in [
        "schema_version",
        "commit_sha",
        "tool_contract_fingerprint",
        "configuration",
        "model",
        "aggregate",
        "per_category_failures",
        "byte_metrics",
        "token_byte_deltas_from_baseline",
    ] {
        assert!(report.get(key).is_some(), "live report must carry `{key}`");
    }
    let deltas = &report["token_byte_deltas_from_baseline"];
    assert_eq!(
        deltas["total_definition_bytes"].as_i64(),
        Some(advertised_surface::SUMMED_DEFINITION_BYTES as i64 - BASELINE_TOTAL_BYTES),
        "candidate summed per-tool definition bytes must record the measured reduction against the M029 baseline: {deltas}"
    );
    assert_eq!(
        deltas["estimated_tokens"].as_i64(),
        Some(advertised_surface::SUMMED_DEFINITION_BYTES.div_ceil(4) as i64 - BASELINE_EST_TOKENS),
        "candidate summed per-tool definitions must record the measured M029 token reduction: {deltas}"
    );
}

#[test]
#[ignore = "opt-in live comparison; run with EGGSEARCH_EVAL_MODEL set and -- --ignored"]
fn tool_surface_live_model_comparison() {
    let model = std::env::var("EGGSEARCH_EVAL_MODEL").unwrap_or_else(|_| "unconfigured".into());
    let surface =
        std::env::var("EGGSEARCH_EVAL_SURFACE").unwrap_or_else(|_| "candidate-full".into());
    if model == "unconfigured" {
        println!("tool-surface-live skipped: set EGGSEARCH_EVAL_MODEL=vendor/model/version");
        return;
    }
    let report = live_report(&model, &surface);
    println!(
        "tool-surface-live-report {}",
        serde_json::to_string_pretty(&report).expect("report stringifies")
    );
    assert!(report["tool_contract_fingerprint"]
        .as_str()
        .is_some_and(|f| f.starts_with("eggsearch-")));
}

#![cfg(feature = "live-smoke")]

//! Bot-challenge conformance sweep.
//!
//! A diagnostic, never a gate: it is not wired into `make check`, never runs in CI, and is never
//! cited as an acceptance criterion for another milestone. Every score it prints is
//! egress-specific and dated.
//!
//! The suite is opt-in twice over: the `live-smoke` feature compiles it in, and `#[ignore]`
//! keeps it out of an ordinary test run. An operator runs it with
//! `cargo test --locked --features live-smoke --test bot_challenge_sweep -- --ignored --nocapture`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eggsearch::core::config::AppConfig;
use eggsearch::mcp::state::ServerState;
use eggsearch::mcp::tools::{run_web_fetch, WebFetchArgs};
use futures::stream::StreamExt;

/// One origin in the sweep table.
struct SweepEntry {
    system: &'static str,
    url: &'static str,
    expected_phrase: &'static str,
}

/// The sweep table.
///
/// At most two entries per system. An entry is present only with a recorded initial observation in
/// the milestone's evidence note, and its expected phrase is text the real page carries and a
/// block page does not.
const SWEEP_TABLE: &[SweepEntry] = &[
    SweepEntry {
        system: "cloudflare",
        url: "https://stackoverflow.com/questions/11227809",
        expected_phrase: "Stack Overflow",
    },
    SweepEntry {
        system: "cloudflare",
        url: "https://www.3m.com/",
        expected_phrase: "What the world needs next",
    },
    SweepEntry {
        system: "akamai",
        url: "https://www.nike.com/",
        expected_phrase: "BEST OF NIKE RUNNING",
    },
    SweepEntry {
        system: "akamai",
        url: "https://www.accuweather.com/",
        expected_phrase: "Privacy Promise",
    },
    SweepEntry {
        system: "aws-waf",
        url: "https://www.espn.com/",
        expected_phrase: "All of ESPN",
    },
    SweepEntry {
        system: "aws-waf",
        url: "https://www.zillow.com/",
        expected_phrase: "About Zillow's Recommendations",
    },
    SweepEntry {
        system: "anubis",
        url: "https://lore.kernel.org/lkml/",
        expected_phrase: "Linux",
    },
    SweepEntry {
        system: "anubis",
        url: "https://sourceware.org/bugzilla/",
        expected_phrase: "Sourceware Bugzilla",
    },
    SweepEntry {
        system: "datadome",
        url: "https://www.yelp.com/",
        expected_phrase: "reviews",
    },
];

/// Bounded worker count.
const SWEEP_WORKERS: usize = 4;

/// Environment variable naming the report output path.
const REPORT_ENV: &str = "EGGSEARCH_BOT_SWEEP_REPORT";

/// Environment variable carrying the operator-declared egress identity class.
const EGRESS_CLASS_ENV: &str = "EGGSEARCH_BOT_SWEEP_EGRESS_CLASS";

/// The outcome of one table entry.
#[derive(Clone, Debug)]
struct Outcome {
    system: &'static str,
    url: &'static str,
    passed: bool,
    transport: String,
    detail: String,
}

#[tokio::test]
#[ignore]
async fn bot_challenge_sweep_measures_per_system_coverage() {
    let config = AppConfig::default();
    let state = Arc::new(ServerState::build(config).expect("the sweep state builds"));
    let outcomes = run_sweep(state).await;
    print_summary(&outcomes);

    if let Some(path) = std::env::var_os(REPORT_ENV) {
        let path = PathBuf::from(path);
        if path.as_os_str().is_empty() {
            return;
        }
        let path = refuse_repository_path(&path);
        write_report(&outcomes, &path).expect("the report bundle is written");
        println!("report written to {}", path.display());
    }
}

async fn run_sweep(state: Arc<ServerState>) -> Vec<Outcome> {
    let results = futures::stream::iter(SWEEP_TABLE.iter())
        .map(|entry| {
            let state = Arc::clone(&state);
            async move { probe(state, entry).await }
        })
        .buffer_unordered(SWEEP_WORKERS)
        .collect::<Vec<_>>()
        .await;
    let mut outcomes = results;
    outcomes.sort_by_key(|outcome| outcome.url);
    outcomes
}

async fn probe(state: Arc<ServerState>, entry: &SweepEntry) -> Outcome {
    let args = WebFetchArgs {
        url: entry.url.to_string(),
        render: Some("auto".to_string()),
        ..Default::default()
    };
    match run_web_fetch(state, args).await {
        Ok(value) => {
            let text = value
                .get("text")
                .and_then(|value| value.as_str())
                .unwrap_or_default();
            let passed = text
                .to_lowercase()
                .contains(&entry.expected_phrase.to_lowercase());
            Outcome {
                system: entry.system,
                url: entry.url,
                passed,
                transport: value
                    .get("transport")
                    .and_then(|value| value.as_str())
                    .unwrap_or("http")
                    .to_string(),
                detail: String::new(),
            }
        }
        Err(error) => Outcome {
            system: entry.system,
            url: entry.url,
            passed: false,
            transport: String::new(),
            detail: format!("{error}"),
        },
    }
}

fn print_summary(outcomes: &[Outcome]) {
    let mut systems: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for outcome in outcomes {
        let entry = systems.entry(outcome.system).or_insert((0, 0));
        entry.1 += 1;
        if outcome.passed {
            entry.0 += 1;
        }
    }
    println!("bot-challenge sweep — {} entries", outcomes.len());
    for (system, (passed, total)) in &systems {
        println!("  {system}: {passed}/{total}");
    }
    let passed = outcomes.iter().filter(|outcome| outcome.passed).count();
    println!("overall: {passed}/{}", outcomes.len());
    for outcome in outcomes.iter().filter(|outcome| !outcome.passed) {
        println!(
            "  FAIL {} [{}] {}",
            outcome.system, outcome.url, outcome.detail
        );
    }
}

fn write_report(outcomes: &[Outcome], path: &Path) -> std::io::Result<()> {
    let mut systems: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for outcome in outcomes {
        let entry = systems.entry(outcome.system).or_insert((0, 0));
        entry.1 += 1;
        if outcome.passed {
            entry.0 += 1;
        }
    }
    let passed = outcomes.iter().filter(|outcome| outcome.passed).count();
    let bundle = serde_json::json!({
        "suite": "bot_challenge_sweep",
        "date_utc": chrono::Utc::now().format("%Y-%m-%d").to_string(),
        "version": env!("CARGO_PKG_VERSION"),
        "egress_class": std::env::var(EGRESS_CLASS_ENV).unwrap_or_else(|_| "unclassified".to_string()),
        "config_digest": config_digest(),
        "totals": { "passed": passed, "total": outcomes.len() },
        "systems": systems
            .iter()
            .map(|(system, (passed, total))| serde_json::json!({
                "system": system,
                "passed": passed,
                "total": total,
            }))
            .collect::<Vec<_>>(),
        "outcomes": outcomes
            .iter()
            .map(|outcome| serde_json::json!({
                "system": outcome.system,
                "url": outcome.url,
                "passed": outcome.passed,
                "transport": outcome.transport,
                "detail": outcome.detail,
            }))
            .collect::<Vec<_>>(),
    });
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(&bundle)?)
}

/// Digest of the resolved, non-credential fetch and browser settings.
fn config_digest() -> String {
    let config = AppConfig::default();
    let mut hasher = eggsearch::core::identity::FnvHasher::new();
    let mut write = |value: &str| {
        hasher.write(value.as_bytes());
        hasher.write(&[0]);
    };
    write(env!("CARGO_PKG_VERSION"));
    write(&config.fetch.enabled.to_string());
    write(&config.fetch.timeout_ms.to_string());
    write(&config.fetch.max_bytes.to_string());
    write(&config.fetch.max_chars_default.to_string());
    write(&config.fetch.redirect_limit.to_string());
    write(&config.fetch.sanitize_output.to_string());
    write(&config.fetch.browser.enabled.to_string());
    write(config.fetch.browser.policy.as_str());
    write(&config.search.challenge.enabled.to_string());
    format!("fnv1a64:{:016x}", hasher.finish())
}

/// Refuses a report path inside the repository.
fn refuse_repository_path(path: &Path) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let normalized = absolute.components().collect::<std::path::PathBuf>();
    if normalized.starts_with(&root) {
        panic!(
            "the sweep writes nothing inside the repository: {} is inside {}",
            path.display(),
            root.display()
        );
    }
    absolute
}

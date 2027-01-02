#![cfg(feature = "mock")]

mod support;

use std::future::pending;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eggsearch::core::config::AppConfig;
use eggsearch::core::document::{
    DeclaredPublicationDate, DECLARED_DATE_FIELD_ARTICLE_PUBLISHED, DECLARED_DATE_FIELD_JSON_LD,
};
use eggsearch::core::knowledge_delta::{
    parse_caller_override, parse_refresh, CutoffOverrideInput, CutoffPolicy, DatePrecision,
};
use eggsearch::mcp::projection::{project_with_limits, ProjectionLimits, ResponseDetail};
use eggsearch::mcp::state::ServerState;
use eggsearch::mcp::tools::{map_tool_result, run_knowledge_brief, KnowledgeBriefArgs};
use eggsearch::meta::adapter::MetadataSearchAdapter;
use eggsearch::meta::engines::{
    error::EngineError, models::SearchResult, BoxFuture, EngineSearchRequest, SearchEngine,
};
use eggsearch::meta::knowledge_delta::{
    run_knowledge_brief as run_meta_brief, BriefQuery, BriefRun, EvidenceFetchFuture,
    EvidenceIndex, FetchedEvidence, IndexRecord, KnowledgeEvidenceFetcher,
};
use eggsearch::meta::mock::{mock_engines, MockEngine, MockFailure, MockResult};
use support::state_with_arc_engines;

fn state(engines: Vec<MockEngine>, cfg: AppConfig) -> Arc<ServerState> {
    state_with_adapter_timeout(engines, cfg, Duration::from_secs(5))
}

fn state_with_adapter_timeout(
    engines: Vec<MockEngine>,
    cfg: AppConfig,
    adapter_timeout: Duration,
) -> Arc<ServerState> {
    let adapter = MetadataSearchAdapter::from_engines(mock_engines(engines), adapter_timeout);
    Arc::new(ServerState::with_adapter(cfg, Arc::new(adapter)))
}

fn deadline_interruption_warning_count(value: &serde_json::Value) -> u64 {
    value["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .filter(|warning| {
            warning.starts_with("knowledge_brief aggregate deadline reached during live retrieval")
                || warning
                    .starts_with("knowledge_brief aggregate deadline interrupted live retrieval")
                || warning
                    .starts_with("knowledge_brief aggregate deadline reached before source fetch")
                || warning.starts_with("source fetch deadline interrupted:")
        })
        .count() as u64
}

struct InterruptAfterFirstSearch {
    calls: AtomicUsize,
}

struct PendingFetcher {
    calls: AtomicUsize,
}

impl KnowledgeEvidenceFetcher for PendingFetcher {
    fn fetch<'a>(&'a self, _url: &'a str, _topic: &'a str) -> EvidenceFetchFuture<'a> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        Box::pin(async { pending::<Result<FetchedEvidence, String>>().await })
    }
}

impl SearchEngine for InterruptAfterFirstSearch {
    fn name(&self) -> &'static str {
        "duckduckgo"
    }

    fn search<'a>(
        &'a self,
        _request: &'a EngineSearchRequest,
    ) -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        let first_call = self.calls.fetch_add(1, Ordering::SeqCst) == 0;
        Box::pin(async move {
            if first_call {
                Ok(vec![SearchResult {
                    title: "widget-runtime notes".into(),
                    url: "https://example.com/undated".into(),
                    snippet: Some("compatibility notes for widget-runtime".into()),
                    source_engine: self.name().into(),
                    metadata: Default::default(),
                    excerpts: Vec::new(),
                    published_at: None,
                }])
            } else {
                pending::<Result<Vec<SearchResult>, EngineError>>().await
            }
        })
    }
}

struct TimeoutRecordingEngine {
    name: &'static str,
    results: Vec<SearchResult>,
    hang: bool,
    timeouts: Arc<Mutex<Vec<Duration>>>,
}

impl TimeoutRecordingEngine {
    fn immediate(
        name: &'static str,
        results: Vec<SearchResult>,
        timeouts: Arc<Mutex<Vec<Duration>>>,
    ) -> Self {
        Self {
            name,
            results,
            hang: false,
            timeouts,
        }
    }

    fn hanging(name: &'static str, timeouts: Arc<Mutex<Vec<Duration>>>) -> Self {
        Self {
            name,
            results: Vec::new(),
            hang: true,
            timeouts,
        }
    }
}

impl SearchEngine for TimeoutRecordingEngine {
    fn name(&self) -> &'static str {
        self.name
    }

    fn search<'a>(
        &'a self,
        request: &'a EngineSearchRequest,
    ) -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>> {
        self.timeouts
            .lock()
            .expect("timeout sink")
            .push(request.timeout);
        let results = self.results.clone();
        let hang = self.hang;
        Box::pin(async move {
            if hang {
                pending::<()>().await;
                unreachable!("pending future resolved");
            }
            Ok(results)
        })
    }
}

fn dated_result(url: &str, published_at: &str) -> SearchResult {
    SearchResult {
        title: "widget-runtime notes".into(),
        url: url.into(),
        snippet: Some("compatibility notes for widget-runtime".into()),
        source_engine: "hn_algolia".into(),
        metadata: Default::default(),
        excerpts: Vec::new(),
        published_at: Some(published_at.into()),
    }
}

fn recorded_timeouts_ms(sink: &Arc<Mutex<Vec<Duration>>>) -> Vec<u128> {
    sink.lock()
        .expect("timeout sink")
        .iter()
        .map(Duration::as_millis)
        .collect()
}

fn dated(url: &str, published_at: &str) -> MockResult {
    let mut result = MockResult::new("widget-runtime notes", url, "mock");
    result.snippet = Some("compatibility notes for widget-runtime".into());
    result.published_at = Some(published_at.into());
    result
}

fn undated(url: &str) -> MockResult {
    MockResult::new("widget-runtime notes", url, "duckduckgo")
        .with_snippet("compatibility notes for widget-runtime")
}

fn override_with_precision(date: &str, precision: &str) -> CutoffOverrideInput {
    CutoffOverrideInput {
        date: date.into(),
        precision: precision.into(),
        source: "caller".into(),
        reason: "test cutoff".into(),
    }
}

fn override_day(date: &str) -> CutoffOverrideInput {
    override_with_precision(date, "day")
}

fn brief(topic: &str, cutoff: Option<CutoffOverrideInput>) -> KnowledgeBriefArgs {
    KnowledgeBriefArgs {
        topic: topic.into(),
        cutoff_override: cutoff,
        ..KnowledgeBriefArgs::default()
    }
}

#[tokio::test]
async fn cutoff_override_accepts_date_spelling_for_each_precision() {
    for (date, precision, expected) in [
        ("2025-06-01", "day", "2025-06-01"),
        ("2025-06", "month", "2025-06"),
        ("2025", "year", "2025"),
        (" 2025-06-01 ", "day", "2025-06-01"),
        (" 2025-06 ", "month", "2025-06"),
        (" 2025 ", "year", "2025"),
        ("\t2025-06-01\n", "day", "2025-06-01"),
        ("\n2025-06\t", "month", "2025-06"),
        ("\t2025\n", "year", "2025"),
        ("0001-01-01", "day", "0001-01-01"),
        ("9999-12-31", "day", "9999-12-31"),
        ("0001-01", "month", "0001-01"),
        ("9999-12", "month", "9999-12"),
        ("0001", "year", "0001"),
        ("9999", "year", "9999"),
    ] {
        let value = run_knowledge_brief(
            state(Vec::new(), AppConfig::default()),
            brief(
                "widget-runtime",
                Some(override_with_precision(date, precision)),
            ),
        )
        .await
        .expect("date spelling matches precision");
        assert_eq!(value["model_resolution"]["cutoff_date"], expected);
        assert_eq!(value["model_resolution"]["precision"], precision);
        assert_eq!(value["model_resolution"]["cutoff_basis"], "caller_override");
    }
}

#[tokio::test]
async fn cutoff_override_mismatched_date_spelling_has_repair_metadata() {
    let args = serde_json::from_value::<KnowledgeBriefArgs>(serde_json::json!({
        "topic": "widget-runtime",
        "cutoff_override": {
            "date": "2025-06-01",
            "precision": "month",
            "source": "caller",
            "reason": "test cutoff"
        }
    }))
    .expect("cutoff override arguments deserialize");
    let error = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
        .await
        .expect_err("date spelling must match precision");
    assert_eq!(error.code().as_str(), "invalid_semantic_value");
    let response = map_tool_result(Err(error)).expect("repairable MCP tool error");
    let payload = response.structured_content.expect("error payload");
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(
        payload["message"],
        "cutoff_override: date does not match precision"
    );
    assert_eq!(payload["repair"]["field"], "cutoff_override.date");
    assert_eq!(
        payload["repair"]["accepted"],
        serde_json::json!([
            "YYYY-MM-DD (precision day)",
            "YYYY-MM (precision month)",
            "YYYY (precision year)"
        ])
    );
}

#[tokio::test]
async fn cutoff_override_rejects_trailing_and_noncanonical_date_spellings_with_repair_metadata() {
    let accepted = serde_json::json!([
        "YYYY-MM-DD (precision day)",
        "YYYY-MM (precision month)",
        "YYYY (precision year)"
    ]);
    let cases = [
        ("day", "2025-06-01T00:00:00Z"),
        ("day", "2025-06-01xyz"),
        ("day", "2025-6-01"),
        ("day", "2025-06-1"),
        ("day", "-001-01-01"),
        ("day", "0000-01-01"),
        ("month", "2025-06-01"),
        ("month", "2025-06x"),
        ("month", "+2025-06"),
        ("month", "-001-01"),
        ("month", "0000-01"),
        ("year", "2025x"),
        ("year", "+123"),
        ("year", "02025"),
        ("year", "-001"),
        ("year", "0000"),
    ];
    for (precision, date) in cases {
        let args = serde_json::from_value::<KnowledgeBriefArgs>(serde_json::json!({
            "topic": "widget-runtime",
            "cutoff_override": {
                "date": date,
                "precision": precision,
                "source": "caller",
                "reason": "test cutoff"
            }
        }))
        .expect("wire arguments");
        let error = match run_knowledge_brief(state(Vec::new(), AppConfig::default()), args).await {
            Ok(_) => panic!("accepted {precision} date {date:?}"),
            Err(error) => error,
        };
        assert_eq!(error.code().as_str(), "invalid_semantic_value");
        let response = map_tool_result(Err(error)).expect("repairable MCP tool error");
        let payload = response.structured_content.expect("error payload");
        assert_eq!(payload["code"], "invalid_semantic_value");
        assert_eq!(payload["field"], "cutoff_override.date");
        assert_eq!(payload["repair"]["field"], "cutoff_override.date");
        assert_eq!(payload["repair"]["accepted"], accepted);
        assert_eq!(
            payload["message"],
            "cutoff_override: date does not match precision"
        );
    }
}

#[tokio::test]
async fn unknown_cutoff_precision_passes_argument_preflight_then_has_repair_metadata() {
    let args = serde_json::from_value::<KnowledgeBriefArgs>(serde_json::json!({
        "topic": "widget-runtime",
        "cutoff_override": {
            "date": "2025-06-01",
            "precision": "bogus",
            "source": "caller",
            "reason": "test cutoff"
        }
    }))
    .expect("string precision passes argument preflight");
    let error = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
        .await
        .expect_err("unknown precision fails at runtime");
    assert_eq!(error.code().as_str(), "invalid_semantic_value");
    let response = map_tool_result(Err(error)).expect("repairable MCP tool error");
    let payload = response.structured_content.expect("error payload");
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["repair"]["field"], "cutoff_override.precision");
    assert_eq!(
        payload["repair"]["accepted"],
        serde_json::json!(["day", "month", "year", "unknown"])
    );
}

#[tokio::test]
async fn cutoff_near_miss_fields_return_repairable_cutoff_override_error() {
    for field in ["cutoff", "knowledge_cutoff", "cutoff_date"] {
        let mut raw = serde_json::json!({"topic": "widget-runtime"});
        raw[field] = serde_json::json!("2024-06-01");
        let args = serde_json::from_value::<KnowledgeBriefArgs>(raw).expect("MCP args");
        let error = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
            .await
            .expect_err("near-miss cutoff field must fail closed");
        assert_eq!(error.code().as_str(), "invalid_semantic_value");
        let result = map_tool_result(Err(error)).expect("repairable MCP tool error");
        assert_eq!(result.is_error, Some(true));
        let payload = result.structured_content.expect("error payload");
        assert_eq!(payload["code"], "invalid_semantic_value");
        assert!(payload["message"].as_str().unwrap().contains(field));
        assert_eq!(payload["repair"]["field"], "cutoff_override");
        assert_eq!(
            payload["repair"]["accepted"],
            serde_json::json!(["date", "precision", "source", "reason"])
        );
    }

    let valid = serde_json::from_value::<KnowledgeBriefArgs>(serde_json::json!({
        "topic": "widget-runtime",
        "cutoff_override": {
            "date": "2024-06-01",
            "precision": "day",
            "source": "caller",
            "reason": "test cutoff"
        }
    }))
    .expect("valid cutoff_override remains accepted");
    assert_eq!(valid.cutoff_override.unwrap().date, "2024-06-01");
}

#[tokio::test]
async fn null_cutoff_fields_are_treated_as_absent() {
    for field in ["cutoff", "knowledge_cutoff", "cutoff_date"] {
        let mut raw = serde_json::json!({"topic": "widget-runtime"});
        raw[field] = serde_json::Value::Null;
        let args = serde_json::from_value::<KnowledgeBriefArgs>(raw)
            .expect("a present null must deserialize");
        assert!(args.cutoff_field_near_miss.is_none());
        if let Err(error) = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args).await
        {
            assert_ne!(
                error.code().as_str(),
                "invalid_semantic_value",
                "{field}: null must not produce a near-miss rejection"
            );
        }
    }
}

#[test]
fn null_cutoff_with_override_applies_the_override() {
    let args = serde_json::from_value::<KnowledgeBriefArgs>(serde_json::json!({
        "topic": "widget-runtime",
        "cutoff": null,
        "cutoff_override": {
            "date": "2024-06-01",
            "precision": "day",
            "source": "caller",
            "reason": "test cutoff"
        }
    }))
    .expect("null cutoff alongside a valid override");
    assert!(args.cutoff_field_near_miss.is_none());
    let cutoff = args.cutoff_override.expect("override retained");
    assert_eq!(cutoff.date, "2024-06-01");
    assert!(parse_caller_override(&cutoff).is_ok());
}

#[tokio::test]
async fn unknown_cutoff_wire_accepts_omitted_null_empty_and_supplied_dates() {
    for date in [
        None,
        Some(serde_json::Value::Null),
        Some(serde_json::json!("")),
        Some(serde_json::json!("2025-06-01")),
    ] {
        let mut raw = serde_json::json!({
            "topic": "widget-runtime",
            "cutoff_override": {
                "precision": "unknown",
                "source": "caller",
                "reason": "test cutoff"
            }
        });
        if let Some(date) = date {
            raw["cutoff_override"]["date"] = date;
        }
        let args = serde_json::from_value::<KnowledgeBriefArgs>(raw)
            .expect("unknown precision accepts omitted, null, empty, or supplied date");
        let value = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
            .await
            .expect("unknown precision resolves");
        let resolution = &value["model_resolution"];
        assert_eq!(resolution["status"], "unknown");
        assert_eq!(resolution["cutoff_disposition"], "caller_declared_unknown");
        assert!(resolution.get("cutoff_date").is_none());
        assert_eq!(value["coverage"]["no_temporal_claim"], true);
    }
}

#[tokio::test]
async fn day_month_year_cutoff_override_requires_matching_date_with_field_repair() {
    let accepted = serde_json::json!([
        "YYYY-MM-DD (precision day)",
        "YYYY-MM (precision month)",
        "YYYY (precision year)"
    ]);
    let cases = [
        ("day", None),
        ("day", Some(serde_json::Value::Null)),
        ("day", Some(serde_json::json!(""))),
        ("day", Some(serde_json::json!("2025"))),
        ("month", None),
        ("month", Some(serde_json::json!(""))),
        ("month", Some(serde_json::json!("2025-06-01"))),
        ("year", None),
        ("year", Some(serde_json::json!(""))),
        ("year", Some(serde_json::json!("2025-06"))),
    ];
    for (precision, date) in cases {
        let mut raw = serde_json::json!({
            "topic": "widget-runtime",
            "cutoff_override": {
                "precision": precision,
                "source": "caller",
                "reason": "test cutoff"
            }
        });
        if let Some(date) = date {
            raw["cutoff_override"]["date"] = date;
        }
        let args = serde_json::from_value::<KnowledgeBriefArgs>(raw).expect("wire arguments");
        let error = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
            .await
            .expect_err("day, month, and year require a matching date");
        assert_eq!(error.code().as_str(), "invalid_semantic_value");
        let response = map_tool_result(Err(error)).expect("repairable tool error");
        let payload = response.structured_content.expect("error payload");
        assert_eq!(payload["field"], "cutoff_override.date");
        assert_eq!(payload["repair"]["field"], "cutoff_override.date");
        assert_eq!(payload["repair"]["accepted"], accepted);
        assert_eq!(
            payload["message"],
            "cutoff_override: date does not match precision"
        );
    }
}

#[tokio::test]
async fn malformed_topic_and_cutoff_override_fields_report_scoped_repairs() {
    let cases = [
        (
            serde_json::json!({"topic": "   "}),
            "topic",
            "non-empty topic",
            "topic must be non-empty",
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {
                    "date": "2024-06-01",
                    "precision": "day",
                    "source": "   ",
                    "reason": "test cutoff"
                }
            }),
            "cutoff_override.source",
            "non-empty source",
            "cutoff_override: source must be non-empty",
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {
                    "date": "2024-06-01",
                    "precision": "day",
                    "source": "caller",
                    "reason": "   "
                }
            }),
            "cutoff_override.reason",
            "non-empty reason",
            "cutoff_override: reason must be non-empty",
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {
                    "date": "2024-06-01",
                    "precision": "day",
                    "source": "provider_official",
                    "reason": "test cutoff"
                }
            }),
            "cutoff_override.source",
            "caller-declared source (not provider_official or official)",
            "cutoff_override: must not be labeled provider-official",
        ),
    ];
    for (raw, field, accepted, message) in cases {
        let args = serde_json::from_value::<KnowledgeBriefArgs>(raw).expect("wire arguments");
        let error = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
            .await
            .expect_err("malformed input must be rejected with a repair");
        assert_eq!(error.code().as_str(), "invalid_semantic_value");
        let response = map_tool_result(Err(error)).expect("repairable tool error");
        let payload = response.structured_content.expect("error payload");
        assert_eq!(payload["field"], field);
        assert_eq!(payload["repair"]["field"], field);
        assert_eq!(payload["repair"]["accepted"], serde_json::json!([accepted]));
        assert_eq!(payload["message"], message);
    }
}

fn knowledge_brief_rejection_payload(arguments: serde_json::Value) -> serde_json::Value {
    let server = eggsearch::mcp::EggsearchServer::new(state(Vec::new(), AppConfig::default()));
    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = "knowledge_brief".into();
    request.arguments = arguments.as_object().cloned();
    let response = server
        .argument_rejection(&request)
        .expect("arguments must be rejected at the wire boundary");
    let rmcp::model::CallToolResponse::Complete(result) = response else {
        panic!("expected complete rejection response");
    };
    assert_eq!(result.is_error, Some(true));
    result.structured_content.expect("rejection payload")
}

#[test]
fn missing_or_invalid_nested_cutoff_fields_report_wire_repairs() {
    let date_accepted = serde_json::json!([
        "YYYY-MM-DD (precision day)",
        "YYYY-MM (precision month)",
        "YYYY (precision year)"
    ]);
    let precision_accepted = serde_json::json!(["day", "month", "year", "unknown"]);
    let cases = [
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"source": "caller", "reason": "test cutoff"}
            }),
            "cutoff_override.precision",
            precision_accepted.clone(),
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"precision": "day", "reason": "test cutoff"}
            }),
            "cutoff_override.source",
            serde_json::json!(["non-empty source"]),
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"precision": "day", "source": "caller"}
            }),
            "cutoff_override.reason",
            serde_json::json!(["non-empty reason"]),
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"date": 5, "precision": "day", "source": "caller", "reason": "test cutoff"}
            }),
            "cutoff_override.date",
            date_accepted.clone(),
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"date": "2025-06-01", "precision": 5, "source": "caller", "reason": "test cutoff"}
            }),
            "cutoff_override.precision",
            precision_accepted,
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"date": "2025-06-01", "precision": "day", "source": 5, "reason": "test cutoff"}
            }),
            "cutoff_override.source",
            serde_json::json!(["non-empty source"]),
        ),
        (
            serde_json::json!({
                "topic": "widget-runtime",
                "cutoff_override": {"date": "2025-06-01", "precision": "day", "source": "caller", "reason": 5}
            }),
            "cutoff_override.reason",
            serde_json::json!(["non-empty reason"]),
        ),
        (
            serde_json::json!({"topic": "widget-runtime", "cutoff_override": "2025-06-01"}),
            "cutoff_override",
            serde_json::json!(["object with date, precision, source, reason"]),
        ),
    ];
    for (raw, field, accepted) in cases {
        let payload = knowledge_brief_rejection_payload(raw);
        assert_eq!(payload["code"], "invalid_request", "{field}: {payload}");
        assert_eq!(payload["field"], field, "{payload}");
        assert_eq!(payload["repair"]["field"], field, "{payload}");
        assert_eq!(payload["accepted"], accepted, "{field}: {payload}");
    }
}

#[test]
fn unknown_knowledge_brief_field_excludes_near_miss_keys_from_accepted_list() {
    let payload = knowledge_brief_rejection_payload(serde_json::json!({
        "topic": "widget-runtime",
        "m064_unknown": true
    }));
    assert_eq!(payload["code"], "invalid_request");
    assert_eq!(payload["field"], "m064_unknown");
    let accepted = payload["accepted"].as_array().expect("accepted fields");
    assert!(
        accepted.iter().any(|field| field == "cutoff_override"),
        "cutoff_override remains an accepted field: {payload}"
    );
    let message = payload["message"].as_str().unwrap_or_default();
    let message_fields: Vec<&str> = message
        .split_once("accepted fields: ")
        .map(|(_, list)| list.split(", ").collect())
        .unwrap_or_default();
    for hidden in ["cutoff", "cutoff_date", "knowledge_cutoff"] {
        assert!(
            !accepted.iter().any(|field| field == hidden),
            "near-miss key {hidden} must not be advertised as accepted: {payload}"
        );
        assert!(
            !message_fields.contains(&hidden),
            "near-miss key {hidden} must not appear in the unknown-field accepted list: {payload}"
        );
    }
}

#[tokio::test]
async fn non_null_cutoff_near_misses_still_fail_closed() {
    for value in [
        serde_json::json!("2024"),
        serde_json::json!(""),
        serde_json::json!(2024),
        serde_json::json!([]),
        serde_json::json!({}),
    ] {
        let raw = serde_json::json!({"topic": "widget-runtime", "cutoff": value});
        let args = serde_json::from_value::<KnowledgeBriefArgs>(raw).expect("MCP args");
        let error = run_knowledge_brief(state(Vec::new(), AppConfig::default()), args)
            .await
            .expect_err("non-null near-miss must fail closed");
        assert_eq!(error.code().as_str(), "invalid_semantic_value");
        let result = map_tool_result(Err(error)).expect("repairable MCP tool error");
        let payload = result.structured_content.expect("error payload");
        assert!(payload["message"].as_str().unwrap().contains("cutoff"));
        assert_eq!(payload["repair"]["field"], "cutoff_override");
    }
}

fn meta_query(refresh: &str, cutoff: &str, retain: bool, related_topics: bool) -> BriefQuery {
    BriefQuery {
        topic: "widget-runtime".into(),
        model_id: None,
        caller_cutoff: Some(parse_caller_override(&override_day(cutoff)).unwrap()),
        max_items: 8,
        max_chars: 6000,
        refresh: parse_refresh(Some(refresh)).unwrap(),
        retain,
        related_topics,
        language: None,
        partition: "anonymous".into(),
        cutoff_policy: CutoffPolicy::UpperBound,
    }
}

async fn meta_brief(
    server: &ServerState,
    config: &AppConfig,
    config_dir: &std::path::Path,
    query: &BriefQuery,
    evidence_fetcher: Option<&dyn KnowledgeEvidenceFetcher>,
) -> serde_json::Value {
    run_meta_brief(
        &BriefRun {
            adapter: server.adapter.as_ref(),
            config,
            max_results_cap: config.search.max_results_cap,
            config_dir: config_dir.to_path_buf(),
            evidence_fetcher,
        },
        query,
    )
    .await
    .expect("meta brief")
}

fn index_record(id: &str, title: &str, excerpt: &str, date: &str) -> IndexRecord {
    IndexRecord {
        partition: "anonymous".into(),
        canonical_url: format!("https://example.com/{id}"),
        source_id: format!("src_{id}"),
        title: title.into(),
        excerpt: excerpt.into(),
        trust: "external_untrusted".into(),
        basis: "publication".into(),
        precision: "day".into(),
        normalized_date: Some(date.into()),
        kdelta_id: format!("kdelta_{id}"),
        conflicted: false,
        temporal_relationship: "after_cutoff".into(),
    }
}

fn private_index_path(root: &std::path::Path) -> std::path::PathBuf {
    let parent = root.join("private-index");
    std::fs::create_dir(&parent).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    parent.join("index.sqlite")
}

struct FixedFetcher {
    calls: AtomicUsize,
    cacheable: bool,
}

impl KnowledgeEvidenceFetcher for FixedFetcher {
    fn fetch<'a>(&'a self, _url: &'a str, _topic: &'a str) -> EvidenceFetchFuture<'a> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        let cacheable = self.cacheable;
        Box::pin(async move {
            Ok(FetchedEvidence {
                excerpt: "fetched public evidence passage".into(),
                source_title: Some("Widget runtime evidence source".into()),
                spans: vec![serde_json::json!({
                    "kind": "document_chunk",
                    "chunk_id": "chunk_fixture",
                    "block_start": 0,
                    "block_end": 0,
                })],
                cacheable,
                source_truncated: false,
                declared_dates: Vec::new(),
            })
        })
    }
}

struct BridgeFetcher;

impl KnowledgeEvidenceFetcher for BridgeFetcher {
    fn fetch<'a>(&'a self, _url: &'a str, _topic: &'a str) -> EvidenceFetchFuture<'a> {
        Box::pin(async {
            Ok(FetchedEvidence {
                excerpt: "pkg:widget-runtime bridges to pkg:zebra-lib evidence".into(),
                source_title: Some("Widget runtime bridge".into()),
                spans: vec![serde_json::json!({"kind": "document_chunk", "span": "bridge"})],
                cacheable: true,
                source_truncated: false,
                declared_dates: Vec::new(),
            })
        })
    }
}

#[tokio::test]
async fn after_cutoff_publication_is_emitted_and_labeled() {
    let engines = vec![MockEngine::success(
        "hn_algolia",
        vec![dated("https://example.com/new", "2024-06-02")],
    )];
    let value = run_knowledge_brief(
        state(engines, AppConfig::default()),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("brief");
    let deltas = value["deltas"].as_array().expect("deltas");
    assert_eq!(deltas.len(), 1);
    assert_eq!(deltas[0]["date_basis"], "publication");
    assert_eq!(deltas[0]["temporal_relationship"], "after_cutoff");
    assert_eq!(deltas[0]["trust"], "external_untrusted");
    assert_eq!(
        deltas[0]["id"],
        eggsearch::core::identity::knowledge_delta_id(
            "https://example.com/new",
            "publication",
            "day",
            "2024-06-02"
        )
    );
    assert_eq!(
        value["coverage"]["selected_providers"],
        serde_json::json!(["hn_algolia"])
    );
    assert_eq!(
        value["coverage"]["timestamp_capable_providers"],
        serde_json::json!(["hn_algolia"])
    );
    assert!(
        !value["warnings"].as_array().unwrap().iter().any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_cutoff_unverifiable_no_timestamp_providers:")
        })
    );
    assert_eq!(value["coverage"]["empty_state_reason"], "deltas_emitted");
    let catalog_as_of = eggsearch::meta::knowledge_delta::bundled_cutoff_snapshot().as_of();
    assert_eq!(
        value["model_resolution"]["catalog_as_of"],
        serde_json::json!(catalog_as_of)
    );
    assert_eq!(value["coverage"]["no_temporal_claim"], false);
    assert_eq!(value["coverage"]["selected_cards"], 1);
    assert_eq!(value["coverage"]["dated"], 1);
    assert_eq!(value["coverage"]["undated"], 0);
    assert_eq!(value["coverage"]["not_after_cutoff"], 0);
    assert_eq!(
        deltas[0]["payload_chars"].as_u64().unwrap() as usize,
        deltas[0].to_string().chars().count()
    );
    assert!(deltas[0]["id"].as_str().unwrap().starts_with("kdelta_"));
    let tools: Vec<_> = value["next_actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["tool"].as_str().unwrap())
        .collect();
    assert!(tools
        .iter()
        .all(|tool| *tool == "fetch" || *tool == "research_search"));
    assert_eq!(value["coverage"]["index_status"], "not_opened");
    let projected = project_with_limits(
        "knowledge_brief",
        value.clone(),
        ResponseDetail::Brief,
        ProjectionLimits::default(),
    );
    assert!(projected.get("deltas").is_some());
    assert!(projected.get("model_resolution").is_some());
}

#[tokio::test]
async fn configured_query_limit_bounds_topic_and_generated_hints() {
    let mut cfg = AppConfig::default();
    cfg.search.max_query_chars = 15;
    let value = run_knowledge_brief(
        state(vec![MockEngine::success("mock", vec![])], cfg.clone()),
        brief("topic", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("bounded subqueries");
    assert_eq!(value["coverage"]["subqueries"], 2);

    let mut too_long = brief("0123456789abcdef", None);
    too_long.refresh = Some("index".into());
    assert!(run_knowledge_brief(
        state(vec![MockEngine::success("mock", vec![])], cfg),
        too_long,
    )
    .await
    .is_err());
}

#[tokio::test]
async fn emitted_payload_budget_includes_the_payload_chars_field() {
    let engines = || {
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/new", "2024-06-02")],
        )]
    };
    let cutoff = Some(override_day("2024-06-01"));
    let full = run_knowledge_brief(
        state(engines(), AppConfig::default()),
        brief("widget-runtime", cutoff.clone()),
    )
    .await
    .expect("unbounded delta");
    let delta_chars = full["deltas"][0]["payload_chars"].as_u64().unwrap() as usize;
    assert_eq!(delta_chars, full["deltas"][0].to_string().chars().count());

    let mut bounded = brief("widget-runtime", cutoff);
    bounded.max_chars = Some(delta_chars - 1);
    let limited = run_knowledge_brief(state(engines(), AppConfig::default()), bounded)
        .await
        .expect("delta beyond the budget is omitted");
    assert!(limited["deltas"].as_array().unwrap().is_empty());
    assert_eq!(limited["coverage"]["empty_state_reason"], "deltas_emitted");
    assert!(limited["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_deltas_emitted:")
        }));
    assert_eq!(limited["budget_exhausted"], true);
    assert_eq!(limited["truncated"], false);
}

#[tokio::test]
async fn same_day_and_unknown_model_make_no_temporal_claim() {
    let engines = vec![MockEngine::success(
        "mock",
        vec![dated("https://example.com/same", "2024-06-01")],
    )];
    let same = run_knowledge_brief(
        state(engines, AppConfig::default()),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("same day");
    assert!(same["deltas"].as_array().unwrap().is_empty());
    assert_eq!(
        same["coverage"]["empty_state_reason"],
        "all_sources_at_or_before_cutoff"
    );
    assert!(same["coverage"]["selected_cards"].as_u64().unwrap() >= 1);
    assert!(same["coverage"]["dated"].as_u64().unwrap() >= 1);
    assert!(same["coverage"]["at_or_before_cutoff"].as_u64().unwrap() >= 1);
    assert_eq!(same["coverage"]["no_temporal_claim"], false);
    assert!(same["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_all_sources_at_or_before_cutoff:")
    }));

    let unknown = run_knowledge_brief(
        state(
            vec![MockEngine::success(
                "mock",
                vec![dated("https://example.com/new", "2024-06-02")],
            )],
            AppConfig::default(),
        ),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            model_id: Some("unknown/model".into()),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("unknown model is not an error");
    assert_eq!(unknown["model_resolution"]["status"], "unknown");
    let catalog_as_of = eggsearch::meta::knowledge_delta::bundled_cutoff_snapshot().as_of();
    assert_eq!(
        unknown["model_resolution"]["catalog_as_of"],
        serde_json::json!(catalog_as_of)
    );
    assert!(unknown["deltas"].as_array().unwrap().is_empty());
    assert_eq!(unknown["coverage"]["no_temporal_claim"], true);
    assert_eq!(
        unknown["coverage"]["empty_state_reason"],
        "no_cutoff_resolved"
    );
    assert!(unknown["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_no_cutoff_resolved:")
        }));
}

#[tokio::test]
async fn malformed_override_is_rejected_and_total_failure_returns_warning_envelope() {
    let bad = run_knowledge_brief(
        state(
            vec![MockEngine::success("mock", vec![])],
            AppConfig::default(),
        ),
        brief(
            "widget-runtime",
            Some(CutoffOverrideInput {
                date: "2024-06-01".into(),
                precision: "day".into(),
                source: "provider-official".into(),
                reason: "must not pass".into(),
            }),
        ),
    )
    .await;
    assert!(
        bad.is_err(),
        "provider-official caller override must be rejected"
    );

    let failed = run_knowledge_brief(
        state(
            vec![MockEngine::failure("mock", MockFailure::Network)],
            AppConfig::default(),
        ),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("zero successful providers return a warning envelope");
    assert!(failed["deltas"].as_array().unwrap().is_empty());
    assert_eq!(failed["budget_exhausted"], true);
    assert_eq!(failed["coverage"]["not_evidence_of_absence"], true);
    assert_eq!(failed["coverage"]["no_temporal_claim"], false);
    assert_eq!(failed["coverage"]["empty_state_reason"], "retrieval_failed");
    assert_eq!(failed["model_resolution"]["status"], "resolved");
    let warnings = failed["warnings"].as_array().unwrap();
    let retrieval_warnings = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .filter(|warning| warning.starts_with("knowledge_brief_retrieval_failed:"))
        .collect::<Vec<_>>();
    assert_eq!(retrieval_warnings.len(), 1);
    assert_eq!(
        retrieval_warnings[0],
        "knowledge_brief_retrieval_failed: no selected provider returned a result, so no dated evidence was compared"
    );
    assert!(!warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_no_dated_sources:")
    }));
    assert!(warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .contains("every selected provider failed")
    }));
}

#[tokio::test]
async fn zero_provider_live_run_is_a_successful_non_absence_envelope() {
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::failure("mock", MockFailure::Network)],
            AppConfig::default(),
        ),
        brief("widget-runtime", None),
    )
    .await
    .expect("zero providers is a normal tool result");
    let response = map_tool_result(Ok(value)).expect("successful MCP response");
    assert_eq!(response.is_error, Some(false));
    let payload = response.structured_content.expect("structured response");
    assert_eq!(payload["deltas"], serde_json::json!([]));
    assert_eq!(payload["budget_exhausted"], true);
    assert_eq!(payload["coverage"]["not_evidence_of_absence"], true);
    assert_eq!(payload["coverage"]["no_temporal_claim"], true);
    assert_eq!(
        payload["coverage"]["empty_state_reason"],
        "no_cutoff_resolved"
    );
    assert_eq!(payload["model_resolution"]["status"], "unknown");
    assert_eq!(payload["not_evidence_of_absence"], true);
    let warnings = payload["warnings"].as_array().unwrap();
    assert!(warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .contains("mock network failure")
    }));
    assert!(warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .contains("every selected provider failed")
    }));
    let cutoff_warning = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_no_cutoff_resolved:"))
        .expect("no_cutoff_resolved warning");
    assert!(cutoff_warning.contains("cutoff_override"));
}

#[tokio::test]
async fn undated_default_provider_reports_date_reason_and_capability() {
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::success(
                "duckduckgo",
                vec![undated("https://example.com/undated")],
            )],
            AppConfig::default(),
        ),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("undated result is a completed search");
    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert_eq!(value["coverage"]["selected_cards"], 1);
    assert_eq!(value["coverage"]["dated"], 0);
    assert_eq!(value["coverage"]["undated"], 1);
    assert_eq!(value["coverage"]["at_or_before_cutoff"], 0);
    assert_eq!(value["coverage"]["not_after_cutoff"], 0);
    assert_eq!(value["coverage"]["empty_state_reason"], "no_dated_sources");
    assert_eq!(value["coverage"]["no_temporal_claim"], false);
    assert_eq!(
        value["coverage"]["selected_providers"],
        serde_json::json!(["duckduckgo"])
    );
    assert!(value["coverage"]["timestamp_capable_providers"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_no_dated_sources:")
    }));
}

#[tokio::test]
async fn a_wave_share_reaches_the_fanout() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 2_000;
    let hanging = Arc::new(Mutex::new(Vec::new()));
    let fast = Arc::new(Mutex::new(Vec::new()));
    let server = state_with_arc_engines(
        cfg.clone(),
        vec![
            Arc::new(TimeoutRecordingEngine::hanging(
                "duckduckgo",
                Arc::clone(&hanging),
            )),
            Arc::new(TimeoutRecordingEngine::immediate(
                "hn_algolia",
                vec![dated_result("https://example.com/fast", "2024-06-02")],
                Arc::clone(&fast),
            )),
        ],
        Duration::from_secs(30),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    let hanging_timeouts = recorded_timeouts_ms(&hanging);
    let fast_timeouts = recorded_timeouts_ms(&fast);
    assert!(!hanging_timeouts.is_empty(), "{value}");
    assert_eq!(hanging_timeouts, fast_timeouts);
    let first_ms = hanging_timeouts[0];
    assert!(
        (400..=500).contains(&first_ms),
        "a 2000 ms budget over four waves gives each fan-out ~500 ms, got {first_ms} ms"
    );
    assert!(
        first_ms > 250,
        "the provider-attempt divisor would clamp the first wave to 250 ms"
    );
    let summary = &value["retrieval_summary"];
    assert!(
        summary["completed_job_count"].as_u64().unwrap() >= 1,
        "{summary}"
    );
    assert!(
        summary["deadline_interrupted_count"].as_u64().unwrap() >= 1,
        "{summary}"
    );
    let interrupted: Vec<_> = summary["dimensions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|dimension| dimension["attempt_outcome"] == "interrupted_by_deadline")
        .collect();
    assert!(!interrupted.is_empty(), "{summary}");
    assert!(interrupted
        .iter()
        .all(|dimension| dimension["provider_id"] == "duckduckgo"));
}

#[tokio::test(start_paused = true)]
async fn a_multi_wave_plan_shares_the_window_proportionally() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 10_000;
    let duck = Arc::new(Mutex::new(Vec::new()));
    let hn = Arc::new(Mutex::new(Vec::new()));
    let server = state_with_arc_engines(
        cfg.clone(),
        vec![
            Arc::new(TimeoutRecordingEngine::immediate(
                "duckduckgo",
                Vec::new(),
                Arc::clone(&duck),
            )),
            Arc::new(TimeoutRecordingEngine::immediate(
                "hn_algolia",
                Vec::new(),
                Arc::clone(&hn),
            )),
        ],
        Duration::from_secs(30),
    );
    let _ = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    assert_eq!(
        recorded_timeouts_ms(&duck),
        vec![2_500, 3_333, 5_000, 5_000]
    );
    assert_eq!(recorded_timeouts_ms(&hn), recorded_timeouts_ms(&duck));
}

#[tokio::test]
async fn the_reserve_survives_the_wave_share() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 4_000;
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::hang("duckduckgo"),
            MockEngine::success(
                "hn_algolia",
                vec![MockResult::new(
                    "widget-runtime notes",
                    "https://example.com/wave-reserve",
                    "hn_algolia",
                )
                .with_snippet("compatibility notes for widget-runtime")],
            ),
        ],
        cfg.clone(),
        Duration::from_secs(30),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![declared(
            DECLARED_DATE_FIELD_JSON_LD,
            "2024-06-02",
            DatePrecision::Day,
        )],
    };
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;

    let split = "aggregate budget of 4000 ms was split into 2000 ms retrieval and 2000 ms dated-evidence fetch";
    assert!(
        value["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(serde_json::Value::as_str)
            .any(|warning| warning.contains(split)),
        "{value}"
    );
    let coverage = &value["coverage"];
    assert!(
        coverage["fetch_attempted"].as_u64().unwrap() >= 1,
        "{coverage}"
    );
    assert_eq!(coverage["fetch_invoked"], true);
    assert!(
        coverage["document_dates"]["sampled"].as_u64().unwrap() >= 1,
        "{coverage}"
    );
    assert!(fetcher.calls.load(Ordering::Relaxed) >= 1);
    assert!(!value["deltas"].as_array().unwrap().is_empty(), "{value}");
}

#[tokio::test]
async fn a_late_wave_still_receives_the_minimum() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 900;
    let hanging = Arc::new(Mutex::new(Vec::new()));
    let server = state_with_arc_engines(
        cfg.clone(),
        vec![Arc::new(TimeoutRecordingEngine::hanging(
            "duckduckgo",
            Arc::clone(&hanging),
        ))],
        Duration::from_secs(30),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    let timeouts = recorded_timeouts_ms(&hanging);
    assert_eq!(timeouts.len(), 3, "{timeouts:?}");
    assert!(timeouts.iter().all(|timeout| *timeout >= 250));
    let summary = &value["retrieval_summary"];
    assert!(
        summary["deadline_interrupted_count"].as_u64().unwrap() >= 1,
        "{summary}"
    );
    assert!(
        value["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(serde_json::Value::as_str)
            .any(|warning| warning
                .starts_with("knowledge_brief aggregate deadline reached during live retrieval")),
        "{value}"
    );
}

#[tokio::test]
async fn a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    assert_eq!(cfg.search.timeout_ms, 15_000);
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::hang("duckduckgo"),
            MockEngine::success(
                "hn_algolia",
                vec![dated("https://example.com/fast", "2024-06-02")],
            ),
        ],
        cfg.clone(),
        Duration::from_secs(30),
    );
    let fetcher = FixedFetcher {
        calls: AtomicUsize::new(0),
        cacheable: true,
    };
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;

    assert!(!value["deltas"].as_array().unwrap().is_empty(), "{value}");
    let summary = &value["retrieval_summary"];
    assert!(summary["attempted_job_count"].as_u64().unwrap() >= 1);
    assert!(summary["completed_job_count"].as_u64().unwrap() >= 1);
    assert!(
        summary["deadline_interrupted_count"].as_u64().unwrap() >= 1,
        "{summary}"
    );
    assert_eq!(summary["timed_out_count"].as_u64().unwrap(), 0, "{summary}");
    let interrupted: Vec<_> = summary["dimensions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|dimension| dimension["attempt_outcome"] == "interrupted_by_deadline")
        .collect();
    assert!(!interrupted.is_empty(), "{summary}");
    assert!(interrupted
        .iter()
        .all(|dimension| dimension["provider_id"] == "duckduckgo"));
    let split = "aggregate budget of 15000 ms was split into 11250 ms retrieval and 3750 ms dated-evidence fetch";
    assert!(value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .any(|warning| warning.contains(split)));
}

#[tokio::test]
async fn a_provider_raised_timeout_stays_a_provider_failure() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::hang("duckduckgo"),
            MockEngine::failure("hn_algolia", MockFailure::Timeout),
        ],
        cfg.clone(),
        Duration::from_secs(30),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    let summary = &value["retrieval_summary"];
    let dimensions = summary["dimensions"].as_array().unwrap();
    let interrupted: Vec<_> = dimensions
        .iter()
        .filter(|dimension| dimension["attempt_outcome"] == "interrupted_by_deadline")
        .collect();
    assert!(!interrupted.is_empty(), "{summary}");
    assert!(interrupted
        .iter()
        .all(|dimension| dimension["provider_id"] == "duckduckgo"));
    let timed_out: Vec<_> = dimensions
        .iter()
        .filter(|dimension| dimension["attempt_outcome"] == "timed_out")
        .collect();
    assert!(!timed_out.is_empty(), "{summary}");
    assert!(timed_out
        .iter()
        .all(|dimension| dimension["provider_id"] == "hn_algolia"));
    assert_eq!(
        summary["deadline_interrupted_count"].as_u64().unwrap(),
        interrupted.len() as u64,
        "{summary}"
    );
    assert_eq!(
        summary["timed_out_count"].as_u64().unwrap(),
        timed_out.len() as u64,
        "{summary}"
    );
}

#[tokio::test]
async fn brief_structured_warnings_keep_provider_identity_for_matching_failures() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state_with_adapter_timeout(
        vec![MockEngine::hang("brave"), MockEngine::hang("duckduckgo")],
        cfg.clone(),
        Duration::from_millis(200),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;
    let strings: Vec<&str> = value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    assert!(
        strings
            .iter()
            .any(|warning| warning.starts_with("brave: [timeout] provider timed out")),
        "{strings:?}"
    );
    assert!(
        strings
            .iter()
            .any(|warning| warning.starts_with("duckduckgo: [timeout] provider timed out")),
        "{strings:?}"
    );
    let typed: Vec<&serde_json::Value> = value["structured_warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|warning| warning["code"] == "provider_timeout")
        .collect();
    assert_eq!(typed.len(), 2, "{typed:?}");
    let mut providers: Vec<Vec<String>> = typed
        .iter()
        .map(|warning| {
            warning["provider_ids"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .collect();
    providers.sort();
    assert_eq!(
        providers,
        vec![vec!["brave".to_string()], vec!["duckduckgo".to_string()]]
    );
    assert!(typed.iter().all(|warning| warning.get("count").is_none()));
}

#[tokio::test]
async fn an_undated_override_cut_by_the_deadline_reports_no_cutoff_resolved() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::success("brave", vec![]),
            MockEngine::hang("duckduckgo"),
        ],
        cfg.clone(),
        Duration::from_millis(200),
    );
    let mut query = meta_query("live", "2024-06-01", false, false);
    query.caller_cutoff =
        Some(parse_caller_override(&override_with_precision("", "unknown")).unwrap());
    let value = meta_brief(&server, &cfg, dir.path(), &query, None).await;
    assert_eq!(
        value["coverage"]["empty_state_reason"], "no_cutoff_resolved",
        "{value}"
    );
    assert_eq!(value["coverage"]["no_temporal_claim"], true);
    assert_eq!(value["model_resolution"]["status"], "unknown");
    assert_eq!(
        value["model_resolution"]["cutoff_disposition"],
        "caller_declared_unknown"
    );
    assert!(value["model_resolution"].get("cutoff_date").is_none());
    let strings = value["warnings"].as_array().expect("string warnings");
    assert!(
        strings.iter().any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_no_cutoff_resolved:")
        }),
        "{strings:?}"
    );
    assert!(
        !strings.iter().any(|warning| {
            let warning = warning.as_str().unwrap_or_default();
            warning.contains("retrieval_deadline_exhausted") || warning.contains("retrieval_failed")
        }),
        "{strings:?}"
    );
    let typed = value["structured_warnings"]
        .as_array()
        .expect("typed warnings");
    assert!(
        typed
            .iter()
            .any(|warning| warning["code"] == "no_cutoff_resolved"),
        "{typed:?}"
    );
    assert!(
        !typed.iter().any(|warning| {
            warning["code"] == "retrieval_deadline_exhausted"
                || warning["code"] == "retrieval_failed"
        }),
        "{typed:?}"
    );

    let day_query = meta_query("live", "2024-06-01", false, false);
    let control = meta_brief(&server, &cfg, dir.path(), &day_query, None).await;
    assert_eq!(
        control["coverage"]["empty_state_reason"], "retrieval_deadline_exhausted",
        "{control}"
    );
    assert!(control["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_retrieval_deadline_exhausted:")
        }));

    let zero_provider = state(
        vec![MockEngine::failure("mock", MockFailure::Network)],
        cfg.clone(),
    );
    let zero = meta_brief(&zero_provider, &cfg, dir.path(), &query, None).await;
    assert_eq!(
        zero["coverage"]["empty_state_reason"], "no_cutoff_resolved",
        "{zero}"
    );
    assert!(!zero["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .contains("knowledge_brief_retrieval_deadline_exhausted:")
    }));
}

#[tokio::test]
async fn all_providers_cut_reports_the_deadline_not_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::hang("duckduckgo"),
            MockEngine::hang("hn_algolia"),
        ],
        cfg.clone(),
        Duration::from_secs(30),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "retrieval_deadline_exhausted"
    );
    assert_eq!(value["not_evidence_of_absence"], true);
    assert_eq!(value["coverage"]["not_evidence_of_absence"], true);
    let summary = &value["retrieval_summary"];
    let dimensions = summary["dimensions"].as_array().unwrap();
    assert!(!dimensions.is_empty(), "{summary}");
    assert!(dimensions
        .iter()
        .all(|dimension| dimension["attempt_outcome"] == "interrupted_by_deadline"));
    assert_eq!(
        summary["deadline_interrupted_count"].as_u64().unwrap(),
        dimensions.len() as u64,
        "{summary}"
    );
    assert_eq!(summary["timed_out_count"].as_u64().unwrap(), 0, "{summary}");
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_retrieval_deadline_exhausted:")
    }));
}

#[tokio::test]
async fn a_zero_result_and_interrupted_attempt_report_deadline_without_aggregate_claim() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 3_000;
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::success("duckduckgo", vec![]),
            MockEngine::hang("hn_algolia"),
        ],
        cfg.clone(),
        Duration::from_secs(30),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    assert_eq!(value["coverage"]["selected_cards"], 0);
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "retrieval_deadline_exhausted"
    );
    let dimensions = value["retrieval_summary"]["dimensions"].as_array().unwrap();
    assert!(dimensions
        .iter()
        .any(|dimension| dimension["attempt_outcome"] == "success_zero_results"));
    assert!(dimensions.iter().any(|dimension| {
        dimension["attempt_outcome"] == "interrupted_by_deadline"
            || dimension["attempt_outcome"] == "timed_out"
    }));
    assert!(!dimensions
        .iter()
        .any(|dimension| dimension["attempt_outcome"] == "success_with_results"));
    let deadline_warning = value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_retrieval_deadline_exhausted:"))
        .expect("deadline empty-state warning");
    assert!(deadline_warning.contains("timed out or were interrupted"));
    assert!(!deadline_warning.contains("aggregate deadline expired"));
}

#[tokio::test]
async fn a_clean_live_zero_card_retrieval_reports_no_selected_sources() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![
            MockEngine::success("duckduckgo", vec![]),
            MockEngine::success("hn_algolia", vec![]),
        ],
        cfg.clone(),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    assert_eq!(value["coverage"]["selected_cards"], 0);
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "no_selected_sources"
    );
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_no_selected_sources:")
    }));
    let response = value.to_string();
    assert!(!response.contains("no_dated_sources"), "{value}");
    assert!(
        !response.contains("all_sources_at_or_before_cutoff"),
        "{value}"
    );
}

#[tokio::test]
async fn a_completed_no_card_retrieval_keeps_no_dated_sources() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state_with_adapter_timeout(
        vec![
            MockEngine::hang("hn_algolia"),
            MockEngine::success("duckduckgo", vec![undated("https://example.com/undated")]),
        ],
        cfg.clone(),
        Duration::from_secs(30),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    assert_eq!(value["coverage"]["empty_state_reason"], "no_dated_sources");
    assert!(value.get("not_evidence_of_absence").is_none());
    assert!(value["coverage"].get("not_evidence_of_absence").is_none());
    assert!(
        value["retrieval_summary"]["deadline_interrupted_count"]
            .as_u64()
            .unwrap()
            >= 1
    );
    assert!(
        !value["warnings"].as_array().unwrap().iter().any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_retrieval_deadline_exhausted:")
        })
    );
}

#[tokio::test]
async fn an_index_brief_reports_no_interruption() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let cfg = AppConfig::default();
    let server = state(vec![MockEngine::hang("duckduckgo")], cfg.clone());
    let value = meta_brief(
        &server,
        &cfg,
        &config_dir,
        &meta_query("index", "2024-06-01", false, false),
        None,
    )
    .await;

    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert_eq!(
        value["retrieval_summary"]
            .get("deadline_interrupted_count")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        0
    );
    assert!(!value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|warning| { warning.as_str().unwrap_or_default().contains("interrupted") }));
}

#[tokio::test]
async fn brief_without_fetcher_keeps_the_full_retrieval_budget() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::failure("duckduckgo", MockFailure::Timeout)],
        cfg.clone(),
    );
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        None,
    )
    .await;

    let warnings = value["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|warning| {
            warning.as_str().unwrap_or_default().contains(
                "aggregate budget of 15000 ms was not split; the full budget remained available for retrieval"
            )
        }),
        "{warnings:?}"
    );
    assert!(
        !warnings.iter().any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .contains("was split into")
        }),
        "{warnings:?}"
    );
}

#[tokio::test]
async fn undated_fallback_fetches_when_no_provider_advertises_timestamps() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![
                undated("https://example.com/undated-one"),
                undated("https://example.com/undated-two"),
                undated("https://example.com/undated-three"),
            ],
        )],
        cfg.clone(),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![declared(
            DECLARED_DATE_FIELD_JSON_LD,
            "2024-06-02",
            DatePrecision::Day,
        )],
    };
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;

    assert_eq!(
        value["coverage"]["timestamp_capable_providers"],
        serde_json::json!([])
    );
    assert!(value["coverage"]["fetch_candidates"].as_u64().unwrap() >= 1);
    assert!(value["coverage"]["fetch_attempted"].as_u64().unwrap() >= 1);
    assert_eq!(value["coverage"]["fetch_invoked"], true);
    assert!(
        value["coverage"]["document_dates"]["sampled"]
            .as_u64()
            .unwrap()
            >= 1
    );
    assert!(fetcher.calls.load(Ordering::Relaxed) >= 1);
    assert!(!value["deltas"].as_array().unwrap().is_empty(), "{value}");
}

#[tokio::test]
async fn aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 100;
    let engines: Vec<Arc<dyn SearchEngine>> = vec![Arc::new(InterruptAfterFirstSearch {
        calls: AtomicUsize::new(0),
    })];
    let adapter = MetadataSearchAdapter::from_engines(engines, Duration::from_secs(5));
    let server = Arc::new(ServerState::with_adapter(cfg.clone(), Arc::new(adapter)));
    let query = meta_query("live", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, dir.path(), &query, None).await;

    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "retrieval_deadline_exhausted"
    );
    assert_eq!(value["coverage"]["no_temporal_claim"], false);
    assert_eq!(value["not_evidence_of_absence"], true);
    assert_eq!(value["coverage"]["not_evidence_of_absence"], true);
    let deadline_interrupted_count = value["retrieval_summary"]["deadline_interrupted_count"]
        .as_u64()
        .expect("deadline interruption count");
    assert!(deadline_interrupted_count >= 1);
    let warnings = value["warnings"].as_array().unwrap();
    assert_eq!(
        deadline_interrupted_count,
        deadline_interruption_warning_count(&value)
    );
    let deadline_warning = format!(
        "knowledge_brief_retrieval_deadline_exhausted: aggregate budget of {} ms was not split; the full budget remained available for retrieval; retrieval was interrupted before dated evidence could be compared; the absence of a delta is not evidence of no developments",
        cfg.search.timeout_ms.max(1)
    );
    assert!(warnings
        .iter()
        .any(|warning| warning.as_str() == Some(&deadline_warning)));
    assert!(!warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_no_dated_sources:")
    }));
    let typed = value["structured_warnings"]
        .as_array()
        .expect("typed warnings are always present");
    assert!(
        typed
            .iter()
            .any(|warning| warning["code"] == "retrieval_deadline_exhausted"),
        "the aggregate deadline must be typed: {typed:?}"
    );
    assert!(
        typed
            .iter()
            .all(|warning| warning["code"] != "unknown_warning"),
        "no brief-owned string may stay unclassified: {typed:?}"
    );
}

#[tokio::test]
async fn an_unopenable_index_states_the_typed_index_code() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, b"not a directory").unwrap();
    let path = blocker.join("index.sqlite");
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/a", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let query = meta_query("index", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, dir.path(), &query, None).await;

    assert_eq!(value["coverage"]["index_status"], "offline");
    assert!(
        value["warnings"].as_array().unwrap().iter().any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge index unavailable:")
        }),
        "{value}"
    );
    let typed = value["structured_warnings"]
        .as_array()
        .expect("typed warnings are always present");
    let typed_index = typed
        .iter()
        .find(|warning| warning["code"] == "index_unavailable")
        .expect("the index failure reaches the typed view");
    let message = typed_index["message"].as_str().unwrap_or_default();
    assert!(
        !message.starts_with("knowledge index"),
        "the typed message must not repeat the prefix: {message}"
    );
    assert!(
        typed
            .iter()
            .all(|warning| warning["code"] != "unknown_warning"),
        "no brief-owned string may stay unclassified: {typed:?}"
    );
}

#[tokio::test]
async fn aggregate_deadline_during_source_fetch_is_counted_and_not_no_dated_sources() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 500;
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/undated")],
        )],
        cfg.clone(),
    );
    let fetcher = PendingFetcher {
        calls: AtomicUsize::new(0),
    };
    let query = meta_query("live", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, dir.path(), &query, Some(&fetcher)).await;

    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "retrieval_deadline_exhausted"
    );
    assert_eq!(value["not_evidence_of_absence"], true);
    assert_eq!(value["coverage"]["not_evidence_of_absence"], true);
    assert_eq!(fetcher.calls.load(Ordering::Relaxed), 1);
    let deadline_interrupted_count = value["retrieval_summary"]["deadline_interrupted_count"]
        .as_u64()
        .expect("deadline interruption count");
    assert_eq!(
        deadline_interrupted_count,
        deadline_interruption_warning_count(&value)
    );
    assert!(deadline_interrupted_count >= 1);
    let warnings = value["warnings"].as_array().unwrap();
    let deadline_warning = format!(
        "knowledge_brief_retrieval_deadline_exhausted: aggregate budget of {} ms was not split; the full budget remained available for retrieval; retrieval was interrupted before dated evidence could be compared; the absence of a delta is not evidence of no developments",
        cfg.search.timeout_ms.max(1)
    );
    assert!(warnings
        .iter()
        .any(|warning| warning.as_str() == Some(&deadline_warning)));
    assert!(warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("source fetch deadline interrupted:")
    }));
    assert!(!warnings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_no_dated_sources:")
    }));
}

#[tokio::test]
async fn completed_live_retrieval_keeps_no_dated_sources_reason() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = AppConfig::default();
    cfg.search.timeout_ms = 500;
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/undated")],
        )],
        cfg.clone(),
    );
    let query = meta_query("live", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, dir.path(), &query, None).await;

    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert!(value["coverage"]["selected_cards"].as_u64().unwrap() >= 1);
    assert_eq!(value["coverage"]["dated"], 0);
    assert!(value["coverage"]["undated"].as_u64().unwrap() >= 1);
    assert_eq!(value["coverage"]["empty_state_reason"], "no_dated_sources");
    assert!(value.get("not_evidence_of_absence").is_none());
    assert!(value["coverage"].get("not_evidence_of_absence").is_none());
    assert_eq!(value["retrieval_summary"]["deadline_interrupted_count"], 0);
    assert!(
        !value["warnings"].as_array().unwrap().iter().any(|warning| {
            warning
                .as_str()
                .unwrap_or_default()
                .starts_with("knowledge_brief_retrieval_deadline_exhausted:")
        })
    );
}

#[tokio::test]
async fn resolved_cutoff_without_timestamp_provider_warns_in_mcp_response() {
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::success(
                "duckduckgo",
                vec![undated("https://example.com/undated")],
            )],
            AppConfig::default(),
        ),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            model_id: Some("gpt-6-luna".into()),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("mock-backed brief with a resolving model");
    assert_eq!(value["model_resolution"]["status"], "resolved");
    assert!(value["coverage"]["timestamp_capable_providers"]
        .as_array()
        .unwrap()
        .is_empty());
    let response = map_tool_result(Ok(value)).expect("successful MCP response");
    assert_eq!(response.is_error, Some(false));
    let payload = response.structured_content.expect("structured response");
    let warning = payload["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| {
            warning.starts_with("knowledge_brief_cutoff_unverifiable_no_timestamp_providers:")
        })
        .expect("cutoff unverifiability warning");
    assert!(warning.contains(payload["model_resolution"]["cutoff_date"].as_str().unwrap()));
    assert!(warning.contains(payload["model_resolution"]["precision"].as_str().unwrap()));
    assert!(warning.contains(payload["model_resolution"]["origin"].as_str().unwrap()));
    assert!(warning.contains("the dated comparison is unverified"));
}

#[tokio::test]
async fn date_accounting_matches_selected_cards_and_emitted_deltas() {
    let cards = vec![
        undated("https://undated.example.com/item"),
        dated("https://old.example.net/item", "2024-05-31"),
        dated("https://new.example.org/item", "2024-06-02"),
    ];
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::success("hn_algolia", cards)],
            AppConfig::default(),
        ),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("dated and undated results");
    assert_eq!(value["coverage"]["selected_cards"], 3);
    assert_eq!(value["coverage"]["dated"], 2);
    assert_eq!(value["coverage"]["undated"], 1);
    assert_eq!(
        value["coverage"]["dated"].as_u64().unwrap()
            + value["coverage"]["undated"].as_u64().unwrap(),
        3
    );
    assert_eq!(value["coverage"]["at_or_before_cutoff"], 1);
    assert_eq!(value["coverage"]["not_after_cutoff"], 1);
    assert_eq!(value["deltas"].as_array().unwrap().len(), 1);
    assert_eq!(value["coverage"]["empty_state_reason"], "deltas_emitted");
}

#[tokio::test]
async fn disabled_index_refresh_reports_disabled_and_creates_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let cfg = AppConfig::default();
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());
    let query = meta_query("index", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, &config_dir, &query, None).await;
    assert!(value["deltas"].as_array().unwrap().is_empty());
    assert_eq!(value["coverage"]["index_status"], "disabled");
    assert_eq!(value["coverage"]["empty_state_reason"], "index_disabled");
    assert_eq!(
        value["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(serde_json::Value::as_str)
            .filter(|warning| warning.starts_with("knowledge_brief_index_disabled:"))
            .count(),
        1
    );
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning.as_str().unwrap_or_default()
            == "index refresh did not search live; freshness is unverified"
    }));
    assert!(!config_dir.join("knowledge-delta").exists());
}

#[tokio::test]
async fn the_brief_publishes_typed_warnings_beside_the_strings() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let cfg = AppConfig::default();
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());
    let query = meta_query("index", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, &config_dir, &query, None).await;
    let strings: Vec<String> = value["warnings"]
        .as_array()
        .expect("string warnings")
        .iter()
        .filter_map(|warning| warning.as_str().map(str::to_string))
        .collect();
    let typed = value["structured_warnings"]
        .as_array()
        .expect("typed warnings are always present");
    assert!(!strings.is_empty());
    assert!(typed
        .iter()
        .any(|warning| warning["code"] == "index_disabled"));
    let typed_count: u64 = typed
        .iter()
        .map(|warning| warning["count"].as_u64().unwrap_or(1))
        .sum();
    assert_eq!(typed_count as usize, strings.len());
    for warning in typed {
        assert!(warning["severity"].as_str().is_some());
        assert!(warning["recommended_action"].as_str().is_some());
        assert!(!warning["message"]
            .as_str()
            .unwrap_or_default()
            .contains("knowledge_brief_"));
    }
}

#[tokio::test]
async fn a_live_brief_carries_the_typed_view_beside_an_unverifiable_cutoff() {
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::success(
                "duckduckgo",
                vec![undated("https://example.com/undated")],
            )],
            AppConfig::default(),
        ),
        brief(
            "widget-runtime",
            Some(override_with_precision("", "unknown")),
        ),
    )
    .await
    .expect("undated result is a completed search");
    assert_eq!(value["coverage"]["no_temporal_claim"], true);
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "no_cutoff_resolved"
    );
    let strings = value["warnings"].as_array().expect("string warnings");
    assert!(strings.iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_cutoff_unverifiable_no_timestamp_providers:")
    }));
    let typed = value["structured_warnings"]
        .as_array()
        .expect("typed warnings are always present");
    let undated_cutoff = typed
        .iter()
        .find(|warning| warning["code"] == "cutoff_unverifiable_no_timestamp_providers")
        .expect("the cutoff family reaches the typed view");
    assert_eq!(
        undated_cutoff["message"],
        "the caller declared an unknown cutoff (origin: caller_override) and no selected provider advertises result_timestamps, so no date was compared"
    );
    assert_eq!(
        typed.len(),
        strings.len(),
        "each distinct string warning has one typed entry"
    );
}

#[tokio::test]
async fn enabled_but_unseeded_index_reports_not_seeded() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());
    let query = meta_query("index", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, &config_dir, &query, None).await;
    assert_eq!(value["coverage"]["index_status"], "open");
    assert_eq!(value["coverage"]["empty_state_reason"], "index_not_seeded");
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_index_not_seeded:")
    }));
}

#[tokio::test]
async fn the_seeding_advice_differs_for_a_caller_who_already_retained() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());

    let unseeded = meta_brief(
        &server,
        &cfg,
        &config_dir,
        &meta_query("index", "2024-06-01", false, false),
        None,
    )
    .await;
    let unseeded_advice = unseeded["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_index_not_seeded:"))
        .expect("an unseeded index names the seeding step")
        .to_string();
    assert!(unseeded_advice.contains("a live call with retain: true is the seeding step"));
    assert!(
        unseeded_advice.contains("reports what it retained and what it skipped"),
        "the unseeded advice names the report the seeding call carries: {unseeded_advice}"
    );

    let retained = meta_brief(
        &server,
        &cfg,
        &config_dir,
        &meta_query("index", "2024-06-01", true, false),
        None,
    )
    .await;
    let retained_advice = retained["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_index_not_seeded:"))
        .expect("the index still reports its state")
        .to_string();
    assert_ne!(
        retained_advice, unseeded_advice,
        "the advice a caller that asked to retain differs from the advice a caller that did not"
    );
    assert!(retained_advice.contains("this call retained nothing"));
    assert!(
        retained_advice.contains("an index refresh selects no live candidates"),
        "the advice names the cause the index-mode call can have: {retained_advice}"
    );
    assert!(
        !retained_advice.contains("reports what it retained and what it skipped"),
        "a caller whose retain wrote nothing is told what happened, not what the next call will report: {retained_advice}"
    );
    assert_eq!(retained["retain"]["retained"], 0);
}

/// The index-mode advice names only what the call can have: an index refresh
/// selects no live candidates, so it retains nothing and skips nothing, and
/// the reason a retain skipped a candidate rides on the retain call itself.
#[tokio::test]
async fn the_index_not_seeded_advice_names_only_what_the_call_can_have() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());

    for retain in [false, true] {
        let value = meta_brief(
            &server,
            &cfg,
            &config_dir,
            &meta_query("index", "2024-06-01", retain, false),
            None,
        )
        .await;
        assert_eq!(value["coverage"]["empty_state_reason"], "index_not_seeded");
        let advice = value["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(serde_json::Value::as_str)
            .find(|warning| warning.starts_with("knowledge_brief_index_not_seeded:"))
            .expect("the unseeded index names its state")
            .to_string();
        assert!(
            !advice.contains("every selected delta was skipped"),
            "the index-mode advice names no skip reason: {advice}"
        );
        assert!(
            !advice.contains("no delta candidate was selected"),
            "the index-mode advice names no plan-derived reason: {advice}"
        );
        assert!(
            advice.contains("a live call with retain: true is the seeding step"),
            "the advice names the seeding step: {advice}"
        );
    }
}

#[tokio::test]
async fn seeded_index_without_a_post_cutoff_match_reports_no_matching_hits() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    index
        .retain(&[index_record(
            "before-cutoff",
            "Widget runtime old record",
            "old widget-runtime evidence",
            "2024-05-31",
        )])
        .unwrap();
    drop(index);
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());
    let query = meta_query("index", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, &config_dir, &query, None).await;
    assert_eq!(value["coverage"]["index_status"], "open");
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "no_matching_index_hits"
    );
}

#[tokio::test]
async fn prefer_live_index_rejection_does_not_claim_no_dated_comparison() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    index
        .retain(&[index_record(
            "before-cutoff",
            "Widget runtime old record",
            "old widget-runtime evidence",
            "2024-05-31",
        )])
        .unwrap();
    drop(index);
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());
    let value = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("prefer_live", "2024-06-01", false, false),
        None,
    )
    .await;
    assert_eq!(value["coverage"]["index_status"], "open");
    assert_eq!(value["coverage"]["selected_cards"], 0);
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "no_selected_sources"
    );
    let matching_warnings = value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .filter(|warning| warning.starts_with("knowledge_brief_no_selected_sources:"))
        .collect::<Vec<_>>();
    assert_eq!(matching_warnings.len(), 1);
    assert!(matching_warnings[0].contains("no live card was date-compared"));
    assert!(!matching_warnings[0].contains("no dated evidence was compared"));
    assert!(!value
        .to_string()
        .contains("all_sources_at_or_before_cutoff"));
}

#[tokio::test]
async fn stale_retained_index_reports_index_stale() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    cfg.knowledge_delta.index.retention_days = 1;
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    index
        .retain(&[index_record(
            "stale-record",
            "Widget runtime old record",
            "old widget-runtime evidence",
            "2024-05-31",
        )])
        .unwrap();
    drop(index);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute(
        "UPDATE candidate_events SET indexed_at = 1 WHERE kdelta_id = ?1",
        ["kdelta_stale-record"],
    )
    .unwrap();
    drop(conn);
    let server = state(vec![MockEngine::success("mock", vec![])], cfg.clone());
    let query = meta_query("index", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, &config_dir, &query, None).await;
    assert_eq!(value["coverage"]["index_status"], "open");
    assert_eq!(value["coverage"]["empty_state_reason"], "index_stale");
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_index_stale:")
    }));
}

#[cfg(unix)]
#[tokio::test]
async fn index_permission_warning_names_directory_and_required_mode() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("shared");
    std::fs::create_dir(&parent).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = parent.join("index.sqlite");
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let mut args = brief("widget-runtime", Some(override_day("2024-06-01")));
    args.refresh = Some("prefer_live".into());
    let value = run_knowledge_brief(
        state(vec![MockEngine::success("duckduckgo", vec![])], cfg),
        args,
    )
    .await
    .expect("shared-parent refusal is a warning");
    assert_eq!(value["coverage"]["index_status"], "offline");
    let warning = value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.contains("knowledge index directory"))
        .expect("directory permission warning");
    assert!(warning.contains(parent.to_str().unwrap()));
    assert!(warning.contains("0755"));
    assert!(warning.contains("0700"));
}

#[tokio::test]
async fn retain_uses_fetched_public_evidence_and_index_mode_is_offline() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.fetch.sanitize_output = false;
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/new", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let fetcher = FixedFetcher {
        calls: AtomicUsize::new(0),
        cacheable: true,
    };
    let cutoff = parse_caller_override(&override_day("2024-06-01")).unwrap();
    let query = BriefQuery {
        topic: "widget-runtime".into(),
        model_id: None,
        caller_cutoff: Some(cutoff),
        max_items: 8,
        max_chars: 6000,
        refresh: parse_refresh(None).unwrap(),
        retain: true,
        related_topics: false,
        language: None,
        partition: "anonymous".into(),
        cutoff_policy: CutoffPolicy::UpperBound,
    };
    let live = run_meta_brief(
        &BriefRun {
            adapter: server.adapter.as_ref(),
            config: &cfg,
            max_results_cap: cfg.search.max_results_cap,
            config_dir: dir.path().to_path_buf(),
            evidence_fetcher: Some(&fetcher),
        },
        &query,
    )
    .await
    .expect("live retain");
    assert_eq!(live["coverage"]["fetch_invoked"], true);
    assert_eq!(live["coverage"]["fetch_completed"], 1);
    assert_eq!(fetcher.calls.load(Ordering::Relaxed), 1);
    assert_eq!(
        live["deltas"][0]["excerpt"],
        "fetched public evidence passage"
    );
    assert!(!live["deltas"][0]["spans"].as_array().unwrap().is_empty());
    assert!(path.exists());
    assert_eq!(live["retain"]["requested"], true);
    assert_eq!(live["retain"]["retained"], 1);
    assert_eq!(live["retain"]["skipped"], 0);
    assert!(!live["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .any(|warning| warning.starts_with("knowledge_brief_nothing_retained:")));

    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    let hits = index.lookup("anonymous", "widget-runtime", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].record.title, "Widget runtime evidence source");
    assert_eq!(hits[0].record.excerpt, "fetched public evidence passage");
    let conn = rusqlite::Connection::open(&path).unwrap();
    let (stored_topic, stored_subject): (String, Option<String>) = conn
        .query_row(
            "SELECT topic, primary_subject FROM candidate_events WHERE kdelta_id = ?1",
            [&hits[0].record.kdelta_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(stored_topic, "");
    assert_ne!(stored_subject.as_deref(), Some("widget-runtime"));
    conn.execute(
        "UPDATE candidate_events SET trust = 'trusted' WHERE kdelta_id = ?1",
        [&hits[0].record.kdelta_id],
    )
    .unwrap();
    drop(conn);
    drop(index);

    let offline = state(
        vec![MockEngine::failure("mock", MockFailure::Network)],
        cfg.clone(),
    );
    let indexed = run_meta_brief(
        &BriefRun {
            adapter: offline.adapter.as_ref(),
            config: &cfg,
            max_results_cap: cfg.search.max_results_cap,
            config_dir: dir.path().to_path_buf(),
            evidence_fetcher: None,
        },
        &BriefQuery {
            refresh: parse_refresh(Some("index")).unwrap(),
            retain: false,
            ..query
        },
    )
    .await
    .expect("index mode does not require live retrieval");
    assert_eq!(indexed["coverage"]["index_status"], "open");
    assert_eq!(indexed["deltas"][0]["provenance"], "index_only");
    assert_eq!(indexed["deltas"][0]["precision"], "day");
    assert_eq!(indexed["deltas"][0]["trust"], "external_untrusted");
}

#[tokio::test]
async fn retain_plans_from_selected_deltas_before_the_output_budget() {
    let engines = || {
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/new", "2024-06-02")],
        )]
    };
    let full = run_knowledge_brief(
        state(engines(), AppConfig::default()),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("unbounded delta");
    let delta_chars = full["deltas"][0]["payload_chars"].as_u64().unwrap() as usize;

    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.fetch.sanitize_output = false;
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(engines(), cfg.clone());
    let fetcher = FixedFetcher {
        calls: AtomicUsize::new(0),
        cacheable: true,
    };
    let query = BriefQuery {
        topic: "widget-runtime".into(),
        model_id: None,
        caller_cutoff: Some(parse_caller_override(&override_day("2024-06-01")).unwrap()),
        max_items: 8,
        max_chars: delta_chars - 1,
        refresh: parse_refresh(None).unwrap(),
        retain: true,
        related_topics: false,
        language: None,
        partition: "anonymous".into(),
        cutoff_policy: CutoffPolicy::UpperBound,
    };
    let bounded = run_meta_brief(
        &BriefRun {
            adapter: server.adapter.as_ref(),
            config: &cfg,
            max_results_cap: cfg.search.max_results_cap,
            config_dir: dir.path().to_path_buf(),
            evidence_fetcher: Some(&fetcher),
        },
        &query,
    )
    .await
    .expect("live retain with bounded output");
    assert!(bounded["deltas"].as_array().unwrap().is_empty());
    assert_eq!(bounded["budget_exhausted"], true);
    assert_eq!(bounded["retain"]["retained"], 1);
    assert_eq!(bounded["retain"]["skipped"], 0);
    assert!(!bounded["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .any(|warning| warning.starts_with("knowledge_brief_nothing_retained:")));
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    assert_eq!(
        index
            .lookup("anonymous", "widget-runtime", 10)
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn default_index_path_follows_the_active_config_file() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("custom").join("config.toml");
    std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
    std::fs::write(&config_path, "[knowledge_delta.index]\nenabled = true\n").unwrap();
    let cfg = AppConfig::load(&config_path).unwrap();
    assert_eq!(cfg.config_dir(), config_path.parent().unwrap());

    let value = run_knowledge_brief(
        state(Vec::new(), cfg),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            cutoff_override: Some(override_day("2024-06-01")),
            refresh: Some("index".into()),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("index refresh opens the configured default index");
    assert_eq!(value["coverage"]["index_status"], "open");
    assert_eq!(value["coverage"]["empty_state_reason"], "index_not_seeded");
    let index_path = config_path
        .parent()
        .unwrap()
        .join("knowledge-delta")
        .join("anonymous")
        .join("index.sqlite");
    assert!(
        index_path.is_file(),
        "default index should be created under the active config directory: {}",
        index_path.display()
    );
}

#[tokio::test]
async fn live_call_does_not_open_the_index_and_disabled_retain_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.sqlite");
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let live = run_knowledge_brief(
        state(
            vec![MockEngine::success(
                "mock",
                vec![dated("https://example.com/new", "2024-06-02")],
            )],
            cfg,
        ),
        brief("widget-runtime", Some(override_day("2024-06-01"))),
    )
    .await
    .expect("live");
    assert_eq!(live["coverage"]["index_status"], "not_opened");
    assert_eq!(live["coverage"]["fetch_invoked"], true);
    assert_eq!(live["coverage"]["fetch_attempted"], 1);
    assert_eq!(live["coverage"]["fetch_completed"], 0);
    assert!(!path.exists());

    let rejected = run_knowledge_brief(
        state(
            vec![MockEngine::success("mock", vec![])],
            AppConfig::default(),
        ),
        KnowledgeBriefArgs {
            retain: true,
            ..brief("widget-runtime", Some(override_day("2024-06-01")))
        },
    )
    .await;
    assert!(
        rejected.is_err(),
        "retain without an enabled index must be rejected"
    );
}

#[tokio::test]
async fn retain_skips_fetched_evidence_not_marked_cacheable() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/new", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let fetcher = FixedFetcher {
        calls: AtomicUsize::new(0),
        cacheable: false,
    };
    let query = BriefQuery {
        topic: "widget-runtime".into(),
        model_id: None,
        caller_cutoff: Some(parse_caller_override(&override_day("2024-06-01")).unwrap()),
        max_items: 8,
        max_chars: 6000,
        refresh: parse_refresh(None).unwrap(),
        retain: true,
        related_topics: false,
        language: None,
        partition: "anonymous".into(),
        cutoff_policy: CutoffPolicy::UpperBound,
    };
    let live = run_meta_brief(
        &BriefRun {
            adapter: server.adapter.as_ref(),
            config: &cfg,
            max_results_cap: cfg.search.max_results_cap,
            config_dir: dir.path().to_path_buf(),
            evidence_fetcher: Some(&fetcher),
        },
        &query,
    )
    .await
    .expect("live brief with non-cacheable fetch");
    assert_eq!(live["coverage"]["fetch_completed"], 1);
    assert_eq!(fetcher.calls.load(Ordering::Relaxed), 1);
    assert_eq!(
        live["deltas"][0]["excerpt"],
        "fetched public evidence passage"
    );
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    assert!(index
        .lookup("anonymous", "widget-runtime", 10)
        .unwrap()
        .is_empty());
    assert_eq!(live["retain"]["requested"], true);
    assert_eq!(live["retain"]["retained"], 0);
    assert_eq!(live["retain"]["skipped"], 1);
    assert_eq!(
        live["retain"]["skipped_reasons"]["evidence_not_cacheable"],
        1
    );
    let warning = live["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("a retain that writes nothing says so");
    assert!(warning.contains("evidence_not_cacheable"));
}

#[tokio::test]
async fn cold_start_enable_seed_restart_and_related_reuse() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let disabled_cfg = AppConfig::default();
    let disabled_server = state(
        vec![MockEngine::success("hn_algolia", vec![])],
        disabled_cfg.clone(),
    );
    let rejected = run_knowledge_brief(
        Arc::clone(&disabled_server),
        KnowledgeBriefArgs {
            retain: true,
            ..brief("widget-runtime", Some(override_day("2024-06-01")))
        },
    )
    .await;
    assert!(rejected.is_err());
    let disabled_query = meta_query("live", "2024-06-01", true, false);
    let disabled = meta_brief(
        &disabled_server,
        &disabled_cfg,
        &config_dir,
        &disabled_query,
        None,
    )
    .await;
    assert_eq!(disabled["coverage"]["index_status"], "disabled");
    assert!(!config_dir.join("knowledge-delta").exists());

    let path = private_index_path(dir.path());
    let mut cfg = disabled_cfg;
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "hn_algolia",
            vec![dated("https://example.com/bridge", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let fetcher = BridgeFetcher;
    let live_query = meta_query("live", "2024-06-01", true, false);
    let live = meta_brief(&server, &cfg, &config_dir, &live_query, Some(&fetcher)).await;
    assert_eq!(live["deltas"].as_array().unwrap().len(), 1);
    assert!(path.exists());
    let live_delta = &live["deltas"][0];
    let retained_id = live_delta["id"].as_str().unwrap().to_string();
    assert_eq!(live_delta["trust"], "external_untrusted");
    assert_eq!(live_delta["date_basis"], "publication");
    drop(live);
    drop(server);

    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    index
        .retain(&[index_record(
            "neighbor",
            "Zebra-lib companion update",
            "pkg:zebra-lib provides a standalone dependency feature",
            "2024-06-03",
        )])
        .unwrap();
    drop(index);

    let restarted_server = state(vec![MockEngine::success("hn_algolia", vec![])], cfg.clone());
    let index_query = meta_query("index", "2024-06-01", false, false);
    let indexed = meta_brief(&restarted_server, &cfg, &config_dir, &index_query, None).await;
    assert_eq!(indexed["deltas"][0]["id"], retained_id);
    assert_eq!(indexed["deltas"][0]["provenance"], "index_only");
    assert_eq!(indexed["deltas"][0]["trust"], "external_untrusted");
    assert_eq!(indexed["deltas"][0]["date_basis"], "publication");
    assert_eq!(indexed["deltas"][0]["precision"], "day");

    let related_query = meta_query("index", "2024-06-01", false, true);
    let related = meta_brief(&restarted_server, &cfg, &config_dir, &related_query, None).await;
    assert_eq!(related["coverage"]["expansion"], "added");
    let neighbor = related["deltas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|delta| delta["expanded"] == true)
        .expect("related indexed neighbor");
    assert!(!neighbor["spans"].as_array().unwrap().is_empty());
    assert!(neighbor["spans"][0]["span"].as_str().is_some());
    for value in [&indexed, &related] {
        assert_eq!(value["retrieval_summary"]["source"], "index");
        assert_eq!(
            value["coverage"]["selected_providers"],
            serde_json::json!([])
        );
        assert_eq!(
            value["coverage"]["timestamp_capable_providers"],
            serde_json::json!([])
        );
        assert!(
            !value["warnings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|warning| warning
                    .as_str()
                    .unwrap_or_default()
                    .starts_with("knowledge_brief_cutoff_unverifiable_no_timestamp_providers:")),
            "index-only reads emit no no-timestamp-provider warning: {value}"
        );
    }
}

#[tokio::test]
async fn ordinary_live_call_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::success(
            "hn_algolia",
            vec![dated("https://example.com/new", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let query = meta_query("live", "2024-06-01", false, false);
    let value = meta_brief(&server, &cfg, &config_dir, &query, None).await;
    assert_eq!(value["coverage"]["index_status"], "not_opened");
    assert!(!config_dir
        .join("knowledge-delta")
        .join("anonymous")
        .join("index.sqlite")
        .exists());
}

fn derived_model_cards() -> Vec<MockResult> {
    vec![
        dated("https://example.org/glm-release", "2026-08-01"),
        dated("https://example.org/glm-coverage", "2026-09-01"),
    ]
}

#[tokio::test]
async fn a_release_dated_model_emits_deltas_after_its_derived_bound() {
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::success("hn_algolia", derived_model_cards())],
            AppConfig::default(),
        ),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            model_id: Some("glm-5.3".into()),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("brief with a derived cutoff");

    let resolution = &value["model_resolution"];
    assert_eq!(resolution["status"], "resolved");
    assert_eq!(resolution["cutoff_date"], "2026-08-14");
    assert_eq!(resolution["cutoff_basis"], "derived");
    assert_eq!(resolution["confidence"], "medium");
    assert_eq!(resolution["provider_official"], false);
    assert_eq!(resolution["origin"], "models_dev");
    assert_eq!(
        resolution["derivation"]["policy"],
        "release_date_upper_bound"
    );
    assert_eq!(resolution["derivation"]["policy_version"], 1);
    assert_eq!(resolution["derivation"]["offset_days"], 0);
    assert_eq!(
        resolution["derivation"]["inputs"]["release_date"],
        "2026-08-14"
    );

    let deltas = value["deltas"].as_array().expect("deltas");
    assert_eq!(deltas.len(), 1, "only the card after the bound is a delta");
    assert_eq!(deltas[0]["temporal_relationship"], "after_cutoff");
    assert_eq!(deltas[0]["cutoff_confidence"], "medium");
    assert_eq!(deltas[0]["urls"][0], "https://example.org/glm-coverage");
    assert_eq!(value["coverage"]["at_or_before_cutoff"], 1);
    assert_eq!(value["coverage"]["empty_state_reason"], "deltas_emitted");
    assert!(value["warnings"]
        .as_array()
        .expect("warnings")
        .iter()
        .any(|warning| warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_cutoff_derived:")));
}

async fn published_only_response(model_id: &str, cutoff_policy: Option<&str>) -> serde_json::Value {
    run_knowledge_brief(
        state(
            vec![MockEngine::success("hn_algolia", derived_model_cards())],
            AppConfig::default(),
        ),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            model_id: Some(model_id.into()),
            cutoff_policy: cutoff_policy.map(str::to_string),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("knowledge brief response")
}

async fn model_resolution_for(model_id: &str) -> serde_json::Value {
    model_resolution_for_with_policy(Some(model_id), None).await
}

async fn model_resolution_for_with_policy(
    model_id: Option<&str>,
    cutoff_policy: Option<&str>,
) -> serde_json::Value {
    let value = run_knowledge_brief(
        state(Vec::new(), AppConfig::default()),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            model_id: model_id.map(str::to_string),
            cutoff_policy: cutoff_policy.map(str::to_string),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("model resolution returns a normal brief envelope");
    value["model_resolution"].clone()
}

#[tokio::test]
async fn model_resolution_output_uses_canonical_ids_and_preserves_the_supplied_spelling() {
    struct Probe {
        name: &'static str,
        model_id: Option<&'static str>,
        cutoff_policy: Option<&'static str>,
        supplied_model_id: Option<&'static str>,
        model_id_expected: Option<&'static str>,
        status: &'static str,
        cutoff_basis: Option<&'static str>,
        cutoff_date: Option<&'static str>,
        candidates: Option<&'static [&'static str]>,
    }

    const PROBES: &[Probe] = &[
        Probe {
            name: "m01_exact",
            model_id: Some("gpt-4o"),
            cutoff_policy: None,
            supplied_model_id: Some("gpt-4o"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m02_upper",
            model_id: Some("GPT-4O"),
            cutoff_policy: None,
            supplied_model_id: Some("GPT-4O"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m03_dot",
            model_id: Some("gpt.4o"),
            cutoff_policy: None,
            supplied_model_id: Some("gpt.4o"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m04_slash",
            model_id: Some("openai/gpt-4o"),
            cutoff_policy: None,
            supplied_model_id: Some("openai/gpt-4o"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m05_tilde_slash",
            model_id: Some("~openai/gpt-4o"),
            cutoff_policy: None,
            supplied_model_id: Some("~openai/gpt-4o"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m06_free",
            model_id: Some("gpt-4o:free"),
            cutoff_policy: None,
            supplied_model_id: Some("gpt-4o:free"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m13_whitespace",
            model_id: Some("  gpt-4o  "),
            cutoff_policy: None,
            supplied_model_id: Some("gpt-4o"),
            model_id_expected: Some("gpt-4o"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2023-09"),
            candidates: None,
        },
        Probe {
            name: "m08_conflicted",
            model_id: Some("DeepSeek-V3.2-Exp"),
            cutoff_policy: None,
            supplied_model_id: Some("DeepSeek-V3.2-Exp"),
            model_id_expected: Some("DeepSeek-V3.2-Exp"),
            status: "unresolved_conflict",
            cutoff_basis: None,
            cutoff_date: None,
            candidates: None,
        },
        Probe {
            name: "m21_alias_resolved",
            model_id: Some("DeepSeek-V3-1-Terminus"),
            cutoff_policy: None,
            supplied_model_id: Some("DeepSeek-V3-1-Terminus"),
            model_id_expected: Some("DeepSeek-V3.1-Terminus"),
            status: "resolved",
            cutoff_basis: Some("derived"),
            cutoff_date: Some("2025-09-29"),
            candidates: None,
        },
        Probe {
            name: "m22_alias_published_only",
            model_id: Some("DeepSeek-V3-1-Terminus"),
            cutoff_policy: Some("published_only"),
            supplied_model_id: Some("DeepSeek-V3-1-Terminus"),
            model_id_expected: Some("DeepSeek-V3.1-Terminus"),
            status: "no_published_cutoff",
            cutoff_basis: None,
            cutoff_date: None,
            candidates: None,
        },
        Probe {
            name: "m07_verified",
            model_id: Some("claude-sonnet-5-5"),
            cutoff_policy: None,
            supplied_model_id: Some("claude-sonnet-5-5"),
            model_id_expected: Some("claude-sonnet-5-5"),
            status: "resolved",
            cutoff_basis: Some("published"),
            cutoff_date: Some("2026-06"),
            candidates: None,
        },
        Probe {
            name: "m11_unknown",
            model_id: Some("gpt-5-nonexistent-model"),
            cutoff_policy: None,
            supplied_model_id: Some("gpt-5-nonexistent-model"),
            model_id_expected: None,
            status: "unknown",
            cutoff_basis: None,
            cutoff_date: None,
            candidates: Some(&["gpt-5"]),
        },
        Probe {
            name: "m17_no_model",
            model_id: None,
            cutoff_policy: None,
            supplied_model_id: None,
            model_id_expected: None,
            status: "unknown",
            cutoff_basis: None,
            cutoff_date: None,
            candidates: None,
        },
    ];

    let mut resolutions = Vec::new();
    for probe in PROBES {
        let resolution =
            model_resolution_for_with_policy(probe.model_id, probe.cutoff_policy).await;
        assert_eq!(
            resolution["supplied_model_id"].as_str(),
            probe.supplied_model_id,
            "{}.supplied_model_id",
            probe.name
        );
        assert_eq!(
            resolution["model_id"].as_str(),
            probe.model_id_expected,
            "{}.model_id",
            probe.name
        );
        assert_eq!(resolution["status"], probe.status, "{}", probe.name);
        assert_eq!(
            resolution["cutoff_basis"].as_str(),
            probe.cutoff_basis,
            "{}.cutoff_basis",
            probe.name
        );
        assert_eq!(
            resolution["cutoff_date"].as_str(),
            probe.cutoff_date,
            "{}.cutoff_date",
            probe.name
        );
        let candidates: Option<Vec<&str>> = resolution["candidates"].as_array().map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect()
        });
        assert_eq!(
            candidates,
            probe.candidates.map(<[&str]>::to_vec),
            "{}.candidates",
            probe.name
        );
        resolutions.push(resolution);
    }

    assert_eq!(resolutions[6]["model_id"], "gpt-4o");
    assert_ne!(resolutions[6]["model_id"], "  gpt-4o  ");
    assert_eq!(resolutions[8]["model_id"], resolutions[9]["model_id"]);
}

#[tokio::test]
async fn model_id_spelling_matrix_preserves_published_and_derived_cutoffs() {
    let canonical = model_resolution_for("claude-sonnet-4-6").await;
    assert_eq!(canonical["status"], "resolved");
    for model_id in [
        "claude-sonnet-4.6",
        "Claude-Sonnet-4.6",
        "anthropic/claude-sonnet-4.6",
        "~anthropic/claude-sonnet-4-6",
        "anthropic/claude-sonnet-4-6:free",
    ] {
        let resolution = model_resolution_for(model_id).await;
        assert_eq!(resolution["status"], "resolved", "{model_id}");
        for field in [
            "cutoff_date",
            "precision",
            "origin",
            "provider_official",
            "cutoff_basis",
            "confidence",
            "derivation",
        ] {
            assert_eq!(
                resolution.get(field),
                canonical.get(field),
                "{model_id}.{field}"
            );
        }
    }

    let derived = model_resolution_for("glm-5.3").await;
    let normalized_derived = model_resolution_for("GLM-5.3").await;
    assert_eq!(derived["status"], "resolved");
    assert_eq!(derived["cutoff_basis"], "derived");
    assert_eq!(derived["provider_official"], false);
    assert_eq!(normalized_derived["cutoff_date"], derived["cutoff_date"]);
    assert_eq!(normalized_derived["derivation"], derived["derivation"]);
    assert_eq!(normalized_derived["provider_official"], false);
}

#[tokio::test]
async fn caller_override_reports_caller_override_basis_and_unknown_confidence() {
    let value = run_knowledge_brief(
        state(Vec::new(), AppConfig::default()),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            model_id: Some("totally-unknown-model-xyz".into()),
            cutoff_override: Some(override_day("2025-06-01")),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("caller override resolves a cutoff");
    assert_eq!(value["model_resolution"]["cutoff_basis"], "caller_override");
    assert_eq!(value["model_resolution"]["provider_official"], false);
    assert_eq!(value["model_resolution"]["confidence"], "unknown");
}

#[tokio::test]
async fn space_separated_model_id_hints_candidates_without_resolving() {
    for (model_id, expected) in [
        ("gpt 5.5", "gpt-5.5"),
        ("claude sonnet 5.5", "claude-sonnet-5-5"),
    ] {
        let resolution = model_resolution_for(model_id).await;
        assert_eq!(resolution["status"], "unknown", "{model_id}");
        assert!(resolution["model_id"].is_null(), "{model_id}");
        assert!(resolution.get("cutoff_date").is_none(), "{model_id}");
        assert!(resolution.get("cutoff_basis").is_none(), "{model_id}");
        assert!(resolution.get("derivation").is_none(), "{model_id}");
        let candidates: Vec<String> = resolution["candidates"]
            .as_array()
            .unwrap_or_else(|| panic!("{model_id} suggests dash-spelled candidates"))
            .iter()
            .map(|candidate| candidate.as_str().unwrap().to_string())
            .collect();
        assert!(candidates.len() <= 3, "{model_id}: {candidates:?}");
        let mut sorted = candidates.clone();
        sorted.sort_unstable();
        assert_eq!(candidates, sorted, "{model_id}");
        assert!(
            candidates.iter().any(|candidate| candidate == expected),
            "{model_id}: {candidates:?}"
        );
    }
}

#[tokio::test]
async fn underscore_separated_model_id_hints_candidates_without_resolving() {
    let resolution = model_resolution_for("gpt_5.5").await;
    assert_eq!(resolution["status"], "unknown");
    assert!(resolution["model_id"].is_null());
    assert!(resolution.get("cutoff_date").is_none());
    assert!(resolution.get("cutoff_basis").is_none());
    assert!(resolution.get("derivation").is_none());
    let candidates: Vec<String> = resolution["candidates"]
        .as_array()
        .expect("underscore spelling suggests dash-spelled candidates")
        .iter()
        .map(|candidate| candidate.as_str().unwrap().to_string())
        .collect();
    assert!(candidates.len() <= 3, "{candidates:?}");
    let mut sorted = candidates.clone();
    sorted.sort_unstable();
    assert_eq!(candidates, sorted);
    assert!(candidates.iter().any(|candidate| candidate == "gpt-5.5"));

    let near_miss = model_resolution_for("claude-sonnet-5.4").await;
    assert_eq!(near_miss["status"], "unknown");
    let near_candidates: Vec<String> = near_miss["candidates"]
        .as_array()
        .expect("dash near miss keeps its candidate list")
        .iter()
        .map(|candidate| candidate.as_str().unwrap().to_string())
        .collect();
    assert_eq!(near_candidates, vec!["claude-sonnet-5".to_string()]);
}

#[tokio::test]
async fn conflicted_model_reports_its_conflict_without_candidates() {
    let resolution = model_resolution_for("claude-opus-4-1").await;
    assert_eq!(resolution["status"], "unresolved_conflict");
    assert_eq!(resolution["cutoff_disposition"], "unresolved_conflict");
    assert_eq!(resolution["origin"], "unknown");
    assert!(!resolution["note"].as_str().unwrap_or_default().is_empty());
    assert!(!resolution["source_url"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(resolution.get("candidates").is_none());
}

#[tokio::test]
async fn unknown_model_reports_sorted_candidates_without_resolving_snapshot_ids() {
    let snapshot = model_resolution_for("claude-sonnet-4-6-20250929").await;
    assert_eq!(snapshot["status"], "unknown");
    assert!(snapshot.get("cutoff_date").is_none());
    let candidates: Vec<String> = snapshot["candidates"]
        .as_array()
        .expect("dated snapshot suggests catalog candidates")
        .iter()
        .map(|candidate| candidate.as_str().unwrap().to_string())
        .collect();
    assert!(!candidates.is_empty());
    assert!(candidates.len() <= 3);
    let mut sorted = candidates.clone();
    sorted.sort_unstable();
    assert_eq!(candidates, sorted);
    assert!(candidates
        .iter()
        .any(|candidate| candidate == "claude-sonnet-4-6"));

    let unknown = model_resolution_for("totally-unknown-model-xyz").await;
    assert_eq!(unknown["status"], "unknown");
    assert!(unknown.get("candidates").is_none());
    assert!(unknown.get("cutoff_disposition").is_none());
}

#[tokio::test]
async fn published_only_distinguishes_known_cutoffless_rows_from_unlisted_ids() {
    let known = published_only_response("DeepSeek-V3.1-Terminus", Some("published_only")).await;
    let resolution = &known["model_resolution"];
    assert_eq!(resolution["model_id"], "DeepSeek-V3.1-Terminus");
    assert_eq!(resolution["status"], "no_published_cutoff");
    assert_eq!(resolution["origin"], "unknown");
    assert_eq!(resolution["provider_official"], false);
    assert_eq!(resolution["cutoff_disposition"], "no_published_cutoff");
    assert_eq!(resolution["policy"], "published_only");
    assert!(resolution.get("candidates").is_none());

    let unknown =
        published_only_response("totally-unknown-model-xyz", Some("published_only")).await;
    let resolution = &unknown["model_resolution"];
    assert_eq!(resolution["status"], "unknown");
    assert!(resolution.get("cutoff_disposition").is_none());
    assert!(resolution.get("candidates").is_none());

    let ambiguous = published_only_response("QWEN3-14B", Some("published_only")).await;
    let resolution = &ambiguous["model_resolution"];
    assert_eq!(resolution["status"], "unknown");
    let candidates = resolution["candidates"]
        .as_array()
        .expect("ambiguous published-only id keeps its catalog candidates");
    assert!(candidates
        .iter()
        .any(|candidate| candidate.as_str() == Some("Qwen3-14B")));
    assert!(candidates
        .iter()
        .any(|candidate| candidate.as_str() == Some("qwen3-14b")));
}

#[tokio::test]
async fn published_only_matches_the_pinned_response_body_bytes() {
    const CATALOG_AS_OF: &str = "2026-12-01";
    const MODELS: [&str; 3] = ["gpt-4o", "DeepSeek-V3.1-Terminus", "glm-5.3"];

    let catalog_as_of = eggsearch::meta::knowledge_delta::bundled_cutoff_snapshot().as_of();
    assert_eq!(catalog_as_of, Some(CATALOG_AS_OF));

    let mut response_bodies = std::collections::BTreeMap::new();
    let mut responses = std::collections::BTreeMap::new();
    for model_id in MODELS {
        let response = published_only_response(model_id, Some("published_only")).await;
        assert_eq!(
            response["model_resolution"]["catalog_as_of"], CATALOG_AS_OF,
            "{model_id}"
        );
        response_bodies.insert(
            model_id.to_string(),
            serde_json::to_string(&response).expect("serialized response body"),
        );
        responses.insert(model_id.to_string(), response);
    }

    assert_eq!(
        responses["gpt-4o"]["model_resolution"]["status"],
        "resolved"
    );
    assert_eq!(
        responses["gpt-4o"]["model_resolution"]["cutoff_date"],
        "2023-09"
    );
    assert_eq!(
        responses["glm-5.3"]["model_resolution"]["status"],
        "no_published_cutoff"
    );
    assert_eq!(
        responses["glm-5.3"]["model_resolution"]["cutoff_disposition"],
        "no_published_cutoff"
    );
    assert_eq!(
        responses["DeepSeek-V3.1-Terminus"]["model_resolution"]["status"],
        "no_published_cutoff"
    );
    assert_eq!(
        responses["DeepSeek-V3.1-Terminus"]["model_resolution"]["cutoff_disposition"],
        "no_published_cutoff"
    );
    let ladder_only = published_only_response("DeepSeek-V3.1-Terminus", None).await;
    assert_eq!(ladder_only["model_resolution"]["status"], "resolved");
    assert_eq!(ladder_only["model_resolution"]["cutoff_basis"], "derived");

    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/m010/published-only-responses.json");
    if std::env::var_os("EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE").is_some() {
        std::fs::create_dir_all(fixture_path.parent().expect("fixture directory"))
            .expect("create fixture directory");
        let fixture = serde_json::json!({
            "catalog_as_of": CATALOG_AS_OF,
            "responses": response_bodies.clone(),
        });
        std::fs::write(
            &fixture_path,
            serde_json::to_vec_pretty(&fixture).expect("serialize fixture"),
        )
        .expect("write live mock response fixture");
        return;
    }

    let fixture: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&fixture_path).expect("read pinned response fixture"),
    )
    .expect("parse pinned response fixture");
    assert_eq!(fixture["catalog_as_of"], CATALOG_AS_OF);
    for model_id in MODELS {
        let expected = fixture["responses"][model_id]
            .as_str()
            .expect("fixture contains the whole response body");
        let actual = response_bodies
            .get(model_id)
            .expect("live mock response was collected");
        assert_eq!(actual.as_bytes(), expected.as_bytes(), "{model_id}");
    }
}

#[tokio::test]
async fn an_unknown_cutoff_policy_is_a_repairable_error() {
    let error = run_knowledge_brief(
        state(Vec::new(), AppConfig::default()),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            cutoff_policy: Some("latest".into()),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect_err("an unsupported policy fails closed");
    assert_eq!(error.code().as_str(), "invalid_semantic_value");
    let result = map_tool_result(Err(error)).expect("repairable MCP tool error");
    let payload = result.structured_content.expect("error payload");
    assert_eq!(payload["repair"]["field"], "cutoff_policy");
    assert_eq!(
        payload["repair"]["accepted"],
        serde_json::json!(["upper_bound", "published_only"])
    );
}
#[tokio::test]
async fn the_no_cutoff_warning_names_the_recovery_argument() {
    let value = run_knowledge_brief(
        state(
            vec![MockEngine::success(
                "mock",
                vec![dated("https://example.com/new", "2024-06-02")],
            )],
            AppConfig::default(),
        ),
        KnowledgeBriefArgs {
            topic: "widget-runtime".into(),
            ..KnowledgeBriefArgs::default()
        },
    )
    .await
    .expect("an omitted model and cutoff is not a failure");
    assert_eq!(
        value["coverage"]["empty_state_reason"],
        "no_cutoff_resolved"
    );
    assert_eq!(value["coverage"]["no_temporal_claim"], true);
    let warning = value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_no_cutoff_resolved:"))
        .expect("no_cutoff_resolved warning");
    assert!(
        warning.contains("cutoff_override"),
        "warning names the argument: {warning}"
    );
    for field in ["date", "precision", "source", "reason"] {
        assert!(warning.contains(field), "warning names {field}: {warning}");
    }
}

struct UncacheableDeclaringFetcher {
    calls: AtomicUsize,
    declared: Vec<DeclaredPublicationDate>,
}

impl KnowledgeEvidenceFetcher for UncacheableDeclaringFetcher {
    fn fetch<'a>(&'a self, _url: &'a str, _topic: &'a str) -> EvidenceFetchFuture<'a> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        let declared = self.declared.clone();
        Box::pin(async move {
            Ok(FetchedEvidence {
                excerpt: "fetched passage declares a publication date".into(),
                source_title: Some("Declared date source".into()),
                spans: Vec::new(),
                cacheable: false,
                source_truncated: false,
                declared_dates: declared,
            })
        })
    }
}

struct FailingFetcher {
    calls: AtomicUsize,
}

impl KnowledgeEvidenceFetcher for FailingFetcher {
    fn fetch<'a>(&'a self, _url: &'a str, _topic: &'a str) -> EvidenceFetchFuture<'a> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        Box::pin(async { Err("bounded web fetch failed".to_string()) })
    }
}

struct DeclaringFetcher {
    calls: AtomicUsize,
    declared: Vec<DeclaredPublicationDate>,
}

impl KnowledgeEvidenceFetcher for DeclaringFetcher {
    fn fetch<'a>(&'a self, _url: &'a str, _topic: &'a str) -> EvidenceFetchFuture<'a> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        let declared = self.declared.clone();
        Box::pin(async move {
            Ok(FetchedEvidence {
                excerpt: "fetched passage declares a publication date".into(),
                source_title: Some("Declared date source".into()),
                spans: Vec::new(),
                cacheable: true,
                source_truncated: false,
                declared_dates: declared,
            })
        })
    }
}

fn declared(field: &str, date: &str, precision: DatePrecision) -> DeclaredPublicationDate {
    DeclaredPublicationDate {
        field: field.to_string(),
        date: date.to_string(),
        precision,
    }
}

#[tokio::test]
async fn a_document_declared_date_dates_an_undated_card() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/declared")],
        )],
        cfg.clone(),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![declared(
            DECLARED_DATE_FIELD_JSON_LD,
            "2024-06-02",
            DatePrecision::Day,
        )],
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;
    let deltas = live["deltas"].as_array().unwrap();
    assert_eq!(deltas.len(), 1, "{live}");
    assert_eq!(deltas[0]["date_basis"], "publication");
    assert_eq!(deltas[0]["date_source"], "document_metadata");
    assert_eq!(deltas[0]["precision"], "day");
    assert_eq!(deltas[0]["temporal_relationship"], "after_cutoff");
    assert_eq!(deltas[0]["conflicted"], false);
    assert_eq!(live["coverage"]["empty_state_reason"], "deltas_emitted");
    assert_eq!(live["coverage"]["dated"], 1);
    assert_eq!(live["coverage"]["undated"], 0);
    assert_eq!(live["coverage"]["document_dates"]["sampled"], 1);
    assert_eq!(live["coverage"]["document_dates"]["declared"], 1);
    assert_eq!(live["coverage"]["document_dates"]["used"], 1);
    assert_eq!(
        live["coverage"]["document_dates"]["fields"][DECLARED_DATE_FIELD_JSON_LD],
        1
    );
    assert_eq!(fetcher.calls.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn a_provider_timestamp_keeps_the_provider_index_source() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/provider", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![declared(
            DECLARED_DATE_FIELD_ARTICLE_PUBLISHED,
            "2024-06-03",
            DatePrecision::Day,
        )],
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;
    assert_eq!(live["deltas"][0]["date_source"], "provider_index");
    assert_eq!(live["coverage"]["document_dates"]["sampled"], 0);
    assert_eq!(live["coverage"]["document_dates"]["used"], 0);
}

#[tokio::test]
async fn a_page_without_a_declaration_leaves_the_empty_state_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/silent")],
        )],
        cfg.clone(),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: Vec::new(),
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;
    assert!(live["deltas"].as_array().unwrap().is_empty());
    assert_eq!(live["coverage"]["empty_state_reason"], "no_dated_sources");
    assert_eq!(live["coverage"]["dated"], 0);
    assert_eq!(live["coverage"]["undated"], 1);
    assert_eq!(live["coverage"]["document_dates"]["sampled"], 1);
    assert_eq!(live["coverage"]["document_dates"]["declared"], 0);
}
#[tokio::test]
async fn disagreeing_declarations_stay_conflicted() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = AppConfig::default();
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/conflicted")],
        )],
        cfg.clone(),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![
            declared(
                DECLARED_DATE_FIELD_JSON_LD,
                "2024-06-02",
                DatePrecision::Day,
            ),
            declared(
                DECLARED_DATE_FIELD_ARTICLE_PUBLISHED,
                "2024-05-20",
                DatePrecision::Day,
            ),
        ],
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", false, false),
        Some(&fetcher),
    )
    .await;
    let deltas = live["deltas"].as_array().unwrap();
    assert_eq!(deltas.len(), 1, "{live}");
    assert_eq!(deltas[0]["conflicted"], true);
    assert_eq!(deltas[0]["temporal_relationship"], "indeterminate");
    assert_eq!(deltas[0]["date_source"], "document_metadata");
    assert_eq!(live["coverage"]["document_dates"]["conflicted"], 1);
    assert_eq!(live["coverage"]["document_dates"]["used"], 0);
    assert!(live["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|warning| warning
            .as_str()
            .unwrap_or_default()
            .starts_with("knowledge_brief_document_date_conflicted:")));
}

#[tokio::test]
async fn declared_dates_outside_the_sanity_bound_are_not_used() {
    let future = (chrono::Utc::now().date_naive() + chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    for date in ["1989-12-31".to_string(), future] {
        let dir = tempfile::tempdir().unwrap();
        let cfg = AppConfig::default();
        let server = state(
            vec![MockEngine::success(
                "duckduckgo",
                vec![undated("https://example.com/bounded")],
            )],
            cfg.clone(),
        );
        let fetcher = DeclaringFetcher {
            calls: AtomicUsize::new(0),
            declared: vec![declared(
                DECLARED_DATE_FIELD_JSON_LD,
                &date,
                DatePrecision::Day,
            )],
        };
        let live = meta_brief(
            &server,
            &cfg,
            dir.path(),
            &meta_query("live", "2024-06-01", false, false),
            Some(&fetcher),
        )
        .await;
        assert!(
            live["deltas"].as_array().unwrap().is_empty(),
            "{date} must not date evidence: {live}"
        );
        assert_eq!(live["coverage"]["document_dates"]["rejected"], 1, "{date}");
        assert_eq!(
            live["coverage"]["empty_state_reason"], "no_dated_sources",
            "{date}"
        );
    }
}

#[tokio::test]
async fn document_dated_deltas_are_not_retained_and_say_so() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/retain")],
        )],
        cfg.clone(),
    );
    let fetcher = DeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![declared(
            DECLARED_DATE_FIELD_JSON_LD,
            "2024-06-02",
            DatePrecision::Day,
        )],
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", true, false),
        Some(&fetcher),
    )
    .await;
    assert_eq!(live["deltas"][0]["date_source"], "document_metadata");
    assert_eq!(live["retain"]["requested"], true);
    assert_eq!(live["retain"]["retained"], 0);
    assert_eq!(live["retain"]["skipped"], 1);
    assert_eq!(live["retain"]["skipped_reasons"]["document_date_source"], 1);
    assert!(live["retain"]["skipped_reasons"]
        .get("evidence_not_cacheable")
        .is_none());
    let warnings = live["warnings"].as_array().unwrap();
    assert!(warnings.iter().any(|warning| warning
        .as_str()
        .unwrap_or_default()
        .starts_with("knowledge_brief_document_dates_not_retained:")));
    let nothing = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("nothing_retained warning");
    assert!(nothing.contains("document_date_source"), "{nothing}");
    assert!(!nothing.contains("evidence_not_cacheable"), "{nothing}");
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    assert!(index
        .lookup("anonymous", "widget-runtime", 10)
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn uncacheable_document_dated_delta_keeps_evidence_not_cacheable_reason() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/retain-uncacheable")],
        )],
        cfg.clone(),
    );
    let fetcher = UncacheableDeclaringFetcher {
        calls: AtomicUsize::new(0),
        declared: vec![declared(
            DECLARED_DATE_FIELD_JSON_LD,
            "2024-06-02",
            DatePrecision::Day,
        )],
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", true, false),
        Some(&fetcher),
    )
    .await;
    assert_eq!(live["deltas"][0]["date_source"], "document_metadata");
    assert_eq!(live["retain"]["retained"], 0);
    assert_eq!(live["retain"]["skipped"], 1);
    assert_eq!(
        live["retain"]["skipped_reasons"]["evidence_not_cacheable"],
        1
    );
    assert!(live["retain"]["skipped_reasons"]
        .get("document_date_source")
        .is_none());
    let nothing = live["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("nothing_retained warning");
    assert!(nothing.contains("evidence_not_cacheable"), "{nothing}");
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    assert!(index
        .lookup("anonymous", "widget-runtime", 10)
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn failed_bounded_fetch_names_source_id_and_url_and_explains_retain() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/unavailable")],
        )],
        cfg.clone(),
    );
    let fetcher = FailingFetcher {
        calls: AtomicUsize::new(0),
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", true, false),
        Some(&fetcher),
    )
    .await;
    assert_eq!(live["coverage"]["fetch_attempted"], 1);
    assert_eq!(live["coverage"]["fetch_completed"], 0);
    assert!(live["deltas"].as_array().unwrap().is_empty());
    assert_eq!(live["retain"]["retained"], 0);
    assert_eq!(live["retain"]["skipped"], 0);
    let warnings = live["warnings"].as_array().unwrap();
    let failure = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("bounded source fetch failed:"))
        .expect("bounded fetch failure warning");
    assert!(
        failure.contains("https://example.com/unavailable"),
        "{failure}"
    );
    assert!(failure.contains("src_"), "{failure}");
    let nothing = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("nothing_retained warning");
    assert!(nothing.contains("bounded source fetch failed"), "{nothing}");
    assert!(!nothing.contains("no delta candidate"), "{nothing}");
    let structured = live["structured_warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|warning| warning["code"] == "bounded_source_fetch_failed")
        .expect("typed bounded fetch failure");
    let message = structured["message"].as_str().unwrap();
    assert!(
        message.contains("https://example.com/unavailable"),
        "{message}"
    );
    assert!(message.contains("src_"), "{message}");
    let action = structured["recommended_action"].as_str().unwrap();
    assert!(action.contains("source id"), "{action}");
    assert!(action.contains("URL"), "{action}");
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    assert!(index
        .lookup("anonymous", "widget-runtime", 10)
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn dated_delta_failed_bounded_fetch_names_internal_source_id_and_url() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let url = "https://example.com/dated-unavailable";
    let server = state(
        vec![MockEngine::success("mock", vec![dated(url, "2024-06-02")])],
        cfg.clone(),
    );
    let fetcher = FailingFetcher {
        calls: AtomicUsize::new(0),
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", true, false),
        Some(&fetcher),
    )
    .await;
    assert_eq!(live["coverage"]["fetch_attempted"], 1);
    assert_eq!(live["coverage"]["fetch_completed"], 0);
    assert_eq!(live["deltas"].as_array().unwrap().len(), 1);
    let delta_id = live["deltas"][0]["id"].as_str().expect("delta id");
    assert!(delta_id.starts_with("kdelta_"), "{delta_id}");
    let source_ids = live["deltas"][0]["source_ids"]
        .as_array()
        .expect("delta source ids");
    assert_eq!(source_ids.len(), 1);
    let source_id = source_ids[0].as_str().expect("internal source id");
    assert!(source_id.starts_with("src_"), "{source_id}");
    assert_eq!(live["deltas"][0]["urls"][0], url);
    let warnings = live["warnings"].as_array().unwrap();
    let failure = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("bounded source fetch failed:"))
        .expect("bounded fetch failure warning");
    assert_eq!(
        failure,
        format!("bounded source fetch failed: {source_id} ({url})")
    );
    assert!(!failure.contains(delta_id), "{failure}");
    assert!(!failure.contains("kdelta_"), "{failure}");
    let structured = live["structured_warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|warning| warning["code"] == "bounded_source_fetch_failed")
        .expect("typed bounded fetch failure");
    let message = structured["message"].as_str().unwrap();
    assert_eq!(message, format!("{source_id} ({url})"));
    assert!(!message.contains(delta_id), "{message}");
    assert!(!message.contains("kdelta_"), "{message}");
    assert_eq!(structured["severity"], "warning");
    assert_eq!(
        structured["recommended_action"],
        "Retry the bounded fetch using the source id and URL the delta cites, or read the returned delta without its fetched page."
    );
    assert_eq!(live["retain"]["requested"], true);
    assert_eq!(live["retain"]["retained"], 0);
    assert_eq!(live["retain"]["skipped"], 1);
    assert_eq!(
        live["retain"]["skipped_reasons"]["evidence_not_cacheable"],
        1
    );
    let nothing = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("nothing_retained warning");
    assert!(nothing.contains("1 evidence_not_cacheable"), "{nothing}");
    assert!(
        nothing.contains("a bounded source fetch failed"),
        "{nothing}"
    );
    let index = EvidenceIndex::open(&path, &cfg.knowledge_delta.index).unwrap();
    assert!(index
        .lookup("anonymous", "widget-runtime", 10)
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn successful_undated_fetch_with_retain_still_reports_no_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "duckduckgo",
            vec![undated("https://example.com/no-date")],
        )],
        cfg.clone(),
    );
    let fetcher = FixedFetcher {
        calls: AtomicUsize::new(0),
        cacheable: true,
    };
    let live = meta_brief(
        &server,
        &cfg,
        dir.path(),
        &meta_query("live", "2024-06-01", true, false),
        Some(&fetcher),
    )
    .await;
    assert_eq!(live["coverage"]["fetch_attempted"], 1);
    assert_eq!(live["coverage"]["fetch_completed"], 1);
    assert!(live["deltas"].as_array().unwrap().is_empty());
    assert_eq!(live["retain"]["retained"], 0);
    assert_eq!(live["retain"]["skipped"], 0);
    let warnings = live["warnings"].as_array().unwrap();
    assert!(!warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .any(|warning| { warning.starts_with("bounded source fetch failed:") }));
    let nothing = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("nothing_retained warning");
    assert!(
        nothing.contains("no delta candidate was selected"),
        "{nothing}"
    );
}
#[tokio::test]
async fn live_retain_without_a_cutoff_does_not_ask_for_refresh_live_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = private_index_path(dir.path());
    let mut cfg = AppConfig::default();
    cfg.knowledge_delta.index.enabled = true;
    cfg.knowledge_delta.index.path = Some(path.to_string_lossy().to_string());
    let server = state(
        vec![MockEngine::success(
            "mock",
            vec![dated("https://example.com/undated-cutoff", "2024-06-02")],
        )],
        cfg.clone(),
    );
    let query = BriefQuery {
        topic: "widget-runtime".into(),
        model_id: None,
        caller_cutoff: None,
        max_items: 8,
        max_chars: 6000,
        refresh: parse_refresh(Some("live")).unwrap(),
        retain: true,
        related_topics: false,
        language: None,
        partition: "anonymous".into(),
        cutoff_policy: CutoffPolicy::UpperBound,
    };
    let live = meta_brief(&server, &cfg, dir.path(), &query, None).await;
    assert_eq!(live["coverage"]["empty_state_reason"], "no_cutoff_resolved");
    assert_eq!(live["retain"]["requested"], true);
    assert_eq!(live["retain"]["retained"], 0);
    let warnings = live["warnings"].as_array().expect("warnings");
    let nothing = warnings
        .iter()
        .filter_map(serde_json::Value::as_str)
        .find(|warning| warning.starts_with("knowledge_brief_nothing_retained:"))
        .expect("nothing_retained warning");
    assert!(
        nothing.contains("no delta candidate was selected"),
        "{nothing}"
    );
    let structured = live["structured_warnings"]
        .as_array()
        .expect("structured warnings");
    let typed = structured
        .iter()
        .find(|warning| warning["code"] == "nothing_retained")
        .expect("typed nothing_retained warning");
    let action = typed["recommended_action"]
        .as_str()
        .expect("recommended action");
    assert!(!action.contains("refresh=live"), "{action}");
    assert!(action.contains("retain.skipped_reasons"), "{action}");
    for condition in [
        "cacheable",
        "live-checked",
        "non-expanded",
        "provider index",
    ] {
        assert!(action.contains(condition), "{action}");
    }
}

#[tokio::test]
async fn every_mixed_case_model_id_resolves_under_three_spellings() {
    const RESOLVED: [(&str, &str); 11] = [
        ("Ling-flash-2.0", "2025-09-18"),
        ("MiniMax-M2", "2025-10-27"),
        ("MiniMax-M2.5-highspeed", "2026-02-13"),
        ("MiniMax-M2.7-highspeed", "2026-03-18"),
        ("MiniMax-M3", "2026-06-01"),
        ("MiniMax-M3.1-Flash", "2026-10-19"),
        ("MiniMax-M3.1-Flash-Preview", "2026-09-27"),
        ("Qwen3-VL-32B-Instruct", "2025-10-21"),
        ("Qwen3-VL-32B-Thinking", "2025-10-21"),
        ("Seed-OSS-36B-Instruct", "2025-09-04"),
        ("gemma-4-E4B-it", "2026-04-02"),
    ];
    for (model_id, cutoff_date) in RESOLVED {
        let exact = model_resolution_for(model_id).await;
        assert_eq!(exact["status"], "resolved", "{model_id}");
        assert_eq!(exact["cutoff_date"], cutoff_date, "{model_id}");
        for spelling in [model_id.to_ascii_lowercase(), model_id.to_ascii_uppercase()] {
            let resolution = model_resolution_for(&spelling).await;
            assert_eq!(resolution["status"], "resolved", "{spelling}");
            for field in [
                "cutoff_date",
                "precision",
                "origin",
                "provider_official",
                "cutoff_basis",
                "confidence",
                "derivation",
            ] {
                assert_eq!(
                    resolution.get(field),
                    exact.get(field),
                    "{spelling}.{field}"
                );
            }
        }
    }
}

#[tokio::test]
async fn every_mixed_case_conflicted_model_id_keeps_its_conflict_under_three_spellings() {
    for model_id in ["MiniMax-M2.1", "MiniMax-M2.5", "MiniMax-M2.7"] {
        for spelling in [
            model_id.to_string(),
            model_id.to_ascii_lowercase(),
            model_id.to_ascii_uppercase(),
        ] {
            let resolution = model_resolution_for(&spelling).await;
            assert_eq!(resolution["status"], "unresolved_conflict", "{spelling}");
            assert_eq!(
                resolution["cutoff_disposition"], "unresolved_conflict",
                "{spelling}"
            );
            assert!(resolution.get("cutoff_date").is_none(), "{spelling}");
            assert!(resolution.get("candidates").is_none(), "{spelling}");
        }
    }
}

#[tokio::test]
async fn an_ambiguous_model_id_reports_the_colliding_spellings() {
    const GROUPS: [(&str, &str); 5] = [
        ("DeepSeek-V3.1-Terminus", "deepseek-v3.1-terminus"),
        ("DeepSeek-V3.2-Exp", "deepseek-v3.2-exp"),
        ("Qwen2.5-72B-Instruct", "qwen2.5-72b-instruct"),
        ("Qwen3-14B", "qwen3-14b"),
        ("Qwen3-VL-8B-Instruct", "qwen3-vl-8b-instruct"),
    ];
    for (exact, lower) in GROUPS {
        let upper = exact.to_ascii_uppercase();
        let resolution = model_resolution_for(&upper).await;
        assert_eq!(resolution["status"], "unknown", "{upper}");
        assert!(resolution.get("cutoff_date").is_none(), "{upper}");
        assert_eq!(resolution["origin"], "unknown", "{upper}");
        assert_eq!(resolution["provider_official"], false, "{upper}");
        let candidates: Vec<String> = resolution["candidates"]
            .as_array()
            .expect("an ambiguous id names the colliding spellings")
            .iter()
            .map(|candidate| candidate.as_str().unwrap().to_string())
            .collect();
        let mut expected = vec![exact.to_string(), lower.to_string()];
        expected.sort();
        assert_eq!(candidates, expected, "{upper}");
    }
}

#[tokio::test]
async fn the_colliding_rows_state_their_conflict_or_their_shared_bound() {
    for (exact, lower) in [
        ("DeepSeek-V3.2-Exp", "deepseek-v3.2-exp"),
        ("Qwen3-14B", "qwen3-14b"),
        ("Qwen2.5-72B-Instruct", "qwen2.5-72b-instruct"),
    ] {
        for spelling in [exact, lower] {
            let resolution = model_resolution_for(spelling).await;
            assert_eq!(resolution["status"], "unresolved_conflict", "{spelling}");
            assert_eq!(
                resolution["cutoff_disposition"], "unresolved_conflict",
                "{spelling}"
            );
            assert!(resolution.get("cutoff_date").is_none(), "{spelling}");
            assert!(resolution.get("cutoff_basis").is_none(), "{spelling}");
            assert_eq!(resolution["provider_official"], false, "{spelling}");
        }
    }

    let terminus = model_resolution_for("DeepSeek-V3.1-Terminus").await;
    let terminus_lower = model_resolution_for("deepseek-v3.1-terminus").await;
    assert_eq!(terminus["status"], "resolved");
    assert_eq!(terminus["cutoff_date"], "2025-09-29");
    assert_eq!(terminus_lower["status"], "unresolved_conflict");
    assert_eq!(terminus_lower["cutoff_disposition"], "unresolved_conflict");

    for spelling in ["Qwen3-VL-8B-Instruct", "qwen3-vl-8b-instruct"] {
        let resolution = model_resolution_for(spelling).await;
        assert_eq!(resolution["status"], "resolved", "{spelling}");
        assert_eq!(resolution["cutoff_date"], "2025-10-15", "{spelling}");
    }
}

#[test]
fn the_bundled_catalog_keeps_its_rows_and_digest() {
    use eggsearch::meta::knowledge_delta::Catalog;
    use sha2::{Digest, Sha256};

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/meta/knowledge_delta/catalog.json");
    let raw = std::fs::read(&path).expect("the bundled catalog is readable");
    assert_eq!(raw.len(), 391_144, "the bundled catalog changed size");
    assert_eq!(
        format!("{:x}", Sha256::digest(&raw)),
        "2bb2c471837507e94234fa972636c41156ce1178f63a1ffc7bcf9919b5e67e2e",
        "the bundled catalog changed content"
    );
    assert_eq!(Catalog::embedded().entries.len(), 700);
}

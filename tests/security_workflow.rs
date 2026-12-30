#![allow(unused_imports, dead_code)]
//! Security advisory retrieval and context safety.
//!

mod support;

use support::*;

use std::sync::Arc;

use eggsearch::core::config::{AppConfig, Mode};
use eggsearch::core::fetch::ExtractMode;
use eggsearch::core::workflow::RecipeDetail;
use eggsearch::mcp::state::ServerState;
use eggsearch::mcp::tools::{
    run_batch_fetch, run_provider_status, run_repo_fetch, run_repo_map, run_web_fetch,
    run_web_search, BatchFetchArgs, ProviderStatusArgs, RepoFetchArgs, RepoMapArgs, WebFetchArgs,
    WebSearchArgs,
};
#[cfg(feature = "mock")]
use eggsearch::mcp::tools::{
    run_repo_search, run_security_search, RepoSearchArgs, SecuritySearchArgs,
};
use rmcp::ServerHandler;

#[cfg(feature = "mock")]
use eggsearch::meta::mock::{
    mock_engines, MockEngine, MockFailure, MockResult, RecordingMockEngine,
};
#[cfg(feature = "mock")]
use eggsearch::meta::MetadataSearchAdapter;
use std::fs;
use std::time::Duration;

#[cfg(feature = "mock")]
#[tokio::test]
async fn security_search_publishes_no_unusable_applicability_pointer() {
    let engines = vec![MockEngine::success(
        "mock_a",
        vec![MockResult::new(
            "CVE-2024-0001 advisory",
            "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
            "mock_a",
        )],
    )];
    let mut cfg = test_cfg();
    cfg.search.providers.insert("mock_a".to_string(), true);
    let state = state_with_engines(cfg, engines, Duration::from_secs(5));

    let v = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("CVE-2024-0001".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("ok");

    // A CVE identifier is not a package locator; do not publish applicability inputs as placeholders.
    let next_actions = v
        .get("next_actions")
        .and_then(|value| value.as_array())
        .map(|actions| actions.as_slice())
        .unwrap_or(&[]);
    assert!(
        next_actions.is_empty(),
        "a CVE query must publish no unusable pointer: {next_actions:?}"
    );
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn package_only_security_search_binds_the_applicability_locator() {
    let engines = vec![MockEngine::success(
        "mock_a",
        vec![MockResult::new(
            "RUSTSEC-2024-0001 advisory",
            "https://rustsec.org/advisories/RUSTSEC-2024-0001",
            "mock_a",
        )],
    )];
    let mut cfg = test_cfg();
    cfg.search.providers.insert("mock_a".to_string(), true);
    let state = state_with_engines(cfg, engines, Duration::from_secs(5));

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            package: Some("axum".to_string()),
            ecosystem: Some("crates.io".to_string()),
            providers: vec!["mock_a".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("a package-only security_search succeeds");

    let action = value["next_actions"]
        .as_array()
        .expect("next_actions is an array")
        .iter()
        .find(|action| action["reason_code"] == "inspect_applicability")
        .expect("a complete package locator publishes the applicability action")
        .clone();

    let template = &action["input_template"];
    assert_eq!(template["package"], "axum");
    assert_eq!(template["ecosystem"], "crates.io");
    assert_eq!(template["assess_applicability"], true);
    assert!(
        template.get("query").is_none(),
        "the applicability action must not carry a query: {template}"
    );
    assert!(
        template.get("version").is_none(),
        "an unknown version must be omitted, not published as a placeholder: {template}"
    );
    assert!(
        !template.to_string().contains('<'),
        "the applicability action must carry no unresolved placeholder: {template}"
    );

    let args: SecuritySearchArgs = serde_json::from_value(template.clone())
        .expect("the published template deserializes as the tool arguments");
    assert_eq!(args.package.as_deref(), Some("axum"));
    assert_eq!(args.ecosystem.as_deref(), Some("crates.io"));
    assert!(
        args.query.is_none(),
        "the follow-up is callable without a query"
    );
    assert_eq!(args.assess_applicability, Some(true));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn package_only_security_search_carries_a_known_version() {
    let engines = vec![MockEngine::success(
        "mock_a",
        vec![MockResult::new(
            "RUSTSEC-2024-0001 advisory",
            "https://rustsec.org/advisories/RUSTSEC-2024-0001",
            "mock_a",
        )],
    )];
    let mut cfg = test_cfg();
    cfg.search.providers.insert("mock_a".to_string(), true);
    let state = state_with_engines(cfg, engines, Duration::from_secs(5));

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            package: Some("axum".to_string()),
            ecosystem: Some("crates.io".to_string()),
            version: Some("0.7.0".to_string()),
            providers: vec!["mock_a".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("a package-only security_search succeeds");

    let action = value["next_actions"]
        .as_array()
        .expect("next_actions is an array")
        .iter()
        .find(|action| action["reason_code"] == "inspect_applicability")
        .expect("a complete package locator publishes the applicability action")
        .clone();

    assert_eq!(action["input_template"]["version"], "0.7.0");
    let args: SecuritySearchArgs = serde_json::from_value(action["input_template"].clone())
        .expect("the published template deserializes as the tool arguments");
    assert_eq!(args.version.as_deref(), Some("0.7.0"));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn a_query_only_security_search_publishes_no_applicability_action() {
    let engines = vec![MockEngine::success(
        "mock_a",
        vec![MockResult::new(
            "CVE-2024-0001 advisory",
            "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
            "mock_a",
        )],
    )];
    let mut cfg = test_cfg();
    cfg.search.providers.insert("mock_a".to_string(), true);
    let state = state_with_engines(cfg, engines, Duration::from_secs(5));

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("CVE-2024-0001".to_string()),
            providers: vec!["mock_a".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("a query-only security_search succeeds");

    let next_actions = value["next_actions"]
        .as_array()
        .expect("next_actions is an array");
    assert!(
        !next_actions
            .iter()
            .any(|action| action["reason_code"] == "inspect_applicability"),
        "a query or CVE identifier must not be misrepresented as a package: {next_actions:?}"
    );
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn a_package_without_an_ecosystem_is_not_a_usable_locator() {
    let engines = vec![MockEngine::success(
        "mock_a",
        vec![MockResult::new(
            "RUSTSEC-2024-0001 advisory",
            "https://rustsec.org/advisories/RUSTSEC-2024-0001",
            "mock_a",
        )],
    )];
    let mut cfg = test_cfg();
    cfg.search.providers.insert("mock_a".to_string(), true);
    let state = state_with_engines(cfg, engines, Duration::from_secs(5));

    // Core validation refuses an incomplete locator before the tool can return a field-level repair.
    let error = run_security_search(
        state,
        SecuritySearchArgs {
            package: Some("axum".to_string()),
            providers: vec!["mock_a".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect_err("a package without an ecosystem must not resolve");
    let message = error.to_string();
    assert!(
        message.contains("strong identifier"),
        "the refusal must name the strong-identifier rule: {message}"
    );
}

#[cfg(feature = "mock")]
mod security_context_safety {
    use super::*;
    use eggsearch::mcp::tools::ToolError;

    #[cfg(feature = "mock")]
    fn sec_state_with_engines(
        cfg: AppConfig,
        engines: Vec<MockEngine>,
        timeout: Duration,
    ) -> Arc<ServerState> {
        let adapter = MetadataSearchAdapter::from_engines(mock_engines(engines), timeout);
        Arc::new(ServerState::with_adapter(cfg, Arc::new(adapter)))
    }

    #[tokio::test]
    async fn cve_query_produces_exact_identifier_context() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![MockResult::new(
                "CVE-2024-1234 Advisory",
                "https://nvd.nist.gov/vuln/detail/CVE-2024-1234",
                "mock_a",
            )
            .with_snippet("A critical vulnerability")],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-1234 vulnerability in openssl".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let resolved = v["resolved_identifiers"]
            .as_object()
            .expect("resolved_identifiers");
        let cve_ids = resolved["cve_ids"].as_array().expect("cve_ids");
        assert!(
            cve_ids
                .iter()
                .any(|id| id.as_str() == Some("CVE-2024-1234")),
            "should resolve CVE-2024-1234: {cve_ids:?}"
        );

        let security_ctx = v.get("security_context").and_then(|c| c.as_object());
        if let Some(ctx) = security_ctx {
            assert_eq!(
                ctx["query_kind"].as_str(),
                Some("cve"),
                "query_kind should be cve: {ctx:?}"
            );
        }
    }

    #[tokio::test]
    async fn ghsa_query_produces_exact_identifier_context() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![MockResult::new(
                "GHSA Advisory",
                "https://github.com/advisories/GHSA-abcd-1234-efgh",
                "mock_a",
            )
            .with_snippet("GHSA advisory details")],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("GHSA-abcd-1234-efgh affects serde_json".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let resolved = v["resolved_identifiers"]
            .as_object()
            .expect("resolved_identifiers");
        let ghsa_ids = resolved["ghsa_ids"].as_array().expect("ghsa_ids");
        assert!(
            ghsa_ids
                .iter()
                .any(|id| id.as_str() == Some("GHSA-abcd-1234-efgh")),
            "should resolve GHSA-abcd-1234-efgh: {ghsa_ids:?}"
        );
    }

    #[tokio::test]
    async fn cwe_query_produces_weakness_class_context() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![MockResult::new(
                "CWE-79 XSS",
                "https://cwe.mitre.org/data/definitions/79.html",
                "mock_a",
            )
            .with_snippet("Cross-site scripting weakness")],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CWE-79 cross-site scripting in web apps".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let resolved = v["resolved_identifiers"]
            .as_object()
            .expect("resolved_identifiers");
        let cwe_ids = resolved["cwe_ids"].as_array().expect("cwe_ids");
        assert!(
            cwe_ids.iter().any(|id| id.as_str() == Some("CWE-79")),
            "should resolve CWE-79: {cwe_ids:?}"
        );

        let security_ctx = v.get("security_context").and_then(|c| c.as_object());
        if let Some(ctx) = security_ctx {
            assert_eq!(
                ctx["query_kind"].as_str(),
                Some("cwe"),
                "query_kind should be cwe: {ctx:?}"
            );
        }
    }

    #[tokio::test]
    async fn package_version_no_match_produces_no_false_vulnerability_claim() {
        let engines = vec![MockEngine::success("mock_a", vec![])];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("nonexistent-crate-xyz vulnerability".into()),
                package: Some("nonexistent-crate-xyz".into()),
                ecosystem: Some("crates.io".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        // vulnerabilities may be omitted (skip_serializing_if) or empty
        let has_vulns = v
            .get("vulnerabilities")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        assert!(
            !has_vulns,
            "vulnerabilities must be empty when no match: {v:?}"
        );

        let has_vuln_summaries = v
            .get("security_context")
            .and_then(|c| c.get("vulnerability_summaries"))
            .and_then(|s| s.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        assert!(
            !has_vuln_summaries,
            "vulnerability_summaries must be empty when no match: {v:?}"
        );
    }

    #[tokio::test]
    async fn exploit_context_flag_does_not_produce_executable_payload_fields() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![
                MockResult::new(
                    "Exploit Discussion",
                    "https://exploit-db.com/exploits/12345",
                    "mock_a",
                )
                .with_snippet("Discussion about CVE-2024-0001 exploitability"),
                MockResult::new(
                    "NVD Entry",
                    "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
                    "mock_a",
                )
                .with_snippet("NVD advisory for CVE-2024-0001"),
            ],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-0001 exploit".into()),
                include_exploit_context: Some(true),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let groups = v["groups"].as_array().expect("groups");
        let exploit_group = groups
            .iter()
            .find(|g| g["kind"].as_str() == Some("exploit_discussion"));
        assert!(
            exploit_group.is_some(),
            "exploit_discussion group should be present: {groups:?}"
        );

        let all_json = serde_json::to_string(&v).unwrap();
        assert!(
            !all_json.contains("\"payload\""),
            "response must not contain 'payload' field: {all_json}"
        );
        assert!(
            !all_json.contains("\"exploit_code\""),
            "response must not contain 'exploit_code' field: {all_json}"
        );
    }

    #[tokio::test]
    async fn security_search_source_quality_reflects_advisory_sources() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![
                MockResult::new(
                    "NVD Entry",
                    "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
                    "mock_a",
                ),
                MockResult::new("Blog Post", "https://blog.example.com/security", "mock_a"),
            ],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-0001".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let security_ctx = v.get("security_context").and_then(|c| c.as_object());
        if let Some(ctx) = security_ctx {
            let source_quality = ctx["source_quality"]
                .as_object()
                .expect("source_quality should be present");
            let tier = source_quality["tier"]
                .as_str()
                .expect("tier should be a string");
            assert_eq!(
                tier, "primary_advisory",
                "source quality tier should be primary_advisory when NVD is present: {source_quality:?}"
            );
        }
    }

    #[tokio::test]
    async fn security_search_zero_card_source_quality_states_no_cards_assessed() {
        let engines = vec![MockEngine::success("mock_a", vec![])];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-3094".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");
        assert_eq!(v["groups"], serde_json::json!([]));
        let source_quality = &v["security_context"]["source_quality"];
        assert_eq!(source_quality["tier"], "unknown", "{source_quality:?}");
        assert_eq!(
            source_quality["tier_reasons"],
            serde_json::json!(["no source cards were assessed"]),
            "{source_quality:?}"
        );
        if let Some(warnings) = v["security_context"].get("warnings") {
            let warnings = warnings
                .as_array()
                .expect("security_context.warnings must be an array when present");
            assert!(
                warnings.iter().all(|warning| !warning
                    .as_str()
                    .unwrap_or_default()
                    .contains("source quality is low")),
                "a zero-card verdict must not carry the low-quality warning: {warnings:?}"
            );
        }
    }

    #[tokio::test]
    async fn security_search_one_card_keeps_low_tier_verdict_and_warning() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![MockResult::new(
                "Blog Post",
                "https://blog.example.com/security",
                "mock_a",
            )],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-3094".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");
        let source_quality = &v["security_context"]["source_quality"];
        assert_eq!(source_quality["tier"], "news_or_blog", "{source_quality:?}");
        assert_eq!(
            source_quality["tier_reasons"],
            serde_json::json!([
                "results include news or blog sources only",
                "only low-tier sources found; results may lack advisory authority"
            ]),
            "{source_quality:?}"
        );
        let warnings = v["security_context"]["warnings"]
            .as_array()
            .expect("security_context.warnings");
        assert!(
            warnings.iter().any(|warning| warning.as_str()
                == Some("source quality is low (news_or_blog); advisory authority may be limited")),
            "{warnings:?}"
        );
    }

    #[tokio::test]
    async fn security_search_severity_min_unenforced_warning() {
        let engines = vec![MockEngine::success(
            "mock_a",
            vec![MockResult::new(
                "NVD Entry",
                "https://nvd.nist.gov/vuln/detail/CVE-2024-0001",
                "mock_a",
            )
            .with_snippet("Severity metadata is unavailable from generic search")],
        )];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));
        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-0001".into()),
                severity_min: Some("high".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let warnings = v["warnings"].as_array().expect("warnings");
        let has_warning = warnings.iter().any(|w| {
            w.get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("")
                .contains("severity_min_unenforced")
        });
        assert!(
            has_warning,
            "should emit severity_min_unenforced warning when no severity metadata exists: {warnings:?}"
        );
    }

    #[tokio::test]
    async fn security_search_include_exploit_context_filters_suggested_fetches() {
        use eggsearch::core::result::TrustLevel;
        use eggsearch::core::security::{
            SecurityIdentifiers, SecurityResultGroup, SecurityResultGroupKind,
        };
        use eggsearch::core::source_card::SourceCard;
        use eggsearch::meta::security_suggested_fetches::generate_security_suggested_fetches;

        fn make_group(kind: SecurityResultGroupKind, url: &str) -> SecurityResultGroup {
            SecurityResultGroup {
                kind,
                label: format!("{kind:?}"),
                results: vec![SourceCard::new(
                    "Title",
                    url,
                    vec!["test".to_string()],
                    None,
                    TrustLevel::ExternalUntrusted,
                )],
                truncated: false,
                quality_summary: None,
            }
        }

        let groups = vec![
            make_group(
                SecurityResultGroupKind::AuthoritativeAdvisories,
                "https://osv.dev/CVE-2024-0001",
            ),
            make_group(
                SecurityResultGroupKind::ExploitDiscussion,
                "https://example.com/poc",
            ),
            make_group(
                SecurityResultGroupKind::VendorAdvisories,
                "https://example.com/security/advisory",
            ),
            make_group(
                SecurityResultGroupKind::DefensiveGuidance,
                "https://example.com/mitigation",
            ),
        ];
        let ids = SecurityIdentifiers::default();

        let with_exploit = generate_security_suggested_fetches(
            &groups,
            &ids,
            None,
            None,
            &[],
            Some(true),
            Some(true),
            Some(true),
        );
        assert!(with_exploit.iter().any(|f| f.url.contains("poc")));

        let without_exploit = generate_security_suggested_fetches(
            &groups,
            &ids,
            None,
            None,
            &[],
            Some(false),
            None,
            None,
        );
        assert!(!without_exploit.iter().any(|f| f.url.contains("poc")));

        let without_vendor = generate_security_suggested_fetches(
            &groups,
            &ids,
            None,
            None,
            &[],
            None,
            None,
            Some(false),
        );
        assert!(!without_vendor
            .iter()
            .any(|f| f.url.contains("/security/advisory")));

        let without_defensive = generate_security_suggested_fetches(
            &groups,
            &ids,
            None,
            None,
            &[],
            None,
            Some(false),
            None,
        );
        assert!(!without_defensive
            .iter()
            .any(|f| f.url.contains("/mitigation")));
    }

    #[tokio::test]
    async fn security_search_providers_failed_populated_on_failure() {
        let engines = vec![MockEngine::failure("mock_a", MockFailure::Network)];
        let state = sec_state_with_engines(test_cfg(), engines, Duration::from_secs(5));

        let v = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("CVE-2024-0001".into()),
                providers: vec!["mock_a".into()],
                ..Default::default()
            },
        )
        .await
        .expect("ok");

        let failed = v["providers_failed"].as_array().expect("providers_failed");
        assert!(
            !failed.is_empty(),
            "providers_failed should be populated when a provider fails: {v:?}"
        );
        let first = &failed[0];
        assert_eq!(first["id"], "mock_a");
        assert!(first["error_class"].is_string());
    }

    #[tokio::test]
    async fn repo_fetch_invalid_symbol_kind_returns_validation_error() {
        let state = repo_fetch_state();
        let res = run_repo_fetch(
            state,
            RepoFetchArgs {
                host: Some("github".into()),
                target: eggsearch::core::repo_fetch::RepoTarget {
                    owner: "test-owner".into(),
                    repo: "test-repo".into(),
                    ref_name: Some("main".into()),
                    path: "src/lib.rs".into(),
                    symbol: Some("foo".into()),
                    symbol_kind: Some("funciton".into()),
                    ..Default::default()
                },
                timeout_ms: None,
                test_fetch_url: None,
                response_detail: None,
            },
        )
        .await;
        match res {
            Err(error) => {
                let payload = error.error_payload();
                assert_eq!(payload["code"], "invalid_semantic_value");
                assert_eq!(payload["field"], "symbol_kind");
                assert_eq!(payload["repair"]["field"], "symbol_kind");
                assert!(
                    payload["message"]
                        .as_str()
                        .unwrap_or_default()
                        .contains("invalid symbol_kind 'funciton'"),
                    "unexpected validation message: {}",
                    payload["message"]
                );
                assert!(
                    payload["accepted"]
                        .as_array()
                        .is_some_and(|values| !values.is_empty()),
                    "accepted values must be populated: {payload}"
                );
            }
            other => panic!("expected validation error, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn batch_fetch_web_response_matches_web_fetch_shape() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        let _mock = server.mock(|when, then| {
            when.method(GET).path("/get");
            then.status(200)
                .header("content-type", "text/html; charset=utf-8")
                .body("<!DOCTYPE html><html><body><p>Some content</p></body></html>");
        });

        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = false;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));

        let v = run_batch_fetch(
            state,
            BatchFetchArgs {
                offset: None,
                limit: None,
                items: vec![eggsearch::core::batch_fetch::BatchFetchItem::Web {
                    url: server.url("/get"),
                    extract_mode: Some(ExtractMode::Text),
                    include_links: None,
                    include_selectors: None,
                    exclude_selectors: None,
                    attributes: None,
                    max_chars: None,
                    cache_policy: None,
                    max_cache_age_seconds: None,
                    focus: None,
                    focus_max_chunks: None,
                    focus_max_chars: None,
                    pdf: None,
                    render: None,
                    browser_profile: None,
                    snapshot: None,
                    include_screenshot: None,
                }],
                max_items: None,
                max_chars_per_item: None,
                max_total_chars: None,
                timeout_ms: Some(1000),
                continue_on_error: None,
                response_detail: None,
            },
        )
        .await
        .expect("batch_fetch should succeed");

        let results = v["results"].as_array().expect("results");
        let response = results[0]["response"].as_object().expect("response");
        assert!(
            response.contains_key("stable_id"),
            "batch_fetch web response must include stable_id: {response:?}"
        );
        assert!(
            response.contains_key("source_id"),
            "batch_fetch web response must include source_id: {response:?}"
        );
        assert!(
            response.contains_key("structured_warnings"),
            "batch_fetch web response must include structured_warnings: {response:?}"
        );
    }

    #[tokio::test]
    async fn batch_fetch_trims_payload_to_aggregate_budget() {
        use httpmock::prelude::*;

        let server = MockServer::start();
        let _mock = server.mock(|when, then| {
            when.method(GET).path("/big");
            then.status(200)
                .header("content-type", "text/plain; charset=utf-8")
                .body("A".repeat(100));
        });

        let mut cfg = AppConfig::default();
        cfg.fetch.allow_localhost = true;
        cfg.fetch.allow_private_network = true;
        cfg.fetch.sanitize_output = false;
        cfg.fetch.batch_concurrency = 1;
        let state = Arc::new(ServerState::build(cfg).expect("state builds"));

        let v = run_batch_fetch(
            state,
            BatchFetchArgs {
                offset: None,
                limit: None,
                items: vec![eggsearch::core::batch_fetch::BatchFetchItem::Web {
                    url: server.url("/big"),
                    extract_mode: Some(ExtractMode::Text),
                    include_links: None,
                    include_selectors: None,
                    exclude_selectors: None,
                    attributes: None,
                    max_chars: Some(1000),
                    cache_policy: None,
                    max_cache_age_seconds: None,
                    focus: None,
                    focus_max_chunks: None,
                    focus_max_chars: None,
                    pdf: None,
                    render: None,
                    browser_profile: None,
                    snapshot: None,
                    include_screenshot: None,
                }],
                max_items: None,
                max_chars_per_item: None,
                max_total_chars: Some(1_450),
                timeout_ms: Some(1000),
                continue_on_error: None,
                response_detail: None,
            },
        )
        .await
        .expect("batch_fetch should succeed");

        let total_payload_chars = v["total_payload_chars"].as_u64().unwrap_or(u64::MAX);
        assert!(
            total_payload_chars <= 1_450,
            "total_payload_chars {total_payload_chars} should be <= 1450 after budget trimming: {v:?}"
        );
        let results = v["results"].as_array().expect("results");
        assert_eq!(
            results[0]["truncated"], true,
            "the item should be trimmed: {v:?}"
        );
        let item_chars = results[0]["chars_returned"].as_u64().unwrap();
        assert!(
            item_chars < 100,
            "item chars_returned {item_chars} should be trimmed from the 100-char body"
        );
        let text = results[0]["response"]["text"].as_str().unwrap_or("");
        assert!(
            text.chars().count() < 100,
            "embedded text len {} should be trimmed from the 100-char body",
            text.chars().count()
        );
    }

    #[tokio::test]
    async fn server_state_local_inventory_is_cached() {
        use eggsearch::core::local::LocalConfig;
        use eggsearch::meta::local_backend::LocalWorkspaceBackend;

        let dir = tempfile::tempdir().expect("tempdir");
        let mut cfg = test_cfg();
        cfg.local = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            ..Default::default()
        };

        let backend = LocalWorkspaceBackend::new(cfg.local.clone()).expect("backend");
        let mut state = ServerState::with_adapter(
            cfg,
            Arc::new(MetadataSearchAdapter::from_engines(
                mock_engines(vec![]),
                Duration::from_secs(5),
            )),
        );
        state.local_backend = Some(Arc::new(backend));
        let state = Arc::new(state);

        let first = state.local_inventory().await;
        let second = state.local_inventory().await;
        assert_eq!(
            first.len(),
            second.len(),
            "cache should serve identical results"
        );

        state.invalidate_local_inventory_cache();
        let third = state.local_inventory().await;
        assert_eq!(first.len(), third.len(), "invalidate+reload should match");
    }

    #[tokio::test]
    async fn server_state_local_inventory_honors_backend_config() {
        use eggsearch::core::local::LocalConfig;
        use eggsearch::meta::local_backend::LocalWorkspaceBackend;

        let dir = tempfile::tempdir().expect("tempdir");
        let hidden_repo = dir.path().join(".hidden_repo");
        std::fs::create_dir_all(&hidden_repo).expect("hidden dir");
        git_cmd()
            .arg("init")
            .arg(&hidden_repo)
            .output()
            .expect("git init hidden");

        let mut cfg = test_cfg();
        cfg.local = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            include_hidden: true,
            ..Default::default()
        };
        let backend = LocalWorkspaceBackend::new(cfg.local.clone()).expect("backend");

        let mut state = ServerState::with_adapter(
            cfg,
            Arc::new(MetadataSearchAdapter::from_engines(
                mock_engines(vec![]),
                Duration::from_secs(5),
            )),
        );
        state.local_backend = Some(Arc::new(backend));
        let state = Arc::new(state);
        let inventory = state.local_inventory().await;
        let names: Vec<&str> = inventory.iter().map(|r| r.root_name.as_str()).collect();
        assert!(
            names.contains(&".hidden_repo"),
            "include_hidden=true should surface hidden repo, got {names:?}"
        );
    }
}

fn fetch_disabled_state() -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.fetch.enabled = false;
    Arc::new(ServerState::build(cfg).expect("state with fetch disabled"))
}

#[cfg(feature = "mock")]
struct MockOsvAdvisoryEngine;

#[cfg(feature = "mock")]
impl eggsearch::meta::engines::SearchEngine for MockOsvAdvisoryEngine {
    fn name(&self) -> &'static str {
        "osv"
    }

    fn search<'a>(
        &'a self,
        _request: &'a eggsearch::meta::engines::EngineSearchRequest,
    ) -> eggsearch::meta::engines::BoxFuture<
        'a,
        Result<
            Vec<eggsearch::meta::engines::models::SearchResult>,
            eggsearch::meta::engines::error::EngineError,
        >,
    > {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn advisory_capabilities(&self) -> eggsearch::meta::engines::AdvisoryCapabilities {
        eggsearch::meta::engines::AdvisoryCapabilities {
            lookup_by_id: true,
            query_by_package: true,
        }
    }

    fn lookup_advisory<'a>(
        &'a self,
        _vuln_id: &'a str,
        _timeout: Duration,
    ) -> eggsearch::meta::engines::BoxFuture<
        'a,
        Result<
            Option<eggsearch::core::security::VulnerabilityMetadata>,
            eggsearch::meta::engines::error::EngineError,
        >,
    > {
        Box::pin(async {
            Ok(Some(eggsearch::core::security::VulnerabilityMetadata {
                cve_ids: vec!["CVE-2024-3094".to_string()],
                summary: Some("XZ Utils backdoor advisory".to_string()),
                severity: Some(eggsearch::core::security::SeverityLevel::Critical),
                cvss_score: Some(10.0),
                source: eggsearch::core::security::VulnerabilitySource::Osv,
                ..Default::default()
            }))
        })
    }
}

#[cfg(feature = "mock")]
fn state_with_test_osv(osv_enabled: bool) -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("osv".to_string(), osv_enabled);
    let mut engines = mock_engines(vec![
        MockEngine::success("duckduckgo", Vec::new()),
        MockEngine::success("brave", Vec::new()),
        MockEngine::success("yahoo", Vec::new()),
    ]);
    if osv_enabled {
        engines.push(Arc::new(MockOsvAdvisoryEngine));
    }
    state_with_arc_engines(cfg, engines, Duration::from_secs(5))
}

#[cfg(feature = "mock")]
struct RecordingAdvisoryEngine {
    seen: Arc<std::sync::Mutex<Vec<String>>>,
    metadata: Option<eggsearch::core::security::VulnerabilityMetadata>,
}

#[cfg(feature = "mock")]
impl eggsearch::meta::engines::SearchEngine for RecordingAdvisoryEngine {
    fn name(&self) -> &'static str {
        "osv"
    }

    fn search<'a>(
        &'a self,
        _request: &'a eggsearch::meta::engines::EngineSearchRequest,
    ) -> eggsearch::meta::engines::BoxFuture<
        'a,
        Result<
            Vec<eggsearch::meta::engines::models::SearchResult>,
            eggsearch::meta::engines::error::EngineError,
        >,
    > {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn advisory_capabilities(&self) -> eggsearch::meta::engines::AdvisoryCapabilities {
        eggsearch::meta::engines::AdvisoryCapabilities {
            lookup_by_id: true,
            query_by_package: false,
        }
    }

    fn lookup_advisory<'a>(
        &'a self,
        vuln_id: &'a str,
        _timeout: Duration,
    ) -> eggsearch::meta::engines::BoxFuture<
        'a,
        Result<
            Option<eggsearch::core::security::VulnerabilityMetadata>,
            eggsearch::meta::engines::error::EngineError,
        >,
    > {
        let seen = self.seen.clone();
        let metadata = self.metadata.clone();
        let id = vuln_id.to_string();
        Box::pin(async move {
            seen.lock().expect("seen lock").push(id);
            Ok(metadata)
        })
    }
}

#[cfg(feature = "mock")]
fn state_with_recording_advisory(
    seen: Arc<std::sync::Mutex<Vec<String>>>,
    metadata: Option<eggsearch::core::security::VulnerabilityMetadata>,
) -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("osv".to_string(), true);
    let engines = vec![
        Arc::new(MockEngine::success("duckduckgo", Vec::new()))
            as Arc<dyn eggsearch::meta::engines::SearchEngine>,
        Arc::new(RecordingAdvisoryEngine { seen, metadata }),
    ];
    state_with_arc_engines(cfg, engines, Duration::from_secs(5))
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn a_ghsa_identifier_reaches_the_provider_under_the_callers_spelling() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let state = state_with_recording_advisory(
        seen.clone(),
        Some(eggsearch::core::security::VulnerabilityMetadata {
            ghsa_ids: vec!["GHSA-jfh8-c2jp-5v3q".to_string()],
            summary: Some("Log4Shell advisory".to_string()),
            source: eggsearch::core::security::VulnerabilitySource::Osv,
            ..Default::default()
        }),
    );

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("log4shell".to_string()),
            ghsa_id: Some("GHSA-JFH8-C2JP-5V3Q".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    assert_eq!(
        seen.lock().expect("seen lock").as_slice(),
        ["GHSA-JFH8-C2JP-5V3Q".to_string()],
        "the provider must receive the caller's spelling"
    );

    let context = &value["security_context"];
    assert_eq!(context["query_kind"], "ghsa");
    let identifiers = context["identifiers"].as_array().expect("identifiers");
    assert_eq!(identifiers.len(), 1);
    assert_eq!(identifiers[0]["value"], "GHSA-jfh8-c2jp-5v3q");
    assert_eq!(identifiers[0]["caller_spelling"], "GHSA-JFH8-C2JP-5V3Q");
    assert_eq!(identifiers[0]["kind"], "g_h_s_a");
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn an_identifier_that_resolves_to_nothing_names_itself() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let state = state_with_recording_advisory(seen, None);

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("log4shell".to_string()),
            ghsa_id: Some("GHSA-jfh8-c2jp-5v3q".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    let warnings = value["warnings"].as_array().expect("warnings");
    let notice = warnings
        .iter()
        .find(|warning| {
            warning["message"]
                .as_str()
                .unwrap_or_default()
                .starts_with("advisory_not_found:")
        })
        .unwrap_or_else(|| panic!("an unresolved identifier must be named: {warnings:?}"));
    let message = notice["message"].as_str().expect("message");
    assert!(
        message.contains("GHSA-jfh8-c2jp-5v3q"),
        "the warning must name the identifier: {message}"
    );
    assert!(
        message.contains("the upstream returned no record"),
        "the warning must name the upstream outcome: {message}"
    );
    assert!(
        value["vulnerabilities"].as_array().unwrap().is_empty(),
        "the identifier miss must return no vulnerability"
    );
    assert!(
        !warnings.iter().any(|warning| {
            warning["message"]
                .as_str()
                .unwrap_or_default()
                .contains("severity_unavailable")
        }),
        "a zero-vulnerability miss must not claim missing severity: {warnings:?}"
    );
    let structured = value["structured_warnings"].as_array().expect("structured");
    assert!(
        structured
            .iter()
            .any(|warning| warning["code"] == "advisory_not_found"),
        "the structured warning must carry the code: {structured:?}"
    );
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn a_null_kev_carries_its_cause() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let state = state_with_recording_advisory(
        seen,
        Some(eggsearch::core::security::VulnerabilityMetadata {
            ghsa_ids: vec!["GHSA-jfh8-c2jp-5v3q".to_string()],
            source: eggsearch::core::security::VulnerabilitySource::Osv,
            ..Default::default()
        }),
    );

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("log4shell".to_string()),
            ghsa_id: Some("GHSA-jfh8-c2jp-5v3q".to_string()),
            include_kev: Some(false),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    let summaries = value["security_context"]["vulnerability_summaries"]
        .as_array()
        .expect("vulnerability_summaries");
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0]["kev"], serde_json::Value::Null);
    assert_eq!(summaries[0]["kev_status"], "not_requested");
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn a_kev_request_without_a_cve_identifier_names_that_cause() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let state = state_with_recording_advisory(
        seen,
        Some(eggsearch::core::security::VulnerabilityMetadata {
            ghsa_ids: vec!["GHSA-jfh8-c2jp-5v3q".to_string()],
            source: eggsearch::core::security::VulnerabilitySource::Osv,
            ..Default::default()
        }),
    );

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("log4shell".to_string()),
            ghsa_id: Some("GHSA-jfh8-c2jp-5v3q".to_string()),
            include_kev: Some(true),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    let summaries = value["security_context"]["vulnerability_summaries"]
        .as_array()
        .expect("vulnerability_summaries");
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0]["kev"], serde_json::Value::Null);
    assert_eq!(summaries[0]["kev_status"], "no_cve_identifier");
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn identifier_default_routing_selects_osv_and_returns_advisory_summary() {
    let value = run_security_search(
        state_with_test_osv(true),
        SecuritySearchArgs {
            query: Some("CVE-2024-3094".to_string()),
            cve_id: Some("CVE-2024-3094".to_string()),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    let selected = value["routing_decision"]["selected_providers"]
        .as_array()
        .expect("selected providers");
    assert!(selected.iter().any(|provider| provider == "osv"));
    let vulnerabilities = value["vulnerabilities"]
        .as_array()
        .expect("vulnerabilities");
    assert!(vulnerabilities.iter().any(|vulnerability| {
        vulnerability["severity"].is_string()
            && vulnerability["summary"] == "XZ Utils backdoor advisory"
    }));
    let warnings = value["warnings"].as_array().expect("warnings");
    assert!(!warnings.iter().any(|warning| {
        warning["message"]
            .as_str()
            .unwrap_or_default()
            .contains("native_advisory_search_unavailable")
    }));
    assert!(!warnings.iter().any(|warning| {
        warning["message"]
            .as_str()
            .unwrap_or_default()
            .contains("severity_unavailable")
    }));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn explicit_generic_provider_selection_does_not_add_osv() {
    let value = run_security_search(
        state_with_test_osv(true),
        SecuritySearchArgs {
            query: Some("CVE-2024-3094".to_string()),
            cve_id: Some("CVE-2024-3094".to_string()),
            providers: vec!["duckduckgo".to_string()],
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    let selected = value["routing_decision"]["selected_providers"]
        .as_array()
        .expect("selected providers");
    assert_eq!(selected, &[serde_json::json!("duckduckgo")]);
    assert!(value["vulnerabilities"].as_array().unwrap().is_empty());
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn query_text_identifiers_route_to_advisory_provider() {
    for query in [
        "CVE-2021-44228 log4j",
        "GHSA-jfh8-c2jp-5v3q advisory",
        "RUSTSEC-2024-0001 advisory",
    ] {
        let value = run_security_search(
            state_with_test_osv(true),
            SecuritySearchArgs {
                query: Some(query.to_string()),
                max_results: Some(3),
                response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
                ..Default::default()
            },
        )
        .await
        .expect("security_search succeeds");
        let selected = value["routing_decision"]["selected_providers"]
            .as_array()
            .expect("selected providers");
        assert!(
            selected.iter().any(|provider| provider == "osv"),
            "query {query} must select osv: {value}"
        );
        assert!(
            value["vulnerabilities"]
                .as_array()
                .is_some_and(|vulnerabilities| {
                    vulnerabilities.iter().any(|vulnerability| {
                        vulnerability["summary"] == "XZ Utils backdoor advisory"
                    })
                }),
            "query {query} must return the advisory summary: {value}"
        );
        let warnings = value["warnings"].as_array().expect("warnings");
        assert!(!warnings.iter().any(|warning| {
            warning["message"]
                .as_str()
                .unwrap_or_default()
                .contains("native_advisory_search_unavailable")
        }));
    }

    let plain = run_security_search(
        state_with_test_osv(true),
        SecuritySearchArgs {
            query: Some("log4j vulnerability background".to_string()),
            response_detail: Some(eggsearch::mcp::projection::ResponseDetail::Diagnostic),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");
    let selected = plain["routing_decision"]["selected_providers"]
        .as_array()
        .expect("selected providers");
    assert!(!selected.iter().any(|provider| provider == "osv"));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn disabled_osv_has_no_native_results_and_warning_names_provider() {
    let value = run_security_search(
        state_with_test_osv(false),
        SecuritySearchArgs {
            query: Some("CVE-2024-3094".to_string()),
            cve_id: Some("CVE-2024-3094".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    assert!(value["vulnerabilities"].as_array().unwrap().is_empty());
    let warning = value["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|warning| warning["message"].as_str())
        .find(|message| message.contains("native_advisory_search_unavailable"))
        .expect("native advisory warning");
    assert!(warning.contains("osv"));
    assert!(warning.contains("disabled"));
    assert!(!warning.contains("enable the"));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn advisory_summary_survives_compact_and_standard_projections() {
    for detail in [
        eggsearch::mcp::projection::ResponseDetail::Compact,
        eggsearch::mcp::projection::ResponseDetail::Standard,
    ] {
        let value = run_security_search(
            state_with_test_osv(true),
            SecuritySearchArgs {
                query: Some("CVE-2024-3094".to_string()),
                cve_id: Some("CVE-2024-3094".to_string()),
                response_detail: Some(detail),
                ..Default::default()
            },
        )
        .await
        .expect("security_search succeeds");
        assert_eq!(
            value["vulnerabilities"][0]["summary"],
            "XZ Utils backdoor advisory"
        );
    }
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn generic_only_search_with_zero_vulnerabilities_has_no_severity_warning() {
    let value = run_security_search(
        state_with_engines(
            test_cfg(),
            vec![MockEngine::success("mock_a", Vec::new())],
            Duration::from_secs(5),
        ),
        SecuritySearchArgs {
            query: Some("CVE-2024-3094".to_string()),
            cve_id: Some("CVE-2024-3094".to_string()),
            providers: vec!["mock_a".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    assert!(value["vulnerabilities"].as_array().unwrap().is_empty());
    assert!(
        !value["warnings"].as_array().unwrap().iter().any(|warning| {
            warning["message"]
                .as_str()
                .unwrap_or_default()
                .contains("severity_unavailable")
        })
    );
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn a_returned_vulnerability_without_severity_keeps_the_warning() {
    let state = state_with_recording_advisory(
        Arc::new(std::sync::Mutex::new(Vec::new())),
        Some(eggsearch::core::security::VulnerabilityMetadata {
            ghsa_ids: vec!["GHSA-jfh8-c2jp-5v3q".to_string()],
            summary: Some("Log4Shell advisory".to_string()),
            source: eggsearch::core::security::VulnerabilitySource::Osv,
            ..Default::default()
        }),
    );

    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("log4shell".to_string()),
            ghsa_id: Some("GHSA-jfh8-c2jp-5v3q".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds");

    assert_eq!(value["vulnerabilities"].as_array().unwrap().len(), 1);
    assert!(value["warnings"].as_array().unwrap().iter().any(|warning| {
        warning["message"]
            .as_str()
            .unwrap_or_default()
            .contains("severity_unavailable")
    }));
}

#[cfg(feature = "mock")]
#[derive(Clone, Copy)]
enum PackageAdvisoryOutcome {
    Empty,
    Failed,
    Returned,
}

#[cfg(feature = "mock")]
type RecordedPackageQueries = Arc<std::sync::Mutex<Vec<(String, String, Option<String>)>>>;

#[cfg(feature = "mock")]
struct RecordingPackageAdvisoryEngine {
    seen: RecordedPackageQueries,
    outcome: PackageAdvisoryOutcome,
    vulnerabilities: Vec<eggsearch::core::security::VulnerabilityMetadata>,
}

#[cfg(feature = "mock")]
impl eggsearch::meta::engines::SearchEngine for RecordingPackageAdvisoryEngine {
    fn name(&self) -> &'static str {
        "osv"
    }

    fn search<'a>(
        &'a self,
        _request: &'a eggsearch::meta::engines::EngineSearchRequest,
    ) -> eggsearch::meta::engines::BoxFuture<
        'a,
        Result<
            Vec<eggsearch::meta::engines::models::SearchResult>,
            eggsearch::meta::engines::error::EngineError,
        >,
    > {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn advisory_capabilities(&self) -> eggsearch::meta::engines::AdvisoryCapabilities {
        eggsearch::meta::engines::AdvisoryCapabilities {
            lookup_by_id: false,
            query_by_package: true,
        }
    }

    fn query_advisories_by_package<'a>(
        &'a self,
        ecosystem: &'a str,
        package: &'a str,
        version: Option<&'a str>,
        _max_results: usize,
        _timeout: Duration,
    ) -> eggsearch::meta::engines::BoxFuture<
        'a,
        Result<
            Vec<eggsearch::core::security::VulnerabilityMetadata>,
            eggsearch::meta::engines::error::EngineError,
        >,
    > {
        self.seen.lock().expect("seen lock").push((
            ecosystem.to_string(),
            package.to_string(),
            version.map(str::to_string),
        ));
        let outcome = self.outcome;
        let vulnerabilities = self.vulnerabilities.clone();
        Box::pin(async move {
            match outcome {
                PackageAdvisoryOutcome::Empty => Ok(Vec::new()),
                PackageAdvisoryOutcome::Failed => {
                    Err(eggsearch::meta::engines::error::EngineError::Timeout { engine: "osv" })
                }
                PackageAdvisoryOutcome::Returned => Ok(vulnerabilities),
            }
        })
    }
}

#[cfg(feature = "mock")]
fn state_with_recording_package_advisory(
    seen: RecordedPackageQueries,
    outcome: PackageAdvisoryOutcome,
    vulnerabilities: Vec<eggsearch::core::security::VulnerabilityMetadata>,
) -> Arc<ServerState> {
    let mut cfg = AppConfig::default();
    cfg.search.providers.insert("osv".to_string(), true);
    let engines: Vec<Arc<dyn eggsearch::meta::engines::SearchEngine>> = vec![
        Arc::new(MockEngine::success("duckduckgo", Vec::new())),
        Arc::new(RecordingPackageAdvisoryEngine {
            seen,
            outcome,
            vulnerabilities,
        }),
    ];
    state_with_arc_engines(cfg, engines, Duration::from_secs(5))
}

#[cfg(feature = "mock")]
fn warning_messages(value: &serde_json::Value) -> Vec<String> {
    value["warnings"]
        .as_array()
        .map(|warnings| {
            warnings
                .iter()
                .filter_map(|warning| warning["message"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn package_ecosystem_aliases_reach_osv_under_canonical_spellings() {
    let aliases = [
        ("crates_io", "crates.io"),
        ("crates.io", "crates.io"),
        ("cratesio", "crates.io"),
        ("crate", "crates.io"),
        ("crates", "crates.io"),
        ("cargo", "crates.io"),
        ("rust", "crates.io"),
        ("Crates_IO", "crates.io"),
        ("pypi", "PyPI"),
        ("pip", "PyPI"),
        ("python", "PyPI"),
        ("npm", "npm"),
        ("npmjs.com", "npm"),
        ("javascript", "npm"),
        ("node", "npm"),
        ("go", "Go"),
        ("golang", "Go"),
        ("pkg.go.dev", "Go"),
        ("go_modules", "Go"),
        ("maven", "Maven"),
        ("java", "Maven"),
        ("gradle", "Maven"),
        ("jvm", "Maven"),
        ("NuGet", "NuGet"),
        ("dotnet", "NuGet"),
        (".net", "NuGet"),
        ("rubygems", "RubyGems"),
        ("ruby", "RubyGems"),
        ("gem", "RubyGems"),
        ("packagist", "Packagist"),
        ("composer", "Packagist"),
        ("php", "Packagist"),
    ];
    for (input, expected) in aliases {
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let state = state_with_recording_package_advisory(
            Arc::clone(&seen),
            PackageAdvisoryOutcome::Empty,
            Vec::new(),
        );
        let value = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("example-package".to_string()),
                package: Some("example-package".to_string()),
                ecosystem: Some(input.to_string()),
                providers: vec!["osv".to_string()],
                ..Default::default()
            },
        )
        .await
        .unwrap_or_else(|error| panic!("{input}: {error}"));
        assert_eq!(
            seen.lock().expect("seen lock").clone(),
            vec![(expected.to_string(), "example-package".to_string(), None)],
            "ecosystem '{input}' must reach OSV as '{expected}'"
        );
        assert!(value["vulnerabilities"]
            .as_array()
            .is_none_or(|items| items.is_empty()));
    }
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn unknown_package_ecosystem_rejects_with_field_scoped_repair() {
    let state = state_with_test_osv(true);
    let error = run_security_search(
        state.clone(),
        SecuritySearchArgs {
            query: Some("example-package".to_string()),
            package: Some("example-package".to_string()),
            ecosystem: Some("bogus_eco".to_string()),
            providers: vec!["osv".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect_err("unknown ecosystems are rejected before dispatch");
    let payload = error.error_payload();
    let accepted = serde_json::json!([
        "crates_io",
        "pypi",
        "npm",
        "go",
        "maven",
        "nuget",
        "rubygems",
        "packagist",
        "oci",
        "github_actions"
    ]);
    assert_eq!(payload["code"], "invalid_semantic_value");
    assert_eq!(payload["field"], "ecosystem");
    assert_eq!(payload["accepted"], accepted);
    assert_eq!(payload["repair"]["field"], "ecosystem");
    assert_eq!(payload["repair"]["accepted"], accepted);
    assert!(payload["message"]
        .as_str()
        .unwrap_or_default()
        .contains("invalid ecosystem 'bogus_eco'"));

    let parsed_error = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("ecosystem:bogus_eco vulnerability".to_string()),
            providers: vec!["osv".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect_err("an unknown parsed ecosystem is rejected before dispatch");
    let parsed_payload = parsed_error.error_payload();
    assert_eq!(parsed_payload["code"], "invalid_semantic_value");
    assert_eq!(parsed_payload["field"], "ecosystem");
    assert_eq!(parsed_payload["accepted"], accepted);
    assert_eq!(parsed_payload["repair"]["field"], "ecosystem");
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn package_ecosystems_without_osv_mapping_skip_the_lookup() {
    for input in ["oci", "docker", "github_actions", "actions"] {
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let state = state_with_recording_package_advisory(
            Arc::clone(&seen),
            PackageAdvisoryOutcome::Failed,
            Vec::new(),
        );
        let value = run_security_search(
            state,
            SecuritySearchArgs {
                query: Some("example-image".to_string()),
                package: Some("example-image".to_string()),
                ecosystem: Some(input.to_string()),
                version: Some("1.0.0".to_string()),
                providers: vec!["osv".to_string()],
                ..Default::default()
            },
        )
        .await
        .unwrap_or_else(|error| panic!("{input}: {error}"));
        assert!(
            seen.lock().expect("seen lock").is_empty(),
            "{input} must not send an OSV package query"
        );
        let messages = warning_messages(&value);
        assert!(
            messages.iter().any(|message| {
                message.starts_with("package_security_skipped:")
                    && message.contains("has no OSV advisory mapping")
            }),
            "{input}: {messages:?}"
        );
        assert!(
            !messages
                .iter()
                .any(|message| message.starts_with("version_mismatch:")),
            "{input}: {messages:?}"
        );
        assert!(
            !messages
                .iter()
                .any(|message| message.starts_with("package_security_lookup_failed:")),
            "{input}: {messages:?}"
        );
    }
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn failed_package_lookup_does_not_claim_version_mismatch() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let state =
        state_with_recording_package_advisory(seen, PackageAdvisoryOutcome::Failed, Vec::new());
    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("example-package".to_string()),
            package: Some("example-package".to_string()),
            ecosystem: Some("maven".to_string()),
            version: Some("1.0.0".to_string()),
            providers: vec!["osv".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds with a failed advisory provider");
    let messages = warning_messages(&value);
    assert!(
        messages.iter().any(|message| message
            .starts_with("package_security_lookup_failed: package advisory lookup did not complete; version-specific advisory status is unknown")),
        "{messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| message.starts_with("version_mismatch:")),
        "{messages:?}"
    );
    let structured = value["structured_warnings"]
        .as_array()
        .expect("structured warnings");
    assert!(structured
        .iter()
        .any(|warning| warning["code"] == "package_security_lookup_failed"));
    assert!(!structured
        .iter()
        .any(|warning| warning["code"] == "version_mismatch"));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn successful_zero_result_package_lookup_keeps_version_mismatch() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let state =
        state_with_recording_package_advisory(seen, PackageAdvisoryOutcome::Empty, Vec::new());
    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("example-package".to_string()),
            package: Some("example-package".to_string()),
            ecosystem: Some("pypi".to_string()),
            version: Some("1.0.0".to_string()),
            providers: vec!["osv".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("security_search succeeds with a completed empty lookup");
    let messages = warning_messages(&value);
    assert!(
        messages
            .iter()
            .any(|message| message.starts_with("version_mismatch:")),
        "{messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| message.starts_with("package_security_lookup_failed:")),
        "{messages:?}"
    );
    let structured = value["structured_warnings"]
        .as_array()
        .expect("structured warnings");
    assert!(structured
        .iter()
        .any(|warning| warning["code"] == "version_mismatch"));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn crates_io_alias_returns_advisories() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let vulnerability = eggsearch::core::security::VulnerabilityMetadata {
        osv_ids: vec!["GHSA-xxxx-xxxx-xxxx".to_string()],
        ecosystem: Some("crates.io".to_string()),
        package: Some("time".to_string()),
        affected_ranges: vec!["< 0.1.45".to_string()],
        summary: Some("time advisory".to_string()),
        source: eggsearch::core::security::VulnerabilitySource::Osv,
        ..Default::default()
    };
    let state = state_with_recording_package_advisory(
        Arc::clone(&seen),
        PackageAdvisoryOutcome::Returned,
        vec![vulnerability],
    );
    let value = run_security_search(
        state,
        SecuritySearchArgs {
            query: Some("time vulnerability".to_string()),
            package: Some("time".to_string()),
            ecosystem: Some("crates_io".to_string()),
            version: Some("0.1.44".to_string()),
            providers: vec!["osv".to_string()],
            ..Default::default()
        },
    )
    .await
    .expect("crates_io package search succeeds");
    assert_eq!(value["resolved_identifiers"]["ecosystem"], "crates.io");
    assert_eq!(
        seen.lock().expect("seen lock").clone(),
        vec![(
            "crates.io".to_string(),
            "time".to_string(),
            Some("0.1.44".to_string())
        )]
    );
    assert_eq!(value["vulnerabilities"].as_array().unwrap().len(), 1);
    let messages = warning_messages(&value);
    assert!(
        !messages
            .iter()
            .any(|message| message.starts_with("version_mismatch:")),
        "{messages:?}"
    );
}

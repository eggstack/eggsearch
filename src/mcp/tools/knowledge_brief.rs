use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::common::{RepairHint, ToolError, ToolErrorCode};
use crate::core::config::default_config_path;
use crate::core::knowledge_delta::{
    bound_chars, bound_items, parse_caller_override, parse_cutoff_policy, parse_refresh,
    BriefInputError, CutoffOverrideInput,
};
use crate::mcp::policy::{live_allowed, live_search_denied_message, Policy};
use crate::mcp::state::ServerState;
use crate::meta::knowledge_delta::{
    EvidenceFetchFuture, FetchedEvidence, KnowledgeEvidenceFetcher,
};

pub(super) const COMPACT_FIELDS: &[&str] = &[];

/// Argument keys accepted as a near miss for `cutoff_override`.
///
/// The advertised schema names `cutoff_override` only, so the near-miss keys
/// are absent from the advertised properties. The unknown-field boundary must
/// still accept them.
pub const CUTOFF_FIELD_NEAR_MISS_KEYS: [&str; 3] = ["cutoff", "knowledge_cutoff", "cutoff_date"];

#[derive(Clone, Debug, Default, Serialize, schemars::JsonSchema)]
pub struct KnowledgeBriefArgs {
    /// First query topic.
    pub topic: String,
    /// Trim/casefold; .↔- separators; strip ~, :free, prefix /. Space/_ unresolved; hints dash spellings; near-miss candidates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    /// cutoff_override: YYYY-MM-DD=day, YYYY-MM=month, YYYY=year; unknown needs no date; precision, source, reason required (date only for day/month/year); not provider-official; near-miss keys cutoff, cutoff_date, knowledge_cutoff are rejected with a repair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutoff_override: Option<CutoffOverrideInput>,
    /// Delta limit (default/cap 8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<usize>,
    /// Delta char limit in Unicode scalars (default 6000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_chars: Option<usize>,
    /// Refresh: `live` (default), `prefer_live`, or `index`; `index` requires `[knowledge_delta.index].enabled = true`; no mode writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh: Option<String>,
    /// Write selected public evidence to local index; requires `[knowledge_delta.index].enabled = true`. The default `live` refresh writes nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retain: bool,
    /// Also read matching indexed topics; requires `[knowledge_delta.index].enabled = true`; the selected refresh mode controls live retrieval.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub related_topics: bool,
    /// Language hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `upper_bound` (default): recorded bounds; `published_only`: published values only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutoff_policy: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    #[schemars(skip)]
    pub cutoff_field_near_miss: Option<String>,
}

#[derive(Deserialize)]
struct KnowledgeBriefArgsWire {
    topic: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    cutoff_override: Option<CutoffOverrideInput>,
    #[serde(default)]
    max_items: Option<usize>,
    #[serde(default)]
    max_chars: Option<usize>,
    #[serde(default)]
    refresh: Option<String>,
    #[serde(default)]
    retain: bool,
    #[serde(default)]
    related_topics: bool,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    cutoff_policy: Option<String>,
}

impl<'de> Deserialize<'de> for KnowledgeBriefArgs {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let cutoff_field_near_miss = CUTOFF_FIELD_NEAR_MISS_KEYS
            .into_iter()
            .find(|field| value.get(*field).is_some_and(|value| !value.is_null()))
            .map(|field| field.to_string());
        let wire = serde_json::from_value::<KnowledgeBriefArgsWire>(value)
            .map_err(<D::Error as serde::de::Error>::custom)?;
        Ok(Self {
            topic: wire.topic,
            model_id: wire.model_id,
            cutoff_override: wire.cutoff_override,
            max_items: wire.max_items,
            max_chars: wire.max_chars,
            refresh: wire.refresh,
            retain: wire.retain,
            related_topics: wire.related_topics,
            language: wire.language,
            cutoff_policy: wire.cutoff_policy,
            cutoff_field_near_miss,
        })
    }
}

struct BriefToolFetcher {
    state: Arc<ServerState>,
}

impl KnowledgeEvidenceFetcher for BriefToolFetcher {
    fn fetch<'a>(&'a self, url: &'a str, topic: &'a str) -> EvidenceFetchFuture<'a> {
        let state = Arc::clone(&self.state);
        let url = url.to_string();
        let topic = topic.to_string();
        Box::pin(async move {
            let value = super::web_fetch::run_web_fetch_for_knowledge_brief(
                state,
                url,
                topic,
                crate::core::knowledge_delta::EXCERPT_CHAR_CAP,
            )
            .await
            .map_err(|_| "bounded web fetch failed".to_string())?;
            let (mut excerpt, mut spans) = value["document"]["chunks"]
                .as_array()
                .map(|chunks| extract_brief_excerpt(chunks))
                .unwrap_or_default();
            if excerpt.is_empty() {
                excerpt = value["text"].as_str().unwrap_or_default().to_string();
            }
            if spans.is_empty() && !excerpt.is_empty() {
                spans.push(serde_json::json!({
                    "kind": "fetched_text",
                    "offset_start": 0,
                    "offset_end": excerpt.chars().count(),
                }));
            }
            let cacheable = fetched_evidence_is_cacheable(&value);
            let source_truncated = value["truncated"].as_bool().unwrap_or(false)
                || value["document"]["document_truncated"]
                    .as_bool()
                    .unwrap_or(false);
            let declared_dates = value["document"]["declared_dates"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| serde_json::from_value(item.clone()).ok())
                        .collect()
                })
                .unwrap_or_default();
            Ok(FetchedEvidence {
                excerpt,
                source_title: value["title"].as_str().map(ToString::to_string),
                spans,
                cacheable,
                source_truncated,
                declared_dates,
            })
        })
    }
}

fn extract_brief_excerpt(chunks: &[serde_json::Value]) -> (String, Vec<serde_json::Value>) {
    let mut ordered: Vec<_> = chunks
        .iter()
        .enumerate()
        .filter(|(_, chunk)| {
            chunk["text"]
                .as_str()
                .is_some_and(|text| !text.trim().is_empty())
        })
        .collect();
    ordered.sort_by_key(|(index, chunk)| {
        let has_heading_path = chunk["heading_path"]
            .as_array()
            .is_some_and(|path| !path.is_empty());
        (
            !has_heading_path,
            chunk["block_start"].as_u64().unwrap_or(u64::MAX),
            *index,
        )
    });
    let mut excerpt = String::new();
    let mut spans = Vec::new();
    for (_, chunk) in ordered.into_iter().take(2) {
        let Some(text) = chunk["text"].as_str() else {
            continue;
        };
        if !excerpt.is_empty() {
            excerpt.push('\n');
        }
        excerpt.push_str(text);
        let has_heading_path = chunk["heading_path"]
            .as_array()
            .is_some_and(|path| !path.is_empty());
        spans.push(serde_json::json!({
            "kind": "document_chunk",
            "chunk_id": chunk["chunk_id"],
            "block_start": chunk["block_start"],
            "block_end": chunk["block_end"],
            "heading_path": chunk["heading_path"],
            "selection_basis": if has_heading_path { "heading_path" } else { "block_order" },
            "chrome_may_remain": !has_heading_path,
        }));
    }
    (excerpt, spans)
}

fn fetched_evidence_is_cacheable(value: &serde_json::Value) -> bool {
    let status = value["status"].as_u64().unwrap_or_default();
    let cache_status = value["cache_status"]
        .as_str()
        .and_then(|cache_status| {
            serde_json::from_value::<crate::fetch::cache::CacheStatus>(serde_json::Value::String(
                cache_status.to_string(),
            ))
            .ok()
        })
        .map(|cache_status| cache_status.is_storable())
        .unwrap_or(false);
    (200..300).contains(&status)
        && cache_status
        && value["trust"] == "external_untrusted"
        && value["browser_profile"].is_null()
        && value["transport"] == "http"
        && value["manual_interaction_required"].as_bool() == Some(false)
}

pub async fn run_knowledge_brief(
    state: Arc<ServerState>,
    args: KnowledgeBriefArgs,
) -> Result<serde_json::Value, ToolError> {
    if let Some(field) = args.cutoff_field_near_miss.as_deref() {
        return Err(ToolError::invalid_semantic_value(
            "cutoff_override",
            field,
            &["date", "precision", "source", "reason"],
        ));
    }
    let refresh = parse_refresh(args.refresh.as_deref()).map_err(input_error)?;
    let cutoff_policy = parse_cutoff_policy(args.cutoff_policy.as_deref()).map_err(input_error)?;
    if refresh.searches_live() && matches!(live_allowed(state.config.search.mode), Policy::Deny) {
        return Err(ToolError::Validation(live_search_denied_message(
            "knowledge_brief",
        )));
    }
    if args.topic.trim().is_empty() {
        return Err(input_error(BriefInputError::EmptyTopic));
    }
    if args.retain && !state.config.knowledge_delta.index.enabled {
        return Err(ToolError::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            "retain requires [knowledge_delta.index].enabled = true; set it and restart the server, then retry",
            RepairHint::new(Some("retain"), &["false"], None),
        ));
    }
    let caller_cutoff = match args.cutoff_override.as_ref() {
        Some(input) => Some(parse_caller_override(input).map_err(input_error)?),
        None => None,
    };
    let max_items = bound_items(args.max_items).map_err(input_error)?;
    let max_chars = bound_chars(args.max_chars).map_err(input_error)?;
    let config_dir = default_config_path()
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let query = crate::meta::knowledge_delta::BriefQuery {
        topic: args.topic,
        model_id: args.model_id.filter(|value| !value.trim().is_empty()),
        caller_cutoff,
        max_items,
        max_chars,
        refresh,
        retain: args.retain,
        related_topics: args.related_topics,
        language: args.language.filter(|value| !value.trim().is_empty()),
        partition: "anonymous".into(),
        cutoff_policy,
    };
    let fetcher = BriefToolFetcher {
        state: Arc::clone(&state),
    };
    let run = crate::meta::knowledge_delta::BriefRun {
        adapter: state.adapter.as_ref(),
        config: state.config.as_ref(),
        max_results_cap: state.config.search.max_results_cap,
        config_dir,
        evidence_fetcher: Some(&fetcher),
    };
    crate::meta::knowledge_delta::run_knowledge_brief(&run, &query)
        .await
        .map_err(|failure| match failure {
            crate::meta::knowledge_delta::BriefFailure::InvalidInput(message) => {
                ToolError::Validation(message)
            }
            crate::meta::knowledge_delta::BriefFailure::RetrievalFailed { message, data } => {
                ToolError::execution_with_data(ToolErrorCode::UpstreamFailed, message, data)
            }
        })
}

fn input_error(error: BriefInputError) -> ToolError {
    match error {
        topic @ BriefInputError::EmptyTopic => ToolError::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            topic.message(),
            RepairHint::new(Some("topic"), &["non-empty topic"], None),
        ),
        BriefInputError::UnknownRefresh(value) => {
            ToolError::invalid_semantic_value("refresh", &value, &["live", "prefer_live", "index"])
        }
        BriefInputError::UnknownCutoffPolicy(value) => ToolError::invalid_semantic_value(
            "cutoff_policy",
            &value,
            &["upper_bound", "published_only"],
        ),
        precision @ BriefInputError::InvalidCutoffPrecision => ToolError::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            precision.message(),
            RepairHint::new(
                Some("cutoff_override.precision"),
                &["day", "month", "year", "unknown"],
                None,
            ),
        ),
        BriefInputError::MalformedOverride(detail) if detail == "reason must be non-empty" => {
            ToolError::execution_with_repair(
                ToolErrorCode::InvalidSemanticValue,
                format!("cutoff_override: {detail}"),
                RepairHint::new(Some("cutoff_override.reason"), &["non-empty reason"], None),
            )
        }
        BriefInputError::MalformedOverride(detail) if detail == "source must be non-empty" => {
            ToolError::execution_with_repair(
                ToolErrorCode::InvalidSemanticValue,
                format!("cutoff_override: {detail}"),
                RepairHint::new(Some("cutoff_override.source"), &["non-empty source"], None),
            )
        }
        BriefInputError::MalformedOverride(detail)
            if detail == "must not be labeled provider-official" =>
        {
            ToolError::execution_with_repair(
                ToolErrorCode::InvalidSemanticValue,
                format!("cutoff_override: {detail}"),
                RepairHint::new(
                    Some("cutoff_override.source"),
                    &["caller-declared source (not provider_official or official)"],
                    None,
                ),
            )
        }
        BriefInputError::MalformedOverride(detail) if detail == "date does not match precision" => {
            ToolError::execution_with_repair(
                ToolErrorCode::InvalidSemanticValue,
                format!("cutoff_override: {detail}"),
                RepairHint::new(
                    Some("cutoff_override.date"),
                    &[
                        "YYYY-MM-DD (precision day)",
                        "YYYY-MM (precision month)",
                        "YYYY (precision year)",
                    ],
                    None,
                ),
            )
        }
        other => ToolError::Validation(other.message()),
    }
}

#[cfg(test)]
mod tests {
    use super::extract_brief_excerpt;

    #[test]
    fn brief_fetcher_prefers_heading_chunks_and_records_residual_chrome() {
        let chunks = vec![
            serde_json::json!({
                "text": "| Hacker Newsnew|past|comments|ask|show|jobs|submitlogin |",
                "chunk_id": "chunk_nav",
                "heading_path": [],
                "block_start": 0,
                "block_end": 0,
            }),
            serde_json::json!({
                "text": "Story: A bounded article passage.",
                "chunk_id": "chunk_story",
                "heading_path": ["Story"],
                "block_start": 4,
                "block_end": 4,
            }),
        ];
        let (excerpt, spans) = extract_brief_excerpt(&chunks);
        assert!(excerpt.starts_with("Story: A bounded article passage."));
        assert_eq!(spans[0]["selection_basis"], "heading_path");
        assert_eq!(spans[0]["chrome_may_remain"], false);
        assert_eq!(spans[1]["chrome_may_remain"], true);
    }

    #[test]
    fn ordinary_http_response_with_false_manual_interaction_flag_is_cacheable() {
        let response = serde_json::json!({
            "status": 200,
            "cache_status": "miss",
            "trust": "external_untrusted",
            "browser_profile": null,
            "transport": "http",
            "manual_interaction_required": false,
        });
        assert!(super::fetched_evidence_is_cacheable(&response));
    }

    #[test]
    fn the_indexability_rule_follows_the_cache_status_vocabulary() {
        use crate::fetch::cache::CacheStatus;
        for (status, storable) in [
            (CacheStatus::Miss, true),
            (CacheStatus::Hit, true),
            (CacheStatus::Revalidated, true),
            (CacheStatus::Bypassed, false),
            (CacheStatus::NotCacheable, false),
        ] {
            assert_eq!(status.is_storable(), storable, "{status:?}");
            let response = serde_json::json!({
                "status": 200,
                "cache_status": serde_json::to_value(status).expect("status serializes"),
                "trust": "external_untrusted",
                "browser_profile": null,
                "transport": "http",
                "manual_interaction_required": false,
            });
            assert_eq!(
                super::fetched_evidence_is_cacheable(&response),
                storable,
                "{status:?}"
            );
        }
    }

    #[test]
    fn an_unknown_cache_status_is_never_indexable() {
        let response = serde_json::json!({
            "status": 200,
            "cache_status": "a_status_the_fetch_layer_does_not_publish",
            "trust": "external_untrusted",
            "browser_profile": null,
            "transport": "http",
            "manual_interaction_required": false,
        });
        assert!(!super::fetched_evidence_is_cacheable(&response));
    }
}

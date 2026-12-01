#[path = "web_fetch_snapshot.rs"]
mod snapshot_response;

use super::common::*;
#[cfg(feature = "browser")]
use super::web_fetch_escalation::{escalate_gated_status, GatedEscalation, GatedEscalationRequest};
use super::web_fetch_window::{windowed_fetch, WindowedFetch};
#[cfg(feature = "browser")]
use crate::fetch::browser::gated_status;
use crate::fetch::FetchClient;
use crate::mcp::policy::{fetch_allowed, web_fetch_denied_message, Policy};
use crate::mcp::state::ServerState;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub(crate) use super::web_fetch_options::{
    cache_only_miss, cache_only_render_conflict, fetch_tool_error, is_none_or_false,
    parse_render_request, selector_validation_error, validate_batch_route_options, RenderRequest,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WebFetchArgs {
    /// The URL to fetch. Must be a valid HTTP(S) URL.
    pub url: String,
    /// Maximum characters to extract. `max_length` is accepted as a
    /// compatibility alias. Defaults to server config.
    #[serde(default, alias = "max_length")]
    pub max_chars: Option<usize>,
    /// Timeout in milliseconds. Defaults to server config.
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    /// Extraction mode: "text" (default), "markdown", or "metadata_only".
    #[serde(default)]
    pub extract_mode: Option<crate::core::fetch::ExtractMode>,
    /// Whether to include extracted links. Defaults to the server's
    /// `[fetch].include_links_default` config value when omitted.
    #[serde(default)]
    pub include_links: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "CSS selectors to include in document order.")]
    pub include_selectors: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "CSS selectors whose subtrees are excluded.")]
    pub exclude_selectors: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Bounded CSS-selector HTML attribute extractions.")]
    pub attributes: Option<Vec<crate::core::fetch::FetchAttributeRequest>>,
    /// PDF-specific options. Only applies when fetching a PDF document.
    #[serde(default)]
    #[cfg_attr(not(feature = "pdf"), schemars(skip))]
    pub pdf: Option<crate::core::fetch::PdfFetchOptions>,
    /// Cache policy: "default" (use cache), "bypass" (skip read),
    /// "refresh" (revalidate even if fresh), or "cache_only" (read stored derived data only).
    #[serde(default)]
    pub cache_policy: Option<crate::core::fetch::FetchCachePolicy>,
    /// Caller maximum acceptable cache age in seconds. Only tightens
    /// origin freshness; `0` forces revalidation without disabling
    /// cache storage. Ignored when `cache_policy = "bypass"`.
    #[serde(default)]
    pub max_cache_age_seconds: Option<u64>,
    /// Optional focus query for deterministic query-focused chunk
    /// selection over the extracted document. No extra URL traversal.
    /// `question` and `prompt` are accepted as compatibility aliases.
    #[serde(default, alias = "question", alias = "prompt")]
    pub focus: Option<String>,
    /// Maximum focused chunks to return (1-5, default 5).
    #[serde(default)]
    pub focus_max_chunks: Option<usize>,
    /// Maximum focused characters to return. Defaults to the effective
    /// `max_chars` budget.
    #[serde(default)]
    pub focus_max_chars: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[allow(missing_docs)]
    pub snapshot: Option<crate::core::fetch::FetchSnapshotRequest>,
    /// Render policy: "http_only" (default), "auto", or "browser".
    /// Controls whether fetch may escalate to headless browser rendering
    /// for JavaScript-heavy pages. Requires the `browser` feature.
    #[serde(default)]
    #[cfg_attr(not(feature = "browser"), schemars(skip))]
    pub render: Option<String>,
    /// Named browser profile for persistent session reuse. When set,
    /// the fetch uses a profile-scoped Chrome context with persisted
    /// cookies and storage. The profile must exist and be allowed for
    /// the requested origin. Profile creation is a CLI-only operation
    /// (`eggsearch browser-login`). Omit for ephemeral browser context.
    /// Requires the `browser` feature.
    #[serde(default)]
    #[cfg_attr(not(feature = "browser"), schemars(skip))]
    pub browser_profile: Option<String>,
    #[cfg_attr(not(feature = "browser"), schemars(skip))]
    #[schemars(
        description = "Include a bounded viewport screenshot of an HTTP(S) webpage as MCP image content."
    )]
    #[serde(default, skip_serializing_if = "is_none_or_false")]
    pub include_screenshot: Option<bool>,
    /// Zero-based character offset into the addressable document text.
    /// `start_index` is accepted as a compatibility alias.
    #[serde(default, alias = "start_index")]
    pub offset: Option<usize>,
    /// Max characters from `offset`; clamped to the server maximum.
    #[serde(default)]
    pub limit: Option<usize>,
    /// Response detail: brief, compact, standard, or diagnostic.
    #[serde(default)]
    pub response_detail: Option<crate::mcp::projection::ResponseDetail>,
}

/// Run the `web_fetch` tool.
pub async fn run_web_fetch(
    state: Arc<ServerState>,
    args: WebFetchArgs,
) -> Result<serde_json::Value, ToolError> {
    let mut progress = crate::mcp::progress::ProgressSink::disabled();
    run_web_fetch_with_progress(state, args, &mut progress).await
}

pub async fn run_web_fetch_with_progress(
    state: Arc<ServerState>,
    args: WebFetchArgs,
    progress: &mut crate::mcp::progress::ProgressSink,
) -> Result<serde_json::Value, ToolError> {
    run_web_fetch_outcome_with_progress(state, args, progress)
        .await
        .map(|outcome| outcome.value)
}

pub(crate) async fn run_web_fetch_outcome_with_progress(
    state: Arc<ServerState>,
    args: WebFetchArgs,
    progress: &mut crate::mcp::progress::ProgressSink,
) -> Result<ToolOutcome, ToolError> {
    run_web_fetch_inner(state, args, progress, None, None, true).await
}

pub(crate) async fn run_web_fetch_with_prepared_client(
    state: Arc<ServerState>,
    args: WebFetchArgs,
    client: Arc<FetchClient>,
    budget_ms: u64,
) -> Result<ToolOutcome, ToolError> {
    let mut progress = crate::mcp::progress::ProgressSink::disabled();
    run_web_fetch_inner(
        state,
        args,
        &mut progress,
        Some(client),
        Some(budget_ms),
        true,
    )
    .await
}

pub(crate) async fn run_web_fetch_for_knowledge_brief(
    state: Arc<ServerState>,
    url: String,
    focus: String,
    max_chars: usize,
) -> Result<serde_json::Value, ToolError> {
    let args = WebFetchArgs {
        url,
        max_chars: Some(max_chars),
        timeout_ms: None,
        extract_mode: Some(crate::core::fetch::ExtractMode::Text),
        include_links: Some(false),
        include_selectors: None,
        exclude_selectors: None,
        attributes: None,
        pdf: None,
        cache_policy: None,
        max_cache_age_seconds: None,
        focus: Some(focus),
        focus_max_chunks: Some(2),
        focus_max_chars: Some(max_chars),
        snapshot: None,
        render: Some("http_only".into()),
        browser_profile: None,
        include_screenshot: Some(false),
        offset: None,
        limit: None,
        response_detail: Some(crate::mcp::projection::ResponseDetail::Diagnostic),
    };
    let mut progress = crate::mcp::progress::ProgressSink::disabled();
    run_web_fetch_inner(state, args, &mut progress, None, None, false)
        .await
        .map(|outcome| outcome.value)
}

async fn run_web_fetch_inner(
    state: Arc<ServerState>,
    args: WebFetchArgs,
    progress: &mut crate::mcp::progress::ProgressSink,
    prepared_client: Option<Arc<FetchClient>>,
    prepared_budget_ms: Option<u64>,
    allow_challenge_replay: bool,
) -> Result<ToolOutcome, ToolError> {
    use crate::core::fetch::ExtractMode;
    use crate::fetch::accept::select_accept_policy;
    use crate::fetch::cache::{
        build_raw_cache_key_with_route, build_raw_response_hash, should_cache_response, CacheScope,
        CacheStatus, FetchCacheMetadata,
    };
    use crate::fetch::origin::{classify_network_error, OriginKey};

    if matches!(fetch_allowed(state.config.fetch.enabled), Policy::Deny) {
        return Err(ToolError::Validation(web_fetch_denied_message()));
    }

    let snapshot_request = line_snapshot_request(args.snapshot)?;

    let selector_scope = crate::fetch::scope::validate_selector_request(
        args.include_selectors.as_deref(),
        args.exclude_selectors.as_deref(),
        args.attributes.as_deref(),
    )
    .map_err(|error| selector_validation_error(error, None))?;
    let include_screenshot = args.include_screenshot.unwrap_or(false);
    let requested_cache_policy =
        crate::core::fetch_policy::cache_policy_or_default(args.cache_policy);
    if requested_cache_policy == crate::core::fetch::FetchCachePolicy::CacheOnly
        && (args.render.as_deref() == Some("browser") || include_screenshot)
    {
        return Err(cache_only_render_conflict(None));
    }

    let target = crate::core::fetch_locator::resolve_fetch_target(
        crate::core::fetch_locator::FetchTarget::WebUrl(&args.url),
    )
    .map_err(ToolError::Validation)?;
    let crate::core::fetch_locator::FetchLocator::WebUrl(resolved_url) = &target else {
        return Err(ToolError::internal(
            "web fetch resolved to a non-web target",
        ));
    };
    let trimmed_url = resolved_url.as_str();
    let proxy_plan = crate::fetch::proxy::FetchProxyPlan::new(&state.config.fetch.proxy)
        .map_err(fetch_tool_error)?;
    validate_batch_route_options(
        state.as_ref(),
        trimmed_url,
        args.render.as_deref(),
        args.browser_profile.as_deref(),
        include_screenshot,
        true,
    )?;

    if let Some(0) = args.max_chars {
        return Err(ToolError::Validation("max_chars must be > 0".to_string()));
    }

    if let Some(0) = args.timeout_ms {
        return Err(ToolError::Validation("timeout_ms must be > 0".to_string()));
    }

    if let Some(0) = args.limit {
        return Err(ToolError::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            "limit must be > 0; an addressed window is a half-open character range".to_string(),
            RepairHint::new(Some("limit"), &[], None),
        ));
    }

    let addressed = args.offset.is_some() || args.limit.is_some();
    let max_chars_cap = state.config.fetch.max_chars_cap;
    if addressed {
        if let Some(supplied) = args.focus_max_chars {
            let effective = supplied.min(max_chars_cap).max(1);
            if effective != supplied {
                return Err(addressing_rejected(AddressError::PlanMismatch {
                    field: "focus_max_chars",
                    supplied,
                    effective,
                }));
            }
        }
    }

    let effective_timeout_ms = args
        .timeout_ms
        .filter(|ms| *ms < state.config.fetch.timeout_ms);
    let budget_ms = prepared_budget_ms
        .unwrap_or_else(|| effective_timeout_ms.unwrap_or(state.config.fetch.timeout_ms));

    let extract_mode = args.extract_mode.unwrap_or(ExtractMode::Text);

    let base_client: Arc<FetchClient> = match prepared_client {
        Some(client) => client,
        None => {
            let base_client: Arc<FetchClient> = state.fetch_client().ok_or_else(|| {
                ToolError::internal(
                    "fetch client unavailable; is [fetch].enabled = true?".to_string(),
                )
            })?;
            if let Some(ms) = effective_timeout_ms {
                Arc::new(base_client.with_timeout_ms(ms).map_err(|e| {
                    ToolError::internal(format!("failed to create timeout override: {e}"))
                })?)
            } else {
                base_client
            }
        }
    };
    let client = Arc::new(base_client.with_proxy_route(proxy_plan.clone()));

    let include_links = args
        .include_links
        .unwrap_or(state.config.fetch.include_links_default);

    let cache_policy = if include_screenshot {
        crate::core::fetch::FetchCachePolicy::Bypass
    } else {
        requested_cache_policy
    };

    if let Err(e) = crate::core::fetch_policy::validate_cache_age(args.max_cache_age_seconds) {
        return Err(ToolError::Validation(e));
    }
    let focus_query = match crate::core::fetch_policy::validate_focus_query(args.focus.as_deref()) {
        Ok(q) => q,
        Err(e) => return Err(ToolError::Validation(e)),
    };
    if let Err(e) = crate::core::fetch_policy::validate_focus_max_chunks(args.focus_max_chunks) {
        return Err(ToolError::Validation(e));
    }
    if let Err(e) = crate::core::fetch_policy::validate_focus_max_chars(args.focus_max_chars) {
        return Err(ToolError::Validation(e));
    }
    if let Err(e) = crate::core::fetch_policy::validate_focus_for_extract_mode(
        focus_query.as_deref(),
        extract_mode,
    ) {
        return Err(ToolError::Validation(e));
    }

    #[cfg(feature = "browser")]
    #[allow(unused_mut)]
    let mut used_profile_name: Option<String> = None;
    #[cfg(not(feature = "browser"))]
    let used_profile_name: Option<String> = None;
    #[cfg(feature = "browser")]
    #[allow(unused_mut)]
    let mut profile_cache_scope_id: Option<String> = None;
    #[cfg(not(feature = "browser"))]
    let profile_cache_scope_id: Option<String> = None;
    #[cfg(feature = "browser")]
    #[allow(unused_mut)]
    let mut profile_chrome_data_dir: Option<std::path::PathBuf> = None;
    #[cfg(not(feature = "browser"))]
    let _profile_chrome_data_dir: Option<std::path::PathBuf> = None;
    #[cfg(feature = "browser")]
    #[allow(unused_mut)]
    let mut _profile_lock: Option<crate::fetch::browser::ProfileLock> = None;
    #[cfg(not(feature = "browser"))]
    let _profile_lock: Option<()> = None;

    let configured_render = if state.config.fetch.browser.enabled {
        match state.config.fetch.browser.policy.as_str() {
            "http_only" | "auto" | "browser" => state.config.fetch.browser.policy.as_str(),
            _ => "http_only",
        }
    } else {
        "http_only"
    };
    let parsed_render_request =
        parse_render_request(Some(args.render.as_deref().unwrap_or(configured_render)))?;
    let render_request = if include_screenshot {
        RenderRequest::Browser
    } else {
        parsed_render_request
    };

    #[cfg(feature = "browser")]
    let render_policy = match render_request {
        RenderRequest::HttpOnly => crate::fetch::browser::RenderPolicy::HttpOnly,
        RenderRequest::Auto => crate::fetch::browser::RenderPolicy::Auto,
        RenderRequest::Browser => crate::fetch::browser::RenderPolicy::Browser,
    };
    #[cfg(feature = "browser")]
    let mut browser_available = false;
    #[cfg(feature = "browser")]
    let browser_unavailable_reason = if state.config.fetch.browser.enabled {
        crate::fetch::browser::browser_discovery_reason(&state.browser_discovery_state)
            .unwrap_or_else(|| "browser rendering is unavailable".to_string())
    } else {
        "browser rendering is disabled in config".to_string()
    };
    #[cfg(not(feature = "browser"))]
    let browser_available = false;
    #[cfg(not(feature = "browser"))]
    let browser_unavailable_reason =
        "browser rendering is not compiled into this build".to_string();

    #[cfg(not(feature = "browser"))]
    {
        if matches!(render_request, RenderRequest::Browser) || args.browser_profile.is_some() {
            return Err(browser_not_compiled_error());
        }
    }

    #[cfg(feature = "browser")]
    {
        use crate::fetch::browser::RenderPolicy;

        if matches!(render_policy, RenderPolicy::HttpOnly) && args.browser_profile.is_some() {
            if !state.config.fetch.browser.enabled {
                return Err(browser_disabled_error());
            }
            return Err(ToolError::Validation(
                "browser_profile is not valid with render=http_only".to_string(),
            ));
        }

        let explicit_browser =
            matches!(render_policy, RenderPolicy::Browser) || args.browser_profile.is_some();
        match state.browser_lifecycle() {
            None => {
                if explicit_browser {
                    return Err(browser_disabled_error());
                }
            }
            Some(lifecycle) if !lifecycle.is_available() => {
                if explicit_browser {
                    return Err(browser_unavailable_error(
                        &crate::fetch::browser::browser_discovery_reason(
                            &state.browser_discovery_state,
                        )
                        .unwrap_or_else(|| "browser rendering is unavailable".to_string()),
                    ));
                }
            }
            Some(_) => {
                if !matches!(render_policy, RenderPolicy::HttpOnly) {
                    browser_available = true;
                }
            }
        }

        if let Some(ref profile_name) = args.browser_profile {
            let mgr = state.profile_manager.as_ref().ok_or_else(|| {
                ToolError::Validation(
                    "browser profiles are not enabled; \
                     set [fetch.browser.persistent_profiles].enabled = true"
                        .to_string(),
                )
            })?;
            let parsed_url = url::Url::parse(trimmed_url)
                .map_err(|e| ToolError::Validation(format!("invalid URL: {e}")))?;
            let request_origin = format!("{}://{}", parsed_url.scheme(), parsed_url.authority());
            let meta = mgr
                .resolve_for_origin(profile_name, &request_origin)
                .map_err(|e| match e {
                    crate::fetch::browser::ProfileError::ProfileNotFound(_) => {
                        let command = format!("eggsearch browser-login {request_origin} --profile {profile_name}");
                        ToolError::execution_with_repair(
                            ToolErrorCode::ManualInteractionRequired,
                            format!("browser_profile: {profile_name}; run `{command}`"),
                            RepairHint::new(
                                Some("browser_profile"),
                                &["an existing or new persistent browser profile"],
                                Some(&command),
                            ),
                        )
                    }
                    crate::fetch::browser::ProfileError::ProfilesDisabled => {
                        ToolError::Validation("browser profiles are not enabled; set [fetch.browser.persistent_profiles].enabled = true".to_string())
                    }
                    other => ToolError::internal(format!("browser_profile: {other}")),
                })?;
            let lock = mgr.acquire_lock(&meta.id).map_err(|e| match e {
                crate::fetch::browser::ProfileError::ProfileBusy(name) => ToolError::Validation(
                    format!("browser_profile '{name}' is busy (locked by another process)"),
                ),
                other => ToolError::internal(format!("browser_profile lock: {other}")),
            })?;
            _profile_lock = Some(lock);
            profile_cache_scope_id = Some(meta.id.clone());
            used_profile_name = Some(meta.display_name.clone());
            profile_chrome_data_dir = Some(mgr.chrome_data_dir_for(&meta.id));
        }
    }

    let scope = if let Some(ref id) = profile_cache_scope_id {
        CacheScope::Profile(crate::fetch::cache::ProfileId::opaque(id.clone()))
    } else {
        CacheScope::Anonymous
    };

    let parsed_url = url::Url::parse(trimmed_url)
        .map_err(|e| ToolError::Validation(format!("invalid URL: {e}")))?;
    let origin_key = OriginKey::from_url(&parsed_url)
        .ok_or_else(|| ToolError::Validation("URL must be http or https".into()))?;
    let (route_fingerprint, response_route) = if matches!(render_request, RenderRequest::Browser) {
        (None, None)
    } else {
        let route_decision = proxy_plan.select(&parsed_url);
        (
            route_decision.fingerprint,
            proxy_plan.response_route(&parsed_url),
        )
    };

    let mut metadata = FetchCacheMetadata::default();

    let pdf_pages = args.pdf.as_ref().and_then(|p| p.pages.as_deref());
    let pdf_ocr = args
        .pdf
        .as_ref()
        .and_then(|p| p.pdf_ocr.as_ref())
        .map(|o| format!("{o:?}"));
    let include_media = args
        .pdf
        .as_ref()
        .and_then(|p| p.include_media.unwrap_or(false).then_some(true))
        .unwrap_or(false);
    let budgets =
        crate::fetch::budget::FetchBudgets::resolve(&state.config.fetch_limits(), args.max_chars);
    let requested_max_chars = budgets.window_chars();
    let requested_limit = args.limit.unwrap_or(requested_max_chars);
    let limit = requested_limit.min(max_chars_cap).max(1);
    let limit_clamped = limit < requested_limit;

    let target_accept_policy = select_accept_policy(trimmed_url, extract_mode);

    let caller_max_age = args
        .max_cache_age_seconds
        .map(std::time::Duration::from_secs);
    let entry_satisfies_caller_max_age = |entry: &crate::fetch::cache::RawFetchCacheEntry| -> bool {
        let Some(max) = caller_max_age else {
            return true;
        };
        let age = std::time::SystemTime::now()
            .duration_since(entry.fetched_at)
            .unwrap_or(std::time::Duration::ZERO);
        age <= max
    };

    let mut cached_response: Option<crate::core::fetch::WebFetchResponse> = None;
    let mut cache_only_miss_state =
        if cache_policy == crate::core::fetch::FetchCachePolicy::CacheOnly {
            Some(if state.fetch_cache.is_some() {
                "raw_missing"
            } else {
                "cache_unavailable"
            })
        } else {
            None
        };
    if cache_policy != crate::core::fetch::FetchCachePolicy::Bypass {
        if let Some(ref cache) = state.fetch_cache {
            let raw_key = build_raw_cache_key_with_route(
                trimmed_url,
                &scope,
                target_accept_policy,
                route_fingerprint,
            );
            if let Some(raw_entry) = cache.get_raw(&raw_key).await {
                let browser_cache_allowed = {
                    #[cfg(feature = "browser")]
                    {
                        match render_policy {
                            crate::fetch::browser::RenderPolicy::HttpOnly => matches!(
                                raw_entry.representation,
                                crate::fetch::cache::RawRepresentation::Http
                            ),
                            crate::fetch::browser::RenderPolicy::Browser => matches!(
                                raw_entry.representation,
                                crate::fetch::cache::RawRepresentation::BrowserDom
                            ),
                            crate::fetch::browser::RenderPolicy::Auto => true,
                        }
                    }
                    #[cfg(not(feature = "browser"))]
                    {
                        true
                    }
                };
                if cache_policy == crate::core::fetch::FetchCachePolicy::CacheOnly {
                    cache_only_miss_state = Some("render_mismatch");
                }
                if browser_cache_allowed {
                    let raw_hash = build_raw_response_hash(&raw_entry.body);
                    let derived_key = crate::fetch::cache::build_derived_key_scoped_with_route(
                        &scope,
                        raw_hash,
                        extract_mode,
                        crate::fetch::cache::ExtractionBudgetClass::for_fetch(
                            raw_entry.content_type.as_deref(),
                            budgets.document_chars(),
                            budgets.window_chars(),
                        ),
                        include_links,
                        pdf_pages,
                        pdf_ocr.as_deref(),
                        include_media,
                        state.config.fetch.sanitize_output,
                        selector_scope.fingerprint,
                        route_fingerprint,
                    );
                    let selector_scope_ref = &selector_scope;
                    let derive = |cache_derived: bool| {
                        let client = &client;
                        let raw_entry = &raw_entry;
                        let derived_key = &derived_key;
                        let pdf = args.pdf.as_ref();
                        async move {
                            let mut derived = client.derive_from_raw_scoped(
                                trimmed_url,
                                raw_entry.final_url.clone(),
                                raw_entry.status,
                                raw_entry.content_type.clone(),
                                raw_entry.headers.clone(),
                                raw_entry.content_length_header,
                                raw_entry.redirect_count,
                                raw_entry.body.to_vec(),
                                raw_entry.truncated,
                                budgets,
                                extract_mode,
                                include_links,
                                pdf,
                                None,
                                Some(selector_scope_ref),
                            )?;
                            derived.transport = Some(
                                match raw_entry.representation {
                                    crate::fetch::cache::RawRepresentation::Http => "http",
                                    crate::fetch::cache::RawRepresentation::BrowserDom => "browser",
                                }
                                .to_string(),
                            );
                            derived.browser_escalated = raw_entry.browser_escalated;
                            if cache_derived {
                                cache
                                    .insert_derived(
                                        derived_key.clone(),
                                        derived_cache_entry(raw_hash, derived_key, &derived),
                                    )
                                    .await;
                            }
                            Ok::<_, crate::fetch::FetchError>(derived)
                        }
                    };
                    if cache_policy == crate::core::fetch::FetchCachePolicy::CacheOnly {
                        cache_only_miss_state = Some("derived_missing");
                        if let Some(derived) = cache.get_derived_shared(&derived_key).await {
                            metadata.cache_status = CacheStatus::Hit;
                            cached_response = Some(cached_document_response(
                                trimmed_url,
                                &raw_entry,
                                &derived.response,
                                budgets.window_chars(),
                                state.config.fetch.sanitize_output,
                            ));
                            cache_only_miss_state = None;
                        }
                    } else {
                        let locally_fresh = raw_entry.freshness.is_fresh()
                            && (!raw_entry.freshness.private
                                || !matches!(&scope, crate::fetch::cache::CacheScope::Anonymous))
                            && entry_satisfies_caller_max_age(&raw_entry);
                        let force_revalidation =
                            cache_policy == crate::core::fetch::FetchCachePolicy::Refresh;
                        if locally_fresh && !force_revalidation {
                            metadata.cache_status = CacheStatus::Hit;
                            cached_response = if let Some(derived) =
                                cache.get_derived_shared(&derived_key).await
                            {
                                Some(cached_document_response(
                                    trimmed_url,
                                    &raw_entry,
                                    &derived.response,
                                    budgets.window_chars(),
                                    state.config.fetch.sanitize_output,
                                ))
                            } else {
                                derive(true).await.ok()
                            };
                        } else if matches!(
                            raw_entry.representation,
                            crate::fetch::cache::RawRepresentation::Http
                        ) && !raw_entry.freshness.no_store
                            && !raw_entry.freshness.no_cache
                            && (!raw_entry.freshness.private
                                || !matches!(&scope, crate::fetch::cache::CacheScope::Anonymous))
                            && (raw_entry.validators.etag.is_some()
                                || raw_entry.validators.last_modified.is_some())
                        {
                            let circuit_blocked = if let Some(ref ctrl) = state.origin_controller {
                                ctrl.circuit_is_open(&origin_key).await.is_some()
                            } else {
                                false
                            };
                            if !circuit_blocked {
                                let conditional =
                                    crate::fetch::cache::build_request_conditional_headers(
                                        &raw_entry.validators,
                                    );
                                if !conditional.is_empty() {
                                    match client
                                        .fetch_conditional(
                                            trimmed_url,
                                            &conditional,
                                            raw_key.accept_policy,
                                        )
                                        .await
                                    {
                                        Ok((304, reval_headers, _, _)) => {
                                            let mut updated_freshness = raw_entry.freshness.clone();
                                            let mut updated_validators =
                                                raw_entry.validators.clone();
                                            crate::fetch::cache::apply_304_headers(
                                                &mut updated_freshness,
                                                &mut updated_validators,
                                                &reval_headers,
                                            );
                                            let revalidated_cacheable =
                                                crate::fetch::cache::should_cache_response(
                                                    raw_entry.status,
                                                    raw_entry.content_type.as_deref(),
                                                    &updated_freshness,
                                                    &scope,
                                                );
                                            let revalidated_status = if revalidated_cacheable {
                                                CacheStatus::Revalidated
                                            } else {
                                                CacheStatus::NotCacheable
                                            };
                                            metadata.cache_status = revalidated_status;
                                            updated_freshness.fetched_at =
                                                Some(std::time::SystemTime::now());
                                            if revalidated_cacheable {
                                                cache
                                                    .insert_raw(
                                                        raw_key.clone(),
                                                        crate::fetch::cache::RawFetchCacheEntry {
                                                            freshness: updated_freshness,
                                                            validators: updated_validators,
                                                            ..raw_entry.clone()
                                                        },
                                                    )
                                                    .await;
                                                cached_response = if let Some(derived) =
                                                    cache.get_derived_shared(&derived_key).await
                                                {
                                                    let mut resp = cached_document_response(
                                                        trimmed_url,
                                                        &raw_entry,
                                                        &derived.response,
                                                        budgets.window_chars(),
                                                        state.config.fetch.sanitize_output,
                                                    );
                                                    resp.cache_status = revalidated_status;
                                                    Some(resp)
                                                } else {
                                                    derive(true).await.ok()
                                                };
                                            } else {
                                                cache
                                                    .invalidate_raw_response(&raw_key, raw_hash)
                                                    .await;
                                                cached_response = derive(false).await.ok();
                                            }
                                        }
                                        Ok(_) => {}
                                        Err(reval_err) => {
                                            // Serve cached content after revalidation fails; retrying would add load to an unhealthy origin.
                                            tracing::warn!(
                                                url = trimmed_url,
                                                error = %reval_err,
                                                "conditional revalidation failed; serving cached response"
                                            );
                                            let cached = match cache
                                                .get_derived_shared(&derived_key)
                                                .await
                                            {
                                                Some(derived) => Some(cached_document_response(
                                                    trimmed_url,
                                                    &raw_entry,
                                                    &derived.response,
                                                    budgets.window_chars(),
                                                    state.config.fetch.sanitize_output,
                                                )),
                                                None => derive(true).await.ok(),
                                            };
                                            if let Some(mut resp) = cached {
                                                metadata.cache_status = CacheStatus::Hit;
                                                resp.cache_status = CacheStatus::Hit;
                                                resp.warnings.push(format!(
                                                    "cache_revalidation_failed: serving cached \
                                                 response without revalidation ({reval_err})"
                                                ));
                                                cached_response = Some(resp);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if cache_policy == crate::core::fetch::FetchCachePolicy::CacheOnly && cached_response.is_none()
    {
        return Err(cache_only_miss(
            cache_only_miss_state.unwrap_or("derived_missing"),
        ));
    }

    let max_attempts = state.config.fetch.retry_max_attempts.max(1);
    let mut last_err: Option<crate::fetch::FetchError> = None;
    let mut response = cached_response;
    let response_is_cached = response.is_some();
    let mut attempt_count: usize = if response.is_some() { 1 } else { 0 };
    let mut retry_after_ms: Option<u64> = None;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(budget_ms);
    progress.phase("plan");
    let mut auto_escalation_unavailable: Option<String> = None;
    #[cfg(feature = "browser")]
    let mut gated_escalation_spent = false;
    #[allow(unused_mut)]
    let mut screenshot_png: Option<Vec<u8>> = None;

    #[cfg(feature = "browser")]
    let browser_direct = matches!(render_policy, crate::fetch::browser::RenderPolicy::Browser);
    #[cfg(not(feature = "browser"))]
    let browser_direct = false;

    let ran_browser_direct = if browser_direct && browser_available && response.is_none() {
        #[cfg(feature = "browser")]
        {
            if state.browser_lifecycle().is_some() {
                let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                if remaining.as_millis() < 2000 {
                    return Err(browser_deadline_exceeded_error());
                }
                match tokio::time::timeout(
                    remaining,
                    run_browser_fetch(
                        state.as_ref(),
                        trimmed_url,
                        state.config.fetch.sanitize_output,
                        &render_policy,
                        profile_chrome_data_dir.as_deref(),
                        include_screenshot,
                    ),
                )
                .await
                {
                    Ok(Ok(outcome)) => {
                        screenshot_png = outcome.screenshot.map(|capture| capture.png().to_vec());
                        if outcome.result.challenge_completed {
                            crate::challenge_replay::record_browser_completion();
                        }
                        let resp = crate::fetch::browser::browser_result_to_response(
                            outcome.result,
                            trimmed_url,
                            budgets,
                            extract_mode,
                            include_links,
                            state.config.fetch.sanitize_output,
                        );
                        attempt_count = 1;
                        response = Some(resp);
                        true
                    }
                    Ok(Err(error)) => {
                        return Err(super::web_fetch_options::browser_fetch_tool_error(
                            error,
                            used_profile_name.as_deref(),
                        ));
                    }
                    Err(_) => {
                        return Err(ToolError::internal(
                            "browser rendering timed out".to_string(),
                        ));
                    }
                }
            } else {
                false
            }
        }
        #[cfg(not(feature = "browser"))]
        {
            false
        }
    } else {
        false
    };

    if !ran_browser_direct && response.is_none() {
        for attempt in 0..max_attempts {
            attempt_count = attempt + 1;

            let _permit = if let Some(ref controller) = state.origin_controller {
                match controller.acquire(&origin_key).await {
                    Ok(permit) => Some(permit),
                    Err(e) => {
                        return Err(ToolError::internal(format!("origin_backoff: {e}")));
                    }
                }
            } else {
                None
            };

            let fetched = client
                .fetch_capturing(
                    trimmed_url,
                    args.max_chars,
                    extract_mode,
                    include_links,
                    args.pdf.as_ref(),
                    state.origin_controller.as_deref(),
                    None,
                )
                .await;

            match fetched {
                Ok((resp, challenge_cookies)) => {
                    #[cfg(feature = "browser")]
                    let mut resp = resp;
                    if let Some(ref ctrl) = state.origin_controller {
                        ctrl.record_success(&origin_key).await;
                    }

                    let challenge_plan = crate::challenge_replay::ChallengePlan {
                        challenge: &state.config.search.challenge,
                        user_agent: &state.config.fetch.user_agent,
                        origin_controller: state.origin_controller.as_deref(),
                        max_chars: args.max_chars,
                        extract_mode,
                        include_links,
                        pdf_options: args.pdf.as_ref(),
                        deadline,
                    };
                    let solved = if allow_challenge_replay {
                        crate::challenge_replay::replay_challenge(
                            client.as_ref(),
                            args.url.trim(),
                            &resp,
                            challenge_cookies,
                            &challenge_plan,
                        )
                        .await
                    } else {
                        None
                    };

                    if let Some(solved) = solved {
                        response = Some(solved);
                    } else {
                        #[cfg(feature = "browser")]
                        if matches!(render_policy, crate::fetch::browser::RenderPolicy::Auto) {
                            let body_bytes = resp.raw_text.as_deref().unwrap_or("").as_bytes();
                            let text_len = resp
                                .document
                                .as_ref()
                                .map(|document| {
                                    document
                                        .blocks
                                        .iter()
                                        .map(|block| block.text.trim().chars().count())
                                        .sum::<usize>()
                                })
                                .or_else(|| {
                                    resp.text.as_deref().map(|text| text.trim().chars().count())
                                })
                                .unwrap_or(0);
                            let title_str = resp.title.as_deref().unwrap_or("");
                            let classification = crate::fetch::browser::classify_response(
                                resp.status,
                                resp.content_type.as_deref(),
                                Some(title_str),
                                text_len,
                                body_bytes,
                            );
                            let challenge_detected = crate::fetch::challenge::detect(
                                Some(title_str),
                                &String::from_utf8_lossy(body_bytes),
                            )
                            .is_some();
                            let should_escalate = challenge_detected
                            || matches!(
                                classification,
                                crate::fetch::browser::FetchDisposition::JavascriptShell
                                    | crate::fetch::browser::FetchDisposition::NonInteractiveVerification
                            );
                            if text_len < crate::fetch::classify::SCRIPT_GATED_TEXT_FLOOR
                                && crate::fetch::classify::carries_script_markers(
                                    &String::from_utf8_lossy(body_bytes),
                                )
                            {
                                resp.warnings.push(
                                    "render_suspected: retry with render: \"browser\"".to_string(),
                                );
                            }
                            if should_escalate {
                                if !browser_available {
                                    auto_escalation_unavailable =
                                        Some(browser_unavailable_reason.clone());
                                } else {
                                    let remaining = deadline
                                        .saturating_duration_since(std::time::Instant::now());
                                    if remaining.as_millis() < 2000 {
                                        auto_escalation_unavailable = Some(
                                            "insufficient remaining call budget for browser rendering"
                                                .to_string(),
                                        );
                                    } else {
                                        match tokio::time::timeout(
                                        remaining,
                                        run_browser_fetch(
                                            state.as_ref(),
                                            trimmed_url,
                                            state.config.fetch.sanitize_output,
                                            &render_policy,
                                            profile_chrome_data_dir.as_deref(),
                                            false,
                                        ),
                                    )
                                    .await
                                    {
                                        Ok(Ok(outcome)) => {
                                            if outcome.result.challenge_completed {
                                                crate::challenge_replay::record_browser_completion();
                                            }
                                            let mut browser_resp =
                                                crate::fetch::browser::browser_result_to_response(
                                                    outcome.result,
                                                    trimmed_url,
                                                    budgets,
                                                    extract_mode,
                                                    include_links,
                                                    state.config.fetch.sanitize_output,
                                                );
                                            browser_resp.browser_escalated = true;
                                            response = Some(browser_resp);
                                        }
                                        Ok(Err(
                                            crate::fetch::browser::BrowserFetchError::InteractiveChallenge(
                                                mir,
                                            ),
                                        )) => {
                                            let next_action = used_profile_name.as_deref().map(|pn| {
                                                format!(
                                                    "eggsearch browser-login {} --profile {}",
                                                    mir.origin, pn
                                                )
                                            }).or_else(|| Some(format!(
                                                "eggsearch browser-login {} --profile <name>",
                                                mir.origin
                                            )));
                                            return Err(browser_manual_interaction_error(
                                                &mir.origin,
                                                &mir.message,
                                                used_profile_name.as_deref(),
                                                next_action.as_deref(),
                                            ));
                                        }
                                        Ok(Err(error)) => {
                                            auto_escalation_unavailable =
                                                Some(format!("browser escalation failed: {error}"));
                                        }
                                        Err(_) => {
                                            auto_escalation_unavailable = Some(
                                                "browser escalation exceeded the call budget"
                                                    .to_string(),
                                            );
                                        }
                                    }
                                    }
                                }
                            }
                        }
                        #[cfg(not(feature = "browser"))]
                        if state.config.fetch.browser.enabled
                            && matches!(render_request, RenderRequest::Auto)
                        {
                            let body_bytes = resp.raw_text.as_deref().unwrap_or("").as_bytes();
                            let text_len = resp
                                .document
                                .as_ref()
                                .map(|document| {
                                    document
                                        .blocks
                                        .iter()
                                        .map(|block| block.text.trim().chars().count())
                                        .sum::<usize>()
                                })
                                .or_else(|| {
                                    resp.text.as_deref().map(|text| text.trim().chars().count())
                                })
                                .unwrap_or(0);
                            if crate::fetch::classify::browser_rendering_is_warranted(
                                resp.status,
                                resp.content_type.as_deref(),
                                resp.title.as_deref(),
                                text_len,
                                body_bytes,
                            ) {
                                auto_escalation_unavailable =
                                    Some(browser_unavailable_reason.clone());
                            }
                        }

                        if response.is_none() {
                            response = Some(resp);
                        }
                    }
                    break;
                }
                Err(err) => {
                    #[allow(unused_mut)]
                    let mut failure = err;
                    #[allow(unused_mut)]
                    let mut suppress_retry = false;

                    // Escalate before circuit-breaker accounting: browser success means the HTTP identity was refused, not the origin.
                    #[cfg(feature = "browser")]
                    if !gated_escalation_spent {
                        if let Some(status) = gated_status(&failure, &render_policy) {
                            gated_escalation_spent = true;
                            suppress_retry = true;
                            let escalation = escalate_gated_status(GatedEscalationRequest {
                                state: state.as_ref(),
                                url: trimmed_url,
                                status,
                                sanitize_output: state.config.fetch.sanitize_output,
                                render_policy: &render_policy,
                                profile_dir: profile_chrome_data_dir.as_deref(),
                                browser_available,
                                used_profile_name: used_profile_name.as_deref(),
                                origin_key: &origin_key,
                                budgets,
                                extract_mode,
                                include_links,
                                deadline,
                            })
                            .await;
                            match escalation {
                                GatedEscalation::Served(served) => {
                                    response = Some(*served);
                                    break;
                                }
                                GatedEscalation::Failed {
                                    error,
                                    escalation_unavailable,
                                } => {
                                    if escalation_unavailable {
                                        auto_escalation_unavailable = Some(error.to_string());
                                    }
                                    failure = error;
                                }
                                GatedEscalation::ManualInteraction {
                                    origin,
                                    message,
                                    next_action,
                                } => {
                                    return Err(browser_manual_interaction_error(
                                        &origin,
                                        &message,
                                        used_profile_name.as_deref(),
                                        next_action.as_deref(),
                                    ));
                                }
                            }
                        }
                    }

                    let kind = failure.kind();
                    let class = match &failure {
                        crate::fetch::FetchError::HttpStatus(status, _) => {
                            crate::fetch::origin::classify_http_status(*status)
                        }
                        _ => classify_network_error(&failure.to_string()),
                    };
                    let is_retryable = !suppress_retry
                        && (matches!(
                            kind,
                            crate::fetch::FetchErrorKind::Timeout
                                | crate::fetch::FetchErrorKind::NetworkError
                        ) || matches!(
                            class,
                            crate::fetch::origin::OriginFailureClass::Retryable
                                | crate::fetch::origin::OriginFailureClass::RateLimited
                        ));

                    if let Some(ref ctrl) = state.origin_controller {
                        let decision = ctrl.record_failure(&origin_key, class).await;
                        match decision {
                            crate::fetch::origin::OriginBackoffDecision::CircuitOpened {
                                delay_ms,
                                ..
                            } => {
                                return Err(ToolError::internal(format!(
                                    "origin_circuit_open: {failure}, retry in {delay_ms}ms"
                                )));
                            }
                            crate::fetch::origin::OriginBackoffDecision::Backoff {
                                delay_ms,
                                retry_after_ms: ra,
                                ..
                            } if is_retryable && attempt + 1 < max_attempts => {
                                retry_after_ms = ra;
                                drop(_permit);
                                let remaining =
                                    deadline.saturating_duration_since(std::time::Instant::now());
                                let sleep_dur =
                                    std::time::Duration::from_millis(
                                        delay_ms
                                            .min(state.config.fetch.timeout_ms / 2)
                                            .min(remaining.as_millis().min(u128::from(u64::MAX))
                                                as u64),
                                    );
                                if !sleep_dur.is_zero() {
                                    tokio::time::sleep(sleep_dur).await;
                                }
                                continue;
                            }
                            crate::fetch::origin::OriginBackoffDecision::Backoff { .. } => {}
                            _ => {}
                        }
                    }

                    last_err = Some(failure);
                    break;
                }
            }
        }
    }

    let resp: crate::core::fetch::WebFetchResponse = match response {
        Some(r) => r,
        None => {
            let err = last_err.unwrap_or(crate::fetch::FetchError::Unknown(
                "fetch failed after all attempts".into(),
            ));
            if let Some(value) =
                snapshot_response::removed_payload(snapshot_response::RemovedPayloadContext {
                    request: snapshot_request.as_ref(),
                    error: &err,
                    config: state.config.fetch.snapshots.clone(),
                    identity: crate::fetch::snapshot::SnapshotIdentity {
                        scope: scope.clone(),
                        url: trimmed_url.to_string(),
                        extract_mode,
                        scoping_fingerprint: selector_scope.fingerprint,
                        representation_class: String::new(),
                    },
                    url: trimmed_url,
                    response_detail: args.response_detail,
                    schema_profile: state.config.mcp.schema_profile,
                    brief_max_chars: state.config.mcp.brief_max_chars,
                })
                .await
            {
                return Ok(ToolOutcome {
                    value,
                    images: Vec::new(),
                });
            }
            if matches!(
                err,
                crate::fetch::FetchError::BrowserInteractiveChallenge(_)
            ) {
                let parsed_url = url::Url::parse(trimmed_url).ok();
                let origin = parsed_url
                    .as_ref()
                    .map(|u| format!("{}://{}", u.scheme(), u.authority()))
                    .unwrap_or_else(|| "<origin>".to_string());
                #[cfg(feature = "browser")]
                if let Some(ref pn) = used_profile_name {
                    return Err(browser_profile_requires_attention_error(&origin, pn));
                }
                let next_action = format!("eggsearch browser-login {origin} --profile <name>");
                let data = serde_json::json!({
                    "code": "browser_profile_requires_attention",
                    "message": format!(
                        "browser profile requires manual login for origin {origin}"
                    ),
                    "origin": origin,
                    "manual_interaction_required": true,
                    "next_action": next_action,
                });
                return Err(ToolError::internal_with_data(
                    format!(
                        "browser_profile_requires_attention: profile requires manual login for {origin}; \
                         reopen with: {next_action}"
                    ),
                    data,
                ));
            }
            return Err(fetch_tool_error(err));
        }
    };

    let mut resp = if response_is_cached || selector_scope.is_empty() {
        resp
    } else {
        client
            .apply_selector_scope(
                resp,
                &selector_scope,
                budgets,
                extract_mode,
                include_links,
                args.pdf.as_ref(),
            )
            .map_err(super::web_fetch_options::fetch_tool_error)?
    };

    let snapshot_change = if let Some(request) = snapshot_request {
        snapshot_response::compare_response(
            state.config.fetch.snapshots.clone(),
            request,
            scope.clone(),
            trimmed_url.to_string(),
            extract_mode,
            selector_scope.fingerprint,
            &mut resp,
        )
        .await
    } else {
        None
    };

    let (route_fingerprint, response_route) = if resp.transport.as_deref() == Some("browser") {
        (None, None)
    } else {
        (route_fingerprint, response_route)
    };
    metadata.attempt_count = attempt_count + resp.attempt_count.unwrap_or(1).saturating_sub(1);
    metadata.retry_after_ms = retry_after_ms;

    if cache_policy == crate::core::fetch::FetchCachePolicy::Bypass {
        metadata.cache_status = CacheStatus::Bypassed;
    } else if metadata.cache_status == CacheStatus::default() {
        metadata.cache_status = crate::fetch::cache::response_cache_status(
            resp.status,
            resp.content_type.as_deref(),
            resp.response_headers.as_ref(),
            &scope,
        );
    }

    if !include_screenshot
        && (metadata.cache_status == CacheStatus::Miss
            || metadata.cache_status == CacheStatus::Bypassed)
    {
        if let Some(ref cache) = state.fetch_cache {
            let raw_key = build_raw_cache_key_with_route(
                trimmed_url,
                &scope,
                resp.accept_policy.unwrap_or(target_accept_policy),
                route_fingerprint,
            );
            let raw_body_bytes = resp.raw_body.as_deref().unwrap_or(&[]);
            let raw_hash = build_raw_response_hash(raw_body_bytes);

            let (mut cache_freshness, validators) = if let Some(ref headers) = resp.response_headers
            {
                let header_map: http::header::HeaderMap = headers
                    .iter()
                    .filter_map(|(k, v)| {
                        let name = http::header::HeaderName::from_bytes(k.as_bytes()).ok()?;
                        let val = http::header::HeaderValue::from_str(v).ok()?;
                        Some((name, val))
                    })
                    .collect();
                crate::fetch::cache::CacheFreshness::from_headers(&header_map)
            } else {
                (
                    crate::fetch::cache::CacheFreshness::default(),
                    crate::fetch::cache::CacheValidators {
                        etag: None,
                        last_modified: None,
                    },
                )
            };
            cache_freshness.fetched_at = Some(std::time::SystemTime::now());
            if cache_freshness.max_age.is_none() && cache_freshness.expires.is_none() {
                let ttl =
                    std::time::Duration::from_secs(state.config.fetch.cache.default_ttl_seconds);
                cache_freshness.max_age = Some(ttl);
            }
            if should_cache_response(
                resp.status,
                resp.content_type.as_deref(),
                &cache_freshness,
                &scope,
            ) {
                let raw_entry = crate::fetch::cache::RawFetchCacheEntry {
                    final_url: resp.final_url.clone(),
                    status: resp.status,
                    headers: resp.response_headers.clone().unwrap_or_default(),
                    body: Arc::from(raw_body_bytes),
                    fetched_at: std::time::SystemTime::now(),
                    freshness: cache_freshness,
                    validators,
                    scope: scope.clone(),
                    content_type: resp.content_type.clone(),
                    content_length_header: resp
                        .document
                        .as_ref()
                        .and_then(|document| document.metadata.as_ref())
                        .and_then(|metadata| metadata.content_length),
                    redirect_count: resp
                        .document
                        .as_ref()
                        .and_then(|document| document.metadata.as_ref())
                        .map(|metadata| metadata.redirects_followed)
                        .unwrap_or(0),
                    representation: if resp.transport.as_deref() == Some("browser") {
                        crate::fetch::cache::RawRepresentation::BrowserDom
                    } else {
                        crate::fetch::cache::RawRepresentation::Http
                    },
                    truncated: resp.truncated,
                    browser_escalated: resp.browser_escalated,
                };
                cache.insert_raw(raw_key, raw_entry).await;

                let derived_key = crate::fetch::cache::build_derived_key_scoped_with_route(
                    &scope,
                    raw_hash,
                    extract_mode,
                    crate::fetch::cache::ExtractionBudgetClass::for_fetch(
                        resp.content_type.as_deref(),
                        budgets.document_chars(),
                        budgets.window_chars(),
                    ),
                    include_links,
                    pdf_pages,
                    pdf_ocr.as_deref(),
                    include_media,
                    state.config.fetch.sanitize_output,
                    selector_scope.fingerprint,
                    route_fingerprint,
                );
                cache
                    .insert_derived(
                        derived_key.clone(),
                        derived_cache_entry(raw_hash, &derived_key, &resp),
                    )
                    .await;
            } else {
                metadata.cache_status = CacheStatus::NotCacheable;
            }
        }
    }

    resp.route = response_route.clone();
    let reported_codes: Vec<crate::core::warning::WarningCode> = resp
        .structured_warnings
        .iter()
        .map(|warning| warning.code.clone())
        .collect();
    let mut structured: Vec<crate::core::warning::AgentWarning> =
        crate::core::warning::convert_fetch_warnings(&resp.warnings)
            .into_iter()
            .filter(|warning| !reported_codes.contains(&warning.code))
            .collect();
    structured.extend(resp.structured_warnings.iter().cloned());
    structured = crate::core::warning::collapse_warnings(structured);
    if resp.links_truncated {
        structured.push(crate::core::warning::AgentWarning::new(
            crate::core::warning::WarningCode::FetchLinksTruncated,
            "link list was truncated; not all links are included".to_string(),
        ));
    }
    if let Some(reason) = auto_escalation_unavailable {
        structured.push(crate::core::warning::AgentWarning::new(
            crate::core::warning::WarningCode::BrowserUnavailable,
            reason,
        ));
    }
    if limit_clamped {
        structured.push(crate::core::warning::AgentWarning::new(
            crate::core::warning::WarningCode::MaxResultsClamped,
            format!("limit was clamped to the server maximum of {max_chars_cap} characters"),
        ));
    }
    let focus_selection = crate::core::fetch_policy::apply_focus_to_document(
        resp.document.as_ref(),
        resp.fetched,
        focus_query.as_deref(),
        args.focus_max_chunks,
        args.focus_max_chars,
        requested_max_chars,
        state.config.fetch.max_chars_cap,
    );
    progress.phase("extract");
    let windowed = windowed_fetch(
        &resp,
        limit,
        addressed,
        args.offset,
        state.config.fetch.sanitize_output,
    );
    if addressed && windowed.window.is_none() {
        let (field, accepted): (&'static str, &'static [&'static str]) = if !resp.fetched {
            ("url", &[])
        } else if matches!(extract_mode, ExtractMode::MetadataOnly) {
            ("extract_mode", &["text", "markdown"])
        } else {
            ("url", &[])
        };
        return Err(addressing_rejected(AddressError::DocumentUnavailable {
            field,
            accepted,
        }));
    }
    let WindowedFetch {
        text: windowed_text,
        document: windowed_document,
        window,
        doc_id,
    } = windowed;
    let total_pages = resp
        .pdf_document_metadata
        .as_ref()
        .map(|meta| meta.page_count);
    let pages_returned = resp.pdf_page_metadata.as_ref().map(|pages| pages.len());
    let mut payload = serde_json::json!({
        "url": resp.url,
        "final_url": resp.final_url,
        "stable_id": resp.stable_id,
        "source_id": resp.source_id,
        "title": resp.title,
        "description": resp.description,
        "content_type": resp.content_type,
        "representation": resp.representation,
        "status": resp.status,
        "fetched": resp.fetched,
        "truncated": resp.truncated,
        "trust": "external_untrusted",
        "text": windowed_text.or(resp.text),
        "links": resp.links,
        "links_seen": resp.links_seen,
        "links_truncated": resp.links_truncated,
        "attributes": resp.attributes,
        "matched_roots": resp.matched_roots,
        "warnings": structured
            .iter()
            .map(crate::core::warning::warning_short_form)
            .collect::<Vec<_>>(),
        "trust_markers": serde_json::to_value(&resp.trust_markers)
            .unwrap_or(serde_json::json!({})),
        "document": windowed_document.or(resp.document),
        "focus": focus_selection,
        "fetch_transform": resp.fetch_transform,
        "structured_warnings": structured,
        "cache_status": serde_json::to_value(metadata.cache_status).unwrap_or(serde_json::json!("miss")),
        "cache_age_seconds": resp.cache_age_seconds,
        "stale": resp.stale,
        "attempt_count": metadata.attempt_count,
        "retry_after_ms": metadata.retry_after_ms,
        "origin_backoff_ms": metadata.origin_backoff_ms,
        "browser_profile": used_profile_name,
        "browser_profile_scope": if used_profile_name.is_some() { "persistent" } else { "ephemeral" },
        "manual_interaction_required": resp.manual_interaction_required,
        "transport": resp.transport.as_deref().unwrap_or("http"),
        "browser_escalated": resp.browser_escalated,
    });
    if let Some(total_pages) = total_pages {
        payload["total_pages"] = serde_json::Value::from(total_pages);
    }
    if let Some(pages_returned) = pages_returned {
        payload["pages_returned"] = serde_json::Value::from(pages_returned);
    }
    if let Some(change) = snapshot_change {
        payload["change"] = change;
    }
    if let Some(route) = response_route {
        payload["route"] = serde_json::to_value(route).unwrap_or(serde_json::Value::Null);
    }
    let payload = match window {
        Some(window) => {
            let mut payload = with_addressing_keys(payload, TEXT_ADDRESS_KEYS, window);
            if let Some(object) = payload.as_object_mut() {
                if let Some(doc_id) = doc_id {
                    object.insert("doc_id".to_string(), serde_json::Value::from(doc_id));
                }
                if focus_selection.is_some() {
                    object.insert(
                        "focus_scope".to_string(),
                        serde_json::Value::from("document"),
                    );
                }
            }
            payload
        }
        None => payload,
    };
    let detail = crate::mcp::projection::ResponseDetail::from_opt_for_profile(
        args.response_detail,
        state.config.mcp.schema_profile,
    );
    progress.phase("project");
    let value = crate::mcp::projection::project_with_budget(
        "web_fetch",
        payload,
        detail,
        state.config.mcp.brief_max_chars,
    );
    let images = if include_screenshot {
        screenshot_png
            .into_iter()
            .map(|png| ImageAttachment {
                association: None,
                png,
            })
            .collect()
    } else {
        Vec::new()
    };
    Ok(ToolOutcome { value, images })
}

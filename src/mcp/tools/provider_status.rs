use super::common::*;
use crate::core::config::Mode;
use crate::core::provider::ProviderDescriptor;
use crate::mcp::policy::{fetch_allowed, live_allowed, Policy};
use crate::mcp::state::ServerState;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub(super) const COMPACT_FIELDS: &[&str] = &["probe", "recipe_detail", "response_detail"];

#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProviderStatusArgs {
    /// Bounded active liveness probes against routable providers,
    /// concurrent and capped per provider by `[search].timeout_ms`.
    /// A probe never writes routing health or starts a cooldown;
    /// non-routable providers report a stable `skip_code`. Default
    /// (`false`) returns process-local config/health only.
    #[serde(default)]
    pub probe: bool,
    /// Recipe verbosity: `none` omits workflow_recipes; `summary` (default) keeps id/title/goal/support/step_tools; `full` adds steps, fallbacks, trust_notes. Compact and brief honor it only when explicitly set.
    #[serde(default)]
    #[schemars(default = "default_recipe_detail")]
    pub recipe_detail: Option<crate::core::workflow::RecipeDetail>,
    #[serde(default)]
    pub response_detail: Option<crate::mcp::projection::ResponseDetail>,
}

fn default_recipe_detail() -> Option<crate::core::workflow::RecipeDetail> {
    Some(crate::core::workflow::RecipeDetail::Summary)
}

fn compact_browser_capabilities(payload: &mut serde_json::Value) {
    let Some(object) = payload
        .get_mut("browser_capabilities")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    for (slot, flag) in [
        ("render_executable", "render_headless_only"),
        ("headed_executable", "headed_headless_only"),
    ] {
        let report = object.get(slot).cloned().unwrap_or(serde_json::Value::Null);
        let headless_only = report
            .get("headless_only")
            .and_then(serde_json::Value::as_bool);
        let executable = report
            .get("executable")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        object.insert(slot.to_string(), executable);
        object.insert(flag.to_string(), serde_json::json!(headless_only));
    }
    object.remove("lifecycle");
    if let Some(posture) = object
        .get_mut("resource_posture")
        .and_then(serde_json::Value::as_object_mut)
    {
        posture.remove("profile_resource_policy");
    }
}

fn project_response(
    mut payload: serde_json::Value,
    response_detail: Option<crate::mcp::projection::ResponseDetail>,
    recipe_detail: Option<crate::core::workflow::RecipeDetail>,
) -> serde_json::Value {
    let Some(detail) = response_detail else {
        return payload;
    };
    if matches!(
        detail,
        crate::mcp::projection::ResponseDetail::Brief
            | crate::mcp::projection::ResponseDetail::Compact
    ) {
        if let Some(providers) = payload
            .get_mut("providers")
            .and_then(serde_json::Value::as_array_mut)
        {
            for provider in providers {
                let routable = provider
                    .get("routable")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                if let Some(object) = provider.as_object_mut() {
                    object.retain(|key, _| {
                        matches!(key.as_str(), "id" | "routable")
                            || (!routable && key == "skip_code")
                    });
                }
            }
        }
        if let Some(solver) = payload
            .get_mut("challenge_solver")
            .and_then(serde_json::Value::as_object_mut)
        {
            if let Some(providers) = solver.remove("providers") {
                let tracked = providers.as_object().map_or(0, serde_json::Map::len);
                solver.insert("providers_tracked".to_string(), tracked.into());
            }
        }
        let label = if matches!(detail, crate::mcp::projection::ResponseDetail::Compact) {
            "compact"
        } else {
            "brief"
        };
        let keeps_recipes = matches!(
            recipe_detail,
            Some(
                crate::core::workflow::RecipeDetail::Summary
                    | crate::core::workflow::RecipeDetail::Full
            )
        );
        if let Some(object) = payload.as_object_mut() {
            for key in [
                "fetch_proxy",
                "code_hosts",
                "health",
                "health_views",
                "mcp_advertisement",
                "quality_metadata",
                "search_cache",
            ] {
                object.remove(key);
            }
            if !keeps_recipes {
                object.remove("workflow_recipes");
            }
            object.insert("response_detail".to_string(), serde_json::json!(label));
        }
        compact_browser_capabilities(&mut payload);
        return payload;
    }
    crate::mcp::projection::project_with_budget("provider_status", payload, detail, 5_000)
}

fn patched_descriptors(state: &ServerState) -> Vec<ProviderDescriptor> {
    let mut descriptors: Vec<ProviderDescriptor> = state.adapter.provider_status();
    if let Some(desc) = descriptors.iter_mut().find(|d| d.id == "local_workspace") {
        let backend_enabled = state.local_backend.is_some();
        desc.enabled = backend_enabled;
        desc.configured = backend_enabled;
        if backend_enabled {
            desc.routable = true;
            desc.skip_reason = None;
            desc.skip_code = None;
        }
    }
    descriptors
}

fn build_payload_without_probe(
    state: &ServerState,
    descriptors: &[ProviderDescriptor],
    recipe_detail: Option<crate::core::workflow::RecipeDetail>,
) -> serde_json::Value {
    let local_enabled = state.local_backend.is_some();
    let code_hosts = build_code_hosts_summary(descriptors);
    let health_snapshots = state.adapter.health().all_snapshots(
        state.adapter.provider_ids(),
        state.adapter.searxng_configured(),
        state.adapter.api_configured(),
        state.local_backend.is_some(),
    );
    let health_registry = state.adapter.health();
    let health_views: std::collections::BTreeMap<String, _> = descriptors
        .iter()
        .map(|d| (d.id.clone(), health_registry.health_view(&d.id)))
        .collect();

    #[cfg(feature = "browser")]
    let browser_lifecycle = state
        .browser_lifecycle
        .as_ref()
        .map(|lifecycle| lifecycle.status());
    let (browser_compiled, browser_configured, browser_discovered, browser_usable, browser_reason) = {
        #[cfg(feature = "browser")]
        {
            let compiled = true;
            let configured = state.config.fetch.browser.enabled;
            let discovery_state = &state.browser_discovery_state;
            let discovered = discovery_state.is_available();
            let usable = compiled && configured && discovered;
            let reason = if !configured {
                Some("disabled in config".to_string())
            } else {
                crate::fetch::browser::browser_discovery_reason(discovery_state)
            };
            (compiled, configured, discovered, usable, reason)
        }
        #[cfg(not(feature = "browser"))]
        {
            (false, false, false, false, Some("not compiled".to_string()))
        }
    };

    #[cfg(feature = "browser")]
    let browser_render_slot = state
        .browser_render_discovery()
        .map(crate::fetch::browser::browser_slot_report);
    #[cfg(feature = "browser")]
    let browser_headed_slot = state
        .browser_headed_discovery()
        .map(crate::fetch::browser::browser_slot_report);
    #[cfg(feature = "browser")]
    let browser_headed_reason = if !state.config.fetch.browser.enabled {
        Some("disabled in config".to_string())
    } else {
        crate::fetch::browser::headed_discovery_reason(&state.browser_headed_discovery_state)
    };
    #[cfg(not(feature = "browser"))]
    let browser_render_slot: Option<serde_json::Value> = None;
    #[cfg(not(feature = "browser"))]
    let browser_headed_slot: Option<serde_json::Value> = None;
    #[cfg(not(feature = "browser"))]
    let browser_headed_reason: Option<String> = Some("not compiled".to_string());
    #[cfg(feature = "browser")]
    let browser_resource_posture = serde_json::json!({
        "resource_policy": state.config.fetch.browser.resource_policy,
        "profile_resource_policy": "full",
        "js_heap_mb": state.config.fetch.browser.js_heap_mb,
    });
    #[cfg(not(feature = "browser"))]
    let browser_resource_posture = serde_json::Value::Null;

    #[cfg(feature = "browser")]
    let browser_lifecycle_json = match browser_lifecycle {
        Some(status) => serde_json::json!({
            "resident": status.resident,
            "session_launches": status.session_launches,
            "renders": status.renders,
            "idle_teardowns": status.idle_teardowns,
            "session_cap_teardowns": status.session_cap_teardowns,
            "blocked_subresources": {
                "images": status.blocked_subresources.images,
                "media": status.blocked_subresources.media,
                "fonts": status.blocked_subresources.fonts,
                "total": status.blocked_subresources.total(),
            },
        }),
        None => serde_json::Value::Null,
    };
    #[cfg(not(feature = "browser"))]
    let browser_lifecycle_json = serde_json::Value::Null;

    let (profiles_compiled, profiles_configured, profiles_usable, profiles_reason) = {
        #[cfg(feature = "browser")]
        {
            let compiled = true;
            let configured = state.config.fetch.browser.persistent_profiles.enabled;
            let usable = compiled && configured;
            let reason = if !configured {
                Some("disabled".to_string())
            } else {
                None
            };
            (compiled, configured, usable, reason)
        }
        #[cfg(not(feature = "browser"))]
        {
            (false, false, false, Some("not compiled".to_string()))
        }
    };

    let (pdf_compiled, pdf_configured, pdf_usable) = {
        #[cfg(feature = "pdf")]
        {
            let compiled = true;
            let configured = state.config.fetch.pdf_enabled;
            let usable = compiled && configured;
            (compiled, configured, usable)
        }
        #[cfg(not(feature = "pdf"))]
        {
            (false, false, false)
        }
    };

    let documents_build = cfg!(feature = "documents");
    let documents_configured = documents_build && state.config.fetch.documents_enabled;
    let documents_usable = documents_configured;

    let solve_snapshot = crate::meta::challenge::solve_ledger().snapshot();
    let mut payload = serde_json::json!({
        "providers": descriptors,
        "fetch_proxy": crate::fetch::proxy::diagnostics(&state.config.fetch.proxy),
        "challenge_solver": {
            "enabled": state.config.search.challenge.enabled,
            "untracked_providers": solve_snapshot.untracked_providers,
            "providers": solve_snapshot.providers,
        },
        "code_hosts": code_hosts,
        "health": health_snapshots,
        "health_views": health_views,
        "mode": mode_str(state.config.search.mode),
        "mcp_advertisement": {
            "tool_preset": state.config.mcp.tool_preset.as_str(),
            "schema_profile": state.config.mcp.schema_profile.as_str(),
            "advertised_count": crate::mcp::advertisement::tools_for(
                state.config.mcp.tool_preset
            )
            .len(),
            "advertised_tools": crate::mcp::advertisement::tools_for(
                state.config.mcp.tool_preset
            ),
            "hidden_tools": crate::mcp::advertisement::hidden_tools(
                state.config.mcp.tool_preset
            ),
        },
        "routing": crate::meta::routing::disclosure(
            state.config.search.routing.intent_mode,
            state.config.search.routing.max_extra_providers,
        ),
        "server_capabilities": {
            "generic_search": matches!(live_allowed(state.config.search.mode), Policy::Allow),
            "explicit_fetch": matches!(fetch_allowed(state.config.fetch.enabled), Policy::Allow),
            "repo_search": matches!(live_allowed(state.config.search.mode), Policy::Allow)
                || local_enabled,
            "repo_fetch": matches!(fetch_allowed(state.config.fetch.enabled), Policy::Allow)
                || local_enabled,
            "repo_map": matches!(live_allowed(state.config.search.mode), Policy::Allow)
                || local_enabled,
            "security_search": matches!(live_allowed(state.config.search.mode), Policy::Allow),
            "research_search": matches!(live_allowed(state.config.search.mode), Policy::Allow),
            "batch_fetch": matches!(fetch_allowed(state.config.fetch.enabled), Policy::Allow),
            "evidence_bundle": true,
            "document_fetch": matches!(fetch_allowed(state.config.fetch.enabled), Policy::Allow),
            "pdf_fetch": pdf_compiled,
            "pdf_text": pdf_compiled,
            "container_documents": documents_usable,
            "pdf_layout": false,
            "pdf_ocr": false,
            "browser_rendering": browser_usable,
            "persistent_browser_profiles": profiles_usable,
            "local_workspace": local_enabled,
        },
        "browser_capabilities": {
            "compiled": browser_compiled,
            "configured": browser_configured,
            "discovered": browser_discovered,
            "usable": browser_usable,
            "reason": browser_reason,
            "render_executable": browser_render_slot,
            "headed_executable": browser_headed_slot,
            "headed_unavailable_reason": browser_headed_reason,
            "resource_posture": browser_resource_posture,
            "lifecycle": browser_lifecycle_json,
        },
        "persistent_browser_profiles_capabilities": {
            "compiled": profiles_compiled,
            "configured": profiles_configured,
            "usable": profiles_usable,
            "reason": profiles_reason,
        },
        "pdf_capabilities": {
            "compiled": pdf_compiled,
            "configured": pdf_configured,
            "usable": pdf_usable,
            "layout": "deferred",
            "ocr": "deferred",
        },
        "documents_capabilities": {
            "compiled": documents_build,
            "configured": documents_configured,
            "usable": documents_usable,
            "formats": ["csv", "epub", "docx", "xlsx", "pptx"],
        },
        "cache_capabilities": {
            "memory_cache_enabled": state.fetch_cache.is_some(),
            "persistent_cache": false,
            "profile_scoping": true,
        },
        "quality_metadata": {
            "enabled": true,
            "per_result": true,
            "group_summary": true,
            "uses_model_judging": false,
        },
        "tool_capabilities": {
            "repo_fetch": {
                "remote_hosts": ["github", "gitlab", "codeberg", "gitea", "forgejo"],
                "workspace": local_enabled,
                "line_ranges": true,
                "context_lines": true,
                "max_chars_enforced": true,
                "symbol_search": true,
                "expand_to_block": true,
                "max_block_lines": true,
            },
            "repo_search": {
                "profiles": ["generic", "coding", "security", "research"],
                "package_resolution": ["crates_io", "pypi", "npm", "go", "maven", "nuget", "rubygems", "packagist", "oci", "github_actions"],
                "local_workspace": local_enabled,
                "repo_search_remote": matches!(live_allowed(state.config.search.mode), Policy::Allow),
                "repo_search_local": local_enabled,
                "subquery_telemetry": true,
                "supported_hosts": ["github", "gitlab", "codeberg", "gitea", "forgejo"],
            },
            "repo_map": {
                "supported_hosts": ["github", "gitlab", "codeberg", "gitea", "forgejo"],
                "local_checkout": local_enabled,
                "repo_map_remote": if matches!(live_allowed(state.config.search.mode), Policy::Allow) {
                    "native"
                } else {
                    "metadata_only"
                },
                "repo_map_local": local_enabled,
            },
            "local_workspace": {
                "enabled": local_enabled,
                "symbol_enrichment": "regex_heuristic",
            },
            "batch_fetch": {
                "enabled": state.config.fetch.enabled,
                "max_items": state.config.fetch.batch_max_items,
                "max_items_cap": state.config.fetch.batch_max_items_cap,
                "max_chars_per_item": state.config.fetch.batch_max_chars_per_item,
                "max_total_chars": state.config.fetch.batch_max_total_chars,
                "max_total_chars_cap": state.config.fetch.batch_max_total_chars_cap,
                "concurrency": state.config.fetch.batch_concurrency,
                "supports_web": true,
                "supports_repo": true,
                "preserves_item_trust": true,
            },
            "evidence_bundle": {
                "enabled": true,
                "summarizes": false,
                "persists": false,
                "max_sources": crate::core::evidence_bundle::MAX_SOURCES_CAP,
                "max_fetched_items": crate::core::evidence_bundle::MAX_FETCHED_ITEMS_CAP,
                "max_total_chars": crate::core::evidence_bundle::MAX_TOTAL_CHARS_CAP,
            },
        },
        "workflow_recipes": match recipe_detail.unwrap_or_default() {
            crate::core::workflow::RecipeDetail::None => serde_json::json!([]),
            crate::core::workflow::RecipeDetail::Summary => {
                let recipes = crate::meta::recipe_catalog::build_recipe_catalog(descriptors, local_enabled);
                serde_json::json!(recipes.iter().map(|r| r.summarize()).collect::<Vec<_>>())
            }
            crate::core::workflow::RecipeDetail::Full => {
                serde_json::json!(crate::meta::recipe_catalog::build_recipe_catalog(descriptors, local_enabled))
            }
        },
    });
    if let serde_json::Value::Object(map) = &mut payload {
        if matches!(
            recipe_detail.unwrap_or_default(),
            crate::core::workflow::RecipeDetail::None
        ) {
            map.remove("workflow_recipes");
        }
    }
    if let Some(stats) = state.adapter.search_cache_stats() {
        if let serde_json::Value::Object(map) = &mut payload {
            map.insert(
                "search_cache".to_string(),
                serde_json::json!({
                    "entries": stats.entries,
                    "hits": stats.hits,
                    "misses": stats.misses,
                    "coalesced": stats.coalesced,
                    "bypassed": stats.bypassed,
                    "evictions": stats.evictions,
                }),
            );
        }
    }
    if let Some(providers) = payload
        .get_mut("providers")
        .and_then(serde_json::Value::as_array_mut)
    {
        for provider in providers {
            let Some(id) = provider.get("id").and_then(serde_json::Value::as_str) else {
                continue;
            };
            if let Some(shape) = health_registry.health_view(id).parse_shape {
                provider["parse_shape"] = serde_json::json!(shape);
            }
        }
    }
    payload
}

fn probe_request(state: &ServerState) -> crate::meta::probe::ProviderProbeRequest {
    crate::meta::probe::ProviderProbeRequest {
        timeout_per_provider_ms: Some(state.config.search.timeout_ms.max(1)),
        ..Default::default()
    }
}

fn insert_probe(payload: &mut serde_json::Value, probe: serde_json::Value) {
    if let serde_json::Value::Object(map) = payload {
        map.insert("probe".to_string(), probe);
    }
}

/// Run the `provider_status` tool without live probes.
/// When `probe=true`, performs bounded active probes by blocking on a
/// fresh current-thread runtime. Fails when called from within an async
/// runtime; async callers must use [`run_provider_status_async`].
pub fn run_provider_status(
    state: Arc<ServerState>,
    args: ProviderStatusArgs,
) -> Result<serde_json::Value, ToolError> {
    let response_detail = Some(
        crate::mcp::projection::ResponseDetail::from_opt_for_profile(
            args.response_detail,
            state.config.mcp.schema_profile,
        ),
    );
    let descriptors = patched_descriptors(&state);
    let mut payload = build_payload_without_probe(&state, &descriptors, args.recipe_detail);
    if !args.probe {
        insert_probe(
            &mut payload,
            serde_json::json!({
                "requested": false,
                "implemented": true,
            }),
        );
        return Ok(project_response(
            payload,
            response_detail,
            args.recipe_detail,
        ));
    }
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(ToolError::internal(
            "provider_status probe requires async context; use run_provider_status_async",
        ));
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| ToolError::internal(format!("probe runtime failed: {e}")))?;
    let summary = rt.block_on(crate::meta::probe::probe_providers(
        &state.adapter,
        probe_request(&state),
    ));
    insert_probe(
        &mut payload,
        serde_json::to_value(&summary).map_err(|e| ToolError::internal(e.to_string()))?,
    );
    Ok(project_response(
        payload,
        response_detail,
        args.recipe_detail,
    ))
}

/// Run the `provider_status` tool with optional live probes.
/// When `probe=true`, performs bounded active probes through the shared
/// probe service and returns a typed `probe` section. Existing descriptor
/// and health fields are preserved; this is additive.
pub async fn run_provider_status_async(
    state: Arc<ServerState>,
    args: ProviderStatusArgs,
) -> Result<serde_json::Value, ToolError> {
    let response_detail = Some(
        crate::mcp::projection::ResponseDetail::from_opt_for_profile(
            args.response_detail,
            state.config.mcp.schema_profile,
        ),
    );
    let descriptors = patched_descriptors(&state);
    let mut payload = build_payload_without_probe(&state, &descriptors, args.recipe_detail);
    if !args.probe {
        insert_probe(
            &mut payload,
            serde_json::json!({
                "requested": false,
                "implemented": true,
            }),
        );
        return Ok(project_response(
            payload,
            response_detail,
            args.recipe_detail,
        ));
    }
    let summary = crate::meta::probe::probe_providers(&state.adapter, probe_request(&state)).await;
    insert_probe(
        &mut payload,
        serde_json::to_value(&summary).map_err(|e| ToolError::internal(e.to_string()))?,
    );
    Ok(project_response(
        payload,
        response_detail,
        args.recipe_detail,
    ))
}

fn build_code_hosts_summary(descriptors: &[ProviderDescriptor]) -> Vec<serde_json::Value> {
    struct HostSummary {
        kind: String,
        id: String,
        enabled: bool,
        configured: bool,
        code_search: bool,
        issue_search: bool,
        release_search: bool,
    }

    let mut hosts: std::collections::BTreeMap<String, HostSummary> =
        std::collections::BTreeMap::new();

    for desc in descriptors {
        let kind = match desc.id.as_str() {
            "github_code" | "github_issues" | "github_releases" => "github",
            "gitlab_code" | "gitlab_issues" | "gitlab_releases" => "gitlab",
            "gitea_code" | "gitea_issues" | "gitea_releases" => "gitea",
            "forgejo_code" | "forgejo_issues" | "forgejo_releases" => "forgejo",
            _ => continue,
        };

        let host_kind = kind.to_string();
        let entry = hosts
            .entry(host_kind.clone())
            .or_insert_with(|| HostSummary {
                kind: host_kind,
                id: kind.to_string(),
                enabled: false,
                configured: false,
                code_search: false,
                issue_search: false,
                release_search: false,
            });

        entry.enabled = entry.enabled || desc.enabled;
        entry.configured = entry.configured || desc.configured;
        entry.code_search = entry.code_search || desc.capabilities.supports_code_search;
        entry.issue_search = entry.issue_search || desc.capabilities.supports_issue_search;
        entry.release_search = entry.release_search || desc.capabilities.supports_release_search;
    }

    hosts
        .into_values()
        .map(|h| {
            serde_json::json!({
                "kind": h.kind,
                "id": h.id,
                "enabled": h.enabled,
                "configured": h.configured,
                "capabilities": {
                    "code_search": h.code_search,
                    "issue_search": h.issue_search,
                    "release_search": h.release_search,
                },
            })
        })
        .collect()
}

fn mode_str(mode: Mode) -> &'static str {
    match mode {
        Mode::Off => "off",
        Mode::Live => "live",
    }
}

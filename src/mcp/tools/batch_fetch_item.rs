use super::batch_fetch::{batch_returned_chars, inject_repo_focus_into_payload};
use super::common::{ImageAttachment, ToolError};
use super::repo_fetch::{run_repo_fetch_with_host_scope, RepoFetchArgs};
use crate::fetch::FetchClient;
use crate::mcp::state::ServerState;
use std::sync::Arc;

pub(crate) struct BatchFetchItemContext<'a> {
    pub(super) index: usize,
    pub(super) item: &'a crate::core::batch_fetch::BatchFetchItem,
    pub(super) item_max_chars: usize,
    pub(super) state: Arc<ServerState>,
    pub(super) client: Arc<FetchClient>,
    pub(super) semaphore: Arc<tokio::sync::Semaphore>,
    pub(super) label: String,
    pub(super) timeout_ms: Option<u64>,
    pub(super) host_local_scope: Option<serde_json::Value>,
    pub(super) document_window: Option<super::batch_fetch::ItemDocumentWindow>,
    pub(super) response_detail: Option<crate::mcp::projection::ResponseDetail>,
}

type BatchFetchItemFuture = std::pin::Pin<
    Box<
        dyn std::future::Future<
                Output = Result<
                    (
                        crate::core::batch_fetch::BatchFetchResult,
                        Option<ImageAttachment>,
                    ),
                    ToolError,
                >,
            > + Send,
    >,
>;

fn repo_fetch_error_with_locator(
    error: &ToolError,
    host: Option<&str>,
    target: &crate::core::repo_fetch::RepoTarget,
) -> String {
    let message = error.to_string();
    if !message.contains("HTTP error: 404") {
        return message;
    }
    let host = host.unwrap_or("github");
    let revision = target
        .commit_sha
        .as_deref()
        .or(target.ref_name.as_deref())
        .unwrap_or("default-ref");
    format!(
        "{message}; repo locator {host}:{}/{}@{revision}:{} was not found; use repo_map to inspect the repository and discover valid paths before retrying",
        target.owner, target.repo, target.path
    )
}

pub(crate) fn make_batch_fetch_future(context: BatchFetchItemContext<'_>) -> BatchFetchItemFuture {
    use crate::core::batch_fetch::{BatchFetchItem, BatchFetchItemType, BatchFetchResult};
    use crate::core::identity::batch_fetch_id;

    let BatchFetchItemContext {
        index: i,
        item,
        item_max_chars,
        state,
        client,
        semaphore,
        label,
        timeout_ms,
        host_local_scope,
        document_window,
        response_detail,
    } = context;

    match item {
        BatchFetchItem::Web {
            url,
            extract_mode,
            include_links,
            include_selectors,
            exclude_selectors,
            attributes,
            max_chars,
            cache_policy,
            max_cache_age_seconds,
            focus,
            focus_max_chunks,
            focus_max_chars,
            snapshot,
            pdf,
            render,
            browser_profile,
            include_screenshot,
        } => {
            let stable_id = batch_fetch_id(&label, i);
            let effective_max = max_chars
                .unwrap_or(item_max_chars)
                .min(item_max_chars)
                .max(1);
            let web_args = super::web_fetch::WebFetchArgs {
                url: url.clone(),
                max_chars: Some(effective_max),
                timeout_ms: None,
                extract_mode: *extract_mode,
                include_links: *include_links,
                include_selectors: include_selectors.clone(),
                exclude_selectors: exclude_selectors.clone(),
                attributes: attributes.clone(),
                pdf: pdf.clone(),
                cache_policy: *cache_policy,
                max_cache_age_seconds: *max_cache_age_seconds,
                focus: focus.clone(),
                focus_max_chunks: *focus_max_chunks,
                focus_max_chars: *focus_max_chars,
                snapshot: snapshot.clone(),
                render: render.clone(),
                browser_profile: browser_profile.clone(),
                include_screenshot: *include_screenshot,
                offset: document_window.and_then(|window| window.offset),
                limit: document_window.and_then(|window| window.limit),
                response_detail: Some(crate::mcp::projection::ResponseDetail::Diagnostic),
            };
            let budget_ms = timeout_ms
                .filter(|ms| *ms < state.config.fetch.timeout_ms)
                .unwrap_or(state.config.fetch.timeout_ms);
            Box::pin(async move {
                let _permit = semaphore
                    .acquire_owned()
                    .await
                    .map_err(|e| ToolError::internal(format!("semaphore closed: {e}")))?;
                match super::web_fetch::run_web_fetch_with_prepared_client(
                    state, web_args, client, budget_ms,
                )
                .await
                {
                    Ok(outcome) => {
                        let image = outcome.images.into_iter().next();
                        let payload = outcome.value;
                        let returned_chars =
                            batch_returned_chars(&payload, BatchFetchItemType::Web);
                        let truncated = payload
                            .get("truncated")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false);
                        Ok((
                            BatchFetchResult {
                                index: i,
                                item_type: BatchFetchItemType::Web,
                                label,
                                stable_id: Some(stable_id),
                                ok: true,
                                response: Some(payload),
                                error: None,
                                chars_returned: returned_chars,
                                payload_chars: 0,
                                degraded_fields: Vec::new(),
                                truncated,
                            },
                            image,
                        ))
                    }
                    Err(error) => {
                        let error_payload = error.error_payload();
                        let code = error_payload
                            .get("data")
                            .and_then(|data| data.get("code"))
                            .and_then(serde_json::Value::as_str)
                            .or_else(|| {
                                error_payload
                                    .get("code")
                                    .and_then(serde_json::Value::as_str)
                            })
                            .unwrap_or("fetch_failed");
                        Ok((
                            BatchFetchResult {
                                index: i,
                                item_type: BatchFetchItemType::Web,
                                label,
                                stable_id: Some(stable_id),
                                ok: false,
                                response: None,
                                error: Some(format!("{code}: {error}")),
                                chars_returned: 0,
                                payload_chars: 0,
                                degraded_fields: Vec::new(),
                                truncated: false,
                            },
                            None,
                        ))
                    }
                }
            })
        }
        BatchFetchItem::Repo {
            host,
            target,
            focus,
            focus_max_chunks,
            focus_max_chars,
        } => {
            let stable_id = batch_fetch_id(&label, i);
            let effective_max = target
                .max_chars
                .unwrap_or(item_max_chars)
                .min(item_max_chars);
            let repo_focus_query = focus.clone();
            let repo_focus_chunks = *focus_max_chunks;
            let repo_focus_chars = *focus_max_chars;
            let repo_max_cap = state.config.fetch.max_chars_cap;
            let repo_label = label.clone();
            let host_for_error = host.clone();
            let target_for_error = target.clone();
            let repo_detail = match response_detail {
                Some(crate::mcp::projection::ResponseDetail::Diagnostic) => {
                    Some(crate::mcp::projection::ResponseDetail::Diagnostic)
                }
                _ => None,
            };
            let repo_args = RepoFetchArgs {
                host: host.clone(),
                target: target.clone(),
                timeout_ms,
                test_fetch_url: None,
                response_detail: repo_detail,
            };
            Box::pin(async move {
                let ok_label = label.clone();
                let _permit = semaphore
                    .acquire_owned()
                    .await
                    .map_err(|e| ToolError::internal(format!("semaphore closed: {e}")))?;
                match run_repo_fetch_with_host_scope(state, repo_args, host_local_scope).await {
                    Ok(raw_payload) => {
                        let payload = inject_repo_focus_into_payload(
                            raw_payload,
                            repo_focus_query.as_deref(),
                            repo_focus_chunks,
                            repo_focus_chars,
                            effective_max.max(1),
                            repo_max_cap,
                            &repo_label,
                        );
                        let returned_chars =
                            batch_returned_chars(&payload, BatchFetchItemType::Repo);
                        let truncated = payload
                            .get("truncated")
                            .and_then(|t| t.as_bool())
                            .unwrap_or(false);
                        Ok((
                            BatchFetchResult {
                                index: i,
                                item_type: BatchFetchItemType::Repo,
                                label: ok_label,
                                stable_id: Some(stable_id),
                                ok: true,
                                response: Some(payload),
                                error: None,
                                chars_returned: returned_chars,
                                payload_chars: 0,
                                degraded_fields: Vec::new(),
                                truncated,
                            },
                            None,
                        ))
                    }
                    Err(error) => Ok((
                        BatchFetchResult {
                            index: i,
                            item_type: BatchFetchItemType::Repo,
                            label,
                            stable_id: Some(stable_id),
                            ok: false,
                            response: None,
                            error: Some(repo_fetch_error_with_locator(
                                &error,
                                host_for_error.as_deref(),
                                &target_for_error,
                            )),
                            chars_returned: 0,
                            payload_chars: 0,
                            degraded_fields: Vec::new(),
                            truncated: false,
                        },
                        None,
                    )),
                }
            })
        }
        BatchFetchItem::Site {
            url,
            limit,
            include_subdomains,
            link_discovery,
            normalize_query,
        } => {
            let stable_id = batch_fetch_id(&label, i);
            let site_request = crate::fetch::site_map::SiteMapRequest {
                url: url.clone(),
                limit: *limit,
                include_subdomains: include_subdomains.unwrap_or(false),
                link_discovery: link_discovery.unwrap_or(true),
                normalize_query: *normalize_query,
                timeout_ms: timeout_ms.unwrap_or(state.config.fetch.timeout_ms),
            };
            Box::pin(async move {
                let _permit = semaphore
                    .acquire_owned()
                    .await
                    .map_err(|error| ToolError::internal(format!("semaphore closed: {error}")))?;
                match crate::fetch::site_map::discover(&client, site_request).await {
                    Ok(site_map) => {
                        let warning = site_map.warning_reason.map(|reason| match reason {
                            crate::fetch::site_map::SiteMapEmptyStateReason::NoLinksFound => {
                                "site_map_no_links_found: entry page was read but no admissible links were found".to_string()
                            }
                            crate::fetch::site_map::SiteMapEmptyStateReason::AllLinksCrossOrigin => {
                                "site_map_all_links_cross_origin: all extracted entry-page anchors were outside the allowed site boundary".to_string()
                            }
                            crate::fetch::site_map::SiteMapEmptyStateReason::SitemapEmpty => {
                                "site_map_sitemap_empty: no in-scope sitemap URLs were found".to_string()
                            }
                            crate::fetch::site_map::SiteMapEmptyStateReason::SitemapReadTruncated => {
                                let count = site_map.counts.sitemap_documents_truncated;
                                format!(
                                    "site_map_sitemap_read_truncated: sitemap read cut at the 64 KiB document cap; {count} sitemap document{} truncated",
                                    if count == 1 { "" } else { "s" }
                                )
                            }
                            crate::fetch::site_map::SiteMapEmptyStateReason::EntryUnavailable => {
                                "site_map_entry_unavailable: a required robots, sitemap, or entry-page read was unavailable".to_string()
                            }
                            crate::fetch::site_map::SiteMapEmptyStateReason::ParseBreak => {
                                "site_map_parse_break: sitemap XML could not be parsed".to_string()
                            }
                            crate::fetch::site_map::SiteMapEmptyStateReason::SitemapFormatUnsupported => {
                                "site_map_sitemap_format_unsupported: sitemap is neither supported XML nor a plain-text URL list".to_string()
                            }
                        });
                        let mut payload = serde_json::json!({"site_map": site_map});
                        if let Some(warning) = warning {
                            let structured_warnings = crate::core::warning::convert_fetch_warnings(
                                std::slice::from_ref(&warning),
                            );
                            payload["warnings"] = serde_json::json!([warning]);
                            payload["structured_warnings"] = serde_json::json!(structured_warnings);
                        }
                        let truncated = payload
                            .pointer("/site_map/truncated")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false);
                        let chars_returned =
                            batch_returned_chars(&payload, BatchFetchItemType::Site);
                        Ok((
                            BatchFetchResult {
                                index: i,
                                item_type: BatchFetchItemType::Site,
                                label,
                                stable_id: Some(stable_id),
                                ok: true,
                                response: Some(payload),
                                error: None,
                                chars_returned,
                                payload_chars: 0,
                                degraded_fields: Vec::new(),
                                truncated,
                            },
                            None,
                        ))
                    }
                    Err(error) => Ok((
                        BatchFetchResult {
                            index: i,
                            item_type: BatchFetchItemType::Site,
                            label,
                            stable_id: Some(stable_id),
                            ok: false,
                            response: None,
                            error: Some(error.to_string()),
                            chars_returned: 0,
                            payload_chars: 0,
                            degraded_fields: Vec::new(),
                            truncated: false,
                        },
                        None,
                    )),
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::repo_fetch_error_with_locator;
    use crate::core::repo_fetch::RepoTarget;
    use crate::mcp::tools::common::ToolError;

    #[test]
    fn repo_fetch_404_error_names_locator_and_repo_map_discovery() {
        let error = ToolError::internal("HTTP error: 404");
        let target = RepoTarget {
            owner: "tokio-rs".to_string(),
            repo: "axum".to_string(),
            ref_name: Some("main".to_string()),
            path: "src/lib.rs".to_string(),
            ..Default::default()
        };
        let message = repo_fetch_error_with_locator(&error, Some("github"), &target);

        assert!(message.contains("github:tokio-rs/axum@main:src/lib.rs"));
        assert!(message.contains("use repo_map"));
        assert!(message.contains("discover valid paths"));
    }
}

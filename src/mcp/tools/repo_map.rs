use super::common::*;
use crate::mcp::policy::{live_allowed, live_search_denied_message, Policy};
use crate::mcp::state::ServerState;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub(super) const COMPACT_FIELDS: &[&str] =
    &["owner", "repo", "host", "max_depth", "response_detail"];

#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoMapArgs {
    /// Code host: github (gh), gitlab (gl), codeberg (cb), gitea, or forgejo.
    /// Defaults to github when omitted under live dispatch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Repository owner.
    pub owner: String,
    /// Repository name.
    pub repo: String,
    /// Branch, tag, or commit ref. Defaults to repository default when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_name: Option<String>,
    /// Full commit SHA for stable permalink construction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_sha: Option<String>,
    /// Maximum root entries to return. Defaults to server config.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_entries: Option<usize>,
    /// Maximum directory depth to traverse. Defaults to server config.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<usize>,
    /// Whether to include file entries (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_files: Option<bool>,
    /// Whether to include directory entries (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_directories: Option<bool>,
    /// Whether to include CI configuration details (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_ci: Option<bool>,
    /// Whether to include security policy details (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_security: Option<bool>,
    /// Per-request timeout override in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// Explicit provider ID list. Hidden from the advertised schema: the
    /// tree is always fetched from the single host named by `host`, so there
    /// is no provider set to select. A non-empty value is rejected rather
    /// than ignored.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(skip)]
    pub providers: Vec<String>,
    /// Response detail: brief, compact, standard, or diagnostic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_detail: Option<crate::mcp::projection::ResponseDetail>,
}

fn clear_generic_native_tree_notice(response: &mut crate::core::repo_map::RepoMapResponse) {
    response
        .warnings
        .retain(|warning| !warning.message.contains("no_native_tree_provider"));
    response
        .structured_warnings
        .retain(|warning| warning.code != crate::core::warning::WarningCode::NoNativeTreeProvider);
}

fn build_forge_tree_config(
    state: &ServerState,
    host: crate::core::code_metadata::CodeHost,
) -> crate::meta::forge_adapter::ForgeTreeConfig {
    let (provider_id, default_base) = match host {
        crate::core::code_metadata::CodeHost::Github => ("github_code", None),
        crate::core::code_metadata::CodeHost::Gitlab => ("gitlab_code", None),
        crate::core::code_metadata::CodeHost::Codeberg => (
            "gitea_code",
            Some("https://codeberg.org/api/v1".to_string()),
        ),
        crate::core::code_metadata::CodeHost::Gitea => ("gitea_code", None),
        crate::core::code_metadata::CodeHost::Forgejo => ("gitea_code", None),
        crate::core::code_metadata::CodeHost::Unknown => ("", None),
    };

    let api_config = state.config.search.api.get(provider_id);
    let api_key = api_config
        .and_then(|c| c.api_key_env.as_deref())
        .and_then(|env| std::env::var(env).ok())
        .filter(|k| !k.is_empty());

    let base_url = api_config.and_then(|c| c.base_url.clone()).or(default_base);

    let endpoint_policy = crate::meta::forge_adapter::ForgeEndpointPolicy {
        allow_loopback: state.config.fetch.allow_localhost,
        allow_private_network: state.config.fetch.allow_private_network,
        require_https: true,
    };

    crate::meta::forge_adapter::ForgeTreeConfig {
        api_key,
        base_url,
        endpoint_policy,
        forge_budget_limit: None,
    }
}

/// Run the `repo_map` tool.
pub async fn run_repo_map(
    state: Arc<ServerState>,
    args: RepoMapArgs,
) -> Result<serde_json::Value, ToolError> {
    run_repo_map_with_host_scope(state, args, None).await
}

pub async fn run_repo_map_with_host_scope(
    state: Arc<ServerState>,
    args: RepoMapArgs,
    host_local_scope: Option<serde_json::Value>,
) -> Result<serde_json::Value, ToolError> {
    use crate::core::code_metadata::CodeHost;
    use crate::core::repo_map::RepoMapRequest;

    let local_view = state
        .local_workspace_view(host_local_scope.as_ref())
        .map_err(ToolError::Validation)?;

    // Permit a local-only path when the local backend is enabled, even in
    // off mode, so air-gapped operators can inspect a configured local
    // checkout without enabling live metasearch.
    let local_only_path =
        matches!(live_allowed(state.config.search.mode), Policy::Deny) && local_view.is_enabled();

    if matches!(live_allowed(state.config.search.mode), Policy::Deny) && !local_only_path {
        return Err(ToolError::Validation(live_search_denied_message(
            "repo_map",
        )));
    }

    let explicit_host = parse_code_host_arg(args.host.as_deref())?;
    let inferred_host =
        explicit_host.is_none() && matches!(live_allowed(state.config.search.mode), Policy::Allow);
    let host = explicit_host.or(inferred_host.then_some(CodeHost::Github));

    if !args.providers.is_empty() {
        return Err(ToolError::Validation(
            "providers is not supported by repo_map; the tree is always fetched from the single \
             host named by `host`. Remove `providers` or set `host` to the intended forge."
                .to_string(),
        ));
    }

    let blank_identity = if args.owner.trim().is_empty() {
        Some("owner")
    } else if args.repo.trim().is_empty() {
        Some("repo")
    } else {
        None
    };
    if let Some(field) = blank_identity {
        return Err(ToolError::Validation(format!(
            "{field} must not be empty; repo_map requires forge identity: `owner` and `repo` name the repository, and `host` \
             selects the forge (github, gitlab, codeberg, gitea, forgejo). A configured local \
             checkout whose remote matches owner/repo is used automatically, so there is no \
             `symbol` selector and no separate local switch."
        )));
    }

    let req = RepoMapRequest {
        query: String::new(),
        host,
        owner: args.owner,
        repo: args.repo,
        ref_name: args.ref_name,
        commit_sha: args.commit_sha,
        max_entries: args.max_entries,
        max_depth: args.max_depth,
        include_files: args.include_files,
        include_directories: args.include_directories,
        include_ci: args.include_ci,
        include_security: args.include_security,
        timeout_ms: args.timeout_ms,
        providers: args.providers,
    };

    if let Err(e) = req.validate() {
        return Err(ToolError::Validation(format!("invalid request: {e}")));
    }

    // Attempt native tree retrieval when a supported host is detected.
    let mut forge_failure_cause = None;
    let mut response = if let Some(host) = req.host {
        if crate::meta::forge_adapter::is_supported_host(host) {
            let forge_config = build_forge_tree_config(&state, host);
            match crate::meta::forge_adapter::fetch_tree(
                host,
                &req.owner,
                &req.repo,
                &req,
                &forge_config,
            )
            .await
            {
                Ok(forge_response) => {
                    let include_files = req.include_files.unwrap_or(true);
                    let include_directories = req.include_directories.unwrap_or(true);
                    let include_ci = req.include_ci.unwrap_or(true);
                    let include_security = req.include_security.unwrap_or(true);
                    let gitea_base = if matches!(host, CodeHost::Gitea | CodeHost::Forgejo) {
                        forge_config.base_url.as_deref().map(|api_base| {
                            crate::meta::forge_adapter::derive_gitea_instance_root(api_base)
                        })
                    } else {
                        None
                    };
                    crate::meta::forge_adapter::build_response(
                        &req,
                        forge_response,
                        include_files,
                        include_directories,
                        include_ci,
                        include_security,
                        gitea_base.as_deref(),
                    )
                }
                Err(_e) => {
                    let mut fallback = crate::meta::repo_mapper::build_fallback_response(&req);
                    clear_generic_native_tree_notice(&mut fallback);
                    let warning_code = if _e.contains("rate_limited") {
                        crate::core::warning::WarningCode::ForgeRateLimited
                    } else if _e.contains("authentication_required") {
                        crate::core::warning::WarningCode::ForgeAuthRequired
                    } else if _e.contains("repository_not_found") {
                        crate::core::warning::WarningCode::RepoRefNotFound
                    } else {
                        crate::core::warning::WarningCode::NoNativeTreeProvider
                    };
                    let deadline_exceeded = _e.contains("timed out")
                        || _e.contains("timeout")
                        || _e.contains("deadline");
                    let repository_not_found = _e.contains("repository_not_found");
                    let message = if repository_not_found {
                        format!(
                            "repository_not_found: repository {}/{} was not found on {}",
                            req.owner,
                            req.repo,
                            format!("{host:?}").to_ascii_lowercase()
                        )
                    } else if inferred_host {
                        format!(
                            "forge tree adapter failed: {_e}; host was not supplied, so github was tried; pass host for gitlab, codeberg, gitea, or forgejo"
                        )
                    } else {
                        format!("forge tree adapter failed: {_e}")
                    };
                    forge_failure_cause = Some(message.clone());
                    fallback
                        .warnings
                        .push(crate::core::result::SearchWarning::new(
                            "_system",
                            format!("{}: {message}", warning_code.as_str()),
                        ));
                    if deadline_exceeded {
                        fallback.telemetry = Some(crate::core::repo_map::RepoMapTelemetry {
                            providers_queried: Vec::new(),
                            deadline_exceeded: true,
                            mode_reason: Some("forge tree request timed out".to_string()),
                            endpoint_origin: None,
                            redirect_rejected: false,
                            response_bytes_observed: None,
                            response_cap_applied: false,
                            dns_policy_class: None,
                            aggregate_byte_cap_reached: false,
                            aggregate_limit: None,
                            aggregate_remaining: None,
                            request_count: None,
                            exhausted_by: None,
                        });
                    }
                    fallback
                }
            }
        } else {
            let mut fallback = crate::meta::repo_mapper::build_fallback_response(&req);
            if host == CodeHost::Unknown {
                fallback
                    .structured_warnings
                    .push(crate::core::warning::AgentWarning::new(
                        crate::core::warning::WarningCode::ForgeTreeUnsupportedHost,
                        "host is not supported for native tree retrieval",
                    ));
            }
            fallback
        }
    } else {
        crate::meta::repo_mapper::build_fallback_response(&req)
    };

    // Discover local checkout for the requested repo
    let mut local_checkout_root: Option<std::path::PathBuf> = None;
    if let Some(backend) = local_view.backend() {
        if backend.is_enabled() {
            let inventory = local_view.inventory().await;
            let matched = crate::meta::local_inventory::match_local_repo(
                &inventory,
                req.host.as_ref(),
                &req.owner,
                &req.repo,
            );
            if let Some(rid) = matched {
                local_checkout_root = Some(rid.root_path.clone());
                response.local_checkout = Some(crate::core::repo_map::RepoMapLocalCheckout {
                    root_name: rid.root_name.clone(),
                    root_path: rid.root_path.display().to_string(),
                    remote_host: rid
                        .matched_host
                        .as_ref()
                        .map(|h| format!("{h:?}").to_lowercase()),
                    remote_owner: rid.matched_owner.clone(),
                    remote_repo: rid.matched_repo.clone(),
                    branch: rid.current_branch.clone(),
                    commit: rid.current_commit.clone(),
                    dirty_state: rid.dirty_state.to_string(),
                    manifests: rid
                        .manifests
                        .iter()
                        .map(|m| crate::core::repo_map::RepoMapLocalManifest {
                            path: m.path.clone(),
                            ecosystem: m.ecosystem.to_string(),
                            package_name: m.package_name.clone(),
                        })
                        .collect(),
                });
                response
                    .warnings
                    .push(crate::core::result::SearchWarning::new(
                        "local_workspace",
                        format!(
                            "local_checkout_match: local checkout found for {}/{} at {}",
                            req.owner,
                            req.repo,
                            rid.root_path.display(),
                        ),
                    ));
                if rid.dirty_state == crate::meta::local_inventory::LocalDirtyState::Dirty {
                    response
                        .warnings
                        .push(crate::core::result::SearchWarning::new(
                            "local_workspace",
                            "local_repo_dirty: local checkout has uncommitted changes",
                        ));
                }
            }
        }
    }

    // Populate repo-map structure from the local checkout when available.
    if let Some(root) = local_checkout_root.as_deref() {
        crate::meta::repo_mapper::populate_from_local_checkout(&mut response, &req, root);
        crate::meta::repo_mapper::populate_structure_from_local_checkout(
            &mut response,
            root,
            local_view
                .backend()
                .map(|backend| backend.config())
                .unwrap_or(&state.config.local),
        );
    }

    if response.root_entries.is_empty()
        && response.entries.is_empty()
        && response.important_files.is_empty()
    {
        if let Some(cause) = forge_failure_cause {
            return Err(ToolError::upstream_failed(cause));
        }
    }

    let next_actions = crate::meta::repo_mapper::build_repo_map_next_actions(&response);
    response.next_actions = crate::core::workflow::sanitize_next_actions(next_actions);

    // Populate structured warnings from accumulated string warnings
    let mut structured_warnings = std::mem::take(&mut response.structured_warnings);
    structured_warnings.extend(crate::core::warning::convert_warnings(&response.warnings));
    response.structured_warnings = structured_warnings;

    let value = serde_json::to_value(&response)
        .map_err(|e| ToolError::internal(format!("serialization error: {e}")))?;
    let detail = crate::mcp::projection::ResponseDetail::from_opt_for_profile(
        args.response_detail,
        state.config.mcp.schema_profile,
    );
    Ok(crate::mcp::projection::project_with_budget(
        "repo_map",
        value,
        detail,
        state.config.mcp.brief_max_chars,
    ))
}

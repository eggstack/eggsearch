use super::common::*;
use crate::mcp::policy::{live_allowed, live_search_denied_message, Policy};
use crate::mcp::state::ServerState;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub(super) const COMPACT_FIELDS: &[&str] = &[
    "query",
    "owner",
    "repo",
    "host",
    "goal",
    "sources",
    "include_local",
    "response_detail",
];

pub(crate) fn package_ecosystem_description() -> String {
    format!(
        "Package ecosystem enrichment, not a search selector; pair with package. Accepted: {}.",
        crate::core::package::PackageEcosystem::accepted_vocabulary()
    )
}

pub(crate) fn compact_repo_search_description() -> String {
    format!(
        "Repo evidence: source, docs, issues, releases, packages. Needs non-empty query or owner+repo; symbol is not a selector. Ecosystem/package fields (version, version_requirement, package_namespace) are enrichment, not selectors; pair ecosystem+package. Ecosystems: {}. Local search: opt-in.",
        crate::core::package::PackageEcosystem::accepted_vocabulary()
    )
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoSearchArgs {
    /// Non-empty query selector; alternatively give owner+repo locator; may contain repo:owner/name hints.
    #[serde(default)]
    pub query: String,
    /// Code host (github, gitlab, codeberg, gitea, forgejo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Repository owner; pair with repo as selector.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Repository name; pair with owner as selector or use owner/name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Organization filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org: Option<String>,
    /// Path hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// File hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Language filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Symbol hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    /// Source set override. Omit for goal defaults.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_docs: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_registry: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_issues: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_releases: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_examples: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_pull_requests: Option<bool>,
    /// Max total results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_results: Option<usize>,
    /// Max results per group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_per_group: Option<usize>,
    /// Freshness hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freshness: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub timeout_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(skip)]
    pub providers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub profile: Option<String>,
    /// Package ecosystem enrichment, not a search selector; pair with package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<String>,
    /// Package name enrichment, not a search selector; pair with ecosystem; needs non-empty query or owner+repo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Package version enrichment; requires ecosystem and package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Package version requirement enrichment; requires ecosystem and package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_requirement: Option<String>,
    /// Package namespace enrichment (e.g. Maven group_id, OCI namespace); requires ecosystem and package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_namespace: Option<String>,
    /// Compare version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_security_context: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_changelog: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub include_migration_guides: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Local workspace search is opt-in configuration; without an enabled backend, warns and returns remote results only."
    )]
    pub include_local: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub workflow: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Response detail defaults to compact; standard keeps full retrieval detail."
    )]
    pub response_detail: Option<crate::mcp::projection::ResponseDetail>,
}

/// Run the `repo_search` tool.
pub async fn run_repo_search(
    state: Arc<ServerState>,
    args: RepoSearchArgs,
) -> Result<serde_json::Value, ToolError> {
    run_repo_search_with_host_scope(state, args, None).await
}

pub async fn run_repo_search_with_host_scope(
    state: Arc<ServerState>,
    args: RepoSearchArgs,
    host_local_scope: Option<serde_json::Value>,
) -> Result<serde_json::Value, ToolError> {
    use crate::core::repo_search::RepoSearchRequest;

    let local_view = state
        .local_workspace_view(host_local_scope.as_ref())
        .map_err(ToolError::Validation)?;

    let remote_denied = matches!(live_allowed(state.config.search.mode), Policy::Deny);
    let local_only_path =
        remote_denied && local_view.is_enabled() && args.include_local != Some(false);

    if remote_denied && !local_only_path {
        return Err(ToolError::Validation(live_search_denied_message(
            "repo_search",
        )));
    }

    let host = parse_code_host_arg(args.host.as_deref())?;

    let freshness = parse_strict_freshness(args.freshness.as_deref())?.unwrap_or_default();

    let semantics = super::canonical::resolve_repo_semantics(
        args.goal.as_deref(),
        args.profile.as_deref(),
        args.mode.as_deref(),
        args.workflow.as_deref(),
    )?;
    let profile = semantics.profile;
    let mode = semantics.mode;
    let workflow = semantics.workflow;

    let resolved_sources = super::canonical::resolve_repo_sources(
        &args.sources,
        args.include_docs,
        args.include_registry,
        args.include_issues,
        args.include_releases,
        args.include_examples,
        args.include_pull_requests,
        args.include_changelog,
        args.include_migration_guides,
        args.include_security_context,
    )?;

    let (owner, repo) = if let Some(r) = &args.repo {
        if let Some((o, rest)) = r.split_once('/') {
            if args.owner.is_none() {
                if o.is_empty() || rest.is_empty() {
                    return Err(ToolError::Validation(format!(
                        "invalid repo '{r}': must be owner/name with non-empty parts"
                    )));
                }
                (Some(o.to_string()), Some(rest.to_string()))
            } else {
                (args.owner.clone(), args.repo.clone())
            }
        } else {
            (args.owner.clone(), args.repo.clone())
        }
    } else {
        (args.owner.clone(), args.repo.clone())
    };

    let ecosystem_values = crate::core::package::PackageEcosystem::accepted_values();
    let mut ecosystem_accepted = ecosystem_values;
    ecosystem_accepted.push("(aliases: cargo, python, node, gradle, ruby, etc.)");

    let req = RepoSearchRequest {
        query: args.query,
        host,
        owner,
        repo,
        org: args.org,
        path: args.path,
        file: args.file,
        language: args.language,
        symbol: args.symbol,
        include_docs: resolved_sources.include_docs,
        include_registry: resolved_sources.include_registry,
        include_issues: resolved_sources.include_issues,
        include_releases: resolved_sources.include_releases,
        include_examples: resolved_sources.include_examples,
        include_pull_requests: resolved_sources.include_pull_requests,
        max_results: args.max_results,
        max_per_group: args.max_per_group,
        freshness,
        timeout_ms: args.timeout_ms,
        providers: args.providers.clone(),
        profile,
        ecosystem: parse_strict_enum_arg(
            "ecosystem",
            args.ecosystem.as_deref(),
            crate::core::package::PackageEcosystem::parse,
            &ecosystem_accepted,
        )?,
        package: args.package.clone(),
        version: args.version.clone(),
        version_requirement: args.version_requirement.clone(),
        package_namespace: args.package_namespace.clone(),
        compare_version: args.compare_version.clone(),
        include_security_context: resolved_sources.include_security_context,
        include_changelog: resolved_sources.include_changelog,
        include_migration_guides: resolved_sources.include_migration_guides,
        include_local: args.include_local,
        mode,
        workflow,
        exact_error_config: Some(state.config.search.exact_error.clone()),
    };

    let missing_package_pair = req
        .package_field_precondition()
        .and_then(crate::core::repo_search::PackageFieldPrecondition::selector_absence_field);
    if req.query.trim().is_empty() && req.resolved_repo_locator().is_none() {
        let message = match missing_package_pair {
            Some("package") => "repo_search requires a non-empty query or a repository locator with both owner and repo; symbol and package fields are not selectors; package must be provided with ecosystem".to_string(),
            Some(_) => "repo_search requires a non-empty query or a repository locator with both owner and repo; symbol and package fields are not selectors; ecosystem must be provided with package".to_string(),
            None => "repo_search requires a non-empty query or a repository locator with both owner and repo; symbol and package fields are not selectors".to_string(),
        };
        let repair = if let Some(field) = missing_package_pair {
            RepairHint::new(
                Some(field),
                &[
                    "ecosystem",
                    "package",
                    "non-empty query",
                    "owner+repo",
                    "repo:owner/name",
                ],
                None,
            )
        } else {
            RepairHint::new(
                Some("query"),
                &["non-empty query", "owner+repo", "repo:owner/name"],
                None,
            )
        };
        return Err(ToolError::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            message,
            repair,
        ));
    }
    if let Err(error) = req.validate_outcome(state.config.search.max_query_chars) {
        return Err(match error {
            crate::core::repo_search::RepoSearchValidationError::PackageField(precondition) => {
                let field = precondition.repair_field();
                let message = match precondition {
                    crate::core::repo_search::PackageFieldPrecondition::MissingPartner { .. } => {
                        "repo_search requires ecosystem and package together; package fields are enrichment, not selectors".to_string()
                    }
                    crate::core::repo_search::PackageFieldPrecondition::RequiresPair { .. } => {
                        precondition.validate_message()
                    }
                };
                ToolError::execution_with_repair(
                    ToolErrorCode::InvalidSemanticValue,
                    message,
                    RepairHint::new(Some(field), &["ecosystem", "package"], None),
                )
            }
            crate::core::repo_search::RepoSearchValidationError::Message(message) => {
                ToolError::Validation(message)
            }
        });
    }

    let routing_decision = if local_only_path {
        crate::meta::provider_diagnostics::ProviderRoutingDecision {
            requested_profile: None,
            requested_providers: req.providers.clone(),
            selected_providers: Vec::new(),
            skipped_providers: Vec::new(),
            degraded: false,
            partial: false,
            reason: Some("local-only execution policy denies remote dispatch".to_string()),
            intent_routing: None,
        }
    } else {
        crate::meta::provider_diagnostics::resolve_provider_routing(
            &req.providers,
            req.profile,
            state.adapter.provider_ids(),
            &state.config,
            state.adapter.health(),
            true,
            None,
        )
        .map_err(|e| match e {
            crate::meta::provider_diagnostics::ProviderRoutingError::NoDefaultProviders(msg) => {
                ToolError::internal(format!("no default providers: {msg}"))
            }
            other => ToolError::Validation(other.to_string()),
        })?
    };

    // Convert routing decision skipped_providers into SearchWarnings
    let mut profile_warnings: Vec<crate::core::result::SearchWarning> = Vec::new();
    for skip in &routing_decision.skipped_providers {
        if skip.skip_code == Some(crate::core::provider::ProviderSkipCode::NotBuilt) {
            profile_warnings.push(crate::core::result::SearchWarning::new(
                "_system",
                format!(
                    "profile_provider_not_built: {} is in {:?} profile but no engine was constructed",
                    skip.provider_id, req.profile
                ),
            ));
        } else if skip.skip_code == Some(crate::core::provider::ProviderSkipCode::CooldownActive) {
            profile_warnings.push(crate::core::result::SearchWarning::new(
                "_system",
                format!(
                    "provider_cooldown: {} skipped due to {}",
                    skip.provider_id, skip.reason
                ),
            ));
        }
    }
    if routing_decision.degraded {
        profile_warnings.push(crate::core::result::SearchWarning::new(
            "_system",
            format!(
                "profile_degraded: {:?} profile fell back to default providers",
                req.profile
            ),
        ));
    } else if routing_decision.partial {
        profile_warnings.push(crate::core::result::SearchWarning::new(
            "_system",
            format!(
                "profile_partial: {:?} profile skipped unavailable providers",
                req.profile
            ),
        ));
    }

    let effective_providers = routing_decision.selected_providers.clone();
    let skipped_provider_ids: Vec<String> = routing_decision
        .skipped_providers
        .iter()
        .map(|s| s.provider_id.clone())
        .collect();

    let effective_max = req.effective_max_results(
        state.config.search.default_max_results,
        state.config.search.max_results_cap,
    );

    let mut req = req;
    if !local_only_path {
        req.providers = effective_providers;
    }

    if remote_denied && !local_view.is_enabled() {
        return Err(ToolError::Validation(
            "local workspace retrieval is required by the active local-only policy, but no authorized local scope is available".to_string(),
        ));
    }
    let local_inventory = local_view.inventory().await;
    let mut response = state
        .adapter
        .repo_search_with_remote_execution(
            &req,
            effective_max,
            state.config.search.max_results_cap,
            local_view.backend(),
            Some(&local_inventory),
            if local_only_path {
                crate::meta::adapter::RepoRemoteExecution::Denied
            } else {
                crate::meta::adapter::RepoRemoteExecution::Allowed
            },
        )
        .await;

    // Merge profile warnings into response warnings
    response.warnings.extend(profile_warnings);

    // Merge profile warnings into structured warnings
    for skip in &routing_decision.skipped_providers {
        if skip.skip_code == Some(crate::core::provider::ProviderSkipCode::NotBuilt) {
            response.structured_warnings.push(
                crate::core::warning::AgentWarning::new(
                    crate::core::warning::WarningCode::ProfileProviderNotBuilt,
                    format!(
                        "{} is in {:?} profile but no engine was constructed",
                        skip.provider_id, req.profile
                    ),
                )
                .with_provider_ids(vec![skip.provider_id.clone()])
                .with_severity(crate::core::warning::WarningSeverity::Warning),
            );
        } else if skip.skip_code == Some(crate::core::provider::ProviderSkipCode::CooldownActive) {
            response.structured_warnings.push(
                crate::core::warning::AgentWarning::new(
                    crate::core::warning::WarningCode::ProviderCooldown,
                    format!("{} skipped due to {}", skip.provider_id, skip.reason),
                )
                .with_provider_ids(vec![skip.provider_id.clone()])
                .with_severity(crate::core::warning::WarningSeverity::Warning),
            );
        }
    }
    if routing_decision.degraded {
        response.structured_warnings.push(
            crate::core::warning::AgentWarning::new(
                crate::core::warning::WarningCode::ProfileDegraded,
                format!("{:?} profile fell back to default providers", req.profile),
            )
            .with_severity(crate::core::warning::WarningSeverity::Warning)
            .with_recommended_action("Configure the required native providers for this profile."),
        );
    } else if routing_decision.partial {
        response.structured_warnings.push(
            crate::core::warning::AgentWarning::new(
                crate::core::warning::WarningCode::ProfilePartial,
                format!("{:?} profile skipped unavailable providers", req.profile),
            )
            .with_severity(crate::core::warning::WarningSeverity::Notice),
        );
    }

    // Populate telemetry provider selection from routing decision.
    // Use original req.profile for profile_requested/applied since
    // resolve_provider_routing clears it for explicit provider lists.
    let is_degraded = routing_decision.degraded;
    let has_partial = routing_decision.partial;
    response.telemetry.provider_selection = crate::core::repo_search::ProviderSelectionTelemetry {
        profile_requested: req.profile,
        profile_applied: req.profile,
        degraded: is_degraded,
        partial: has_partial && !is_degraded,
        skipped_providers: skipped_provider_ids,
        reason: routing_decision.reason.clone(),
    };

    // Propagate degraded/partial provider selection into uncertainty_summary
    if let Some(ref mut summary) = response.telemetry.uncertainty_summary {
        summary.degraded_provider_selection = is_degraded;
        summary.partial_provider_selection = has_partial && !is_degraded;
    }

    // Add capability enforcement telemetry
    response.telemetry.capability_enforcement = Some(
        crate::meta::provider_diagnostics::CapabilityEnforcementTelemetry::for_repo_search(
            &req,
            &req.providers,
        ),
    );

    // Add routing decision telemetry
    merge_selection_stage_attempts(&routing_decision, &mut response.retrieval_summary);
    response.telemetry.routing_decision = Some(routing_decision);

    // Supplement gap-driven next actions with recipe-based hints when
    // the adapter did not produce gap-driven actions.
    if response.next_actions.is_empty() {
        let source_ids: Vec<String> = response
            .groups
            .iter()
            .flat_map(|g| &g.results)
            .filter_map(|r| r.stable_id.clone())
            .collect();
        let has_suggested_fetches = !response.suggested_fetches.is_empty();
        response.next_actions =
            crate::meta::repo_search_next_actions(&source_ids, has_suggested_fetches);
    }

    let mut bindings = crate::core::workflow::NextActionBindings {
        query: Some(req.query.clone()),
        owner: req.owner.clone(),
        repo: req.repo.clone(),
        ..Default::default()
    };
    let cards = response
        .groups
        .iter()
        .flat_map(|group| group.results.iter())
        .cloned()
        .collect::<Vec<_>>();
    crate::core::workflow::bind_source_cards(&mut bindings, &cards);
    crate::core::workflow::bind_next_actions(&mut response.next_actions, &bindings);

    let value = serde_json::to_value(&response)
        .map_err(|e| ToolError::internal(format!("serialization error: {e}")))?;

    let detail = crate::mcp::projection::ResponseDetail::from_opt_for_profile(
        args.response_detail,
        state.config.mcp.schema_profile,
    );
    Ok(crate::mcp::projection::project_with_limits(
        "repo_search",
        value,
        detail,
        crate::mcp::projection::ProjectionLimits {
            brief_max_chars: state.config.mcp.brief_max_chars,
            excerpt_budget_chars: state.config.mcp.excerpt_budget_chars,
        },
    ))
}

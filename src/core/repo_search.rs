//! Types for the repo-oriented structured search (repo_search) tool.

use crate::core::code_metadata::CodeHost;
use crate::core::fetch::ExtractMode;
use crate::core::package::{PackageCoordinate, PackageEcosystem, PackageResolution};
use crate::core::query::{resolve_max_results, Freshness};
use crate::core::repo_query::RepoQueryHints;
use crate::core::result::SearchWarning;
use crate::core::sanitize::TrustMarkers;
use crate::core::source_card::{SourceCard, SourceKind};
use crate::core::validation::{require_char_limit, require_positive};
use crate::meta::response::ProviderFailure;
use serde::{Deserialize, Serialize};

/// Canonical resolved repository identity.
///
/// A single resolution path for repository identity across validation,
/// planning, local matching, and warnings. The identity can originate
/// from explicit request fields, slash-form `repo` normalization, or
/// query-hint parsing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedRepoIdentity {
    /// Repository owner (or namespace for GitLab nested groups).
    pub owner: String,
    /// Repository name.
    pub repo: String,
    /// How this identity was resolved.
    pub source: RepoIdentitySource,
}

/// How a repository identity was resolved from the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepoIdentitySource {
    /// Explicit `owner` + `repo` fields were both present.
    ExplicitOwnerRepo,
    /// `repo` contained `owner/name` (slash-form normalization).
    RepoSlashName,
    /// Identity parsed from query-hint syntax (e.g. `repo:owner/name`).
    QueryHint,
}

impl ResolvedRepoIdentity {
    /// Resolve a repository identity from request fields and query text.
    pub fn resolve(owner: &Option<String>, repo: &Option<String>, query: &str) -> Option<Self> {
        if let (Some(o), Some(r)) = (owner, repo) {
            if !o.trim().is_empty() && !r.trim().is_empty() {
                return Some(Self {
                    owner: o.clone(),
                    repo: r.clone(),
                    source: RepoIdentitySource::ExplicitOwnerRepo,
                });
            }
        }
        if owner.is_none() {
            if let Some(r) = repo {
                if let Some((o, name)) = r.split_once('/') {
                    if !o.trim().is_empty() && !name.trim().is_empty() {
                        return Some(Self {
                            owner: o.to_string(),
                            repo: name.to_string(),
                            source: RepoIdentitySource::RepoSlashName,
                        });
                    }
                }
            }
        }
        let hints = RepoQueryHints::parse(query);
        if let (Some(o), Some(r)) = (hints.owner, hints.repo) {
            return Some(Self {
                owner: o,
                repo: r,
                source: RepoIdentitySource::QueryHint,
            });
        }
        None
    }
}

/// Search mode for `repo_search`. Controls subquery generation and ranking.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RepoSearchMode {
    /// Default mode: general-purpose repo search with docs/source/issues/releases subqueries.
    #[default]
    Normal,
    /// Exact-error mode: optimized for compiler errors, runtime exceptions, linker errors,
    /// and opaque toolchain messages. Preserves exact phrases, extracts error codes, and
    /// generates targeted subqueries for docs, issues, and changelogs.
    ExactError,
}

impl RepoSearchMode {
    /// Parse a mode string.
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "normal" | "default" | "repo_metasearch" => Some(Self::Normal),
            "exact_error" | "exact-error" | "error" => Some(Self::ExactError),
            _ => None,
        }
    }
}

/// Named search profile that controls provider selection behavior.
///
/// Profiles are advisory: they influence which providers are selected
/// when no explicit `providers` list is given, and they emit telemetry
/// so callers can observe degradation.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SearchProfile {
    /// Default behavior: use configured default providers.
    #[default]
    Generic,
    /// Prefer native code/issues/releases providers when configured,
    /// then API/web providers, then generic HTML fallback.
    Coding,
    /// Prefer OSV and security-capable providers, then authoritative
    /// advisory domains through generic search.
    Security,
    /// Prefer diverse source discovery and broad web/API providers.
    Research,
}

impl SearchProfile {
    /// Parse a profile string, accepting common aliases.
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "generic" | "default" | "web" => Some(Self::Generic),
            "coding" | "code" | "repo" | "repository" | "project" => Some(Self::Coding),
            "security" | "vuln" | "vulnerability" | "advisory" => Some(Self::Security),
            "research" | "deep" | "thorough" => Some(Self::Research),
            _ => None,
        }
    }

    /// Stable snake-case string form.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::Coding => "coding",
            Self::Security => "security",
            Self::Research => "research",
        }
    }
}

impl std::fmt::Display for SearchProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Telemetry for provider selection in a search response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProviderSelectionTelemetry {
    /// The profile that was requested by the caller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_requested: Option<SearchProfile>,
    /// The profile that was actually applied (may differ if the
    /// requested profile was unavailable or fell back).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_applied: Option<SearchProfile>,
    /// Whether the profile fell back to generic providers.
    pub degraded: bool,
    /// Whether some providers were skipped but others remain active.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub partial: bool,
    /// Provider IDs that were skipped (e.g. not built or disabled).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped_providers: Vec<String>,
    /// Human-readable reason for the provider selection or degradation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Telemetry for a single subquery in a repo search.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoSearchSubqueryTelemetry {
    /// Label for this subquery (e.g. "docs", "source", "issues").
    pub label: String,
    /// The query text that was sent to providers.
    pub query: String,
    /// Which result group this subquery targets.
    pub intended_group: Option<String>,
    /// Required native capability for this subquery (e.g. "code_search",
    /// "issue_search", "release_search"), if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_capability: Option<String>,
    /// Provider IDs that were attempted for this subquery.
    pub providers_attempted: Vec<String>,
}

/// Telemetry for a repo search response.
#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoSearchTelemetry {
    /// Provider selection telemetry.
    pub provider_selection: ProviderSelectionTelemetry,
    /// Subqueries that were generated and dispatched.
    pub subqueries: Vec<RepoSearchSubqueryTelemetry>,
    /// Whether the request-level deadline was exceeded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deadline_exceeded: bool,
    /// Number of subqueries that were interrupted by deadline.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub subqueries_interrupted: usize,
    /// Number of subqueries that were skipped (never started).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub subqueries_skipped: usize,
    /// Aggregate uncertainty summary for the response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncertainty_summary: Option<crate::core::quality::SearchUncertaintySummary>,
    /// Capability enforcement telemetry for this request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_enforcement:
        Option<crate::meta::provider_diagnostics::CapabilityEnforcementTelemetry>,
    /// Provider routing decision for this request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing_decision: Option<crate::meta::provider_diagnostics::ProviderRoutingDecision>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Structured request for repo-oriented bundle search.
#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoSearchRequest {
    /// Free-text query. May be empty when a repository locator
    /// (owner+repo or repo:owner/name) is provided.
    pub query: String,
    /// Optional. Code host to target (github, gitlab, codeberg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<CodeHost>,
    /// Optional. Repository owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Optional. Repository name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Optional. Organization filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org: Option<String>,
    /// Optional. Path hint for source files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Optional. File hint for source files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Optional. Language filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Optional. Symbol hint for code search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Optional. Include official documentation results. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_docs: Option<bool>,
    /// Optional. Include package registry results. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_registry: Option<bool>,
    /// Optional. Include issue results. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_issues: Option<bool>,
    /// Optional. Include release results. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_releases: Option<bool>,
    /// Optional. Include example results. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_examples: Option<bool>,
    /// Optional. Include pull request results. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_pull_requests: Option<bool>,
    /// Optional. Maximum total results to return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_results: Option<usize>,
    /// Optional. Maximum results per group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_per_group: Option<usize>,
    /// Optional. Freshness hint for results.
    #[serde(default)]
    pub freshness: Freshness,
    /// Optional. Per-request timeout override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// Optional. Explicit provider ID list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<String>,
    /// Optional. Search profile for provider selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<SearchProfile>,
    /// Optional. Package ecosystem enrichment, not a search selector; pair with package. Accepts crates_io, pypi, npm, go, maven, nuget, rubygems, packagist, oci, and github_actions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem: Option<PackageEcosystem>,
    /// Optional. Package name enrichment, not a search selector; pair with ecosystem and supply a non-empty query or owner+repo selector.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Optional. Specific package version enrichment; requires ecosystem and package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Optional. Version requirement enrichment for range queries; requires ecosystem and package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_requirement: Option<String>,
    /// Optional. Package namespace enrichment (e.g. Maven group_id, OCI registry namespace); requires ecosystem and package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_namespace: Option<String>,
    /// Optional. Compare version for migration/changelog context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare_version: Option<String>,
    /// Optional. Include security advisory context (default false).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_security_context: Option<bool>,
    /// Optional. Include changelog results (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_changelog: Option<bool>,
    /// Optional. Include migration guide results (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_migration_guides: Option<bool>,
    /// Optional. Include local workspace results when local backend is enabled.
    /// When omitted, local results are included for unscoped requests only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_local: Option<bool>,
    /// Optional. Search mode. `"normal"` (default) uses standard repo-search
    /// subqueries. `"exact_error"` optimizes for compiler/runtime error messages
    /// with phrase-preserving subqueries, error-code extraction, and sensitive
    /// token redaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<RepoSearchMode>,
    /// Optional. Workflow type for coverage model selection. Overrides
    /// profile-based and mode-based defaults when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<crate::core::workflow_coverage::WorkflowKind>,
    /// Exact-error configuration propagated from server config.
    /// Populated by the MCP layer; not set by callers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact_error_config: Option<crate::core::error_query::ExactErrorConfig>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PackageFieldPrecondition {
    MissingPartner { field: &'static str },
    RequiresPair { field: &'static str },
}

impl PackageFieldPrecondition {
    pub(crate) fn repair_field(self) -> &'static str {
        match self {
            Self::MissingPartner { field } => field,
            Self::RequiresPair { .. } => "ecosystem",
        }
    }

    pub(crate) fn validate_message(self) -> String {
        match self {
            Self::MissingPartner { .. } => {
                "both 'ecosystem' and 'package' must be provided together".to_string()
            }
            Self::RequiresPair { field } => {
                format!("{field} requires both 'ecosystem' and 'package' to be set")
            }
        }
    }

    pub(crate) fn selector_absence_field(self) -> Option<&'static str> {
        match self {
            Self::MissingPartner { field } => Some(field),
            Self::RequiresPair {
                field: "package_namespace",
            } => Some("ecosystem"),
            Self::RequiresPair { .. } => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum RepoSearchValidationError {
    Message(String),
    PackageField(PackageFieldPrecondition),
}

impl RepoSearchRequest {
    /// Resolve a canonical repository identity from explicit fields or parsed query hints.
    ///
    /// Returns `Some(ResolvedRepoIdentity)` when a locator can be determined.
    /// This is the single canonical resolution path — use this instead of
    /// accessing `self.owner`/`self.repo` directly for identity-sensitive logic.
    pub fn resolved_repo_identity(&self) -> Option<ResolvedRepoIdentity> {
        ResolvedRepoIdentity::resolve(&self.owner, &self.repo, &self.query)
    }

    /// Resolve a repository locator from explicit fields or parsed query hints.
    ///
    /// Returns `Some((owner, repo))` when a locator can be determined:
    /// - explicit `owner` + `repo` fields
    /// - `repo` containing `owner/name` (split on first `/`)
    /// - `RepoQueryHints::parse(&self.query)` when hints have owner+repo
    pub fn resolved_repo_locator(&self) -> Option<(String, String)> {
        self.resolved_repo_identity().map(|id| (id.owner, id.repo))
    }

    /// Validate the request, returning an error if invalid.
    pub fn validate(&self, max_query_chars: usize) -> Result<(), String> {
        self.validate_outcome(max_query_chars)
            .map_err(|error| match error {
                RepoSearchValidationError::Message(message) => message,
                RepoSearchValidationError::PackageField(precondition) => {
                    precondition.validate_message()
                }
            })
    }

    pub(crate) fn package_field_precondition(&self) -> Option<PackageFieldPrecondition> {
        match (self.ecosystem.is_some(), self.package.is_some()) {
            (true, false) => {
                return Some(PackageFieldPrecondition::MissingPartner { field: "package" })
            }
            (false, true) => {
                return Some(PackageFieldPrecondition::MissingPartner { field: "ecosystem" })
            }
            (true, true) => return None,
            (false, false) => {}
        }
        if self.version.is_some() {
            return Some(PackageFieldPrecondition::RequiresPair { field: "version" });
        }
        if self.version_requirement.is_some() {
            return Some(PackageFieldPrecondition::RequiresPair {
                field: "version_requirement",
            });
        }
        if self.package_namespace.is_some() {
            return Some(PackageFieldPrecondition::RequiresPair {
                field: "package_namespace",
            });
        }
        None
    }

    pub(crate) fn validate_outcome(
        &self,
        max_query_chars: usize,
    ) -> Result<(), RepoSearchValidationError> {
        if self.owner.is_some() && self.repo.as_deref().is_some_and(|repo| repo.contains('/')) {
            return Err(RepoSearchValidationError::Message(
                "repo must not contain '/' when owner is provided".to_string(),
            ));
        }
        if self.query.trim().is_empty() && self.resolved_repo_locator().is_none() {
            return Err(RepoSearchValidationError::Message(
                "repo_search requires a non-empty query or a repository locator such as owner+repo or repo:owner/name"
                    .to_string(),
            ));
        }
        if self.mode == Some(RepoSearchMode::ExactError) && self.query.trim().is_empty() {
            return Err(RepoSearchValidationError::Message(
                "exact-error mode requires a non-empty error query".to_string(),
            ));
        }
        // In exact-error mode, use the configured max_error_chars cap
        let effective_max = if self.mode == Some(RepoSearchMode::ExactError) {
            let ee_config = self
                .exact_error_config
                .as_ref()
                .cloned()
                .unwrap_or_default();
            if !ee_config.enabled {
                return Err(RepoSearchValidationError::Message(
                    "exact-error mode is disabled in server configuration".to_string(),
                ));
            }
            ee_config.max_error_chars
        } else {
            max_query_chars
        };
        require_char_limit("query", &self.query, effective_max)
            .map_err(RepoSearchValidationError::Message)?;
        require_positive("max_results", self.max_results)
            .map_err(RepoSearchValidationError::Message)?;
        require_positive("max_per_group", self.max_per_group)
            .map_err(RepoSearchValidationError::Message)?;
        require_positive(
            "timeout_ms",
            self.timeout_ms.map(|value| if value == 0 { 0 } else { 1 }),
        )
        .map_err(RepoSearchValidationError::Message)?;
        if let Some(precondition) = self.package_field_precondition() {
            return Err(RepoSearchValidationError::PackageField(precondition));
        }
        if let Some(coord) = self.package_coordinate() {
            coord
                .validate()
                .map_err(RepoSearchValidationError::Message)?;
        }
        Ok(())
    }

    /// Effective max_results, defaulting to the given default.
    pub fn effective_max_results(&self, default: usize, cap: usize) -> usize {
        resolve_max_results(self.max_results, default, cap).effective
    }

    /// Merge explicit fields with parsed hints from the query string.
    /// Explicit fields always override parsed query hints.
    /// Slash-form repo identity (e.g. `repo = "owner/name"`) is normalized
    /// into separate owner/repo hints via `resolved_repo_identity`.
    pub fn resolved_hints(&self) -> RepoQueryHints {
        let mut hints = RepoQueryHints::parse(&self.query);
        // Normalize repo identity: slash-form repo is split into owner/repo,
        // and explicit owner+repo overrides any parsed identity.
        if let Some(identity) = self.resolved_repo_identity() {
            hints.owner = Some(identity.owner);
            hints.repo = Some(identity.repo);
        } else {
            // No resolved identity — preserve explicit fields as-is
            if self.owner.is_some() {
                hints.owner = self.owner.clone();
            }
            if self.repo.is_some() {
                hints.repo = self.repo.clone();
            }
        }
        // Non-identity fields: explicit fields always override parsed hints
        if self.host.is_some() {
            hints.host = self.host;
        }
        if self.org.is_some() {
            hints.org = self.org.clone();
        }
        if self.path.is_some() {
            hints.path = self.path.clone();
        }
        if self.file.is_some() {
            hints.file = self.file.clone();
        }
        if self.language.is_some() {
            hints.language = self.language.clone().map(|s| s.to_lowercase());
        }
        if self.symbol.is_some() {
            hints.symbol = self.symbol.clone();
        }
        hints
    }

    /// Whether official docs results are included (default true).
    pub fn include_docs_enabled(&self) -> bool {
        self.include_docs.unwrap_or(true)
    }

    /// Whether package registry results are included (default true).
    pub fn include_registry_enabled(&self) -> bool {
        self.include_registry.unwrap_or(true)
    }

    /// Whether issue results are included (default true).
    pub fn include_issues_enabled(&self) -> bool {
        self.include_issues.unwrap_or(true)
    }

    /// Whether release results are included (default true).
    pub fn include_releases_enabled(&self) -> bool {
        self.include_releases.unwrap_or(true)
    }

    /// Whether example results are included (default true).
    pub fn include_examples_enabled(&self) -> bool {
        self.include_examples.unwrap_or(true)
    }

    /// Whether pull request results are included (default true).
    pub fn include_pull_requests_enabled(&self) -> bool {
        self.include_pull_requests.unwrap_or(true)
    }

    /// Whether changelog results are included (default true).
    pub fn include_changelog_enabled(&self) -> bool {
        self.include_changelog.unwrap_or(true)
    }

    /// Whether migration guide results are included (default true).
    pub fn include_migration_guides_enabled(&self) -> bool {
        self.include_migration_guides.unwrap_or(true)
    }

    /// Whether security context should be included (default false).
    pub fn include_security_context_enabled(&self) -> bool {
        self.include_security_context.unwrap_or(false)
    }

    /// Whether local results should be included under the resolved repository scope.
    pub fn include_local_enabled(&self) -> bool {
        self.include_local.unwrap_or_else(|| {
            let hints = self.resolved_hints();
            hints.host.is_none()
                && hints.owner.is_none()
                && hints.repo.is_none()
                && hints.org.is_none()
        })
    }

    /// Build a PackageCoordinate from the request fields if package fields are present.
    pub fn package_coordinate(&self) -> Option<PackageCoordinate> {
        let ecosystem = self.ecosystem.clone()?;
        let name = self.package.clone()?;
        Some(PackageCoordinate {
            ecosystem,
            name,
            namespace: self.package_namespace.clone(),
            version: self.version.clone(),
            version_requirement: self.version_requirement.clone(),
        })
    }
}

/// Classification for result groups.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum RepoResultGroupKind {
    /// Official documentation (docs.rs, MDN, etc.).
    #[default]
    OfficialDocs,
    /// Package registry listing (crates.io, npm, PyPI, etc.).
    PackageRegistry,
    /// Repository root or general repository reference.
    Repository,
    /// README file.
    Readme,
    /// Example code or demo projects.
    Examples,
    /// Test files and test suites.
    Tests,
    /// Individual source files.
    SourceFiles,
    /// Issue tracker entries.
    Issues,
    /// Pull requests.
    PullRequests,
    /// Releases, tags, and security advisories.
    Releases,
    /// Migration guides and upgrade notes.
    MigrationNotes,
    /// Changelog entries.
    Changelog,
    /// Community discussions, tutorials, and forums.
    CommunityDiscussion,
    /// Unclassified results.
    Other,
}

/// A group of source cards sharing a classification.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoResultGroup {
    /// The classification kind for this group.
    pub kind: RepoResultGroupKind,
    /// Human-readable label for the group.
    pub label: String,
    /// Source cards in this group.
    pub results: Vec<SourceCard>,
    /// Whether additional results were truncated.
    pub truncated: bool,
    /// Aggregate quality summary for this group's results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_summary: Option<crate::core::quality::GroupQualitySummary>,
}

/// A suggested URL for the caller to fetch.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoSuggestedFetch {
    /// The URL to fetch.
    pub url: String,
    /// Why this URL is suggested.
    pub reason: String,
    /// Which result group this fetch belongs to.
    pub group: RepoResultGroupKind,
    /// Expected content kind (e.g. "documentation", "source").
    pub expected_kind: SourceKind,
    /// Recommended extract mode for the fetch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_extract_mode: Option<ExtractMode>,
    /// Priority (lower is higher priority).
    pub priority: u8,
    /// Optional structured repo_fetch request. When present, the
    /// caller can use `repo_fetch` with these locator fields instead
    /// of constructing a raw URL. Only populated for source-file
    /// results with code evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structured_repo_fetch: Option<super::repo_fetch::RepoFetchRequest>,
    /// Deterministic, content-derived identifier stable across runs.
    /// Format: `suggested_<16hex>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable_id: Option<String>,
    /// Deterministic source card ID linking this suggested fetch back
    /// to the source card that produced it. Matches the source card's
    /// `stable_id` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// Deterministic score for this suggestion. Higher = more relevant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i32>,
    /// Machine-readable reason code for this suggested fetch (e.g. "official_docs",
    /// "source_evidence", "nearby_test_candidate").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    /// Rank reasons explaining why this fetch was scored as it was.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rank_reasons: Vec<String>,
    /// Information gain estimate (0.0 to 1.0). Higher = more novel evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub information_gain: Option<f32>,
    /// Whether this fetch comes from a stable/pinned source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable: Option<bool>,
    /// Recommended tool for this fetch (e.g. "fetch").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_tool: Option<String>,
    /// Recommended focus query for bounded batch retrieval. Additive;
    /// derived deterministically from symbol/path hints when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_focus_query: Option<String>,
    /// Direct batch-fetch handoff for this suggestion. When present,
    /// callers can pass it as an item to `batch_fetch` without
    /// reconstructing locators from URLs or prose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch_item: Option<super::batch_fetch::BatchFetchItem>,
}

impl RepoSuggestedFetch {
    /// Build a direct batch-fetch handoff item for this suggestion.
    pub fn to_batch_item(&self) -> super::batch_fetch::BatchFetchItem {
        if let Some(item) = self.batch_item.clone() {
            return item;
        }
        if let Some(ref req) = self.structured_repo_fetch {
            let mut item = crate::core::fetch_locator::structured_repo_fetch_to_batch_item(req);
            if let crate::core::batch_fetch::BatchFetchItem::Repo { ref mut focus, .. } = item {
                *focus = self.recommended_focus_query.clone();
            }
            return item;
        }
        crate::core::fetch_locator::url_to_batch_web_item(&self.url, self.recommended_extract_mode)
    }
}

/// Response from repo_search.
#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepoSearchResponse {
    /// The original query string.
    pub query: String,
    /// Search mode used.
    pub mode: String,
    /// Resolved hints merged from explicit fields and query tokens.
    pub resolved_hints: RepoQueryHints,
    /// Human-readable summary of resolved hints.
    pub resolved_hints_summary: String,
    /// Grouped results.
    pub groups: Vec<RepoResultGroup>,
    /// Suggested URLs to fetch next.
    pub suggested_fetches: Vec<RepoSuggestedFetch>,
    /// Provider IDs that were queried.
    pub providers_queried: Vec<String>,
    /// Per-provider failures, if any.
    pub providers_failed: Vec<ProviderFailure>,
    /// Aggregated warnings.
    pub warnings: Vec<SearchWarning>,
    /// Aggregate trust markers across all results.
    pub trust_markers: TrustMarkers,
    /// Telemetry for provider selection, subqueries, and deadline status.
    pub telemetry: RepoSearchTelemetry,
    /// Optional package resolution metadata when package fields were provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_resolution: Option<PackageResolution>,
    /// Optional compact security context when include_security_context is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_context: Option<crate::core::security::CompactSecurityContext>,
    /// Optional error search context when mode is `exact_error`.
    /// Contains the parsed error parts, redactions, and generated subqueries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_context: Option<crate::core::error_query::ErrorSearchContext>,
    /// Structured warnings with stable machine-readable codes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structured_warnings: Vec<crate::core::warning::AgentWarning>,
    /// Next-action hints for chaining tool calls.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next_actions: Vec<crate::core::workflow::AgentNextAction>,
    /// Workflow coverage evaluation when a workflow model is applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow_coverage: Option<crate::core::workflow_coverage::WorkflowCoverageResult>,
    /// Retrieval status summary across providers and evidence dimensions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieval_summary: Option<crate::core::retrieval_status::ResponseRetrievalSummary>,
    /// Structured conflicts detected between directly comparable values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflict_metadata: Vec<crate::core::conflict::EvidenceConflict>,
    /// Role-based evidence summary with counts and coverage status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_role_summary: Option<crate::core::evidence_postprocess::EvidenceRoleSummary>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_rejects_empty_query() {
        let req = RepoSearchRequest {
            query: "   ".to_string(),
            ..Default::default()
        };
        assert!(req.validate(512).is_err());
    }

    #[test]
    fn validate_accepts_empty_query_with_owner_repo() {
        let req = RepoSearchRequest {
            query: String::new(),
            owner: Some("tokio-rs".to_string()),
            repo: Some("axum".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_ok());
    }

    #[test]
    fn validate_accepts_empty_query_with_repo_owner_name() {
        let req = RepoSearchRequest {
            query: String::new(),
            repo: Some("tokio-rs/axum".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_ok());
    }

    #[test]
    fn validate_accepts_empty_query_with_hint() {
        let req = RepoSearchRequest {
            query: "repo:tokio-rs/axum".to_string(),
            ..Default::default()
        };
        assert!(req.validate(512).is_ok());
    }

    #[test]
    fn validate_rejects_empty_query_without_locator() {
        let req = RepoSearchRequest {
            query: String::new(),
            ..Default::default()
        };
        assert_eq!(
            req.validate(512).unwrap_err(),
            "repo_search requires a non-empty query or a repository locator such as owner+repo or repo:owner/name"
        );
    }

    #[test]
    fn validate_rejects_exact_error_empty_query_with_locator() {
        let req = RepoSearchRequest {
            query: String::new(),
            owner: Some("tokio-rs".to_string()),
            repo: Some("axum".to_string()),
            mode: Some(RepoSearchMode::ExactError),
            ..Default::default()
        };
        let err = req.validate(512).unwrap_err();
        assert!(err.contains("exact-error mode requires a non-empty error query"));
    }

    #[test]
    fn resolved_repo_locator_explicit_fields() {
        let req = RepoSearchRequest {
            query: String::new(),
            owner: Some("tokio-rs".to_string()),
            repo: Some("axum".to_string()),
            ..Default::default()
        };
        assert_eq!(
            req.resolved_repo_locator(),
            Some(("tokio-rs".to_string(), "axum".to_string()))
        );
    }

    #[test]
    fn resolved_repo_locator_repo_owner_name() {
        let req = RepoSearchRequest {
            query: String::new(),
            repo: Some("tokio-rs/axum".to_string()),
            ..Default::default()
        };
        assert_eq!(
            req.resolved_repo_locator(),
            Some(("tokio-rs".to_string(), "axum".to_string()))
        );
    }

    #[test]
    fn resolved_repo_locator_from_query_hint() {
        let req = RepoSearchRequest {
            query: "repo:tokio-rs/axum".to_string(),
            ..Default::default()
        };
        assert_eq!(
            req.resolved_repo_locator(),
            Some(("tokio-rs".to_string(), "axum".to_string()))
        );
    }

    #[test]
    fn resolved_repo_locator_none_when_empty() {
        let req = RepoSearchRequest {
            query: "axum middleware".to_string(),
            ..Default::default()
        };
        assert!(req.resolved_repo_locator().is_none());
    }

    #[test]
    fn resolved_repo_locator_explicit_overrides_repo_owner_name() {
        let req = RepoSearchRequest {
            query: String::new(),
            owner: Some("other-owner".to_string()),
            repo: Some("other-repo".to_string()),
            ..Default::default()
        };
        assert_eq!(
            req.resolved_repo_locator(),
            Some(("other-owner".to_string(), "other-repo".to_string()))
        );
    }

    #[test]
    fn validate_rejects_oversized_query() {
        let req = RepoSearchRequest {
            query: "a".repeat(1000),
            ..Default::default()
        };
        assert_eq!(
            req.validate(512).unwrap_err(),
            "query must be <= 512 characters"
        );
    }

    #[test]
    fn validate_rejects_zero_max_results() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            max_results: Some(0),
            ..Default::default()
        };
        assert!(req.validate(512).is_err());
    }

    #[test]
    fn validate_rejects_zero_timeout_ms() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            timeout_ms: Some(0),
            ..Default::default()
        };
        let err = req.validate(512).unwrap_err();
        assert!(err.contains("timeout_ms"));
    }

    #[test]
    fn validate_rejects_slash_repo_with_explicit_owner() {
        let req = RepoSearchRequest {
            owner: Some("my-org".to_string()),
            repo: Some("tokio-rs/axum".to_string()),
            ..Default::default()
        };
        let err = req.validate(512).unwrap_err();
        assert!(err.contains("must not contain '/'"));
    }

    #[test]
    fn validate_accepts_valid_query() {
        let req = RepoSearchRequest {
            query: "axum middleware".to_string(),
            ..Default::default()
        };
        assert!(req.validate(512).is_ok());
    }

    #[test]
    fn effective_max_results_defaults() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ..Default::default()
        };
        assert_eq!(req.effective_max_results(10, 50), 10);
    }

    #[test]
    fn effective_max_results_clamps_to_cap() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            max_results: Some(100),
            ..Default::default()
        };
        assert_eq!(req.effective_max_results(10, 50), 50);
    }

    #[test]
    fn default_include_flags_all_true() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ..Default::default()
        };
        assert!(req.include_docs_enabled());
        assert!(req.include_registry_enabled());
        assert!(req.include_issues_enabled());
        assert!(req.include_releases_enabled());
        assert!(req.include_examples_enabled());
        assert!(req.include_pull_requests_enabled());
    }

    #[test]
    fn explicit_false_flags_disable_includes() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            include_docs: Some(false),
            include_registry: Some(false),
            include_issues: Some(false),
            include_releases: Some(false),
            include_examples: Some(false),
            include_pull_requests: Some(false),
            ..Default::default()
        };
        assert!(!req.include_docs_enabled());
        assert!(!req.include_registry_enabled());
        assert!(!req.include_issues_enabled());
        assert!(!req.include_releases_enabled());
        assert!(!req.include_examples_enabled());
        assert!(!req.include_pull_requests_enabled());
    }

    #[test]
    fn resolved_hints_merges_explicit_fields() {
        let req = RepoSearchRequest {
            query: "router middleware".to_string(),
            owner: Some("tokio-rs".to_string()),
            repo: Some("axum".to_string()),
            host: Some(CodeHost::Github),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.owner.as_deref(), Some("tokio-rs"));
        assert_eq!(hints.repo.as_deref(), Some("axum"));
        assert_eq!(hints.host, Some(CodeHost::Github));
        assert_eq!(hints.residual_query, "router middleware");
    }

    #[test]
    fn resolved_hints_explicit_fields_override_query() {
        let req = RepoSearchRequest {
            query: "repo:serde-rs/serde serializer".to_string(),
            owner: Some("other-owner".to_string()),
            repo: Some("other-repo".to_string()),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.owner.as_deref(), Some("other-owner"));
        assert_eq!(hints.repo.as_deref(), Some("other-repo"));
    }

    #[test]
    fn resolved_hints_lowercases_language() {
        let req = RepoSearchRequest {
            query: "middleware".to_string(),
            language: Some("Python".to_string()),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.language.as_deref(), Some("python"));
    }

    #[test]
    fn repo_result_group_kind_default() {
        assert_eq!(
            RepoResultGroupKind::default(),
            RepoResultGroupKind::OfficialDocs
        );
    }

    #[test]
    fn serde_roundtrip_request() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            host: Some(CodeHost::Github),
            owner: Some("tokio-rs".to_string()),
            ..Default::default()
        };
        let json = serde_json::to_string(&req).unwrap();
        let parsed: RepoSearchRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.query, req.query);
        assert_eq!(parsed.host, req.host);
        assert_eq!(parsed.owner, req.owner);
    }

    #[test]
    fn search_profile_parse_aliases() {
        assert_eq!(
            SearchProfile::parse("generic"),
            Some(SearchProfile::Generic)
        );
        assert_eq!(
            SearchProfile::parse("default"),
            Some(SearchProfile::Generic)
        );
        assert_eq!(SearchProfile::parse("web"), Some(SearchProfile::Generic));
        assert_eq!(SearchProfile::parse("coding"), Some(SearchProfile::Coding));
        assert_eq!(SearchProfile::parse("code"), Some(SearchProfile::Coding));
        assert_eq!(SearchProfile::parse("repo"), Some(SearchProfile::Coding));
        assert_eq!(
            SearchProfile::parse("repository"),
            Some(SearchProfile::Coding)
        );
        assert_eq!(SearchProfile::parse("project"), Some(SearchProfile::Coding));
        assert_eq!(
            SearchProfile::parse("security"),
            Some(SearchProfile::Security)
        );
        assert_eq!(SearchProfile::parse("vuln"), Some(SearchProfile::Security));
        assert_eq!(
            SearchProfile::parse("advisory"),
            Some(SearchProfile::Security)
        );
        assert_eq!(
            SearchProfile::parse("research"),
            Some(SearchProfile::Research)
        );
        assert_eq!(SearchProfile::parse("deep"), Some(SearchProfile::Research));
        assert_eq!(
            SearchProfile::parse("thorough"),
            Some(SearchProfile::Research)
        );
        assert_eq!(SearchProfile::parse("unknown"), None);
        assert_eq!(SearchProfile::parse(""), None);
    }

    #[test]
    fn search_profile_as_str() {
        assert_eq!(SearchProfile::Generic.as_str(), "generic");
        assert_eq!(SearchProfile::Coding.as_str(), "coding");
        assert_eq!(SearchProfile::Security.as_str(), "security");
        assert_eq!(SearchProfile::Research.as_str(), "research");
    }

    #[test]
    fn search_profile_display() {
        assert_eq!(SearchProfile::Generic.to_string(), "generic");
        assert_eq!(SearchProfile::Coding.to_string(), "coding");
    }

    #[test]
    fn search_profile_default_is_generic() {
        assert_eq!(SearchProfile::default(), SearchProfile::Generic);
    }

    #[test]
    fn search_profile_serde_roundtrip() {
        let profiles = vec![
            SearchProfile::Generic,
            SearchProfile::Coding,
            SearchProfile::Security,
            SearchProfile::Research,
        ];
        for p in profiles {
            let json = serde_json::to_string(&p).unwrap();
            let parsed: SearchProfile = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, p);
        }
    }

    #[test]
    fn search_profile_serde_snake_case() {
        let json = serde_json::to_string(&SearchProfile::Coding).unwrap();
        assert_eq!(json, "\"coding\"");
        let json = serde_json::to_string(&SearchProfile::Security).unwrap();
        assert_eq!(json, "\"security\"");
    }

    #[test]
    fn request_with_profile_roundtrips() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            profile: Some(SearchProfile::Coding),
            ..Default::default()
        };
        let json = serde_json::to_string(&req).unwrap();
        let parsed: RepoSearchRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.profile, Some(SearchProfile::Coding));
    }

    #[test]
    fn response_without_profile_omits_in_json() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ..Default::default()
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(!json.contains("profile"));
    }

    #[test]
    fn validate_rejects_ecosystem_without_package() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::CratesIo),
            package: None,
            ..Default::default()
        };
        assert!(req.validate(512).is_err());
    }

    #[test]
    fn validate_rejects_package_without_ecosystem() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: None,
            package: Some("axum".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_err());
    }

    #[test]
    fn validate_rejects_empty_package_name() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::CratesIo),
            package: Some("  ".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_err());
    }

    #[test]
    fn validate_accepts_valid_package_coordinate() {
        let req = RepoSearchRequest {
            query: "Router::layer middleware".to_string(),
            ecosystem: Some(PackageEcosystem::CratesIo),
            package: Some("axum".to_string()),
            version: Some("0.7.0".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_ok());
    }

    #[test]
    fn package_coordinate_returns_some_when_fields_present() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::Npm),
            package: Some("express".to_string()),
            version: Some("4.18.0".to_string()),
            ..Default::default()
        };
        let coord = req.package_coordinate().unwrap();
        assert_eq!(coord.ecosystem, PackageEcosystem::Npm);
        assert_eq!(coord.name, "express");
        assert_eq!(coord.version.as_deref(), Some("4.18.0"));
    }

    #[test]
    fn package_coordinate_returns_none_when_fields_missing() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ..Default::default()
        };
        assert!(req.package_coordinate().is_none());
    }

    #[test]
    fn include_security_context_defaults_false() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ..Default::default()
        };
        assert!(!req.include_security_context_enabled());
    }

    #[test]
    fn include_changelog_defaults_true() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ..Default::default()
        };
        assert!(req.include_changelog_enabled());
        assert!(req.include_migration_guides_enabled());
    }

    #[test]
    fn serde_roundtrip_request_with_package() {
        let req = RepoSearchRequest {
            query: "Router::layer".to_string(),
            ecosystem: Some(PackageEcosystem::CratesIo),
            package: Some("axum".to_string()),
            version: Some("0.7.0".to_string()),
            include_security_context: Some(true),
            ..Default::default()
        };
        let json = serde_json::to_string(&req).unwrap();
        let parsed: RepoSearchRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.ecosystem, Some(PackageEcosystem::CratesIo));
        assert_eq!(parsed.package.as_deref(), Some("axum"));
        assert_eq!(parsed.version.as_deref(), Some("0.7.0"));
        assert_eq!(parsed.include_security_context, Some(true));
    }

    #[test]
    fn response_with_package_resolution_includes_field() {
        use crate::core::package::{PackageCoordinate, PackageEcosystem, PackageResolution};

        let response = RepoSearchResponse {
            query: "test".to_string(),
            mode: "repo_metasearch".to_string(),
            package_resolution: Some(PackageResolution {
                coordinate: PackageCoordinate {
                    ecosystem: PackageEcosystem::CratesIo,
                    name: "axum".to_string(),
                    namespace: None,
                    version: Some("0.7.0".to_string()),
                    version_requirement: None,
                },
                registry_url: Some("https://crates.io/crates/axum".to_string()),
                verified: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("package_resolution"));
        assert!(json.contains("axum"));
        let parsed: RepoSearchResponse = serde_json::from_str(&json).unwrap();
        let pr = parsed.package_resolution.unwrap();
        assert!(pr.verified);
        assert_eq!(pr.coordinate.name, "axum");
    }

    #[test]
    fn telemetry_roundtrip() {
        let telemetry = RepoSearchTelemetry {
            provider_selection: ProviderSelectionTelemetry {
                profile_requested: Some(SearchProfile::Coding),
                profile_applied: Some(SearchProfile::Coding),
                degraded: false,
                partial: false,
                skipped_providers: vec![],
                reason: Some("using coding profile providers".to_string()),
            },
            subqueries: vec![RepoSearchSubqueryTelemetry {
                label: "docs".to_string(),
                query: "tokio-rs/axum docs".to_string(),
                intended_group: Some("official_docs".to_string()),
                required_capability: None,
                providers_attempted: vec!["duckduckgo".to_string()],
            }],
            deadline_exceeded: false,
            subqueries_interrupted: 0,
            subqueries_skipped: 0,
            uncertainty_summary: None,
            capability_enforcement: None,
            routing_decision: None,
        };
        let json = serde_json::to_string(&telemetry).unwrap();
        let parsed: RepoSearchTelemetry = serde_json::from_str(&json).unwrap();
        assert_eq!(
            parsed.provider_selection.profile_requested,
            Some(SearchProfile::Coding)
        );
        assert_eq!(parsed.subqueries.len(), 1);
        assert_eq!(parsed.subqueries[0].label, "docs");
        assert!(!parsed.deadline_exceeded);
    }

    #[test]
    fn response_with_profile_includes_telemetry() {
        let response = RepoSearchResponse {
            query: "test".to_string(),
            mode: "repo_metasearch".to_string(),
            ..Default::default()
        };
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("telemetry"));
        assert!(json.contains("provider_selection"));
    }

    #[test]
    fn resolved_hints_explicit_owner_repo() {
        let req = RepoSearchRequest {
            owner: Some("tokio-rs".to_string()),
            repo: Some("axum".to_string()),
            query: "Router::layer".to_string(),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.owner.as_deref(), Some("tokio-rs"));
        assert_eq!(hints.repo.as_deref(), Some("axum"));
    }

    #[test]
    fn resolved_hints_slash_form_repo() {
        let req = RepoSearchRequest {
            repo: Some("tokio-rs/axum".to_string()),
            query: "Router::layer".to_string(),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.owner.as_deref(), Some("tokio-rs"));
        assert_eq!(hints.repo.as_deref(), Some("axum"));
    }

    #[test]
    fn resolved_hints_query_hint_repo() {
        let req = RepoSearchRequest {
            query: "repo:tokio-rs/axum Router::layer".to_string(),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.owner.as_deref(), Some("tokio-rs"));
        assert_eq!(hints.repo.as_deref(), Some("axum"));
    }

    #[test]
    fn resolved_hints_explicit_overrides_query_hint() {
        let req = RepoSearchRequest {
            owner: Some("other-owner".to_string()),
            repo: Some("other-repo".to_string()),
            query: "repo:tokio-rs/axum Router::layer".to_string(),
            ..Default::default()
        };
        let hints = req.resolved_hints();
        assert_eq!(hints.owner.as_deref(), Some("other-owner"));
        assert_eq!(hints.repo.as_deref(), Some("other-repo"));
    }

    #[test]
    fn package_coordinate_includes_namespace() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::Maven),
            package: Some("commons-lang3".to_string()),
            package_namespace: Some("org.apache".to_string()),
            version: Some("3.12.0".to_string()),
            ..Default::default()
        };
        let coord = req.package_coordinate().unwrap();
        assert_eq!(coord.ecosystem, PackageEcosystem::Maven);
        assert_eq!(coord.name, "commons-lang3");
        assert_eq!(coord.namespace.as_deref(), Some("org.apache"));
        assert_eq!(coord.version.as_deref(), Some("3.12.0"));
    }

    #[test]
    fn package_coordinate_namespace_none_when_not_set() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::CratesIo),
            package: Some("axum".to_string()),
            ..Default::default()
        };
        let coord = req.package_coordinate().unwrap();
        assert!(coord.namespace.is_none());
    }

    #[test]
    fn validate_rejects_namespace_without_ecosystem() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            package_namespace: Some("org.apache".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_err());
    }

    #[test]
    fn validate_accepts_namespace_with_ecosystem_and_package() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::Maven),
            package: Some("commons-lang3".to_string()),
            package_namespace: Some("org.apache".to_string()),
            ..Default::default()
        };
        assert!(req.validate(512).is_ok());
    }

    #[test]
    fn serde_roundtrip_request_with_package_namespace() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::Maven),
            package: Some("commons-lang3".to_string()),
            package_namespace: Some("org.apache".to_string()),
            version: Some("3.12.0".to_string()),
            ..Default::default()
        };
        let json = serde_json::to_string(&req).unwrap();
        let parsed: RepoSearchRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.package_namespace.as_deref(), Some("org.apache"));
        assert_eq!(parsed.ecosystem, Some(PackageEcosystem::Maven));
        assert_eq!(parsed.package.as_deref(), Some("commons-lang3"));
    }

    #[test]
    fn serde_skips_none_package_namespace() {
        let req = RepoSearchRequest {
            query: "test".to_string(),
            ecosystem: Some(PackageEcosystem::CratesIo),
            package: Some("axum".to_string()),
            ..Default::default()
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(!json.contains("package_namespace"));
    }
}

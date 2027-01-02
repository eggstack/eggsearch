//! Structured repository fetch request and response types.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::core::code_evidence::SourceRole;
use crate::core::code_metadata::CodeHost;
use crate::core::document::FetchDocument;
use crate::core::sanitize::TrustMarkers;
use crate::fetch::span::{SelectedSpan, SpanConfidence, SpanSelectionKind};

pub use crate::core::repo_target::RepoTarget;

/// Deterministic metadata for a code span returned by `repo_fetch`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CodeSpanEvidence {
    /// Deterministic span ID: `span_<16hex>`.
    pub span_id: String,
    /// Detected programming language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Effective start line (1-indexed, inclusive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_start: Option<u32>,
    /// Effective end line (1-indexed, inclusive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_end: Option<u32>,
    /// Matched or enclosing symbol name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Kind of the matched symbol (if known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_kind: Option<String>,
    /// How the span was selected (from `SelectedSpan.selection_kind`).
    pub selection_kind: SpanSelectionKind,
    /// Confidence in the span selection (from `SelectedSpan.confidence`).
    pub confidence: SpanConfidence,

    /// Deterministic source card ID linking this span back to the
    /// source card that produced it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// Deterministic fetch ID linking this span to the fetch that
    /// retrieved its content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetch_id: Option<String>,
    /// File path relative to repository or workspace root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Inferred source role for the file containing this span.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_role: Option<SourceRole>,
    /// Top-level imports or use declarations from the file prefix.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<String>,
    /// Trust label for the fetched content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust: Option<FetchTrust>,
    /// Stable permalink URL (human-viewable, when commit SHA is known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permalink_url: Option<String>,
    /// Raw content URL at the commit SHA (when commit SHA is known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_permalink_url: Option<String>,
}

/// Discriminator for repository locator kinds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RepoLocatorKind {
    /// Remote repository file (GitHub, GitLab, etc.).
    #[default]
    Remote,
    /// Local workspace file.
    Workspace,
}

/// Structured locator for a repository file.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RepoLocator {
    /// Locator kind discriminator.
    pub kind: RepoLocatorKind,
    /// Code host for remote locators; absent for workspace locators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<CodeHost>,
    /// Repository owner or GitLab namespace; absent for workspace locators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Repository name for remote locators; absent for workspace locators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Branch, tag, or commit ref for remote locators; absent for workspace locators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_name: Option<String>,
    /// Full commit SHA, when known. Used for permalink construction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_sha: Option<String>,
    /// File path relative to the repository or workspace root.
    pub path: String,
    /// Workspace root directory name for workspace locators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_root: Option<String>,
}
/// Request type for the repo_fetch tool.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct RepoFetchRequest {
    /// Code host. Optional when owner/repo are unambiguous; validated against known hosts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<CodeHost>,
    /// Common repository target fields.
    #[serde(flatten)]
    pub target: RepoTarget,
    /// Per-request timeout override in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}
impl std::ops::Deref for RepoFetchRequest {
    type Target = RepoTarget;

    fn deref(&self) -> &Self::Target {
        &self.target
    }
}

/// A single line in the fetched result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RepoFetchedLine {
    /// 1-indexed line number in the original file.
    pub number: u32,
    /// Line content (without trailing newline).
    pub text: String,
}

/// Response type for the `repo_fetch` tool.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RepoFetchResponse {
    /// The resolved locator for the fetched file.
    pub locator: RepoLocator,
    /// Whether content was successfully fetched.
    pub fetched: bool,
    /// Deterministic, content-derived identifier stable across runs.
    /// Format: `fetch_<16hex>`. Derived from locator + line range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable_id: Option<String>,
    /// Deterministic source card ID linking this fetch back to the
    /// source card or suggested fetch that triggered it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// HTTP status code, if a network request was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Detected content type (e.g. `"text/plain"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Detected programming language from the extension or content type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Inferred source role for this file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_role: Option<SourceRole>,
    /// Browser-viewable URL for this file.
    pub browser_url: String,
    /// Raw content URL fetched.
    pub raw_url: String,
    /// Stable permalink URL (human-viewable, when commit SHA is known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permalink_url: Option<String>,
    /// Raw content URL at the commit SHA (when commit SHA is known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_permalink_url: Option<String>,
    /// URL actually fetched; may differ from `raw_url` after commit pinning or a test override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_url: Option<String>,
    /// Ref actually used for fetching, which may differ after a redirect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_resolved: Option<String>,
    /// Requested 1-indexed start line, or `None` when no range was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_start: Option<u32>,
    /// Requested end line (1-indexed, inclusive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_end: Option<u32>,
    /// Actual 1-indexed start line after clamping and applying context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returned_line_start: Option<u32>,
    /// Actual end line returned (1-indexed, inclusive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returned_line_end: Option<u32>,
    /// Total number of lines in the full file (when known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_lines: Option<u32>,
    /// Extracted text, or `None` for metadata-only requests and failures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Fetched lines with original line numbers, including ranged requests.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<RepoFetchedLine>,
    /// Structured document representation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<FetchDocument>,
    /// Whether the output was truncated.
    pub truncated: bool,
    /// Warning messages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// Structured warnings with stable codes and severity.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structured_warnings: Vec<crate::core::warning::AgentWarning>,
    /// Whether the fetched body is an anti-bot challenge requiring manual interaction.
    #[serde(default)]
    pub manual_interaction_required: bool,
    /// Trust label for the fetched content.
    pub trust: FetchTrust,
    /// Trust markers describing what sanitization was applied.
    pub trust_markers: TrustMarkers,
    /// Selection metadata, present when symbol, match_text, or expand_to_block was used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_span: Option<SelectedSpan>,
    /// Code-span evidence, present when the selected span has a recognized language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_span: Option<CodeSpanEvidence>,
    /// Code context, present when the fetched file is recognized as source code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_context: Option<crate::core::code_context::CodeContext>,
}

/// Trust label for fetched repository content.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FetchTrust {
    /// External untrusted content.
    #[default]
    ExternalUntrusted,
    /// Local workspace content with operator-configured provenance.
    LocalTrusted,
}

impl RepoFetchRequest {
    /// Validate the request against the server-configured `max_chars` cap.
    pub fn validate(&self, max_chars_cap: usize) -> Result<(), String> {
        if self.owner.trim().is_empty() {
            return Err("owner must not be empty".to_string());
        }
        if self.repo.trim().is_empty() {
            return Err("repo must not be empty".to_string());
        }
        // Shared path safety with batch_fetch and locator conversions.
        crate::core::fetch_locator::validate_repo_path(&self.path).map_err(|e| {
            if e.contains("..") {
                "path must not contain '..' (path traversal)".to_string()
            } else {
                e
            }
        })?;

        if let Some(host) = self.host {
            match host {
                CodeHost::Github
                | CodeHost::Gitlab
                | CodeHost::Codeberg
                | CodeHost::Gitea
                | CodeHost::Forgejo => {}
                CodeHost::Unknown => {
                    return Err("host 'unknown' is not supported for repo_fetch; \
                         use github, gitlab, codeberg, gitea, or forgejo"
                        .to_string());
                }
            }
        }

        if let (Some(start), Some(end)) = (self.line_start, self.line_end) {
            if start == 0 {
                return Err("line_start must be >= 1 (1-indexed)".to_string());
            }
            if end == 0 {
                return Err("line_end must be >= 1 (1-indexed)".to_string());
            }
            if start > end {
                return Err(format!("line_start ({start}) must be <= line_end ({end})"));
            }
        } else if let Some(start) = self.line_start {
            if start == 0 {
                return Err("line_start must be >= 1 (1-indexed)".to_string());
            }
        } else if let Some(end) = self.line_end {
            if end == 0 {
                return Err("line_end must be >= 1 (1-indexed)".to_string());
            }
        }

        if let Some(ctx) = self.context_before {
            if ctx > 500 {
                return Err("context_before must be <= 500".to_string());
            }
        }
        if let Some(ctx) = self.context_after {
            if ctx > 500 {
                return Err("context_after must be <= 500".to_string());
            }
        }

        if let Some(mbl) = self.max_block_lines {
            if mbl == 0 {
                return Err("max_block_lines must be > 0".to_string());
            }
        }

        if let Some(max) = self.max_chars {
            if max == 0 {
                return Err("max_chars must be > 0".to_string());
            }
            if max > max_chars_cap {
                return Err(format!(
                    "max_chars ({max}) exceeds server cap ({max_chars_cap})"
                ));
            }
        }

        if let Some(0) = self.timeout_ms {
            return Err("timeout_ms must be > 0".to_string());
        }

        Ok(())
    }
}

/// Use `HEAD` for GitHub, GitLab, and Codeberg; Gitea and Forgejo require `main`.
pub fn default_ref_name(host: CodeHost) -> &'static str {
    match host {
        CodeHost::Github | CodeHost::Gitlab | CodeHost::Codeberg => "HEAD",
        CodeHost::Gitea | CodeHost::Forgejo | CodeHost::Unknown => "main",
    }
}

pub(crate) fn encode_forge_url_segments(value: &str) -> String {
    let segments: Vec<String> = value
        .split('/')
        .map(|segment| urlencoding::encode(segment).into_owned())
        .collect();
    segments.join("/")
}

/// Build a browser-viewable URL for a GitHub source file.
pub fn github_browser_url(owner: &str, repo: &str, ref_name: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    format!("https://github.com/{owner}/{repo}/blob/{ref_name}/{path}")
}

/// Build a raw content URL for a GitHub source file.
pub fn github_raw_url(owner: &str, repo: &str, ref_name: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    format!("https://raw.githubusercontent.com/{owner}/{repo}/{ref_name}/{path}")
}

/// Build a browser-viewable permalink URL for a GitHub source file at a specific commit SHA.
pub fn github_permalink_url(owner: &str, repo: &str, commit_sha: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let commit_sha = encode_forge_url_segments(commit_sha);
    let path = encode_forge_url_segments(path);
    format!("https://github.com/{owner}/{repo}/blob/{commit_sha}/{path}")
}

/// Build a raw content permalink URL for a GitHub source file at a specific commit SHA.
pub fn github_raw_permalink_url(owner: &str, repo: &str, commit_sha: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let commit_sha = encode_forge_url_segments(commit_sha);
    let path = encode_forge_url_segments(path);
    format!("https://raw.githubusercontent.com/{owner}/{repo}/{commit_sha}/{path}")
}

/// Build a browser-viewable URL for a GitLab source file.
pub fn gitlab_browser_url(owner: &str, repo: &str, ref_name: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    let namespace = if owner.is_empty() {
        repo
    } else {
        format!("{owner}/{repo}")
    };
    format!("https://gitlab.com/{namespace}/-/blob/{ref_name}/{path}")
}

/// Build a raw content URL for a GitLab source file.
pub fn gitlab_raw_url(owner: &str, repo: &str, ref_name: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    let namespace = if owner.is_empty() {
        repo
    } else {
        format!("{owner}/{repo}")
    };
    format!("https://gitlab.com/{namespace}/-/raw/{ref_name}/{path}")
}

/// Build a browser-viewable URL for a Codeberg source file.
pub fn codeberg_browser_url(owner: &str, repo: &str, ref_name: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    format!("https://codeberg.org/{owner}/{repo}/src/branch/{ref_name}/{path}")
}

/// Build a raw content URL for a Codeberg source file.
pub fn codeberg_raw_url(owner: &str, repo: &str, ref_name: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    format!("https://codeberg.org/{owner}/{repo}/raw/branch/{ref_name}/{path}")
}

/// Build a browser-viewable permalink URL for a Codeberg file at a specific commit SHA.
pub fn codeberg_permalink_url(owner: &str, repo: &str, commit_sha: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let commit_sha = encode_forge_url_segments(commit_sha);
    let path = encode_forge_url_segments(path);
    format!("https://codeberg.org/{owner}/{repo}/src/commit/{commit_sha}/{path}")
}

/// Build a raw content permalink URL for a Codeberg file at a specific commit SHA.
pub fn codeberg_raw_permalink_url(owner: &str, repo: &str, commit_sha: &str, path: &str) -> String {
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let commit_sha = encode_forge_url_segments(commit_sha);
    let path = encode_forge_url_segments(path);
    format!("https://codeberg.org/{owner}/{repo}/raw/commit/{commit_sha}/{path}")
}

/// Build a browser-viewable URL for a Gitea/Forgejo file at the instance `base_url`.
pub fn gitea_browser_url(
    base_url: &str,
    owner: &str,
    repo: &str,
    ref_name: &str,
    path: &str,
) -> String {
    let base = base_url.trim_end_matches('/');
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    format!("{base}/{owner}/{repo}/src/branch/{ref_name}/{path}")
}

/// Build a raw content URL for a Gitea/Forgejo file at the instance `base_url`.
pub fn gitea_raw_url(
    base_url: &str,
    owner: &str,
    repo: &str,
    ref_name: &str,
    path: &str,
) -> String {
    let base = base_url.trim_end_matches('/');
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let ref_name = encode_forge_url_segments(ref_name);
    let path = encode_forge_url_segments(path);
    format!("{base}/{owner}/{repo}/raw/branch/{ref_name}/{path}")
}

/// Build a browser-viewable permalink URL for a Gitea/Forgejo file at a specific commit SHA.
pub fn gitea_permalink_url(
    base_url: &str,
    owner: &str,
    repo: &str,
    commit_sha: &str,
    path: &str,
) -> String {
    let base = base_url.trim_end_matches('/');
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let commit_sha = encode_forge_url_segments(commit_sha);
    let path = encode_forge_url_segments(path);
    format!("{base}/{owner}/{repo}/src/commit/{commit_sha}/{path}")
}

/// Build a raw content permalink URL for a Gitea/Forgejo file at a specific commit SHA.
pub fn gitea_raw_permalink_url(
    base_url: &str,
    owner: &str,
    repo: &str,
    commit_sha: &str,
    path: &str,
) -> String {
    let base = base_url.trim_end_matches('/');
    let owner = encode_forge_url_segments(owner);
    let repo = encode_forge_url_segments(repo);
    let commit_sha = encode_forge_url_segments(commit_sha);
    let path = encode_forge_url_segments(path);
    format!("{base}/{owner}/{repo}/raw/commit/{commit_sha}/{path}")
}

/// Apply a 1-indexed line range and context, clamped to file boundaries.
pub fn apply_line_range(
    lines: &[String],
    line_start: Option<u32>,
    line_end: Option<u32>,
    context_before: u32,
    context_after: u32,
) -> (
    Vec<RepoFetchedLine>,
    Option<u32>,
    Option<u32>,
    bool,
    Option<String>,
) {
    if lines.is_empty() {
        return (vec![], None, None, false, None);
    }

    let total = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    let start = line_start.unwrap_or(1).clamp(1, total);
    let end = line_end.unwrap_or(total).min(total);

    let mut warnings = Vec::new();

    if let Some(req_end) = line_end {
        if req_end > total {
            warnings.push(format!(
                "line_end ({req_end}) exceeds file length ({total}); \
                 clamped to {total}"
            ));
        }
    }
    if let Some(req_start) = line_start {
        if req_start > total {
            warnings.push(format!(
                "line_start ({req_start}) exceeds file length ({total}); \
                 clamped to {total}"
            ));
        }
    }

    let ctx_start = start.saturating_sub(context_before).max(1);
    let ctx_end = end.saturating_add(context_after).min(total);

    let context_truncated =
        context_before > start.saturating_sub(1) || context_after > total.saturating_sub(end);
    let truncated = line_end.is_some_and(|e| e > total)
        || line_start.is_some_and(|s| s > total)
        || context_truncated;

    let sliced: Vec<RepoFetchedLine> = (ctx_start..=ctx_end)
        .filter_map(|n| {
            let idx = (n - 1) as usize;
            lines.get(idx).map(|text| RepoFetchedLine {
                number: n,
                text: text.clone(),
            })
        })
        .collect();

    let warning = if warnings.is_empty() {
        None
    } else {
        Some(warnings.join("; "))
    };

    (sliced, Some(ctx_start), Some(ctx_end), truncated, warning)
}

/// Clamp numbered lines to a character budget, preserving line boundaries unless none fits.
pub fn clamp_lines_to_max_chars(
    lines: &[RepoFetchedLine],
    max_chars: Option<usize>,
) -> (Vec<RepoFetchedLine>, Option<String>, bool) {
    let Some(max) = max_chars else {
        let text = if lines.is_empty() {
            None
        } else {
            Some(
                lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        };
        return (lines.to_vec(), text, false);
    };

    if lines.is_empty() {
        return (vec![], None, false);
    }

    let full_text: String = lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    if full_text.chars().count() <= max {
        return (lines.to_vec(), Some(full_text), false);
    }

    let mut used = 0usize;
    let mut kept = Vec::new();
    for line in lines {
        let line_len = line.text.chars().count();
        let cost = if kept.is_empty() {
            line_len
        } else {
            line_len + 1 // +1 for '\n'
        };

        if used + cost <= max {
            used += cost;
            kept.push(line.clone());
        } else {
            // Keep line boundaries intact; later lines cannot fit once this line exceeds the budget.
            break;
        }
    }

    if kept.is_empty() {
        let first = &lines[0];
        let prefix: String = first.text.chars().take(max).collect();
        let truncated_line = RepoFetchedLine {
            number: first.number,
            text: prefix,
        };
        let text = Some(truncated_line.text.clone());
        return (vec![truncated_line], text, true);
    }

    let text = Some(
        kept.iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let truncated = kept.len() < lines.len();
    (kept, text, truncated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ref_resolves_the_host_default_branch() {
        assert_eq!(default_ref_name(CodeHost::Github), "HEAD");
        assert_eq!(default_ref_name(CodeHost::Gitlab), "HEAD");
        assert_eq!(default_ref_name(CodeHost::Codeberg), "HEAD");
        assert_eq!(default_ref_name(CodeHost::Gitea), "main");
        assert_eq!(default_ref_name(CodeHost::Forgejo), "main");
    }

    #[test]
    fn valid_github_request() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        req.validate(50000).unwrap();
    }

    #[test]
    fn empty_owner_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("owner"));
    }

    #[test]
    fn empty_repo_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("repo"));
    }

    #[test]
    fn empty_path_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("path"));
    }

    #[test]
    fn absolute_path_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "/src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("relative"));
    }

    #[test]
    fn path_traversal_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                commit_sha: None,
                path: "../etc/passwd".to_string(),
                line_start: None,
                line_end: None,
                context_before: None,
                context_after: None,
                max_chars: None,
                symbol: None,
                symbol_kind: None,
                match_text: None,
                expand_to_block: None,
                max_block_lines: None,
                prefer_local: None,
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("traversal"));
    }

    #[test]
    fn inverted_line_range_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                line_start: Some(50),
                line_end: Some(10),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("line_start"));
    }

    #[test]
    fn zero_line_start_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                line_start: Some(0),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains(">= 1"));
    }

    #[test]
    fn zero_line_end_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                line_end: Some(0),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains(">= 1"));
    }

    #[test]
    fn excessive_context_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                context_before: Some(501),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("context_before"));
    }

    #[test]
    fn max_chars_above_cap_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                max_chars: Some(60000),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("exceeds server cap"));
    }

    #[test]
    fn zero_max_chars_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                max_chars: Some(0),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("> 0"));
    }

    #[test]
    fn zero_timeout_ms_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: Some(0),
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("timeout_ms"));
    }

    #[test]
    fn embedded_path_traversal_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                commit_sha: None,
                path: "src/../etc/passwd".to_string(),
                line_start: None,
                line_end: None,
                context_before: None,
                context_after: None,
                max_chars: None,
                symbol: None,
                symbol_kind: None,
                match_text: None,
                expand_to_block: None,
                max_block_lines: None,
                prefer_local: None,
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("traversal"));
    }

    #[test]
    fn deep_path_traversal_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                commit_sha: None,
                path: "foo/../../etc/passwd".to_string(),
                line_start: None,
                line_end: None,
                context_before: None,
                context_after: None,
                max_chars: None,
                symbol: None,
                symbol_kind: None,
                match_text: None,
                expand_to_block: None,
                max_block_lines: None,
                prefer_local: None,
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("traversal"));
    }

    #[test]
    fn trailing_dotdot_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Github),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "tokio-rs".to_string(),
                repo: "axum".to_string(),
                ref_name: Some("main".to_string()),
                commit_sha: None,
                path: "src/lib.rs/..".to_string(),
                line_start: None,
                line_end: None,
                context_before: None,
                context_after: None,
                max_chars: None,
                symbol: None,
                symbol_kind: None,
                match_text: None,
                expand_to_block: None,
                max_block_lines: None,
                prefer_local: None,
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("traversal"));
    }

    #[test]
    fn unsupported_host_rejected() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Unknown),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "owner".to_string(),
                repo: "repo".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        let err = req.validate(50000).unwrap_err();
        assert!(err.contains("not supported"));
    }

    #[test]
    fn codeberg_host_accepted() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Codeberg),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "owner".to_string(),
                repo: "repo".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        req.validate(50000).unwrap();
    }

    #[test]
    fn gitea_host_accepted() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Gitea),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "owner".to_string(),
                repo: "repo".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        req.validate(50000).unwrap();
    }

    #[test]
    fn forgejo_host_accepted() {
        let req = RepoFetchRequest {
            host: Some(CodeHost::Forgejo),
            target: crate::core::repo_fetch::RepoTarget {
                owner: "owner".to_string(),
                repo: "repo".to_string(),
                ref_name: Some("main".to_string()),
                path: "src/lib.rs".to_string(),
                ..Default::default()
            },
            timeout_ms: None,
        };
        req.validate(50000).unwrap();
    }

    #[test]
    fn gitea_browser_url_requires_base_url_not_empty() {
        let url = gitea_browser_url("", "owner", "repo", "main", "src/lib.rs");
        assert!(url.starts_with('/'), "empty base produces a relative URL");
    }

    #[test]
    fn gitea_raw_url_requires_base_url_not_empty() {
        let url = gitea_raw_url("", "owner", "repo", "main", "src/lib.rs");
        assert!(url.starts_with('/'), "empty base produces a relative URL");
    }

    #[test]
    fn gitea_browser_url_with_base_url() {
        let url = gitea_browser_url(
            "https://git.example.com",
            "alice",
            "myrepo",
            "develop",
            "Cargo.toml",
        );
        assert_eq!(
            url,
            "https://git.example.com/alice/myrepo/src/branch/develop/Cargo.toml"
        );
    }

    #[test]
    fn gitea_raw_url_with_base_url() {
        let url = gitea_raw_url(
            "https://git.example.com",
            "alice",
            "myrepo",
            "develop",
            "Cargo.toml",
        );
        assert_eq!(
            url,
            "https://git.example.com/alice/myrepo/raw/branch/develop/Cargo.toml"
        );
    }

    #[test]
    fn github_browser_url_basic() {
        let url = github_browser_url("tokio-rs", "axum", "main", "src/lib.rs");
        assert_eq!(url, "https://github.com/tokio-rs/axum/blob/main/src/lib.rs");
    }

    #[test]
    fn github_raw_url_basic() {
        let url = github_raw_url("tokio-rs", "axum", "main", "src/lib.rs");
        assert_eq!(
            url,
            "https://raw.githubusercontent.com/tokio-rs/axum/main/src/lib.rs"
        );
    }

    #[test]
    fn github_urls_percent_encode_reserved_characters() {
        let raw = github_raw_url("o", "r", "main", "docs/c#.md");
        assert_eq!(
            raw,
            "https://raw.githubusercontent.com/o/r/main/docs/c%23.md"
        );
        let parsed = url::Url::parse(&raw).expect("encoded raw URL parses");
        assert!(parsed.fragment().is_none());
        assert!(parsed.query().is_none());
        assert_eq!(
            github_browser_url("o#1", "r?x", "feature/a?b", "docs/100%.md"),
            "https://github.com/o%231/r%3Fx/blob/feature/a%3Fb/docs/100%25.md"
        );
    }

    #[test]
    fn forge_url_builders_encode_segments_and_preserve_slashes() {
        assert_eq!(
            gitlab_raw_url("group/sub", "project", "main", "dir/a#b.md"),
            "https://gitlab.com/group/sub/project/-/raw/main/dir/a%23b.md"
        );
        assert_eq!(
            codeberg_browser_url("owner", "repo", "v1#rc", "docs/a?b.md"),
            "https://codeberg.org/owner/repo/src/branch/v1%23rc/docs/a%3Fb.md"
        );
        let gitea = gitea_raw_url(
            "https://git.example.com/",
            "owner",
            "repo",
            "main",
            "docs/c#.md",
        );
        assert_eq!(
            gitea,
            "https://git.example.com/owner/repo/raw/branch/main/docs/c%23.md"
        );
        let parsed = url::Url::parse(&gitea).expect("encoded gitea URL parses");
        assert!(parsed.fragment().is_none());
    }

    #[test]
    fn forge_permalink_builders_encode_segments() {
        let codeberg = codeberg_permalink_url("owner", "repo", "abc#1", "docs/a?b.md");
        assert_eq!(
            codeberg,
            "https://codeberg.org/owner/repo/src/commit/abc%231/docs/a%3Fb.md"
        );
        let raw = codeberg_raw_permalink_url("owner", "repo", "abc#1", "docs/a?b.md");
        assert_eq!(
            raw,
            "https://codeberg.org/owner/repo/raw/commit/abc%231/docs/a%3Fb.md"
        );
        let parsed = url::Url::parse(&raw).expect("encoded codeberg permalink parses");
        assert!(parsed.fragment().is_none());
        assert!(parsed.query().is_none());
        let gitea = gitea_permalink_url(
            "https://git.example.com/",
            "owner",
            "repo",
            "abc123",
            "docs/c#.md",
        );
        assert_eq!(
            gitea,
            "https://git.example.com/owner/repo/src/commit/abc123/docs/c%23.md"
        );
        let gitea_raw = gitea_raw_permalink_url(
            "https://git.example.com/",
            "owner",
            "repo",
            "abc123",
            "docs/c#.md",
        );
        assert_eq!(
            gitea_raw,
            "https://git.example.com/owner/repo/raw/commit/abc123/docs/c%23.md"
        );
    }

    #[test]
    fn github_permalink_url_with_sha() {
        let url = github_permalink_url("tokio-rs", "axum", "abc123def", "src/lib.rs");
        assert_eq!(
            url,
            "https://github.com/tokio-rs/axum/blob/abc123def/src/lib.rs"
        );
    }

    #[test]
    fn github_raw_permalink_url_with_sha() {
        let url = github_raw_permalink_url("tokio-rs", "axum", "abc123def", "src/lib.rs");
        assert_eq!(
            url,
            "https://raw.githubusercontent.com/tokio-rs/axum/abc123def/src/lib.rs"
        );
    }

    #[test]
    fn gitlab_browser_url_basic() {
        let url = gitlab_browser_url("group", "project", "main", "src/lib.rs");
        assert_eq!(
            url,
            "https://gitlab.com/group/project/-/blob/main/src/lib.rs"
        );
    }

    #[test]
    fn gitlab_raw_url_basic() {
        let url = gitlab_raw_url("group", "project", "main", "src/lib.rs");
        assert_eq!(
            url,
            "https://gitlab.com/group/project/-/raw/main/src/lib.rs"
        );
    }

    #[test]
    fn gitlab_browser_url_nested_namespace() {
        let url = gitlab_browser_url("group/sub", "project", "main", "src/lib.rs");
        assert_eq!(
            url,
            "https://gitlab.com/group/sub/project/-/blob/main/src/lib.rs"
        );
    }

    #[test]
    fn gitlab_browser_url_with_sha_is_permalink() {
        let sha = "abc123def456";
        let url = gitlab_browser_url("group", "project", sha, "src/lib.rs");
        assert_eq!(
            url,
            "https://gitlab.com/group/project/-/blob/abc123def456/src/lib.rs"
        );
        assert!(url.contains("blob"));
    }

    #[test]
    fn gitlab_raw_url_with_sha_is_raw_permalink() {
        let sha = "abc123def456";
        let url = gitlab_raw_url("group", "project", sha, "src/lib.rs");
        assert_eq!(
            url,
            "https://gitlab.com/group/project/-/raw/abc123def456/src/lib.rs"
        );
        assert!(url.contains("raw"));
    }

    #[test]
    fn gitlab_permalink_urls_are_distinct() {
        let sha = "abc123def456";
        let browser = gitlab_browser_url("g", "p", sha, "src/lib.rs");
        let raw = gitlab_raw_url("g", "p", sha, "src/lib.rs");
        assert_ne!(browser, raw);
        assert!(browser.contains("/blob/"));
        assert!(raw.contains("/raw/"));
    }

    #[test]
    fn codeberg_browser_url_basic() {
        let url = codeberg_browser_url("owner", "repo", "main", "src/lib.rs");
        assert_eq!(
            url,
            "https://codeberg.org/owner/repo/src/branch/main/src/lib.rs"
        );
    }

    #[test]
    fn codeberg_raw_url_basic() {
        let url = codeberg_raw_url("owner", "repo", "main", "src/lib.rs");
        assert_eq!(
            url,
            "https://codeberg.org/owner/repo/raw/branch/main/src/lib.rs"
        );
    }

    #[test]
    fn codeberg_browser_url_with_sha() {
        let url = codeberg_browser_url("owner", "repo", "abc123def", "src/lib.rs");
        assert_eq!(
            url,
            "https://codeberg.org/owner/repo/src/branch/abc123def/src/lib.rs"
        );
    }

    #[test]
    fn codeberg_raw_url_with_sha() {
        let url = codeberg_raw_url("owner", "repo", "abc123def", "src/lib.rs");
        assert_eq!(
            url,
            "https://codeberg.org/owner/repo/raw/branch/abc123def/src/lib.rs"
        );
    }

    #[test]
    fn gitea_browser_url_basic() {
        let url = gitea_browser_url(
            "https://git.example.com",
            "owner",
            "repo",
            "main",
            "src/lib.rs",
        );
        assert_eq!(
            url,
            "https://git.example.com/owner/repo/src/branch/main/src/lib.rs"
        );
    }

    #[test]
    fn gitea_raw_url_basic() {
        let url = gitea_raw_url(
            "https://git.example.com",
            "owner",
            "repo",
            "main",
            "src/lib.rs",
        );
        assert_eq!(
            url,
            "https://git.example.com/owner/repo/raw/branch/main/src/lib.rs"
        );
    }

    #[test]
    fn gitea_browser_url_trailing_slash_stripped() {
        let url = gitea_browser_url("https://git.example.com/", "o", "r", "main", "f.txt");
        assert_eq!(url, "https://git.example.com/o/r/src/branch/main/f.txt");
    }

    #[test]
    fn gitea_raw_url_trailing_slash_stripped() {
        let url = gitea_raw_url("https://git.example.com/", "o", "r", "main", "f.txt");
        assert_eq!(url, "https://git.example.com/o/r/raw/branch/main/f.txt");
    }

    #[test]
    fn apply_line_range_no_range_returns_all() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, _truncated, _warn) = apply_line_range(&lines, None, None, 0, 0);
        assert_eq!(sliced.len(), 5);
        assert_eq!(start, Some(1));
        assert_eq!(end, Some(5));
    }

    #[test]
    fn apply_line_range_specific_range() {
        let lines: Vec<String> = (1..=10).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, _truncated, _warn) =
            apply_line_range(&lines, Some(3), Some(5), 0, 0);
        assert_eq!(sliced.len(), 3);
        assert_eq!(start, Some(3));
        assert_eq!(end, Some(5));
        assert_eq!(sliced[0].number, 3);
        assert_eq!(sliced[2].number, 5);
    }

    #[test]
    fn apply_line_range_with_context() {
        let lines: Vec<String> = (1..=10).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, _truncated, _warn) =
            apply_line_range(&lines, Some(3), Some(5), 1, 1);
        assert_eq!(sliced.len(), 5);
        assert_eq!(start, Some(2));
        assert_eq!(end, Some(6));
    }

    #[test]
    fn apply_line_range_context_clamped() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, truncated, _warn) =
            apply_line_range(&lines, Some(1), Some(2), 10, 10);
        assert_eq!(start, Some(1));
        assert_eq!(end, Some(5));
        assert_eq!(sliced.len(), 5);
        assert!(truncated);
    }

    #[test]
    fn apply_line_range_empty_lines() {
        let lines: Vec<String> = vec![];
        let (sliced, start, end, _truncated, _warn) = apply_line_range(&lines, None, None, 0, 0);
        assert!(sliced.is_empty());
        assert_eq!(start, None);
        assert_eq!(end, None);
    }

    #[test]
    fn apply_line_range_line_end_clamped() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, _start, end, truncated, warn) =
            apply_line_range(&lines, Some(3), Some(100), 0, 0);
        assert_eq!(end, Some(5));
        assert_eq!(sliced.len(), 3);
        assert_eq!(sliced[0].number, 3);
        assert_eq!(sliced[2].number, 5);
        assert!(truncated);
        assert!(warn.is_some());
        assert!(warn.unwrap().contains("line_end (100)"));
    }

    #[test]
    fn apply_line_range_line_start_exceeds_file() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, truncated, warn) =
            apply_line_range(&lines, Some(10), Some(15), 0, 0);
        assert!(truncated);
        let w = warn.unwrap();
        assert!(w.contains("line_start (10)"));
        assert!(w.contains("line_end (15)"));
        assert_eq!(start, Some(5), "start should clamp to total");
        assert_eq!(end, Some(5), "end should clamp to total");
        assert_eq!(sliced.len(), 1, "should return only the last line");
        assert_eq!(sliced[0].number, 5);
    }

    #[test]
    fn apply_line_range_line_start_only_beyond_eof() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, truncated, warn) = apply_line_range(&lines, Some(100), None, 0, 0);
        assert_eq!(start, Some(5));
        assert_eq!(end, Some(5));
        assert_eq!(sliced.len(), 1, "should return only the last line");
        assert_eq!(sliced[0].number, 5);
        assert!(truncated);
        assert!(warn.is_some());
        assert!(warn.unwrap().contains("line_start (100)"));
    }

    #[test]
    fn apply_line_range_line_end_only_beyond_eof() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, truncated, warn) = apply_line_range(&lines, None, Some(100), 0, 0);
        assert_eq!(start, Some(1));
        assert_eq!(end, Some(5));
        assert_eq!(sliced.len(), 5);
        assert!(truncated);
        assert!(warn.is_some());
        assert!(warn.unwrap().contains("line_end (100)"));
    }

    #[test]
    fn apply_line_range_both_line_args_beyond_eof() {
        let lines: Vec<String> = (1..=5).map(|n| format!("line {n}")).collect();
        let (sliced, start, end, truncated, _warn) =
            apply_line_range(&lines, Some(50), Some(99), 0, 0);
        assert_eq!(start, Some(5), "start should clamp to total");
        assert_eq!(end, Some(5), "end should clamp to total");
        assert_eq!(
            sliced.len(),
            1,
            "should return single clamped line, not empty"
        );
        assert_eq!(sliced[0].number, 5);
        assert!(truncated);
    }

    fn make_fetched_lines(texts: &[&str]) -> Vec<RepoFetchedLine> {
        texts
            .iter()
            .enumerate()
            .map(|(i, t)| RepoFetchedLine {
                number: (i + 1) as u32,
                text: t.to_string(),
            })
            .collect()
    }

    #[test]
    fn clamp_no_budget_returns_all() {
        let lines = make_fetched_lines(&["line 1", "line 2", "line 3"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, None);
        assert_eq!(kept.len(), 3);
        assert_eq!(text.as_deref(), Some("line 1\nline 2\nline 3"));
        assert!(!truncated);
    }

    #[test]
    fn clamp_within_budget() {
        let lines = make_fetched_lines(&["hi", "ok"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, Some(100));
        assert_eq!(kept.len(), 2);
        assert!(!truncated);
        assert_eq!(text.as_deref(), Some("hi\nok"));
    }

    #[test]
    fn clamp_truncates_from_end() {
        let lines = make_fetched_lines(&["aaa", "bbb", "ccc", "ddd"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, Some(7));
        assert_eq!(kept.len(), 2);
        assert!(truncated);
        assert_eq!(kept[0].number, 1);
        assert_eq!(kept[1].number, 2);
        assert_eq!(text.as_deref(), Some("aaa\nbbb"));
    }

    #[test]
    fn clamp_empty_lines() {
        let (kept, text, truncated) = clamp_lines_to_max_chars(&[], Some(100));
        assert!(kept.is_empty());
        assert_eq!(text, None);
        assert!(!truncated);
    }

    #[test]
    fn clamp_no_line_fits_returns_prefix() {
        let lines = make_fetched_lines(&["this is a very long line"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, Some(5));
        assert_eq!(kept.len(), 1);
        assert!(truncated);
        assert_eq!(kept[0].text, "this ");
        assert_eq!(text.as_deref(), Some("this "));
    }

    #[test]
    fn clamp_preserves_line_numbers() {
        let lines = make_fetched_lines(&["a", "b", "c", "d", "e"]);
        let (kept, _, truncated) = clamp_lines_to_max_chars(&lines, Some(5));
        assert_eq!(kept.len(), 3);
        assert_eq!(kept[0].number, 1);
        assert_eq!(kept[2].number, 3);
        assert!(truncated);
    }

    #[test]
    fn clamp_single_line_within_budget() {
        let lines = make_fetched_lines(&["hello"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, Some(100));
        assert_eq!(kept.len(), 1);
        assert!(!truncated);
        assert_eq!(text.as_deref(), Some("hello"));
    }

    #[test]
    fn clamp_counts_chars_not_bytes_for_multibyte() {
        let lines = make_fetched_lines(&["ééé"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, Some(3));
        assert_eq!(kept.len(), 1);
        assert!(!truncated);
        assert_eq!(text.as_deref(), Some("ééé"));
    }

    #[test]
    fn clamp_truncates_multibyte_by_char_count() {
        let lines = make_fetched_lines(&["ééé", "éé"]);
        let (kept, text, truncated) = clamp_lines_to_max_chars(&lines, Some(5));
        assert_eq!(kept.len(), 1);
        assert!(truncated);
        assert_eq!(text.as_deref(), Some("ééé"));
    }
}

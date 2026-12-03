//! Shared locator resolution for web, repo, and local fetches.
//!
//! Consolidates host/ref/path/line/symbol resolution shared by
//! `batch_fetch`, `repo_fetch`, and suggested-fetch conversions so
//! locator semantics stay uniform without exposing one generic public
//! MCP fetch tool.

use std::path::{Component, Path};

use crate::core::code_metadata::CodeHost;
use crate::core::repo_fetch::RepoLocator;

/// Internal unified fetch locator distinguishing web, repo, and local
/// targets without collapsing public tool semantics.
#[derive(Clone, Debug)]
pub enum FetchLocator {
    /// Explicit HTTP(S) URL.
    WebUrl(String),
    /// Structured remote repository locator.
    Repo(RepoLocator),
    /// Local workspace file locator.
    Local(LocalLocator),
}

/// Local workspace file locator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalLocator {
    /// Workspace root directory name.
    pub root: String,
    /// File path relative to the workspace root.
    pub path: String,
}

/// Parsed repo host for batch items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchRepoHost {
    /// Remote code host.
    Remote(CodeHost),
    /// Local workspace host.
    Workspace,
}

pub(crate) enum FetchTarget<'a> {
    WebUrl(&'a str),
    Repo {
        host: BatchRepoHost,
        owner: &'a str,
        repo: &'a str,
        ref_name: Option<&'a str>,
        commit_sha: Option<&'a str>,
        path: &'a str,
    },
}

pub(crate) fn resolve_fetch_target(target: FetchTarget<'_>) -> Result<FetchLocator, String> {
    match target {
        FetchTarget::WebUrl(url) => Ok(FetchLocator::WebUrl(validate_web_url(url)?)),
        FetchTarget::Repo {
            host,
            owner,
            repo,
            ref_name,
            commit_sha,
            path,
        } => {
            if owner.trim().is_empty() {
                return Err("owner must not be empty".to_string());
            }
            if matches!(host, BatchRepoHost::Remote(_)) && repo.trim().is_empty() {
                return Err("repo must not be empty".to_string());
            }
            validate_repo_path(path)?;
            match host {
                BatchRepoHost::Workspace => Ok(FetchLocator::Local(LocalLocator {
                    root: owner.to_string(),
                    path: path.to_string(),
                })),
                BatchRepoHost::Remote(CodeHost::Unknown) => Err(
                    "host 'unknown' is not supported for repo_fetch; use github, gitlab, codeberg, gitea, or forgejo"
                        .to_string(),
                ),
                BatchRepoHost::Remote(host) => Ok(FetchLocator::Repo(RepoLocator {
                    kind: crate::core::repo_fetch::RepoLocatorKind::Remote,
                    host: Some(host),
                    owner: Some(owner.to_string()),
                    repo: Some(repo.to_string()),
                    ref_name: Some(
                        ref_name
                            .unwrap_or(crate::core::repo_fetch::default_ref_name(host))
                            .to_string(),
                    ),
                    commit_sha: commit_sha.map(String::from),
                    path: path.to_string(),
                    workspace_root: None,
                })),
            }
        }
    }
}

/// Validate an explicit web URL for batch fetching.
pub fn validate_web_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("url must not be empty".to_string());
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err(format!(
            "url scheme must be http or https, got: {}",
            trimmed.chars().take(20).collect::<String>()
        ));
    }
    Ok(trimmed.to_string())
}

/// Validate a repository-relative file path.
pub fn validate_repo_path(path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("path must not be empty".to_string());
    }
    let path_obj = Path::new(path);
    if path_obj
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("path must not contain '..' (path traversal)".to_string());
    }
    if path_obj.is_absolute()
        || path_obj
            .components()
            .any(|c| matches!(c, Component::RootDir | Component::Prefix(_)))
    {
        return Err(
            "path must be relative and must not be absolute (do not start with '/')".to_string(),
        );
    }
    Ok(())
}

/// Parse a batch repo host string.
pub fn parse_batch_repo_host(host: Option<&str>) -> Result<BatchRepoHost, String> {
    match host {
        None => Ok(BatchRepoHost::Remote(CodeHost::Github)),
        Some(h) => {
            let normalized = h.trim().to_ascii_lowercase();
            if normalized == "workspace" {
                return Ok(BatchRepoHost::Workspace);
            }
            match CodeHost::parse_alias(h) {
                Some(c) => Ok(BatchRepoHost::Remote(c)),
                None => Err(format!(
                    "unknown host '{normalized}'; accepted: {}, workspace",
                    CodeHost::accepted_aliases()
                )),
            }
        }
    }
}

/// Build an internal locator from batch repo item fields.
pub fn batch_repo_item_to_locator(
    host: Option<&str>,
    owner: &str,
    repo: &str,
    ref_name: Option<&str>,
    commit_sha: Option<&str>,
    path: &str,
) -> Result<FetchLocator, String> {
    if owner.trim().is_empty() {
        return Err("owner must not be empty".to_string());
    }
    validate_repo_path(path)?;
    let host = parse_batch_repo_host(host)?;
    resolve_fetch_target(FetchTarget::Repo {
        host,
        owner,
        repo,
        ref_name,
        commit_sha,
        path,
    })
}

/// Convert a code host to its canonical string form.
pub fn code_host_to_string(host: CodeHost) -> String {
    match host {
        CodeHost::Github => "github".to_string(),
        CodeHost::Gitlab => "gitlab".to_string(),
        CodeHost::Codeberg => "codeberg".to_string(),
        CodeHost::Gitea => "gitea".to_string(),
        CodeHost::Forgejo => "forgejo".to_string(),
        CodeHost::Unknown => "unknown".to_string(),
    }
}

/// Convert a structured repo fetch request to a batch repo item.
pub fn structured_repo_fetch_to_batch_item(
    req: &crate::core::repo_fetch::RepoFetchRequest,
) -> crate::core::batch_fetch::BatchFetchItem {
    use crate::core::batch_fetch::BatchFetchItem;
    let host = req.host.map(code_host_to_string);
    BatchFetchItem::Repo {
        host,
        target: req.target.clone(),
        focus: None,
        focus_max_chunks: None,
        focus_max_chars: None,
    }
}

/// Convert a URL to a batch web item.
pub fn url_to_batch_web_item(
    url: &str,
    extract_mode: Option<crate::core::fetch::ExtractMode>,
) -> crate::core::batch_fetch::BatchFetchItem {
    crate::core::batch_fetch::BatchFetchItem::Web {
        url: url.to_string(),
        extract_mode,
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
        snapshot: None,
        pdf: None,
        render: None,
        browser_profile: None,
        include_screenshot: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_url_validation() {
        assert!(validate_web_url("").is_err());
        assert!(validate_web_url("ftp://example.com").is_err());
        assert!(validate_web_url("https://example.com").is_ok());
        assert!(validate_web_url("HTTP://example.com").is_ok());
    }

    #[test]
    fn target_resolution_defaults_ref_per_host() {
        let github = resolve_fetch_target(FetchTarget::Repo {
            host: BatchRepoHost::Remote(CodeHost::Github),
            owner: "tokio-rs",
            repo: "tokio",
            ref_name: None,
            commit_sha: None,
            path: "src/lib.rs",
        })
        .unwrap();
        assert!(matches!(github, FetchLocator::Repo(locator)
            if locator.ref_name.as_deref() == Some("HEAD")));

        let gitea = resolve_fetch_target(FetchTarget::Repo {
            host: BatchRepoHost::Remote(CodeHost::Gitea),
            owner: "forgejo",
            repo: "forgejo",
            ref_name: None,
            commit_sha: None,
            path: "README.md",
        })
        .unwrap();
        assert!(matches!(gitea, FetchLocator::Repo(locator)
            if locator.ref_name.as_deref() == Some("main")));
    }

    #[test]
    fn target_resolution_preserves_typed_routes() {
        let web = resolve_fetch_target(FetchTarget::WebUrl(" https://example.com ")).unwrap();
        assert!(matches!(web, FetchLocator::WebUrl(url) if url == "https://example.com"));

        let remote = resolve_fetch_target(FetchTarget::Repo {
            host: BatchRepoHost::Remote(CodeHost::Github),
            owner: "tokio-rs",
            repo: "axum",
            ref_name: Some("v1"),
            commit_sha: Some("abc123"),
            path: "src/lib.rs",
        })
        .unwrap();
        assert!(matches!(remote, FetchLocator::Repo(locator)
            if locator.host == Some(CodeHost::Github)
                && locator.owner.as_deref() == Some("tokio-rs")
                && locator.repo.as_deref() == Some("axum")
                && locator.ref_name.as_deref() == Some("v1")
                && locator.commit_sha.as_deref() == Some("abc123")
                && locator.path == "src/lib.rs"));

        let local = resolve_fetch_target(FetchTarget::Repo {
            host: BatchRepoHost::Workspace,
            owner: "workspace-root",
            repo: "",
            ref_name: None,
            commit_sha: None,
            path: "src/main.rs",
        })
        .unwrap();
        assert!(matches!(local, FetchLocator::Local(locator)
            if locator.root == "workspace-root" && locator.path == "src/main.rs"));
    }

    #[test]
    fn target_resolution_rejects_invalid_routes() {
        assert!(resolve_fetch_target(FetchTarget::WebUrl("file:///tmp/a")).is_err());
        assert!(resolve_fetch_target(FetchTarget::Repo {
            host: BatchRepoHost::Remote(CodeHost::Github),
            owner: "owner",
            repo: "repo",
            ref_name: None,
            commit_sha: None,
            path: "../secret",
        })
        .is_err());
    }

    #[test]
    fn repo_path_validation() {
        assert!(validate_repo_path("").is_err());
        assert!(validate_repo_path("../evil").is_err());
        assert!(validate_repo_path("/absolute").is_err());
        assert!(validate_repo_path("src/lib.rs").is_ok());
    }

    #[test]
    fn batch_host_parsing() {
        assert!(matches!(
            parse_batch_repo_host(None).unwrap(),
            BatchRepoHost::Remote(_)
        ));
        assert!(matches!(
            parse_batch_repo_host(Some("workspace")).unwrap(),
            BatchRepoHost::Workspace
        ));
        assert!(parse_batch_repo_host(Some("nope")).is_err());
    }

    #[test]
    fn repo_item_to_locator() {
        let loc = batch_repo_item_to_locator(
            Some("github"),
            "tokio-rs",
            "axum",
            None,
            None,
            "src/lib.rs",
        )
        .unwrap();
        assert!(matches!(loc, FetchLocator::Repo(_)));
        let loc = batch_repo_item_to_locator(
            Some("workspace"),
            "myroot",
            "ignored",
            None,
            None,
            "src/main.rs",
        )
        .unwrap();
        assert!(matches!(loc, FetchLocator::Local(_)));

        let loc =
            batch_repo_item_to_locator(Some("workspace"), "myroot", "", None, None, "src/main.rs")
                .unwrap();
        assert!(matches!(loc, FetchLocator::Local(_)));
        assert!(batch_repo_item_to_locator(
            Some("github"),
            "tokio-rs",
            "",
            None,
            None,
            "src/lib.rs",
        )
        .is_err());
    }
}

//! Bounded local Git inventory, remote identity matching, and manifest detection.
//! See `architecture/local-workspace.md`.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::core::code_metadata::CodeHost;
use crate::core::local::LocalConfig;

const GIT_OP_TIMEOUT: Duration = Duration::from_secs(5);
const GIT_OP_STDOUT_CAP: usize = 64 * 1024;
const GIT_POINTER_READ_CAP: usize = 4 * 1024;
const GIT_CONFIG_READ_CAP: usize = 256 * 1024;

fn run_bounded(cmd: &mut Command) -> Option<(bool, Vec<u8>)> {
    crate::meta::local_inventory_cache::run_bounded_for_discovery(
        cmd,
        GIT_OP_TIMEOUT,
        GIT_OP_STDOUT_CAP,
    )
}

/// Normalized remote URL identity supporting HTTPS and SSH forms.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NormalizedRepoId {
    /// The code-hosting platform.
    pub host: CodeHost,
    /// The host domain (e.g. `github.com`, `gitlab.com`, `git.example.com`).
    pub host_domain: Option<String>,
    /// Repository owner (or namespace for GitLab nested groups).
    pub owner: String,
    /// Repository name (without `.git` suffix).
    pub repo: String,
}

impl std::fmt::Display for NormalizedRepoId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}/{}/{}",
            self.host_domain.as_deref().unwrap_or("unknown"),
            self.owner,
            self.repo
        )
    }
}

/// Dirty state of a Git working tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalDirtyState {
    /// Working tree has no uncommitted changes.
    #[default]
    Clean,
    /// Working tree has uncommitted changes (staged or unstaged).
    Dirty,
    /// Dirty state could not be determined.
    Unknown,
    /// Path is not a Git repository.
    NotGit,
}

impl std::fmt::Display for LocalDirtyState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Clean => write!(f, "clean"),
            Self::Dirty => write!(f, "dirty"),
            Self::Unknown => write!(f, "unknown"),
            Self::NotGit => write!(f, "not_git"),
        }
    }
}

/// Summary of a detected package manifest in a local repository.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalManifestSummary {
    /// The manifest file path relative to the repository root.
    pub path: String,
    /// Detected package ecosystem.
    pub ecosystem: LocalManifestEcosystem,
    /// Package name extracted from the manifest, if available.
    pub package_name: Option<String>,
}

/// Ecosystem detected from a manifest file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalManifestEcosystem {
    /// Rust workspace or crate (`Cargo.toml`).
    CratesIo,
    /// Node.js project (`package.json`).
    Npm,
    /// Python project (`pyproject.toml`, `setup.py`, `setup.cfg`).
    PyPI,
    /// Go module (`go.mod`).
    Go,
    /// Java/Kotlin with Maven (`pom.xml`).
    Maven,
    /// Java/Kotlin with Gradle (`build.gradle`, `build.gradle.kts`, `settings.gradle`).
    Gradle,
    /// .NET solution or project (`.sln`, `.csproj`).
    Dotnet,
    /// Unrecognized manifest.
    Other,
}

impl std::fmt::Display for LocalManifestEcosystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CratesIo => write!(f, "crates_io"),
            Self::Npm => write!(f, "npm"),
            Self::PyPI => write!(f, "pypi"),
            Self::Go => write!(f, "go"),
            Self::Maven => write!(f, "maven"),
            Self::Gradle => write!(f, "gradle"),
            Self::Dotnet => write!(f, "dotnet"),
            Self::Other => write!(f, "other"),
        }
    }
}

/// Identity and state of a local Git repository checkout.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalRepoIdentity {
    /// Root directory name of the checkout (e.g. `axum`).
    pub root_name: String,
    /// Canonical path to the repository root.
    pub root_path: PathBuf,
    /// Worktree path (may differ from root_path in worktree setups).
    pub worktree_path: PathBuf,
    /// All configured remote URLs, normalized.
    pub remotes: Vec<NormalizedRepoId>,
    /// Whether the checkout matches a recognized code host.
    pub matched_host: Option<CodeHost>,
    /// Matched owner (from remote URL).
    pub matched_owner: Option<String>,
    /// Matched repo name (from remote URL).
    pub matched_repo: Option<String>,
    /// Current branch name, if determinable.
    pub current_branch: Option<String>,
    /// Current commit SHA, if determinable.
    pub current_commit: Option<String>,
    /// Working tree dirty state.
    pub dirty_state: LocalDirtyState,
    /// Detected package manifests.
    pub manifests: Vec<LocalManifestSummary>,
    /// Stable identifier derived from canonical root + remote URLs + HEAD commit.
    pub workspace_id: String,
    /// Number of untracked files (from `git status --porcelain`), capped at 999.
    /// `None` if not a git repo.
    pub untracked_count: Option<u32>,
    /// Number of ignored files (from `git status --porcelain --ignored`), capped at 999.
    /// `None` if not a git repo.
    pub ignored_count: Option<u32>,
}

impl LocalRepoIdentity {
    /// Whether this identity matches the given (host, owner, repo) tuple.
    pub fn matches(&self, host: Option<&CodeHost>, owner: &str, repo: &str) -> bool {
        let owner_eq = self
            .matched_owner
            .as_deref()
            .is_some_and(|o| o.eq_ignore_ascii_case(owner));
        let repo_eq = self
            .matched_repo
            .as_deref()
            .is_some_and(|r| r.eq_ignore_ascii_case(repo));
        if !owner_eq || !repo_eq {
            return false;
        }
        match host {
            Some(h) => self.matched_host.as_ref() == Some(h),
            None => true,
        }
    }
}

/// Compute a stable workspace identifier from the canonical root path,
/// remote URLs, and HEAD commit.
pub fn compute_workspace_id(
    root: &Path,
    remotes: &[NormalizedRepoId],
    head_commit: Option<&str>,
) -> String {
    use crate::core::identity::{write_entity_prefix, write_str, FnvHasher};
    let mut hasher = FnvHasher::new();
    write_entity_prefix(&mut hasher, "workspace");
    write_str(&mut hasher, &root.display().to_string());
    for r in remotes {
        write_str(&mut hasher, &r.to_string());
    }
    write_str(&mut hasher, head_commit.unwrap_or(""));
    format!("ws_{:016x}", hasher.finish())
}

/// Parse a supported HTTPS, SSH, scp-style SSH, or Git remote URL.
pub fn normalize_remote_url(url: &str) -> Option<NormalizedRepoId> {
    let url = url.trim();

    if let Some(repo_id) = parse_url_form(url) {
        return Some(repo_id);
    }

    if let Some(repo_id) = parse_scp_form(url) {
        return Some(repo_id);
    }

    None
}

fn parse_url_form(url: &str) -> Option<NormalizedRepoId> {
    let parsed = url::Url::parse(url).ok()?;
    let scheme = parsed.scheme();
    if !["https", "http", "ssh", "git"].contains(&scheme) {
        return None;
    }

    let host_domain = parsed.host_str()?.to_string();
    let host = classify_host(&host_domain);

    let path = parsed.path().trim_start_matches('/');
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);

    let segments: Vec<&str> = path.split('/').collect();
    if segments.len() < 2 {
        return None;
    }

    let owner = segments[..segments.len() - 1].join("/");
    let repo = segments[segments.len() - 1].to_string();

    Some(NormalizedRepoId {
        host,
        host_domain: Some(host_domain),
        owner,
        repo,
    })
}

fn parse_scp_form(url: &str) -> Option<NormalizedRepoId> {
    if url.contains("://") {
        return None;
    }

    let rest = url.rsplit_once('@').map_or(url, |(_, after_at)| after_at);

    let (host_part, path_part) = rest.split_once(':')?;
    if host_part.is_empty() || path_part.is_empty() {
        return None;
    }

    let host_domain = host_part.to_string();
    let host = classify_host(&host_domain);

    let path_part = path_part.trim_start_matches('/');
    let path_part = path_part.strip_suffix(".git").unwrap_or(path_part);

    let segments: Vec<&str> = path_part.split('/').collect();
    if segments.len() < 2 {
        return None;
    }

    let owner = segments[..segments.len() - 1].join("/");
    let repo = segments[segments.len() - 1].to_string();

    Some(NormalizedRepoId {
        host,
        host_domain: Some(host_domain),
        owner,
        repo,
    })
}

/// Classify a host domain into a `CodeHost` variant.
pub fn classify_host(domain: &str) -> CodeHost {
    let domain = domain.trim_start_matches("www.").to_lowercase();
    match domain.as_str() {
        "github.com" => CodeHost::Github,
        "gitlab.com" => CodeHost::Gitlab,
        "codeberg.org" => CodeHost::Codeberg,
        _ => {
            if domain.contains("gitlab") {
                CodeHost::Gitlab
            } else if domain.contains("gitea") || domain.contains("forgejo") {
                CodeHost::Gitea
            } else {
                CodeHost::Unknown
            }
        }
    }
}

/// Detect a repository or worktree by the presence of `.git`.
pub fn detect_git_worktree(path: &Path) -> bool {
    let git_path = path.join(".git");
    git_path.exists()
}

fn is_regular_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .ok()
        .is_some_and(|metadata| metadata.file_type().is_file())
}

fn read_bounded_git_file(path: &Path, max_bytes: usize) -> Option<String> {
    use std::io::Read;

    let metadata = std::fs::symlink_metadata(path).ok()?;
    if !metadata.file_type().is_file() || metadata.len() > max_bytes as u64 {
        return None;
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(path).ok()?;
    let mut content = String::new();
    file.take(max_bytes as u64 + 1)
        .read_to_string(&mut content)
        .ok()?;
    (content.len() <= max_bytes).then_some(content)
}

fn resolve_git_config_path(repo_root: &Path) -> Option<PathBuf> {
    let git_path = repo_root.join(".git");
    let git_dir = resolve_git_dir(repo_root)?;
    let git_dir = git_dir.canonicalize().unwrap_or(git_dir);
    let git_config_path = git_dir.join("config");

    if git_path.is_dir() {
        return Some(git_config_path);
    }

    if std::fs::symlink_metadata(&git_path)
        .ok()
        .is_some_and(|metadata| metadata.file_type().is_file())
    {
        if is_regular_file(&git_config_path) {
            return Some(git_config_path);
        }
        if let Some(commondir) =
            read_bounded_git_file(&git_dir.join("commondir"), GIT_POINTER_READ_CAP)
        {
            let commondir = commondir.trim();
            if !commondir.is_empty() && !commondir.contains('\0') {
                let common_path = Path::new(commondir);
                let common_path = if common_path.is_absolute() {
                    common_path.to_path_buf()
                } else {
                    git_dir.join(common_path)
                };
                if let Ok(common_dir) = common_path.canonicalize() {
                    let common_config_path = common_dir.join("config");
                    if is_regular_file(&common_config_path) {
                        return Some(common_config_path);
                    }
                }
            }
        }
    }

    Some(git_config_path)
}

/// Resolve the Git directory from a repository or worktree/submodule gitfile.
pub(crate) fn resolve_git_dir(repo_root: &Path) -> Option<PathBuf> {
    let git_path = repo_root.join(".git");
    if !git_path.exists() {
        return None;
    }
    if git_path.is_dir() {
        return Some(git_path);
    }
    let content = read_bounded_git_file(&git_path, GIT_POINTER_READ_CAP)?;
    let gitdir_line = content.lines().find(|l| l.starts_with("gitdir:"))?;
    let git_dir_str = gitdir_line.strip_prefix("gitdir:")?.trim();
    let resolved = if Path::new(git_dir_str).is_absolute() {
        PathBuf::from(git_dir_str)
    } else {
        repo_root.join(git_dir_str)
    };
    resolved.canonicalize().ok().or(Some(resolved))
}

/// Read normalized remotes directly from Git config, including worktree/submodule gitfiles.
pub fn read_remotes_from_config(repo_root: &Path) -> Vec<(String, NormalizedRepoId)> {
    let config_path = match resolve_git_config_path(repo_root) {
        Some(path) => path,
        None => return Vec::new(),
    };
    let content = match read_bounded_git_file(&config_path, GIT_CONFIG_READ_CAP) {
        Some(content) => content,
        None => return Vec::new(),
    };

    let mut remotes = Vec::new();
    let mut current_remote: Option<String> = None;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("[remote") {
            if let Some(name_start) = trimmed.find('"') {
                if let Some(name_end) = trimmed[name_start + 1..].find('"') {
                    let name = &trimmed[name_start + 1..name_start + 1 + name_end];
                    current_remote = Some(name.to_string());
                }
            }
            continue;
        }

        if let Some(remote) = &current_remote {
            if let Some(url_value) = trimmed.strip_prefix("url") {
                let url_value = url_value.trim();
                if let Some(url_value) = url_value.strip_prefix('=') {
                    let url_value = url_value.trim();
                    if let Some(normalized) = normalize_remote_url(url_value) {
                        remotes.push((remote.clone(), normalized));
                    }
                }
            }
        }

        if trimmed.starts_with('[') && !trimmed.starts_with("[remote") {
            current_remote = None;
        }
    }

    remotes
}

/// Read the symbolic HEAD branch, resolving worktree and submodule gitfiles.
pub fn read_head_branch(repo_root: &Path) -> Option<String> {
    let git_dir = resolve_git_dir(repo_root)?;
    let head_path = git_dir.join("HEAD");
    let content = std::fs::read_to_string(&head_path).ok()?;
    let content = content.trim();
    content
        .strip_prefix("ref: refs/heads/")
        .map(|s| s.to_string())
}

/// Read HEAD's commit SHA from a detached ref, loose ref, or packed refs.
pub fn read_head_commit(repo_root: &Path) -> Option<String> {
    let git_dir = resolve_git_dir(repo_root)?;
    let head_path = git_dir.join("HEAD");
    let content = std::fs::read_to_string(&head_path).ok()?;
    let content = content.trim().to_string();

    // Detached HEAD: the content is a SHA
    if !content.starts_with("ref: ") {
        // Validate it looks like a SHA (hex chars, 7-40 chars)
        let sha = content;
        if sha.len() >= 7 && sha.len() <= 40 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(sha);
        }
        return None;
    }

    // Symbolic ref: resolve through packed-refs
    let ref_path = content.strip_prefix("ref: ")?;
    let full_ref_path = git_dir.join(ref_path);

    // Try loose ref first
    if let Ok(sha) = std::fs::read_to_string(&full_ref_path) {
        let sha = sha.trim().to_string();
        if !sha.is_empty() {
            return Some(sha);
        }
    }

    // Try packed-refs
    let packed_path = git_dir.join("packed-refs");
    if let Ok(packed) = std::fs::read_to_string(&packed_path) {
        for line in packed.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((sha, ref_name)) = line.split_once(' ') {
                if ref_name == ref_path {
                    return Some(sha.to_string());
                }
            }
        }
    }

    None
}

/// Detect dirty state with bounded `git status`; command failure yields `Unknown`.
pub fn detect_dirty_state(repo_root: &Path) -> LocalDirtyState {
    let result = run_bounded(
        Command::new("git")
            .arg("-C")
            .arg(repo_root)
            .arg("status")
            .arg("--porcelain"),
    );
    match result {
        Some((true, stdout)) => {
            if stdout.is_empty() || std::str::from_utf8(&stdout).is_ok_and(|s| s.trim().is_empty())
            {
                LocalDirtyState::Clean
            } else {
                LocalDirtyState::Dirty
            }
        }
        _ => LocalDirtyState::Unknown,
    }
}

/// Count untracked and ignored entries, capped at 999; unavailable counts are `None`.
fn count_untracked_ignored(repo_root: &Path) -> (Option<u32>, Option<u32>) {
    let result = run_bounded(
        Command::new("git")
            .arg("-C")
            .arg(repo_root)
            .arg("status")
            .arg("--porcelain")
            .arg("--ignored"),
    );
    match result {
        Some((true, stdout)) => {
            let text = std::str::from_utf8(&stdout).unwrap_or("");
            let mut untracked = 0u32;
            let mut ignored = 0u32;
            for line in text.lines() {
                if line.starts_with("??") {
                    untracked = untracked.saturating_add(1).min(999);
                } else if line.starts_with("!!") {
                    ignored = ignored.saturating_add(1).min(999);
                }
            }
            (Some(untracked), Some(ignored))
        }
        _ => (None, None),
    }
}

/// Identify known root-level manifest files without parsing their contents.
pub fn detect_manifests(repo_root: &Path) -> Vec<LocalManifestSummary> {
    let mut manifests = Vec::new();

    let manifest_checks: &[(&str, LocalManifestEcosystem)] = &[
        ("Cargo.toml", LocalManifestEcosystem::CratesIo),
        ("package.json", LocalManifestEcosystem::Npm),
        ("pyproject.toml", LocalManifestEcosystem::PyPI),
        ("setup.py", LocalManifestEcosystem::PyPI),
        ("setup.cfg", LocalManifestEcosystem::PyPI),
        ("go.mod", LocalManifestEcosystem::Go),
        ("pom.xml", LocalManifestEcosystem::Maven),
        ("build.gradle", LocalManifestEcosystem::Gradle),
        ("build.gradle.kts", LocalManifestEcosystem::Gradle),
        ("settings.gradle", LocalManifestEcosystem::Gradle),
        ("settings.gradle.kts", LocalManifestEcosystem::Gradle),
    ];

    for &(filename, ecosystem) in manifest_checks {
        if repo_root.join(filename).exists() {
            manifests.push(LocalManifestSummary {
                path: filename.to_string(),
                ecosystem,
                package_name: None,
            });
        }
    }

    if let Ok(entries) = std::fs::read_dir(repo_root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".sln") || name.ends_with(".csproj") {
                manifests.push(LocalManifestSummary {
                    path: name,
                    ecosystem: LocalManifestEcosystem::Dotnet,
                    package_name: None,
                });
            }
        }
    }

    manifests
}

/// Discover Git repositories under configured roots up to `max_depth`.
pub fn discover_local_repos(config: &LocalConfig, max_depth: usize) -> Vec<LocalRepoIdentity> {
    if !config.enabled || config.roots.is_empty() {
        return Vec::new();
    }

    let mut repos = Vec::new();
    let mut visited_dirs = HashSet::new();

    for root in &config.roots {
        let canonical = match root.canonicalize() {
            Ok(p) => p,
            Err(_) => continue,
        };
        if !canonical.is_dir() {
            continue;
        }
        discover_in_dir(
            &canonical,
            0,
            max_depth,
            config,
            &mut repos,
            &mut visited_dirs,
        );
    }

    repos
}

fn discover_in_dir(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    config: &LocalConfig,
    repos: &mut Vec<LocalRepoIdentity>,
    visited_dirs: &mut HashSet<PathBuf>,
) {
    if depth > max_depth {
        return;
    }

    if detect_git_worktree(dir) {
        if let Some(identity) = build_repo_identity(dir) {
            repos.push(identity);
        }
        return;
    }

    if let Ok(canonical) = dir.canonicalize() {
        if !visited_dirs.insert(canonical) {
            return;
        }
    }

    let read_dir = match std::fs::read_dir(dir) {
        Ok(d) => d,
        Err(_) => return,
    };

    for entry in read_dir.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if !config.include_hidden && name_str.starts_with('.') {
            continue;
        }
        if crate::core::local::SKIP_DIRS.contains(&name_str.as_ref()) {
            continue;
        }

        let path = entry.path();

        if !config.follow_symlinks {
            match entry.file_type() {
                Ok(ft) if ft.is_symlink() => continue,
                Err(_) => continue,
                _ => {}
            }
        }

        if path.is_dir() {
            if config.respect_gitignore && is_gitignored(&path) {
                continue;
            }
            discover_in_dir(&path, depth + 1, max_depth, config, repos, visited_dirs);
        }
    }
}

/// Check if a path is ignored by Git using `git check-ignore`.
fn is_gitignored(path: &Path) -> bool {
    let result = run_bounded(Command::new("git").arg("check-ignore").arg("-q").arg(path));
    matches!(result, Some((true, _)))
}

/// Build a `LocalRepoIdentity` from a Git repository root.
fn build_repo_identity(repo_root: &Path) -> Option<LocalRepoIdentity> {
    let root_name = repo_root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let remotes_data = read_remotes_from_config(repo_root);

    // Prefer `origin` when selecting the repository identity.
    let (matched_host, matched_owner, matched_repo) = remotes_data
        .iter()
        .find(|(name, _)| name == "origin")
        .or_else(|| remotes_data.first())
        .map(|(_, id)| (Some(id.host), Some(id.owner.clone()), Some(id.repo.clone())))
        .unwrap_or((None, None, None));

    let remotes: Vec<NormalizedRepoId> = remotes_data.into_iter().map(|(_, id)| id).collect();

    let current_branch = read_head_branch(repo_root);
    let current_commit = read_head_commit(repo_root);
    let dirty_state = detect_dirty_state(repo_root);
    let manifests = detect_manifests(repo_root);

    let (untracked_count, ignored_count) = count_untracked_ignored(repo_root);

    let workspace_id = compute_workspace_id(repo_root, &remotes, current_commit.as_deref());

    Some(LocalRepoIdentity {
        root_name,
        root_path: repo_root.to_path_buf(),
        worktree_path: repo_root.to_path_buf(),
        remotes,
        matched_host,
        matched_owner,
        matched_repo,
        current_branch,
        current_commit,
        dirty_state,
        manifests,
        workspace_id,
        untracked_count,
        ignored_count,
    })
}

/// Match a repository locator case-insensitively on owner and repo.
pub fn match_local_repo<'a>(
    identities: &'a [LocalRepoIdentity],
    host: Option<&CodeHost>,
    owner: &str,
    repo: &str,
) -> Option<&'a LocalRepoIdentity> {
    identities.iter().find(|id| id.matches(host, owner, repo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_https_github() {
        let id = normalize_remote_url("https://github.com/tokio-rs/axum.git").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.host_domain.as_deref(), Some("github.com"));
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_https_github_no_dot_git() {
        let id = normalize_remote_url("https://github.com/tokio-rs/axum").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_scp_github() {
        let id = normalize_remote_url("git@github.com:tokio-rs/axum.git").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_scp_github_no_dot_git() {
        let id = normalize_remote_url("git@github.com:tokio-rs/axum").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_scp_form_without_user() {
        let id = normalize_remote_url("github.com:tokio-rs/axum").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_ssh_url() {
        let id = normalize_remote_url("ssh://git@github.com/tokio-rs/axum.git").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_git_protocol() {
        let id = normalize_remote_url("git://github.com/tokio-rs/axum.git").unwrap();
        assert_eq!(id.host, CodeHost::Github);
        assert_eq!(id.owner, "tokio-rs");
        assert_eq!(id.repo, "axum");
    }

    #[test]
    fn normalize_gitlab() {
        let id = normalize_remote_url("https://gitlab.com/group/subgroup/project.git").unwrap();
        assert_eq!(id.host, CodeHost::Gitlab);
        assert_eq!(id.owner, "group/subgroup");
        assert_eq!(id.repo, "project");
    }

    #[test]
    fn normalize_gitlab_scp() {
        let id = normalize_remote_url("git@gitlab.com:group/subgroup/project.git").unwrap();
        assert_eq!(id.host, CodeHost::Gitlab);
        assert_eq!(id.owner, "group/subgroup");
        assert_eq!(id.repo, "project");
    }

    #[test]
    fn normalize_self_hosted_gitlab() {
        let id = normalize_remote_url("https://gitlab.example.com/team/project.git").unwrap();
        assert_eq!(id.host, CodeHost::Gitlab);
        assert_eq!(id.host_domain.as_deref(), Some("gitlab.example.com"));
        assert_eq!(id.owner, "team");
        assert_eq!(id.repo, "project");
    }

    #[test]
    fn normalize_codeberg() {
        let id = normalize_remote_url("https://codeberg.org/owner/repo.git").unwrap();
        assert_eq!(id.host, CodeHost::Codeberg);
        assert_eq!(id.owner, "owner");
        assert_eq!(id.repo, "repo");
    }

    #[test]
    fn normalize_unknown_host() {
        let id = normalize_remote_url("https://example.com/team/project.git").unwrap();
        assert_eq!(id.host, CodeHost::Unknown);
        assert_eq!(id.owner, "team");
        assert_eq!(id.repo, "project");
    }

    #[test]
    fn normalize_invalid_url() {
        assert!(normalize_remote_url("not a url").is_none());
    }

    #[test]
    fn normalize_too_few_segments() {
        assert!(normalize_remote_url("https://github.com/onlyowner").is_none());
    }

    #[test]
    fn classify_host_known() {
        assert_eq!(classify_host("github.com"), CodeHost::Github);
        assert_eq!(classify_host("gitlab.com"), CodeHost::Gitlab);
        assert_eq!(classify_host("codeberg.org"), CodeHost::Codeberg);
    }

    #[test]
    fn classify_host_gitlab_self_hosted() {
        assert_eq!(classify_host("gitlab.internal.co"), CodeHost::Gitlab);
    }

    #[test]
    fn classify_host_gitea_self_hosted() {
        assert_eq!(classify_host("gitea.example.com"), CodeHost::Gitea);
    }

    #[test]
    fn classify_host_forgejo() {
        assert_eq!(classify_host("forgejo.example.com"), CodeHost::Gitea);
    }

    #[test]
    fn classify_host_unknown() {
        assert_eq!(classify_host("example.com"), CodeHost::Unknown);
    }

    #[test]
    fn detect_git_worktree_with_git_dir() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        assert!(detect_git_worktree(dir.path()));
    }

    #[test]
    fn detect_git_worktree_without_git_dir() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!detect_git_worktree(dir.path()));
    }

    #[test]
    fn bounded_command_drains_stderr_without_deadlocking() {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(
            "i=0; while [ $i -lt 10000 ]; do printf 'stderr_line_%d\\n' $i >&2; i=$((i+1)); done",
        );
        let result = run_bounded(&mut cmd);
        assert!(result.is_some());
    }

    #[test]
    fn detect_git_worktree_with_gitfile() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".git"), "gitdir: ../.git/modules/foo\n").unwrap();
        assert!(detect_git_worktree(dir.path()));
    }

    #[test]
    fn read_head_branch_detached() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        std::fs::write(dir.path().join(".git").join("HEAD"), "abc123def456789\n").unwrap();
        assert_eq!(read_head_branch(dir.path()), None);
    }

    #[test]
    fn read_head_branch_symbolic() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        std::fs::write(
            dir.path().join(".git").join("HEAD"),
            "ref: refs/heads/main\n",
        )
        .unwrap();
        assert_eq!(read_head_branch(dir.path()).as_deref(), Some("main"));
    }

    #[test]
    fn read_head_commit_detached() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        std::fs::write(
            dir.path().join(".git").join("HEAD"),
            "abc123def456789012345678901234567890abcd\n",
        )
        .unwrap();
        let commit = read_head_commit(dir.path()).unwrap();
        assert_eq!(commit.len(), 40);
        assert!(commit.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn read_head_commit_symbolic_loose_ref() {
        let dir = tempfile::tempdir().unwrap();
        let git_dir = dir.path().join(".git");
        std::fs::create_dir_all(git_dir.join("refs").join("heads")).unwrap();
        std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(
            git_dir.join("refs").join("heads").join("main"),
            "abc123def456789012345678901234567890abcd\n",
        )
        .unwrap();
        let commit = read_head_commit(dir.path()).unwrap();
        assert_eq!(commit, "abc123def456789012345678901234567890abcd");
    }

    #[test]
    fn dirty_state_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(dir.path())
            .output()
            .ok();
        assert_eq!(detect_dirty_state(dir.path()), LocalDirtyState::Clean);
    }

    #[test]
    fn dirty_state_dirty() {
        let dir = tempfile::tempdir().unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(dir.path())
            .output()
            .ok();
        std::fs::write(dir.path().join("new_file.txt"), "hello").unwrap();
        assert_eq!(detect_dirty_state(dir.path()), LocalDirtyState::Dirty);
    }

    #[test]
    fn dirty_state_non_git() {
        let dir = tempfile::tempdir().unwrap();
        let state = detect_dirty_state(dir.path());
        assert_eq!(state, LocalDirtyState::Unknown);
    }

    #[test]
    fn detect_manifests_empty() {
        let dir = tempfile::tempdir().unwrap();
        let manifests = detect_manifests(dir.path());
        assert!(manifests.is_empty());
    }

    #[test]
    fn detect_manifests_cargo() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();
        let manifests = detect_manifests(dir.path());
        assert_eq!(manifests.len(), 1);
        assert_eq!(manifests[0].ecosystem, LocalManifestEcosystem::CratesIo);
    }

    #[test]
    fn detect_manifests_multiple() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "").unwrap();
        std::fs::write(dir.path().join("package.json"), "{}").unwrap();
        let manifests = detect_manifests(dir.path());
        assert!(manifests.len() >= 2);
    }

    #[test]
    fn identity_matches_case_insensitive() {
        let id = LocalRepoIdentity {
            root_name: "axum".to_string(),
            root_path: PathBuf::from("/tmp/axum"),
            worktree_path: PathBuf::from("/tmp/axum"),
            remotes: vec![],
            matched_host: Some(CodeHost::Github),
            matched_owner: Some("tokio-rs".to_string()),
            matched_repo: Some("axum".to_string()),
            current_branch: Some("main".to_string()),
            current_commit: None,
            dirty_state: LocalDirtyState::Clean,
            manifests: vec![],
            workspace_id: "ws_test".to_string(),
            untracked_count: None,
            ignored_count: None,
        };
        assert!(id.matches(Some(&CodeHost::Github), "tokio-rs", "axum"));
        assert!(id.matches(Some(&CodeHost::Github), "Tokio-Rs", "Axum"));
        assert!(id.matches(None, "tokio-rs", "axum"));
        assert!(!id.matches(Some(&CodeHost::Gitlab), "tokio-rs", "axum"));
        assert!(!id.matches(Some(&CodeHost::Github), "other", "axum"));
        assert!(!id.matches(Some(&CodeHost::Github), "tokio-rs", "other"));
    }

    #[test]
    fn match_local_repo_finds_match() {
        let identities = vec![LocalRepoIdentity {
            root_name: "axum".to_string(),
            root_path: PathBuf::from("/tmp/axum"),
            worktree_path: PathBuf::from("/tmp/axum"),
            remotes: vec![],
            matched_host: Some(CodeHost::Github),
            matched_owner: Some("tokio-rs".to_string()),
            matched_repo: Some("axum".to_string()),
            current_branch: None,
            current_commit: None,
            dirty_state: LocalDirtyState::Unknown,
            manifests: vec![],
            workspace_id: "ws_test".to_string(),
            untracked_count: None,
            ignored_count: None,
        }];
        let found = match_local_repo(&identities, Some(&CodeHost::Github), "tokio-rs", "axum");
        assert!(found.is_some());
        assert_eq!(found.unwrap().root_name, "axum");
    }

    #[test]
    fn match_local_repo_no_match() {
        let identities = vec![LocalRepoIdentity {
            root_name: "axum".to_string(),
            root_path: PathBuf::from("/tmp/axum"),
            worktree_path: PathBuf::from("/tmp/axum"),
            remotes: vec![],
            matched_host: Some(CodeHost::Github),
            matched_owner: Some("tokio-rs".to_string()),
            matched_repo: Some("axum".to_string()),
            current_branch: None,
            current_commit: None,
            dirty_state: LocalDirtyState::Unknown,
            manifests: vec![],
            workspace_id: "ws_test".to_string(),
            untracked_count: None,
            ignored_count: None,
        }];
        let found = match_local_repo(&identities, Some(&CodeHost::Github), "other", "repo");
        assert!(found.is_none());
    }

    #[test]
    fn discover_local_repos_disabled() {
        let config = LocalConfig::default();
        let repos = discover_local_repos(&config, 2);
        assert!(repos.is_empty());
    }

    #[test]
    fn discover_local_repos_finds_git_repo() {
        let dir = tempfile::tempdir().unwrap();
        let repo_dir = dir.path().join("myrepo");
        std::fs::create_dir_all(&repo_dir).unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(&repo_dir)
            .output()
            .ok();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 2);
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].root_name, "myrepo");
    }

    #[test]
    fn discover_local_repos_with_remote() {
        let dir = tempfile::tempdir().unwrap();
        let repo_dir = dir.path().join("axum");
        std::fs::create_dir_all(&repo_dir).unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(&repo_dir)
            .output()
            .ok();

        let git_dir = repo_dir.join(".git");
        std::fs::write(
            git_dir.join("config"),
            "[remote \"origin\"]\n\turl = https://github.com/tokio-rs/axum.git\n",
        )
        .unwrap();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 2);
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].matched_owner.as_deref(), Some("tokio-rs"));
        assert_eq!(repos[0].matched_repo.as_deref(), Some("axum"));
        assert_eq!(repos[0].matched_host, Some(CodeHost::Github));
    }

    #[test]
    fn dirty_state_display() {
        assert_eq!(LocalDirtyState::Clean.to_string(), "clean");
        assert_eq!(LocalDirtyState::Dirty.to_string(), "dirty");
        assert_eq!(LocalDirtyState::Unknown.to_string(), "unknown");
        assert_eq!(LocalDirtyState::NotGit.to_string(), "not_git");
    }

    #[test]
    fn repo_id_display() {
        let id = NormalizedRepoId {
            host: CodeHost::Github,
            host_domain: Some("github.com".to_string()),
            owner: "tokio-rs".to_string(),
            repo: "axum".to_string(),
        };
        assert_eq!(id.to_string(), "github.com/tokio-rs/axum");
    }

    #[test]
    fn resolve_git_dir_normal_repo() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        let resolved = resolve_git_dir(dir.path()).unwrap();
        assert!(resolved.is_dir());
    }

    #[test]
    fn resolve_git_dir_gitfile() {
        let dir = tempfile::tempdir().unwrap();
        let real_git = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(real_git.path()).unwrap();
        let gitfile_content = format!("gitdir: {}\n", real_git.path().display());
        std::fs::write(dir.path().join(".git"), &gitfile_content).unwrap();
        let resolved = resolve_git_dir(dir.path()).unwrap();
        assert!(resolved.is_dir());
    }

    #[test]
    fn resolve_git_dir_missing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(resolve_git_dir(dir.path()).is_none());
    }

    #[test]
    fn read_remotes_from_config_gitfile() {
        let dir = tempfile::tempdir().unwrap();
        let real_git = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(real_git.path()).unwrap();
        std::fs::write(
            real_git.path().join("config"),
            "[remote \"origin\"]\n\turl = https://github.com/test/repo.git\n",
        )
        .unwrap();
        let gitfile_content = format!("gitdir: {}\n", real_git.path().display());
        std::fs::write(dir.path().join(".git"), &gitfile_content).unwrap();

        let remotes = read_remotes_from_config(dir.path());
        assert_eq!(remotes.len(), 1);
        assert_eq!(remotes[0].0, "origin");
        assert_eq!(remotes[0].1.repo, "repo");
    }

    #[test]
    fn read_head_branch_gitfile() {
        let dir = tempfile::tempdir().unwrap();
        let real_git = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(real_git.path()).unwrap();
        std::fs::write(real_git.path().join("HEAD"), "ref: refs/heads/main\n").unwrap();
        let gitfile_content = format!("gitdir: {}\n", real_git.path().display());
        std::fs::write(dir.path().join(".git"), &gitfile_content).unwrap();

        assert_eq!(read_head_branch(dir.path()).as_deref(), Some("main"));
    }

    #[test]
    fn read_head_commit_gitfile() {
        let dir = tempfile::tempdir().unwrap();
        let real_git = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(real_git.path()).unwrap();
        std::fs::write(
            real_git.path().join("HEAD"),
            "abc123def456789012345678901234567890abcd\n",
        )
        .unwrap();
        let gitfile_content = format!("gitdir: {}\n", real_git.path().display());
        std::fs::write(dir.path().join(".git"), &gitfile_content).unwrap();

        let commit = read_head_commit(dir.path()).unwrap();
        assert_eq!(commit, "abc123def456789012345678901234567890abcd");
    }

    #[test]
    fn discover_respects_follow_symlinks_false() {
        let dir = tempfile::tempdir().unwrap();
        let repo_dir = dir.path().join("real_repo");
        std::fs::create_dir_all(&repo_dir).unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(&repo_dir)
            .output()
            .ok();

        let symlink_path = dir.path().join("link_repo");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&repo_dir, &symlink_path).unwrap();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            follow_symlinks: false,
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 2);

        assert!(
            repos.iter().any(|r| r.root_name == "real_repo"),
            "should find real_repo"
        );
        #[cfg(unix)]
        assert!(
            !repos.iter().any(|r| r.root_name == "link_repo"),
            "should not follow symlink when follow_symlinks=false"
        );
    }

    #[test]
    fn discover_respects_follow_symlinks_true() {
        let dir = tempfile::tempdir().unwrap();
        let repo_dir = dir.path().join("real_repo");
        std::fs::create_dir_all(&repo_dir).unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(&repo_dir)
            .output()
            .ok();

        let symlink_path = dir.path().join("link_repo");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&repo_dir, &symlink_path).unwrap();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            follow_symlinks: true,
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 2);

        assert!(
            repos.iter().any(|r| r.root_name == "real_repo"),
            "should find real_repo"
        );
    }

    #[cfg(unix)]
    #[test]
    fn discover_follow_symlinks_stops_directory_cycles() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        std::os::unix::fs::symlink(dir.path(), nested.join("parent")).unwrap();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            follow_symlinks: true,
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 100);
        assert!(repos.is_empty());
    }

    #[test]
    fn discover_respects_respect_gitignore() {
        let dir = tempfile::tempdir().unwrap();

        std::process::Command::new("git")
            .arg("init")
            .arg(dir.path())
            .output()
            .ok();
        let git_config = dir.path().join(".git").join("config");
        std::fs::write(
            &git_config,
            "[remote \"origin\"]\n\turl = https://github.com/test/repo.git\n",
        )
        .unwrap();

        let ignored_dir = dir.path().join("ignored_repo");
        std::fs::create_dir_all(&ignored_dir).unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(&ignored_dir)
            .output()
            .ok();

        std::fs::write(dir.path().join(".gitignore"), "ignored_repo/\n").unwrap();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            respect_gitignore: true,
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 2);

        assert!(
            repos
                .iter()
                .any(|r| r.root_name == dir.path().file_name().unwrap().to_str().unwrap()),
            "should find root repo"
        );
        assert!(
            !repos.iter().any(|r| r.root_name == "ignored_repo"),
            "should skip gitignored directory when respect_gitignore=true"
        );
    }

    #[test]
    fn workspace_id_deterministic() {
        let root = PathBuf::from("/workspace/myproject");
        let remotes = vec![NormalizedRepoId {
            host: CodeHost::Github,
            host_domain: Some("github.com".to_string()),
            owner: "tokio-rs".to_string(),
            repo: "axum".to_string(),
        }];
        let id1 = compute_workspace_id(&root, &remotes, Some("abc123"));
        let id2 = compute_workspace_id(&root, &remotes, Some("abc123"));
        assert_eq!(id1, id2);
        assert!(id1.starts_with("ws_"));
    }

    #[test]
    fn workspace_id_changes_with_root() {
        let remotes = vec![];
        let id1 = compute_workspace_id(&PathBuf::from("/a"), &remotes, None);
        let id2 = compute_workspace_id(&PathBuf::from("/b"), &remotes, None);
        assert_ne!(id1, id2);
    }

    #[test]
    fn workspace_id_changes_with_remote() {
        let root = PathBuf::from("/workspace");
        let r1 = vec![NormalizedRepoId {
            host: CodeHost::Github,
            host_domain: Some("github.com".to_string()),
            owner: "a".to_string(),
            repo: "b".to_string(),
        }];
        let r2 = vec![NormalizedRepoId {
            host: CodeHost::Github,
            host_domain: Some("github.com".to_string()),
            owner: "x".to_string(),
            repo: "y".to_string(),
        }];
        let id1 = compute_workspace_id(&root, &r1, None);
        let id2 = compute_workspace_id(&root, &r2, None);
        assert_ne!(id1, id2);
    }

    #[test]
    fn discover_ignores_gitignore_when_disabled() {
        let dir = tempfile::tempdir().unwrap();

        let sub_dir = dir.path().join("sub_repo");
        std::fs::create_dir_all(&sub_dir).unwrap();
        std::process::Command::new("git")
            .arg("init")
            .arg(&sub_dir)
            .output()
            .ok();

        std::fs::write(dir.path().join(".gitignore"), "sub_repo/\n").unwrap();

        let config = LocalConfig {
            enabled: true,
            roots: vec![dir.path().to_path_buf()],
            respect_gitignore: false,
            ..Default::default()
        };
        let repos = discover_local_repos(&config, 2);

        assert!(
            repos.iter().any(|r| r.root_name == "sub_repo"),
            "should find sub_repo when respect_gitignore=false"
        );
    }
}

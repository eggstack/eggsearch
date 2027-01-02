//! Generate and rank structured fetch suggestions from repository search results.

use crate::core::fetch::ExtractMode;
use crate::core::repo_fetch::RepoFetchRequest;
use crate::core::repo_query::RepoQueryHints;
use crate::core::repo_search::{RepoResultGroup, RepoResultGroupKind, RepoSuggestedFetch};
use crate::core::source_card::SourceKind;

use super::fetch_ranking::{
    extract_domain, is_pinned_permalink, is_raw_url, rank_and_select, DiversityConfig,
    FetchCandidateBuilder, FetchRankMode, RankContext,
};

const MAX_COMPLEMENTARY_SUGGESTIONS: usize = 8;

/// Resolve a fetch URL from a card, preferring its code-evidence URLs.
fn resolve_fetch_url(card: &crate::core::source_card::SourceCard) -> &str {
    card.metadata
        .code_evidence
        .as_ref()
        .and_then(|ce| {
            ce.raw_permalink_url
                .as_deref()
                .or(ce.raw_url.as_deref())
                .or(ce.permalink_url.as_deref())
                .or(ce.browser_url.as_deref())
        })
        .unwrap_or(&card.url)
}

/// Build a structured fetch request when code evidence has a complete locator.
fn build_structured_fetch(card: &crate::core::source_card::SourceCard) -> Option<RepoFetchRequest> {
    let ce = card.metadata.code_evidence.as_ref()?;
    let host = ce.host?;
    let owner = ce.owner.as_deref()?;
    let repo = ce.repo.as_deref()?;
    let ref_name = ce.ref_name.as_deref()?;
    let path = ce.path.as_deref()?;
    let mut request = RepoFetchRequest::from(crate::core::repo_fetch::RepoTarget {
        owner: owner.to_string(),
        repo: repo.to_string(),
        ref_name: Some(ref_name.to_string()),
        commit_sha: ce.commit_sha.clone(),
        path: path.to_string(),
        line_start: ce.match_line_start,
        line_end: ce.match_line_end,
        context_before: ce.context_line_start.map(|_| 3),
        context_after: ce.context_line_end.map(|_| 3),
        symbol: ce.matched_symbol.clone(),
        symbol_kind: ce.symbol_kind.map(|kind| kind.as_str().to_string()),
        expand_to_block: Some(matches!(
            ce.source_role,
            Some(crate::core::code_evidence::SourceRole::Implementation)
                | Some(crate::core::code_evidence::SourceRole::Test)
                | Some(crate::core::code_evidence::SourceRole::Example)
        )),
        ..Default::default()
    });
    request.host = Some(host);
    Some(request)
}

/// Determine expected content kind from source kind.
fn expected_kind_for(source_kind: SourceKind) -> SourceKind {
    source_kind
}

/// Derive a machine-readable reason code from a result group kind.
fn reason_code_for_group(kind: &RepoResultGroupKind) -> &'static str {
    match kind {
        RepoResultGroupKind::OfficialDocs => "official_docs",
        RepoResultGroupKind::PackageRegistry => "database_record",
        RepoResultGroupKind::Repository => "source_evidence",
        RepoResultGroupKind::Readme => "readme_source",
        RepoResultGroupKind::Examples => "example_evidence",
        RepoResultGroupKind::Tests => "test_evidence",
        RepoResultGroupKind::SourceFiles => "source_evidence",
        RepoResultGroupKind::Issues => "issue_context",
        RepoResultGroupKind::PullRequests => "issue_context",
        RepoResultGroupKind::Releases => "release_notes",
        RepoResultGroupKind::MigrationNotes => "changelog_source",
        RepoResultGroupKind::Changelog => "changelog_source",
        RepoResultGroupKind::CommunityDiscussion => "suggested_evidence",
        RepoResultGroupKind::Other => "suggested_evidence",
    }
}

/// Determine recommended extract mode from source kind and group.
fn recommended_extract_mode(
    source_kind: SourceKind,
    group: &RepoResultGroupKind,
) -> Option<ExtractMode> {
    match group {
        RepoResultGroupKind::OfficialDocs
        | RepoResultGroupKind::PackageRegistry
        | RepoResultGroupKind::Readme
        | RepoResultGroupKind::Releases
        | RepoResultGroupKind::MigrationNotes
        | RepoResultGroupKind::Changelog => Some(ExtractMode::Markdown),
        _ => match source_kind {
            SourceKind::OfficialDocs | SourceKind::PackageRegistry => Some(ExtractMode::Markdown),
            _ => None,
        },
    }
}

/// Generate fetch suggestions using normal ranking.
pub fn generate_suggested_fetches(
    groups: &[RepoResultGroup],
    hints: &RepoQueryHints,
) -> Vec<RepoSuggestedFetch> {
    generate_suggested_fetches_with_mode(groups, hints, FetchRankMode::Normal)
}

/// Rank cards with diversity caps and convert the highest-scoring candidates to fetch suggestions.
pub fn generate_suggested_fetches_with_mode(
    groups: &[RepoResultGroup],
    hints: &RepoQueryHints,
    mode: FetchRankMode,
) -> Vec<RepoSuggestedFetch> {
    let ctx = RankContext::from_hints(hints, mode);

    let label_to_kind: std::collections::HashMap<String, RepoResultGroupKind> = groups
        .iter()
        .map(|g| {
            let label = format!("{:?}", g.kind).to_lowercase();
            (label, g.kind)
        })
        .collect();

    let mut structured_fetch_map: std::collections::HashMap<String, Option<RepoFetchRequest>> =
        std::collections::HashMap::new();

    let mut candidates = Vec::new();
    for group in groups {
        let group_label = format!("{:?}", group.kind).to_lowercase();
        for (idx, card) in group.results.iter().enumerate() {
            let fetch_url = resolve_fetch_url(card).to_string();
            let source_kind = card.metadata.source_kind;
            let code_evidence = card.metadata.code_evidence.as_ref();
            let source_role = code_evidence.and_then(|ce| ce.source_role);
            let evidence_confidence = code_evidence.and_then(|ce| ce.evidence_confidence);
            let structured = build_structured_fetch(card);

            structured_fetch_map
                .entry(fetch_url.clone())
                .or_insert_with(|| structured);

            candidates.push(
                FetchCandidateBuilder::from_card(card, fetch_url.clone())
                    .structured_repo_fetch(structured_fetch_map[&fetch_url].is_some())
                    .group(group_label.clone())
                    .expected_kind(expected_kind_for(source_kind))
                    .recommended_extract_mode(recommended_extract_mode(source_kind, &group.kind))
                    .original_order(idx)
                    .source_kind(source_kind)
                    .source_role(source_role)
                    .evidence_confidence(evidence_confidence)
                    .is_pinned_permalink(is_pinned_permalink(&fetch_url))
                    .is_raw_url(is_raw_url(&fetch_url))
                    .is_browser_url(crate::meta::engines::is_http_url(&fetch_url))
                    .domain(extract_domain(&fetch_url))
                    .source_card_stable_id(card.stable_id.clone())
                    .build(),
            );
        }
    }

    let config = DiversityConfig::default();
    let ranked = rank_and_select(candidates, &ctx, &config);

    let mut all_suggestions: Vec<RepoSuggestedFetch> = ranked
        .into_iter()
        .enumerate()
        .map(|(pos, candidate)| {
            let group_kind = label_to_kind
                .get(&candidate.group)
                .copied()
                .unwrap_or(RepoResultGroupKind::Other);

            let structured_repo_fetch = structured_fetch_map.remove(&candidate.url).flatten();

            let reason = candidate
                .reasons
                .first()
                .map(|r| r.as_str())
                .unwrap_or("suggested")
                .to_string();

            let rank_reasons: Vec<String> = candidate
                .reasons
                .iter()
                .map(|r| r.as_str().to_string())
                .collect();

            let preferred_tool = Some("fetch".to_string());

            let recommended_focus_query = structured_repo_fetch
                .as_ref()
                .and_then(|r| r.symbol.clone());
            let batch_item = {
                use crate::core::batch_fetch::BatchFetchItem;
                if let Some(ref req) = structured_repo_fetch {
                    let mut item =
                        crate::core::fetch_locator::structured_repo_fetch_to_batch_item(req);
                    if let BatchFetchItem::Repo { ref mut focus, .. } = item {
                        *focus = recommended_focus_query.clone();
                    }
                    Some(item)
                } else {
                    let mut item = crate::core::fetch_locator::url_to_batch_web_item(
                        &candidate.url,
                        candidate.recommended_extract_mode,
                    );
                    if let BatchFetchItem::Web { ref mut focus, .. } = item {
                        *focus = None;
                    }
                    Some(item)
                }
            };

            RepoSuggestedFetch {
                url: candidate.url,
                reason,
                group: group_kind,
                expected_kind: candidate.expected_kind,
                recommended_extract_mode: candidate.recommended_extract_mode,
                priority: (pos + 1).min(usize::from(u8::MAX)) as u8,
                structured_repo_fetch,
                score: Some(candidate.score),
                reason_code: Some(reason_code_for_group(&group_kind).to_string()),
                rank_reasons,
                information_gain: Some(candidate.information_gain),
                stable: Some(candidate.stable),
                stable_id: None,
                source_id: candidate.source_card_stable_id,
                preferred_tool,
                recommended_focus_query,
                batch_item,
            }
        })
        .collect();

    let mut complementary = generate_complementary_suggestions(groups);
    let next_priority = all_suggestions.len() + 1;
    for (offset, suggestion) in complementary.iter_mut().enumerate() {
        suggestion.priority = u8::try_from(next_priority.saturating_add(offset)).unwrap_or(u8::MAX);
    }
    all_suggestions.extend(complementary);

    all_suggestions
}

/// Suggest related tests, examples, or manifests using URL-based heuristics without network access.
pub fn generate_complementary_suggestions(groups: &[RepoResultGroup]) -> Vec<RepoSuggestedFetch> {
    use crate::core::code_evidence::SourceRole;

    let mut suggestions = Vec::new();

    for group in groups {
        for card in &group.results {
            let ce = match card.metadata.code_evidence.as_ref() {
                Some(ce) => ce,
                None => continue,
            };

            let source_role = match ce.source_role {
                Some(role) => role,
                None => continue,
            };

            let owner = match ce.owner.as_deref() {
                Some(o) => o,
                None => continue,
            };
            let repo = match ce.repo.as_deref() {
                Some(r) => r,
                None => continue,
            };
            let path = match ce.path.as_deref() {
                Some(p) => p,
                None => continue,
            };
            let host = ce
                .host
                .unwrap_or(crate::core::code_metadata::CodeHost::Github);
            let ref_name = ce
                .ref_name
                .as_deref()
                .unwrap_or_else(|| crate::core::repo_fetch::default_ref_name(host));

            match source_role {
                SourceRole::Implementation => {
                    if let Some(test_path) = infer_test_path(path) {
                        let url = build_raw_url(host, owner, repo, ref_name, &test_path);
                        let batch_item = Some(crate::core::fetch_locator::url_to_batch_web_item(
                            &url, None,
                        ));
                        suggestions.push(RepoSuggestedFetch {
                            url,
                            reason: "nearby_test_candidate".to_string(),
                            group: RepoResultGroupKind::Tests,
                            expected_kind: SourceKind::SourceFile,
                            recommended_extract_mode: None,
                            priority: 0,
                            structured_repo_fetch: None,
                            score: None,
                            reason_code: Some("nearby_test_candidate".to_string()),
                            rank_reasons: vec!["nearby_test_candidate".to_string()],
                            information_gain: None,
                            stable: None,
                            stable_id: None,
                            source_id: card.stable_id.clone(),
                            preferred_tool: Some("fetch".to_string()),
                            recommended_focus_query: None,
                            batch_item,
                        });
                    }

                    if let Some(example_path) = infer_example_path(path) {
                        let url = build_raw_url(host, owner, repo, ref_name, &example_path);
                        let batch_item = Some(crate::core::fetch_locator::url_to_batch_web_item(
                            &url, None,
                        ));
                        suggestions.push(RepoSuggestedFetch {
                            url,
                            reason: "example_candidate".to_string(),
                            group: RepoResultGroupKind::Examples,
                            expected_kind: SourceKind::SourceFile,
                            recommended_extract_mode: None,
                            priority: 0,
                            structured_repo_fetch: None,
                            score: None,
                            reason_code: Some("example_candidate".to_string()),
                            rank_reasons: vec!["example_candidate".to_string()],
                            information_gain: None,
                            stable: None,
                            stable_id: None,
                            source_id: card.stable_id.clone(),
                            preferred_tool: Some("fetch".to_string()),
                            recommended_focus_query: None,
                            batch_item,
                        });
                    }
                }
                SourceRole::Test => {
                    if let Some(impl_path) = infer_implementation_path(path) {
                        let url = build_raw_url(host, owner, repo, ref_name, &impl_path);
                        let batch_item = Some(crate::core::fetch_locator::url_to_batch_web_item(
                            &url, None,
                        ));
                        suggestions.push(RepoSuggestedFetch {
                            url,
                            reason: "implementation_candidate".to_string(),
                            group: RepoResultGroupKind::SourceFiles,
                            expected_kind: SourceKind::SourceFile,
                            recommended_extract_mode: None,
                            priority: 0,
                            structured_repo_fetch: None,
                            score: None,
                            reason_code: Some("implementation_candidate".to_string()),
                            rank_reasons: vec!["implementation_candidate".to_string()],
                            information_gain: None,
                            stable: None,
                            stable_id: None,
                            source_id: card.stable_id.clone(),
                            preferred_tool: Some("fetch".to_string()),
                            recommended_focus_query: None,
                            batch_item,
                        });
                    }
                }
                _ => {}
            }

            // Always suggest manifest for any code result
            if matches!(
                source_role,
                SourceRole::Implementation | SourceRole::Configuration
            ) {
                for manifest in &["Cargo.toml", "package.json", "pyproject.toml", "go.mod"] {
                    if let Some(manifest_path) = find_manifest_in_repo(path, manifest) {
                        let url = build_raw_url(host, owner, repo, ref_name, &manifest_path);
                        let batch_item = Some(crate::core::fetch_locator::url_to_batch_web_item(
                            &url, None,
                        ));
                        suggestions.push(RepoSuggestedFetch {
                            url,
                            reason: "manifest_context".to_string(),
                            group: RepoResultGroupKind::Repository,
                            expected_kind: SourceKind::SourceFile,
                            recommended_extract_mode: None,
                            priority: 0,
                            structured_repo_fetch: None,
                            score: None,
                            reason_code: Some("manifest_context".to_string()),
                            rank_reasons: vec!["manifest_context".to_string()],
                            information_gain: None,
                            stable: None,
                            stable_id: None,
                            source_id: card.stable_id.clone(),
                            preferred_tool: Some("fetch".to_string()),
                            recommended_focus_query: None,
                            batch_item,
                        });
                        break; // only suggest one manifest
                    }
                }
            }

            if matches!(source_role, SourceRole::Changelog | SourceRole::Migration) {
                let url = card.url.clone();
                let batch_url = url.clone();
                suggestions.push(RepoSuggestedFetch {
                    url,
                    reason: "changelog_source".to_string(),
                    group: RepoResultGroupKind::Changelog,
                    expected_kind: SourceKind::ReleaseNotes,
                    recommended_extract_mode: Some(ExtractMode::Markdown),
                    priority: 0,
                    structured_repo_fetch: None,
                    score: None,
                    reason_code: Some("changelog_source".to_string()),
                    rank_reasons: vec!["changelog_source".to_string()],
                    information_gain: None,
                    stable: None,
                    stable_id: None,
                    source_id: card.stable_id.clone(),
                    preferred_tool: Some("fetch".to_string()),
                    recommended_focus_query: None,
                    batch_item: Some(crate::core::fetch_locator::url_to_batch_web_item(
                        &batch_url,
                        Some(ExtractMode::Markdown),
                    )),
                });
            }
        }
    }

    suggestions.truncate(MAX_COMPLEMENTARY_SUGGESTIONS);
    suggestions
}

/// Infer a test path using the implementation filename under `tests/`.
fn infer_test_path(path: &str) -> Option<String> {
    let filename = path.rsplit('/').next()?;
    if !path.contains('/') {
        return None;
    }
    Some(format!("tests/{filename}"))
}

/// Infer an example path using the implementation filename under `examples/`.
fn infer_example_path(path: &str) -> Option<String> {
    let filename = path.rsplit('/').next()?;
    if !path.contains('/') {
        return None;
    }
    Some(format!("examples/{filename}"))
}

/// Infer an implementation path under `src/` using the test filename.
fn infer_implementation_path(path: &str) -> Option<String> {
    let filename = path.rsplit('/').next()?;
    if !path.contains('/') {
        return None;
    }
    Some(format!("src/{filename}"))
}

/// Return the manifest path relative to the repository root when it matches the file's ecosystem.
fn find_manifest_in_repo(path: &str, manifest: &str) -> Option<String> {
    let filename = path.rsplit('/').next().unwrap_or(path);
    let extension = filename.rsplit_once('.')?.1.to_ascii_lowercase();
    let expected = match extension.as_str() {
        "rs" => "Cargo.toml",
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "vue" | "svelte" => "package.json",
        "py" | "pyi" => "pyproject.toml",
        "go" => "go.mod",
        _ => return None,
    };
    (manifest == expected).then(|| expected.to_string())
}

/// Build a raw URL for a file based on the code host.
fn build_raw_url(
    host: crate::core::code_metadata::CodeHost,
    owner: &str,
    repo: &str,
    ref_name: &str,
    path: &str,
) -> String {
    match host {
        crate::core::code_metadata::CodeHost::Github => {
            crate::core::repo_fetch::github_raw_url(owner, repo, ref_name, path)
        }
        crate::core::code_metadata::CodeHost::Gitlab => {
            crate::core::repo_fetch::gitlab_raw_url(owner, repo, ref_name, path)
        }
        crate::core::code_metadata::CodeHost::Codeberg => {
            crate::core::repo_fetch::codeberg_raw_url(owner, repo, ref_name, path)
        }
        _ => crate::core::repo_fetch::github_browser_url(owner, repo, ref_name, path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::code_evidence::{CodeEvidence, EvidenceConfidence};
    use crate::core::code_metadata::CodeHost;
    use crate::core::repo_search::RepoResultGroup;
    use crate::core::result::TrustLevel;
    use crate::core::source_card::{SourceCard, SourceKind, SourceMetadata};

    fn make_card(title: &str, url: &str) -> SourceCard {
        SourceCard::new(
            title,
            url,
            vec!["test".to_string()],
            None,
            TrustLevel::ExternalUntrusted,
        )
    }

    fn make_group(kind: RepoResultGroupKind, cards: Vec<SourceCard>) -> RepoResultGroup {
        RepoResultGroup {
            kind,
            label: format!("{kind:?}"),
            results: cards,
            truncated: false,
            quality_summary: None,
        }
    }

    #[test]
    fn generates_fetch_for_official_docs() {
        let groups = vec![make_group(
            RepoResultGroupKind::OfficialDocs,
            vec![make_card("Docs", "https://docs.example.com")],
        )];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);
        assert_eq!(fetches.len(), 1);
        assert_eq!(fetches[0].group, RepoResultGroupKind::OfficialDocs);
        assert_eq!(fetches[0].priority, 1);
        assert!(fetches[0].score.is_some());
        assert!(!fetches[0].rank_reasons.is_empty());
    }

    #[test]
    fn generates_fetches_scored_and_ranked() {
        let groups = vec![
            make_group(
                RepoResultGroupKind::OfficialDocs,
                vec![make_card("Docs", "https://docs.example.com")],
            ),
            make_group(
                RepoResultGroupKind::SourceFiles,
                vec![make_card(
                    "Source",
                    "https://github.com/foo/bar/blob/main/src/lib.rs",
                )],
            ),
            make_group(
                RepoResultGroupKind::Issues,
                vec![make_card("Issue #1", "https://github.com/foo/bar/issues/1")],
            ),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);
        assert!(fetches.len() >= 3);
        assert_eq!(fetches[0].group, RepoResultGroupKind::OfficialDocs);
        assert_eq!(fetches[1].group, RepoResultGroupKind::SourceFiles);
        assert_eq!(fetches[2].group, RepoResultGroupKind::Issues);
        assert!(fetches[0].score.is_some());
        assert!(!fetches[0].rank_reasons.is_empty());
    }

    #[test]
    fn caps_at_8_suggestions() {
        let mut groups = Vec::new();
        for kind in [
            RepoResultGroupKind::OfficialDocs,
            RepoResultGroupKind::PackageRegistry,
            RepoResultGroupKind::Readme,
            RepoResultGroupKind::SourceFiles,
            RepoResultGroupKind::Examples,
            RepoResultGroupKind::Releases,
            RepoResultGroupKind::MigrationNotes,
            RepoResultGroupKind::Issues,
            RepoResultGroupKind::PullRequests,
        ] {
            groups.push(make_group(
                kind,
                vec![make_card("x", "https://example.com")],
            ));
        }
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);
        assert!(fetches.len() <= 8);
    }

    #[test]
    fn empty_groups_produce_no_suggestions() {
        let groups = vec![];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);
        assert!(fetches.is_empty());
    }

    #[test]
    fn code_evidence_browser_url_wins_over_card_url() {
        let mut card = make_card("Source", "https://example.com/raw/card-url");
        card.metadata = SourceMetadata {
            source_kind: SourceKind::SourceFile,
            code_evidence: Some(CodeEvidence {
                host: Some(CodeHost::Github),
                owner: Some("owner".to_string()),
                repo: Some("repo".to_string()),
                ref_name: Some("main".to_string()),
                path: Some("src/lib.rs".to_string()),
                browser_url: Some("https://github.com/owner/repo/blob/main/src/lib.rs".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        };

        let groups = vec![make_group(RepoResultGroupKind::SourceFiles, vec![card])];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        assert!(!fetches.is_empty());
        assert_eq!(
            fetches[0].url, "https://github.com/owner/repo/blob/main/src/lib.rs",
            "suggested fetch should use code_evidence.browser_url before card.url"
        );
    }

    #[test]
    fn card_url_remains_final_fallback() {
        let mut card = make_card("Source", "https://example.com/raw/card-url");
        card.metadata = SourceMetadata {
            source_kind: SourceKind::SourceFile,
            code_evidence: Some(CodeEvidence {
                host: Some(CodeHost::Github),
                owner: Some("owner".to_string()),
                repo: Some("repo".to_string()),
                ref_name: Some("main".to_string()),
                path: Some("src/lib.rs".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        };

        let groups = vec![make_group(RepoResultGroupKind::SourceFiles, vec![card])];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        assert!(!fetches.is_empty());
        assert_eq!(
            fetches[0].url, "https://example.com/raw/card-url",
            "card.url should be the final fallback when no code-evidence URL is set"
        );
    }

    #[test]
    fn code_evidence_url_priority_order() {
        let mut card = make_card("Source", "https://example.com/raw/card-url");
        card.metadata = SourceMetadata {
            source_kind: SourceKind::SourceFile,
            code_evidence: Some(CodeEvidence {
                host: Some(CodeHost::Github),
                owner: Some("owner".to_string()),
                repo: Some("repo".to_string()),
                ref_name: Some("main".to_string()),
                path: Some("src/lib.rs".to_string()),
                browser_url: Some("https://github.com/owner/repo/blob/main/src/lib.rs".to_string()),
                raw_url: Some(
                    "https://raw.githubusercontent.com/owner/repo/main/src/lib.rs".to_string(),
                ),
                permalink_url: Some(
                    "https://github.com/owner/repo/blob/abc/src/lib.rs".to_string(),
                ),
                raw_permalink_url: Some(
                    "https://raw.githubusercontent.com/owner/repo/abc/src/lib.rs".to_string(),
                ),
                ..Default::default()
            }),
            ..Default::default()
        };

        let groups = vec![make_group(RepoResultGroupKind::SourceFiles, vec![card])];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        assert_eq!(
            fetches[0].url, "https://raw.githubusercontent.com/owner/repo/abc/src/lib.rs",
            "raw_permalink_url must win over raw_url, permalink_url, and browser_url"
        );
    }

    #[test]
    fn source_with_symbol_hint_outranks_docs() {
        let mut source_card = make_card(
            "lib.rs",
            "https://github.com/owner/repo/blob/abc123def45678901/src/lib.rs",
        );
        source_card.metadata = SourceMetadata {
            source_kind: SourceKind::SourceFile,
            code_evidence: Some(CodeEvidence {
                host: Some(CodeHost::Github),
                owner: Some("owner".to_string()),
                repo: Some("repo".to_string()),
                ref_name: Some("main".to_string()),
                path: Some("src/lib.rs".to_string()),
                raw_permalink_url: Some(
                    "https://raw.githubusercontent.com/owner/repo/abc123def45678901/src/lib.rs"
                        .to_string(),
                ),
                evidence_confidence: Some(EvidenceConfidence::Exact),
                source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                ..Default::default()
            }),
            ..Default::default()
        };

        let docs_card = make_card("Docs", "https://docs.example.com/api");

        let groups = vec![
            make_group(RepoResultGroupKind::SourceFiles, vec![source_card]),
            make_group(RepoResultGroupKind::OfficialDocs, vec![docs_card]),
        ];
        let hints = crate::core::repo_query::RepoQueryHints {
            symbol: Some("Router::layer".to_string()),
            ..Default::default()
        };
        let fetches = generate_suggested_fetches(&groups, &hints);

        assert!(fetches.len() >= 2, "should have at least 2 fetches");
        assert!(
            fetches[0].group == RepoResultGroupKind::SourceFiles,
            "source with symbol hint and pinned raw permalink should outrank docs, got {:?} (score {:?})",
            fetches[0].group,
            fetches[0].score,
        );
    }

    #[test]
    fn exact_error_mode_boosts_issues() {
        let issue_card = make_card("Issue #123", "https://github.com/owner/repo/issues/123");
        let docs_card = make_card("Docs", "https://docs.example.com/api");

        let groups = vec![
            make_group(RepoResultGroupKind::Issues, vec![issue_card]),
            make_group(RepoResultGroupKind::OfficialDocs, vec![docs_card]),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches =
            generate_suggested_fetches_with_mode(&groups, &hints, FetchRankMode::ExactError);

        assert!(fetches.len() >= 2);
        assert_eq!(
            fetches[0].group,
            RepoResultGroupKind::Issues,
            "issues should outrank docs in exact-error mode, got {:?} (score {:?})",
            fetches[0].group,
            fetches[0].score,
        );
    }

    #[test]
    fn diversity_caps_prevent_domain_dominance() {
        let cards: Vec<SourceCard> = vec![
            make_card("a", "https://same.example.com/a"),
            make_card("b", "https://same.example.com/b"),
            make_card("c", "https://same.example.com/c"),
            make_card("d", "https://other.example.com/d"),
        ];

        let groups = vec![
            make_group(RepoResultGroupKind::OfficialDocs, vec![cards[0].clone()]),
            make_group(RepoResultGroupKind::SourceFiles, vec![cards[1].clone()]),
            make_group(RepoResultGroupKind::Releases, vec![cards[2].clone()]),
            make_group(RepoResultGroupKind::Issues, vec![cards[3].clone()]),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        let same_domain_count = fetches
            .iter()
            .filter(|f| f.url.contains("same.example.com"))
            .count();
        assert!(
            same_domain_count <= 2,
            "expected at most 2 from same domain, got {same_domain_count}"
        );
    }

    #[test]
    fn diversity_caps_prevent_group_dominance() {
        let cards: Vec<SourceCard> = vec![
            make_card("a", "https://a.example.com/1"),
            make_card("b", "https://b.example.com/2"),
            make_card("c", "https://c.example.com/3"),
            make_card("d", "https://d.example.com/4"),
        ];

        let groups = vec![make_group(RepoResultGroupKind::SourceFiles, cards)];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        let source_count = fetches
            .iter()
            .filter(|f| f.group == RepoResultGroupKind::SourceFiles)
            .count();
        assert!(
            source_count <= 2,
            "expected at most 2 from same group, got {source_count}"
        );
    }

    #[test]
    fn score_and_rank_reasons_are_populated() {
        let groups = vec![
            make_group(
                RepoResultGroupKind::OfficialDocs,
                vec![make_card("Docs", "https://docs.example.com/api")],
            ),
            make_group(
                RepoResultGroupKind::SourceFiles,
                vec![make_card(
                    "Source",
                    "https://github.com/foo/bar/blob/main/src/lib.rs",
                )],
            ),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        for fetch in &fetches {
            assert!(
                fetch.score.is_some(),
                "score should be populated for all fetches"
            );
            assert!(
                !fetch.rank_reasons.is_empty(),
                "rank_reasons should be non-empty for all fetches"
            );
            assert!(
                fetch.information_gain.is_some(),
                "information_gain should be populated for all fetches"
            );
            assert!(
                fetch.stable.is_some(),
                "stable should be populated for all fetches"
            );
            assert!(
                fetch.preferred_tool.is_some(),
                "preferred_tool should be populated for all fetches"
            );
        }
    }

    #[test]
    fn preferred_tool_matches_structured_fetch_availability() {
        let mut card = make_card(
            "lib.rs",
            "https://github.com/owner/repo/blob/main/src/lib.rs",
        );
        card.metadata = SourceMetadata {
            source_kind: SourceKind::SourceFile,
            code_evidence: Some(CodeEvidence {
                host: Some(CodeHost::Github),
                owner: Some("owner".to_string()),
                repo: Some("repo".to_string()),
                ref_name: Some("main".to_string()),
                path: Some("src/lib.rs".to_string()),
                raw_url: Some(
                    "https://raw.githubusercontent.com/owner/repo/main/src/lib.rs".to_string(),
                ),
                ..Default::default()
            }),
            ..Default::default()
        };

        let groups = vec![make_group(RepoResultGroupKind::SourceFiles, vec![card])];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        assert!(!fetches.is_empty());
        assert_eq!(
            fetches[0].preferred_tool.as_deref(),
            Some("fetch"),
            "candidate with structured_repo_fetch should prefer fetch"
        );
    }

    #[test]
    fn fetch_preferred_for_non_structured() {
        let groups = vec![make_group(
            RepoResultGroupKind::OfficialDocs,
            vec![make_card("Docs", "https://docs.example.com")],
        )];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        assert!(!fetches.is_empty());
        assert_eq!(
            fetches[0].preferred_tool.as_deref(),
            Some("fetch"),
            "non-structured candidate should prefer fetch"
        );
    }

    #[test]
    fn default_mode_delegates_to_normal() {
        let groups = vec![make_group(
            RepoResultGroupKind::OfficialDocs,
            vec![make_card("Docs", "https://docs.example.com")],
        )];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let a = generate_suggested_fetches(&groups, &hints);
        let b = generate_suggested_fetches_with_mode(&groups, &hints, FetchRankMode::Normal);
        assert_eq!(a.len(), b.len());
        for (a_f, b_f) in a.iter().zip(b.iter()) {
            assert_eq!(a_f.url, b_f.url);
            assert_eq!(a_f.score, b_f.score);
        }
    }

    #[test]
    fn package_migration_mode_boosts_releases() {
        let release_card = make_card(
            "Release v2.0",
            "https://github.com/owner/repo/releases/tag/v2.0",
        );
        let docs_card = make_card("Docs", "https://docs.example.com/api");

        let groups = vec![
            make_group(RepoResultGroupKind::Releases, vec![release_card]),
            make_group(RepoResultGroupKind::OfficialDocs, vec![docs_card]),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches =
            generate_suggested_fetches_with_mode(&groups, &hints, FetchRankMode::PackageMigration);

        assert!(fetches.len() >= 2);
        assert_eq!(
            fetches[0].group,
            RepoResultGroupKind::Releases,
            "releases should outrank docs in package/migration mode, got {:?} (score {:?})",
            fetches[0].group,
            fetches[0].score,
        );
    }

    #[test]
    fn infer_test_path_from_src() {
        let result = infer_test_path("src/lib.rs");
        assert!(result.is_some());
        assert_eq!(result.unwrap(), "tests/lib.rs");
    }

    #[test]
    fn infer_test_path_from_nested_src() {
        let result = infer_test_path("src/foo/bar.rs");
        assert!(result.is_some());
        assert_eq!(result.unwrap(), "tests/bar.rs");
    }

    #[test]
    fn infer_test_path_returns_none_for_single_component() {
        assert!(infer_test_path("lib.rs").is_none());
    }

    #[test]
    fn infer_example_path_from_src() {
        let result = infer_example_path("src/main.rs");
        assert!(result.is_some());
        assert_eq!(result.unwrap(), "examples/main.rs");
    }

    #[test]
    fn infer_example_path_returns_none_for_single_component() {
        assert!(infer_example_path("main.rs").is_none());
    }

    #[test]
    fn infer_implementation_path_from_test() {
        let result = infer_implementation_path("tests/lib.rs");
        assert!(result.is_some());
        assert_eq!(result.unwrap(), "src/lib.rs");
    }

    #[test]
    fn find_manifest_in_repo_root() {
        let result = find_manifest_in_repo("src/lib.rs", "Cargo.toml");
        assert_eq!(result, Some("Cargo.toml".to_string()));
    }

    #[test]
    fn find_manifest_always_returns_root_path() {
        assert_eq!(
            find_manifest_in_repo("lib.rs", "Cargo.toml"),
            Some("Cargo.toml".to_string())
        );
    }

    #[test]
    fn find_manifest_maps_extension_to_ecosystem() {
        assert_eq!(
            find_manifest_in_repo("src/app.py", "pyproject.toml"),
            Some("pyproject.toml".to_string())
        );
        assert_eq!(find_manifest_in_repo("src/app.py", "Cargo.toml"), None);
        assert_eq!(
            find_manifest_in_repo("cmd/main.go", "go.mod"),
            Some("go.mod".to_string())
        );
        assert_eq!(find_manifest_in_repo("cmd/main.go", "package.json"), None);
        assert_eq!(
            find_manifest_in_repo("web/app.tsx", "package.json"),
            Some("package.json".to_string())
        );
        assert_eq!(find_manifest_in_repo("src/lib.rs", "package.json"), None);
        assert_eq!(
            find_manifest_in_repo("src/LIB.RS", "Cargo.toml"),
            Some("Cargo.toml".to_string())
        );
        assert_eq!(find_manifest_in_repo("README.md", "Cargo.toml"), None);
        assert_eq!(find_manifest_in_repo("Makefile", "Cargo.toml"), None);
    }

    fn suggestions_for_implementation_path(path: &str) -> Vec<RepoSuggestedFetch> {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card = make_card(
                    path,
                    &format!("https://github.com/foo/bar/blob/main/{path}"),
                );
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some(path.to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        generate_complementary_suggestions(&groups)
    }

    #[test]
    fn complementary_suggestions_match_manifest_to_ecosystem() {
        for (path, expected_manifest) in [
            ("src/lib.rs", "Cargo.toml"),
            ("web/app.tsx", "package.json"),
            ("pkg/client.py", "pyproject.toml"),
            ("cmd/main.go", "go.mod"),
        ] {
            let suggestions = suggestions_for_implementation_path(path);
            let urls: Vec<&str> = suggestions
                .iter()
                .filter(|s| s.reason == "manifest_context")
                .map(|s| s.url.as_str())
                .collect();
            assert_eq!(
                urls.len(),
                1,
                "{path} should suggest exactly one manifest, got {urls:?}"
            );
            assert!(
                urls[0].ends_with(expected_manifest),
                "{path} suggested {urls:?} instead of {expected_manifest}"
            );
        }
        let unknown = suggestions_for_implementation_path("scripts/tool.sh");
        assert!(
            !unknown.iter().any(|s| s.reason == "manifest_context"),
            "unknown ecosystem should not suggest a manifest: {unknown:?}"
        );
    }

    #[test]
    fn complementary_suggestions_for_implementation() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card =
                    make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("src/lib.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        assert!(
            suggestions
                .iter()
                .any(|s| s.reason == "nearby_test_candidate"),
            "should suggest a test file"
        );
        assert!(
            suggestions.iter().any(|s| s.reason == "example_candidate"),
            "should suggest an example file"
        );
        assert!(
            suggestions.iter().any(|s| s.reason == "manifest_context"),
            "should suggest a manifest"
        );
    }

    #[test]
    fn complementary_suggestions_for_test_role() {
        let groups = vec![make_group(
            RepoResultGroupKind::Tests,
            vec![{
                let mut card = make_card(
                    "lib_test.rs",
                    "https://github.com/foo/bar/blob/main/tests/lib_test.rs",
                );
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("tests/lib_test.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Test),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        assert!(
            suggestions
                .iter()
                .any(|s| s.reason == "implementation_candidate"),
            "test role should suggest the implementation file"
        );
    }

    #[test]
    fn complementary_suggestions_for_configuration_role() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card =
                    make_card("build.rs", "https://github.com/foo/bar/blob/main/build.rs");
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("build.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Configuration),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        assert!(
            suggestions.iter().any(|s| s.reason == "manifest_context"),
            "configuration role should suggest a manifest"
        );
    }

    #[test]
    fn complementary_suggestions_for_changelog_role() {
        let groups = vec![make_group(
            RepoResultGroupKind::Changelog,
            vec![{
                let mut card = make_card(
                    "CHANGELOG.md",
                    "https://github.com/foo/bar/blob/main/CHANGELOG.md",
                );
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("CHANGELOG.md".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Changelog),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        assert!(
            suggestions.iter().any(|s| s.reason == "changelog_source"),
            "changelog role should suggest itself as changelog source"
        );
    }

    #[test]
    fn complementary_suggestions_skip_cards_without_code_evidence() {
        let groups = vec![make_group(
            RepoResultGroupKind::OfficialDocs,
            vec![make_card("Docs", "https://docs.example.com")],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        assert!(
            suggestions.is_empty(),
            "cards without code_evidence should produce no complementary suggestions"
        );
    }

    #[test]
    fn build_raw_url_encodes_reserved_characters() {
        assert_eq!(
            build_raw_url(CodeHost::Github, "owner", "repo", "main", "docs/c#.md"),
            "https://raw.githubusercontent.com/owner/repo/main/docs/c%23.md"
        );
        assert_eq!(
            build_raw_url(CodeHost::Gitlab, "group", "repo", "main", "docs/a?b.md"),
            "https://gitlab.com/group/repo/-/raw/main/docs/a%3Fb.md"
        );
        assert_eq!(
            build_raw_url(CodeHost::Codeberg, "owner", "repo", "main", "docs/100%.md"),
            "https://codeberg.org/owner/repo/raw/branch/main/docs/100%25.md"
        );
        let fallback = build_raw_url(CodeHost::Gitea, "owner", "repo", "main", "docs/c#.md");
        assert_eq!(
            fallback,
            "https://github.com/owner/repo/blob/main/docs/c%23.md"
        );
    }

    #[test]
    fn complementary_suggestions_use_raw_url_for_github() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card =
                    make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("src/lib.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        for s in &suggestions {
            assert!(
                s.url.contains("raw.githubusercontent.com"),
                "GitHub complementary suggestions should use raw.githubusercontent.com URLs, got: {}",
                s.url
            );
        }
    }

    #[test]
    fn complementary_suggestions_for_gitlab_use_correct_raw_url() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card = make_card(
                    "lib.rs",
                    "https://gitlab.com/group/project/-/blob/main/src/lib.rs",
                );
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Gitlab),
                    owner: Some("group".to_string()),
                    repo: Some("project".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("src/lib.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        for s in &suggestions {
            assert!(
                s.url.contains("gitlab.com") && s.url.contains("/raw/"),
                "GitLab complementary suggestions should use gitlab.com/.../raw/ URLs, got: {}",
                s.url
            );
        }
    }

    #[test]
    fn complementary_suggestions_prefer_repo_fetch_tool() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card =
                    make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("src/lib.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        for s in &suggestions {
            if s.reason != "changelog_source" {
                assert_eq!(
                    s.preferred_tool.as_deref(),
                    Some("fetch"),
                    "non-changelog complementary suggestions should prefer fetch"
                );
            }
        }
    }

    #[test]
    fn complementary_suggestions_link_to_source_card() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card =
                    make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                card.stable_id = Some("src_abc123".to_string());
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("src/lib.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        for s in &suggestions {
            assert_eq!(
                s.source_id.as_deref(),
                Some("src_abc123"),
                "complementary suggestions should link back to the source card"
            );
        }
    }

    #[test]
    fn complementary_suggestions_dedup_per_manifest() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![
                {
                    let mut card =
                        make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                    card.metadata.code_evidence = Some(CodeEvidence {
                        host: Some(CodeHost::Github),
                        owner: Some("foo".to_string()),
                        repo: Some("bar".to_string()),
                        ref_name: Some("main".to_string()),
                        path: Some("src/lib.rs".to_string()),
                        source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                        ..Default::default()
                    });
                    card
                },
                {
                    let mut card = make_card(
                        "util.rs",
                        "https://github.com/foo/bar/blob/main/src/util.rs",
                    );
                    card.metadata.code_evidence = Some(CodeEvidence {
                        host: Some(CodeHost::Github),
                        owner: Some("foo".to_string()),
                        repo: Some("bar".to_string()),
                        ref_name: Some("main".to_string()),
                        path: Some("src/util.rs".to_string()),
                        source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                        ..Default::default()
                    });
                    card
                },
            ],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        let manifest_count = suggestions
            .iter()
            .filter(|s| s.reason == "manifest_context")
            .count();
        assert_eq!(
            manifest_count, 2,
            "each implementation card should get its own manifest suggestion, got {manifest_count}"
        );
    }

    #[test]
    fn all_suggested_fetches_have_reason_code() {
        let groups = vec![
            make_group(
                RepoResultGroupKind::OfficialDocs,
                vec![make_card("Docs", "https://docs.example.com/api")],
            ),
            make_group(
                RepoResultGroupKind::SourceFiles,
                vec![make_card(
                    "Source",
                    "https://github.com/foo/bar/blob/main/src/lib.rs",
                )],
            ),
            make_group(
                RepoResultGroupKind::Issues,
                vec![make_card("Issue #1", "https://github.com/foo/bar/issues/1")],
            ),
            make_group(
                RepoResultGroupKind::Releases,
                vec![make_card(
                    "Release v1.0",
                    "https://github.com/foo/bar/releases/tag/v1.0",
                )],
            ),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);

        for fetch in &fetches {
            assert!(
                fetch.reason_code.is_some(),
                "reason_code should be populated for all fetches, missing on: {} (group {:?})",
                fetch.url,
                fetch.group
            );
        }
    }

    #[test]
    fn complementary_suggestions_have_reason_code() {
        let groups = vec![make_group(
            RepoResultGroupKind::SourceFiles,
            vec![{
                let mut card =
                    make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                card.metadata.code_evidence = Some(CodeEvidence {
                    host: Some(CodeHost::Github),
                    owner: Some("foo".to_string()),
                    repo: Some("bar".to_string()),
                    ref_name: Some("main".to_string()),
                    path: Some("src/lib.rs".to_string()),
                    source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                    ..Default::default()
                });
                card
            }],
        )];
        let suggestions = generate_complementary_suggestions(&groups);
        for s in &suggestions {
            assert!(
                s.reason_code.is_some(),
                "reason_code should be populated for all complementary suggestions, missing on: {} (reason: {})",
                s.url,
                s.reason
            );
        }
    }

    #[test]
    fn complementary_suggestions_rank_after_scored_candidates() {
        let groups = vec![
            make_group(
                RepoResultGroupKind::OfficialDocs,
                vec![make_card("Docs", "https://docs.example.com/api")],
            ),
            make_group(
                RepoResultGroupKind::SourceFiles,
                vec![{
                    let mut card =
                        make_card("lib.rs", "https://github.com/foo/bar/blob/main/src/lib.rs");
                    card.metadata.code_evidence = Some(CodeEvidence {
                        host: Some(CodeHost::Github),
                        owner: Some("foo".to_string()),
                        repo: Some("bar".to_string()),
                        ref_name: Some("main".to_string()),
                        path: Some("src/lib.rs".to_string()),
                        source_role: Some(crate::core::code_evidence::SourceRole::Implementation),
                        ..Default::default()
                    });
                    card
                }],
            ),
        ];
        let hints = crate::core::repo_query::RepoQueryHints::default();
        let fetches = generate_suggested_fetches(&groups, &hints);
        let scored: Vec<&RepoSuggestedFetch> =
            fetches.iter().filter(|f| f.score.is_some()).collect();
        let complementary: Vec<&RepoSuggestedFetch> =
            fetches.iter().filter(|f| f.score.is_none()).collect();
        assert!(
            !scored.is_empty(),
            "fixture must produce scored suggestions"
        );
        assert!(
            !complementary.is_empty(),
            "fixture must produce complementary suggestions"
        );
        let max_scored = scored.iter().map(|f| f.priority).max().expect("max");
        let min_complementary = complementary.iter().map(|f| f.priority).min().expect("min");
        assert!(
            min_complementary > max_scored,
            "complementary priorities must follow scored ones: scored max {max_scored}, complementary min {min_complementary}"
        );
        let mut expected = max_scored;
        for suggestion in &complementary {
            expected = expected.saturating_add(1);
            assert_eq!(suggestion.priority, expected);
        }
    }
}

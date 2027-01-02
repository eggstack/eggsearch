use crate::core::package::PackageEcosystem;

/// Compare two version strings for the given ecosystem.
/// Returns None if versions cannot be compared reliably.
pub fn compare_versions_for_ecosystem(
    ecosystem: &PackageEcosystem,
    a: &str,
    b: &str,
) -> Option<std::cmp::Ordering> {
    match ecosystem {
        PackageEcosystem::CratesIo
        | PackageEcosystem::Npm
        | PackageEcosystem::Go
        | PackageEcosystem::Nuget
        | PackageEcosystem::Rubygems
        | PackageEcosystem::Packagist
        | PackageEcosystem::Pypi => compare_semver_like(a, b),

        PackageEcosystem::Maven => compare_maven(a, b),

        PackageEcosystem::Oci | PackageEcosystem::GithubActions => {
            if a == b {
                Some(std::cmp::Ordering::Equal)
            } else {
                None
            }
        }
    }
}

/// Check if a version satisfies a range expression.
/// Returns None if the range cannot be evaluated.
pub fn version_satisfies_range(
    ecosystem: &PackageEcosystem,
    version: &str,
    range: &str,
) -> Option<bool> {
    match ecosystem {
        PackageEcosystem::CratesIo
        | PackageEcosystem::Npm
        | PackageEcosystem::Go
        | PackageEcosystem::Nuget
        | PackageEcosystem::Rubygems
        | PackageEcosystem::Packagist
        | PackageEcosystem::Pypi => evaluate_semver_range(version, range),

        PackageEcosystem::Maven => evaluate_maven_range(version, range),

        PackageEcosystem::Oci | PackageEcosystem::GithubActions => Some(range.trim() == version),
    }
}

/// Parsed ordering suffix for a semver-like or PEP 440 version.
#[derive(Debug, Clone, PartialEq, Eq)]
struct VersionSuffix {
    rank: u8,
    number: Option<u64>,
    label: String,
}

struct ParsedVersion {
    segments: Vec<u64>,
    suffix: Option<VersionSuffix>,
}

fn parse_numeric_segments(core: &str) -> Option<Vec<u64>> {
    if core.is_empty() {
        return None;
    }
    let mut segments = Vec::new();
    for part in core.split('.') {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        segments.push(part.parse().ok()?);
    }
    if segments.is_empty() {
        None
    } else {
        Some(segments)
    }
}

fn parse_version_suffix(raw: &str, hyphenated: bool) -> Option<VersionSuffix> {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return None;
    }
    let digits_start = lower
        .rfind(|c: char| !c.is_ascii_digit())
        .map(|index| index + 1)
        .unwrap_or(0);
    let (tag_part, digits) = lower.split_at(digits_start);
    let tag = tag_part.trim_matches(|c| c == '.' || c == '-' || c == '_');
    let number = if digits.is_empty() {
        None
    } else {
        Some(digits.parse::<u64>().ok()?)
    };
    if tag.is_empty() {
        if hyphenated && number.is_some() {
            return Some(VersionSuffix {
                rank: 0,
                number,
                label: lower,
            });
        }
        return None;
    }
    let rank = match tag {
        "dev" => 1,
        "a" | "alpha" => 2,
        "b" | "beta" => 3,
        "c" | "rc" | "pre" | "preview" => 4,
        "post" | "rev" | "r" => 7,
        _ if hyphenated && tag.chars().all(|c| c.is_ascii_alphabetic()) => 5,
        _ => return None,
    };
    Some(VersionSuffix {
        rank,
        number,
        label: tag.to_string(),
    })
}

/// Parse a semver-like or PEP 440 version into numeric core segments and an
/// optional pre-release, development, or post-release suffix; build metadata is
/// ignored and non-numeric cores or unknown inline suffixes return None.
fn parse_version_parts(version: &str) -> Option<ParsedVersion> {
    let v = version.trim().trim_start_matches('v');
    let v = v.split('+').next().unwrap_or(v);
    if v.is_empty() {
        return None;
    }
    if let Some((core, suffix)) = v.split_once('-') {
        let segments = parse_numeric_segments(core)?;
        let suffix = parse_version_suffix(suffix, true)?;
        return Some(ParsedVersion {
            segments,
            suffix: Some(suffix),
        });
    }
    let parts: Vec<&str> = v.split('.').collect();
    let mut segments = Vec::new();
    let mut suffix = None;
    for (index, part) in parts.iter().enumerate() {
        if part.is_empty() {
            return None;
        }
        if part.chars().all(|c| c.is_ascii_digit()) {
            segments.push(part.parse().ok()?);
            continue;
        }
        let digit_len = part
            .bytes()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digit_len == 0 {
            if segments.is_empty() {
                return None;
            }
            let raw = parts[index..].join(".");
            suffix = Some(parse_version_suffix(&raw, false)?);
            break;
        }
        let (digits, rest) = part.split_at(digit_len);
        segments.push(digits.parse().ok()?);
        let mut raw = rest.to_string();
        for later in &parts[index + 1..] {
            raw.push('.');
            raw.push_str(later);
        }
        suffix = Some(parse_version_suffix(&raw, false)?);
        break;
    }
    if segments.is_empty() {
        return None;
    }
    Some(ParsedVersion { segments, suffix })
}

const RELEASE_RANK: u8 = 6;

fn compare_version_suffixes(
    a: Option<&VersionSuffix>,
    b: Option<&VersionSuffix>,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a, b) {
        (None, None) => Ordering::Equal,
        (Some(a), None) => a.rank.cmp(&RELEASE_RANK),
        (None, Some(b)) => RELEASE_RANK.cmp(&b.rank),
        (Some(a), Some(b)) => a
            .rank
            .cmp(&b.rank)
            .then_with(|| a.number.unwrap_or(0).cmp(&b.number.unwrap_or(0)))
            .then_with(|| a.label.cmp(&b.label)),
    }
}

/// Compare two semver-like version strings.
///
/// Missing segments are padded with zeros so `1.2 == 1.2.0`. Pre-release and
/// development suffixes order below the corresponding release
/// (`2.0.0rc1 < 2.0.0`), post-release suffixes above it
/// (`1.0.post1 > 1.0`).
fn compare_semver_like(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let a = parse_version_parts(a)?;
    let b = parse_version_parts(b)?;

    let len = a.segments.len().max(b.segments.len());
    for i in 0..len {
        let a_val = a.segments.get(i).copied().unwrap_or(0);
        let b_val = b.segments.get(i).copied().unwrap_or(0);
        match a_val.cmp(&b_val) {
            std::cmp::Ordering::Equal => continue,
            other => return Some(other),
        }
    }

    Some(compare_version_suffixes(
        a.suffix.as_ref(),
        b.suffix.as_ref(),
    ))
}

/// Canonicalize a Maven qualifier: `final`/`ga`/`release` all collapse
/// to the empty (release) qualifier; others lowercase.
fn normalize_maven_qualifier(qualifier: &str) -> String {
    let lower = qualifier.to_ascii_lowercase();
    match lower.as_str() {
        "" | "final" | "ga" | "release" => String::new(),
        _ => lower,
    }
}

/// Split a normalized Maven qualifier into its known rank and optional numeric
/// suffix; unknown qualifiers rank with release and tie-break lexically.
fn maven_qualifier_key(qualifier: &str) -> (u8, Option<u64>) {
    if qualifier.is_empty() {
        return (5, None);
    }
    let prefixes: [(&str, u8); 10] = [
        ("milestone", 2),
        ("snapshot", 4),
        ("alpha", 0),
        ("beta", 1),
        ("rc", 3),
        ("cr", 3),
        ("sp", 6),
        ("a", 0),
        ("b", 1),
        ("m", 2),
    ];
    for (prefix, rank) in prefixes {
        let Some(rest) = qualifier.strip_prefix(prefix) else {
            continue;
        };
        let Some(number) = parse_maven_qualifier_number(rest) else {
            continue;
        };
        return (rank, number);
    }
    (5, None)
}

fn parse_maven_qualifier_number(rest: &str) -> Option<Option<u64>> {
    if rest.is_empty() {
        return Some(None);
    }
    let digits = rest
        .strip_prefix('-')
        .or_else(|| rest.strip_prefix('.'))
        .or_else(|| rest.strip_prefix('_'))
        .unwrap_or(rest);
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok().map(Some)
}

/// Parse a Maven version into numeric segments plus a normalized
/// trailing qualifier. Tokens are split on `.`, `-`, `_`, and `+`;
/// leading numeric tokens form the segments and the first non-numeric
/// token starts the qualifier. Returns None when there is no numeric
/// segment.
fn parse_maven_version(version: &str) -> Option<(Vec<u64>, String)> {
    let v = version.trim().trim_start_matches('v');
    if v.is_empty() {
        return None;
    }
    let mut segments = Vec::new();
    let mut qualifier_tokens: Vec<&str> = Vec::new();
    for token in v.split(['.', '-', '_', '+']) {
        if qualifier_tokens.is_empty() {
            if let Ok(n) = token.parse::<u64>() {
                segments.push(n);
                continue;
            }
        }
        qualifier_tokens.push(token);
    }
    if segments.is_empty() {
        return None;
    }
    Some((
        segments,
        normalize_maven_qualifier(&qualifier_tokens.join("-")),
    ))
}

/// Compare Maven versions: numeric cores first (zero-padded), then qualifier
/// ordering (`alpha < beta < milestone < rc < snapshot < release/final < sp`)
/// with numeric suffixes ranked within a qualifier; no numeric core returns None.
fn compare_maven(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let (a_parts, a_q) = parse_maven_version(a)?;
    let (b_parts, b_q) = parse_maven_version(b)?;

    let len = a_parts.len().max(b_parts.len());
    for i in 0..len {
        let a_val = a_parts.get(i).copied().unwrap_or(0);
        let b_val = b_parts.get(i).copied().unwrap_or(0);
        match a_val.cmp(&b_val) {
            std::cmp::Ordering::Equal => continue,
            other => return Some(other),
        }
    }

    let (a_rank, a_num) = maven_qualifier_key(&a_q);
    let (b_rank, b_num) = maven_qualifier_key(&b_q);
    let rank_ord = a_rank.cmp(&b_rank);
    Some(if rank_ord != std::cmp::Ordering::Equal {
        rank_ord
    } else if a_rank == 5 {
        a_q.cmp(&b_q)
    } else {
        match (a_num, b_num) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a_q.cmp(&b_q),
        }
    })
}

/// Evaluate a range expression against the given comparator.
/// Supports: exact, >=, >, <=, <, !=, and comma-separated intersections.
fn evaluate_range<F>(version: &str, range: &str, compare: F) -> Option<bool>
where
    F: Fn(&str, &str) -> Option<std::cmp::Ordering>,
{
    let range = range.trim();
    if range.is_empty() {
        return None;
    }

    if !range.contains(['>', '<', '=', '!', ',']) {
        return compare(version, range).map(|ord| ord == std::cmp::Ordering::Equal);
    }

    let mut saw_clause = false;
    let mut saw_unknown = false;
    for part in range.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        saw_clause = true;

        let satisfied = if let Some(ver) = part.strip_prefix(">=") {
            compare(version, ver.trim()).map(|ord| ord != std::cmp::Ordering::Less)
        } else if let Some(ver) = part.strip_prefix('>') {
            compare(version, ver.trim()).map(|ord| ord == std::cmp::Ordering::Greater)
        } else if let Some(ver) = part.strip_prefix("<=") {
            compare(version, ver.trim()).map(|ord| ord != std::cmp::Ordering::Greater)
        } else if let Some(ver) = part.strip_prefix('<') {
            compare(version, ver.trim()).map(|ord| ord == std::cmp::Ordering::Less)
        } else if let Some(ver) = part.strip_prefix("!=") {
            compare(version, ver.trim()).map(|ord| ord != std::cmp::Ordering::Equal)
        } else if let Some(ver) = part.strip_prefix('=') {
            compare(version, ver.trim()).map(|ord| ord == std::cmp::Ordering::Equal)
        } else {
            None
        };

        match satisfied {
            Some(false) => return Some(false),
            None => saw_unknown = true,
            Some(true) => {}
        }
    }

    if !saw_clause || saw_unknown {
        None
    } else {
        Some(true)
    }
}

/// Evaluate a semver range expression.
fn evaluate_semver_range(version: &str, range: &str) -> Option<bool> {
    evaluate_range(version, range, compare_semver_like)
}

/// Evaluate a Maven range expression.
fn evaluate_maven_range(version: &str, range: &str) -> Option<bool> {
    evaluate_range(version, range, compare_maven)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_equal() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::CratesIo, "1.0.0", "1.0.0"),
            Some(std::cmp::Ordering::Equal)
        );
    }

    #[test]
    fn semver_greater() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Npm, "2.0.0", "1.0.0"),
            Some(std::cmp::Ordering::Greater)
        );
    }

    #[test]
    fn semver_less() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Go, "1.0.0", "2.0.0"),
            Some(std::cmp::Ordering::Less)
        );
    }

    #[test]
    fn oci_exact_match() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Oci, "v1.2.3", "v1.2.3"),
            Some(std::cmp::Ordering::Equal)
        );
    }

    #[test]
    fn oci_no_partial() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Oci, "v1.2.3", "v1.2.4"),
            None
        );
    }

    #[test]
    fn range_exact() {
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "1.5.0", "1.5.0"),
            Some(true)
        );
    }

    #[test]
    fn range_gte() {
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "1.5.0", ">= 1.0.0"),
            Some(true)
        );
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "0.9.0", ">= 1.0.0"),
            Some(false)
        );
    }

    #[test]
    fn range_lt() {
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "1.5.0", "< 2.0.0"),
            Some(true)
        );
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "2.0.0", "< 2.0.0"),
            Some(false)
        );
    }

    #[test]
    fn range_intersection() {
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::Npm, "1.5.0", ">= 1.0.0, < 2.0.0"),
            Some(true)
        );
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::Npm, "2.5.0", ">= 1.0.0, < 2.0.0"),
            Some(false)
        );
    }

    #[test]
    fn range_not_equal() {
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "1.5.0", "!= 1.5.0"),
            Some(false)
        );
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::CratesIo, "1.5.1", "!= 1.5.0"),
            Some(true)
        );
    }

    #[test]
    fn unparseable_version_returns_none() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::CratesIo, "not-a-version", "1.0.0"),
            None
        );
    }

    #[test]
    fn missing_segments_padded_with_zeros() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Npm, "1.2", "1.2.0"),
            Some(std::cmp::Ordering::Equal)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Pypi, "1.2", "1.2.1"),
            Some(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::CratesIo, "1.10", "1.9"),
            Some(std::cmp::Ordering::Greater)
        );
    }

    #[test]
    fn prerelease_orders_below_release() {
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Npm, "2.0.0-beta", "2.0.0"),
            Some(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&PackageEcosystem::Npm, "2.0.0", "2.0.0-beta"),
            Some(std::cmp::Ordering::Greater)
        );
        assert_eq!(
            version_satisfies_range(&PackageEcosystem::Npm, "2.0.0-beta", "< 2.0.0"),
            Some(true)
        );
    }

    #[test]
    fn prerelease_tags_compare_lexically() {
        assert_eq!(
            compare_versions_for_ecosystem(
                &PackageEcosystem::CratesIo,
                "2.0.0-alpha",
                "2.0.0-beta"
            ),
            Some(std::cmp::Ordering::Less)
        );
    }

    #[test]
    fn inline_prerelease_and_post_release_order() {
        use std::cmp::Ordering;
        let pypi = PackageEcosystem::Pypi;
        assert_eq!(
            compare_versions_for_ecosystem(&pypi, "2.0.0rc1", "2.0.0"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&pypi, "1.0.post1", "1.0"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&pypi, "1.0.post1", "1.0.post2"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&pypi, "1.0a1", "1.0b1"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&pypi, "1.0.dev1", "1.0a1"),
            Some(Ordering::Less)
        );
        assert_eq!(
            version_satisfies_range(&pypi, "2.0.0rc1", "< 2.0.0"),
            Some(true)
        );
    }

    #[test]
    fn unsupported_range_syntax_returns_none() {
        let npm = PackageEcosystem::Npm;
        assert_eq!(version_satisfies_range(&npm, "1.5.0", "^1.0.0"), None);
        assert_eq!(version_satisfies_range(&npm, "1.5.0", "~1.0.0"), None);
    }

    #[test]
    fn maven_qualifier_numeric_suffixes_order_below_release() {
        use std::cmp::Ordering;
        let maven = PackageEcosystem::Maven;
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-rc1", "1.0"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-alpha-1", "1.0"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-rc1", "1.0-rc2"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-rc2", "1.0-rc10"),
            Some(Ordering::Less)
        );
        assert_eq!(
            version_satisfies_range(&maven, "1.0-rc1", "< 1.0"),
            Some(true)
        );
    }

    #[test]
    fn maven_qualifier_ordering() {
        let maven = PackageEcosystem::Maven;
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-alpha", "1.0-beta"),
            Some(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-beta", "1.0-rc"),
            Some(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-rc", "1.0"),
            Some(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-snapshot", "1.0"),
            Some(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&maven, "1.0-final", "1.0"),
            Some(std::cmp::Ordering::Equal)
        );
        assert_eq!(
            version_satisfies_range(&maven, "1.0-alpha", "< 1.0"),
            Some(true)
        );
    }

    #[test]
    fn hyphenated_numeric_prerelease_orders_numerically_below_named_tags() {
        use std::cmp::Ordering;
        let npm = PackageEcosystem::Npm;
        assert_eq!(
            compare_versions_for_ecosystem(&npm, "1.0.0-10", "1.0.0-2"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&npm, "1.0.0-2", "1.0.0-beta"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&npm, "1.0.0-2", "1.0.0-rc1"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&npm, "1.0.0-rc1", "1.0.0"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions_for_ecosystem(&npm, "1.0.0-2", "1.0.0"),
            Some(Ordering::Less)
        );
    }

    #[test]
    fn range_conjunction_is_order_independent_and_rejects_empty_clauses() {
        let npm = PackageEcosystem::Npm;
        assert_eq!(version_satisfies_range(&npm, "1.0.0", ","), None);
        assert_eq!(
            version_satisfies_range(&npm, "1.5.0", ">= banana, > 2.0.0"),
            Some(false)
        );
        assert_eq!(
            version_satisfies_range(&npm, "1.5.0", "> 2.0.0, >= banana"),
            Some(false)
        );
        assert_eq!(
            version_satisfies_range(&npm, "1.5.0", ">= 1.0.0, banana"),
            None
        );
        assert_eq!(
            version_satisfies_range(&npm, "1.5.0", "banana, >= 1.0.0"),
            None
        );
    }
}

use std::time::Duration;

use eggfetch_core::Client;

use super::error::EngineError;
use super::models::{ResultMetadata, SearchResult};
use crate::core::package::{PackageCoordinate, PackageEcosystem};

pub async fn search(
    client: &Client,
    query: &str,
    max_results: usize,
    timeout: Duration,
) -> Result<Vec<SearchResult>, EngineError> {
    if max_results == 0 {
        return Ok(Vec::new());
    }

    let (group, artifact, version) = parse_maven_query(query);
    if artifact.is_empty() {
        return Ok(Vec::new());
    }

    let coord = PackageCoordinate {
        ecosystem: PackageEcosystem::Maven,
        name: artifact,
        namespace: if group.is_empty() { None } else { Some(group) },
        version,
        version_requirement: None,
    };

    let resolution =
        crate::meta::package_resolver::resolve_package(client, &coord, Some(timeout)).await;

    Ok(vec![resolution_to_result(&resolution)])
}

fn parse_maven_query(query: &str) -> (String, String, Option<String>) {
    let trimmed = query.trim();

    let (coord_part, explicit_version) = if let Some(pos) = trimmed.rfind('@') {
        let version = trimmed[pos + 1..].trim();
        (
            trimmed[..pos].trim().to_string(),
            (!version.is_empty()).then(|| version.to_string()),
        )
    } else if let Some(pos) = trimmed.rfind(" version:") {
        let version = trimmed[pos + 9..].trim();
        (
            trimmed[..pos].trim().to_string(),
            (!version.is_empty()).then(|| version.to_string()),
        )
    } else {
        (trimmed.to_string(), None)
    };

    let segments: Vec<&str> = coord_part.split(':').map(str::trim).collect();
    let (group, artifact, coordinate_version) = match segments.as_slice() {
        [group, artifact, version] => (
            (*group).to_string(),
            (*artifact).to_string(),
            (!version.is_empty()).then(|| (*version).to_string()),
        ),
        [first, second] => {
            if explicit_version.is_none()
                && second.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                (
                    String::new(),
                    (*first).to_string(),
                    Some((*second).to_string()),
                )
            } else {
                ((*first).to_string(), (*second).to_string(), None)
            }
        }
        [single] => (String::new(), (*single).to_string(), None),
        _ => {
            let (coords, trailing_version) = match segments.split_last() {
                Some((last, rest)) if last.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                    (rest, Some((*last).to_string()))
                }
                _ => (&segments[..], None),
            };
            let group = coords.first().copied().unwrap_or("").to_string();
            let artifact = coords
                .get(1..)
                .map(|parts| parts.join(":"))
                .unwrap_or_default();
            (group, artifact, trailing_version)
        }
    };

    (group, artifact, explicit_version.or(coordinate_version))
}

fn resolution_to_result(resolution: &crate::core::package::PackageResolution) -> SearchResult {
    let name = &resolution.coordinate.name;
    let group_display = resolution
        .coordinate
        .namespace
        .as_deref()
        .unwrap_or("unknown");
    let version_display = resolution
        .resolved_version
        .as_deref()
        .or(resolution.latest_version.as_deref())
        .unwrap_or("unknown");

    let title = format!("{group_display}:{name} {version_display}");

    let mut snippet_parts = Vec::new();
    if let Some(ref repo) = resolution.source_repository_url {
        snippet_parts.push(format!("Repository: {repo}"));
    }
    if let Some(ref docs) = resolution.docs_url {
        snippet_parts.push(format!("Docs: {docs}"));
    }
    for w in &resolution.warnings {
        snippet_parts.push(format!("Warning: {w}"));
    }

    let url = resolution
        .registry_url
        .clone()
        .unwrap_or_else(|| format!("https://central.sonatype.com/artifact/{group_display}/{name}"));

    SearchResult {
        title,
        url,
        snippet: if snippet_parts.is_empty() {
            None
        } else {
            Some(snippet_parts.join(" | "))
        },
        source_engine: "maven_central".to_string(),
        excerpts: Vec::new(),
        published_at: None,
        metadata: ResultMetadata::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_maven_query_with_colon() {
        let (group, artifact, version) = parse_maven_query("org.apache:commons-lang3");
        assert_eq!(group, "org.apache");
        assert_eq!(artifact, "commons-lang3");
        assert!(version.is_none());
    }

    #[test]
    fn parse_maven_query_with_version_keyword() {
        let (group, artifact, version) =
            parse_maven_query("org.apache:commons-lang3 version:3.14.0");
        assert_eq!(group, "org.apache");
        assert_eq!(artifact, "commons-lang3");
        assert_eq!(version.as_deref(), Some("3.14.0"));
    }

    #[test]
    fn parse_maven_query_simple_artifact() {
        let (group, artifact, version) = parse_maven_query("commons-lang3");
        assert!(group.is_empty());
        assert_eq!(artifact, "commons-lang3");
        assert!(version.is_none());
    }

    #[test]
    fn parse_maven_query_empty() {
        let (group, artifact, version) = parse_maven_query("");
        assert!(group.is_empty());
        assert!(artifact.is_empty());
        assert!(version.is_none());
    }

    #[test]
    fn parse_maven_query_three_part_release_version() {
        let (group, artifact, version) = parse_maven_query("org.example:lib:RELEASE");
        assert_eq!(group, "org.example");
        assert_eq!(artifact, "lib");
        assert_eq!(version.as_deref(), Some("RELEASE"));
    }

    #[test]
    fn parse_maven_query_three_part_v_prefixed_version() {
        let (group, artifact, version) = parse_maven_query("org.example:lib:v1.0");
        assert_eq!(group, "org.example");
        assert_eq!(artifact, "lib");
        assert_eq!(version.as_deref(), Some("v1.0"));
    }
}

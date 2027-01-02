use eggsearch::core::config::AppConfig;
use std::fs;

fn extract_config_snippets(path: &str) -> Vec<(String, String)> {
    let text = fs::read_to_string(path).expect("failed to read file");
    let lines: Vec<&str> = text.lines().collect();
    let mut snippets = Vec::new();
    let mut i = 0;
    let mut heading = String::new();

    while i < lines.len() {
        let line = lines[i];
        if let Some(h) = line.strip_prefix("# ") {
            heading = h.to_string();
        } else if let Some(h) = line.strip_prefix("## ") {
            heading = h.to_string();
        } else if let Some(h) = line.strip_prefix("### ") {
            heading = h.to_string();
        }

        if line.starts_with("```toml eggsearch-config") && !line.contains("parse-only") {
            i += 1;
            let mut block = String::new();
            while i < lines.len() && lines[i] != "```" {
                block.push_str(lines[i]);
                block.push('\n');
                i += 1;
            }
            let slug: String = heading
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            snippets.push((slug, block));
        }
        i += 1;
    }

    snippets
}

#[test]
fn config_snippets_docs_config() {
    let snippets = extract_config_snippets("docs/config.md");
    assert!(
        !snippets.is_empty(),
        "no config snippets found in docs/config.md"
    );
    for (slug, toml_str) in &snippets {
        let cfg: AppConfig = toml::from_str(toml_str)
            .unwrap_or_else(|e| panic!("TOML parse failed for snippet '{slug}': {e}"));
        cfg.validate()
            .unwrap_or_else(|e| panic!("validate() failed for snippet '{slug}': {e}"));
    }
}

#[test]
fn config_snippets_docs_codegg_integration() {
    let snippets = extract_config_snippets("docs/codegg-integration.md");
    assert!(
        !snippets.is_empty(),
        "no config snippets found in docs/codegg-integration.md"
    );
    for (slug, toml_str) in &snippets {
        let cfg: AppConfig = toml::from_str(toml_str)
            .unwrap_or_else(|e| panic!("TOML parse failed for snippet '{slug}': {e}"));
        cfg.validate()
            .unwrap_or_else(|e| panic!("validate() failed for snippet '{slug}': {e}"));
    }
}

struct ParsedTomlFence {
    file: &'static str,
    heading: String,
    value: toml::Value,
}

struct PinnedSearchTimeout {
    file: &'static str,
    heading: &'static str,
    timeout_ms: i64,
    reason: &'static str,
}

const PINNED_SEARCH_TIMEOUTS: [PinnedSearchTimeout; 4] = [
    PinnedSearchTimeout {
        file: "docs/config.md",
        heading: "Low-Power / Conservative",
        timeout_ms: 6000,
        reason: "constrained-device profile",
    },
    PinnedSearchTimeout {
        file: "docs/codegg-integration.md",
        heading: "Codegg Coding Profile with Local Workspace",
        timeout_ms: 20000,
        reason: "coding and local-workspace profile",
    },
    PinnedSearchTimeout {
        file: "docs/codegg-integration.md",
        heading: "Security-Focused",
        timeout_ms: 20000,
        reason: "security-focused profile",
    },
    PinnedSearchTimeout {
        file: "docs/codegg-integration.md",
        heading: "Research-Focused",
        timeout_ms: 25000,
        reason: "higher-concurrency research profile",
    },
];

fn markdown_heading(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let level = trimmed
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if (1..=6).contains(&level) && trimmed.as_bytes().get(level) == Some(&b' ') {
        Some(trimmed[level..].trim())
    } else {
        None
    }
}

fn opening_fence(line: &str) -> Option<(char, usize, &str)> {
    let trimmed = line.trim_start();
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let length = trimmed
        .chars()
        .take_while(|character| *character == marker)
        .count();
    if length < 3 {
        return None;
    }
    Some((marker, length, &trimmed[length..]))
}

fn is_closing_fence(line: &str, marker: char, minimum_length: usize) -> bool {
    let trimmed = line.trim_start();
    let length = trimmed
        .chars()
        .take_while(|character| *character == marker)
        .count();
    length >= minimum_length && trimmed[length..].trim().is_empty()
}

fn extract_toml_fences(path: &'static str) -> (Vec<ParsedTomlFence>, usize) {
    let text = fs::read_to_string(path).expect("failed to read file");
    let lines: Vec<&str> = text.lines().collect();
    let mut fences = Vec::new();
    let mut skipped_non_toml = 0;
    let mut heading = String::new();
    let mut index = 0;

    while index < lines.len() {
        if let Some(current_heading) = markdown_heading(lines[index]) {
            heading = current_heading.to_string();
        }

        if let Some((marker, minimum_length, info)) = opening_fence(lines[index]) {
            let is_toml = info.starts_with("toml");
            let mut body = String::new();
            index += 1;
            while index < lines.len() && !is_closing_fence(lines[index], marker, minimum_length) {
                if is_toml {
                    body.push_str(lines[index]);
                    body.push(char::from(10));
                }
                index += 1;
            }
            if is_toml {
                match toml::from_str::<toml::Value>(&body) {
                    Ok(value) => fences.push(ParsedTomlFence {
                        file: path,
                        heading: heading.clone(),
                        value,
                    }),
                    Err(_) => skipped_non_toml += 1,
                }
            }
        }
        index += 1;
    }

    (fences, skipped_non_toml)
}

fn documented_table_timeout(
    path: &str,
    section_heading: &str,
    row_labels: &[&str],
    value_cell_index: usize,
) -> i64 {
    let text = fs::read_to_string(path).expect("failed to read file");
    let mut in_section = false;

    for line in text.lines() {
        if let Some(heading) = markdown_heading(line) {
            if in_section {
                break;
            }
            in_section = heading == section_heading;
            continue;
        }
        if !in_section || !line.trim_start().starts_with('|') {
            continue;
        }

        let mut cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.first() == Some(&"") {
            cells.remove(0);
        }
        if cells.last() == Some(&"") {
            cells.pop();
        }
        if cells.len() <= value_cell_index
            || !row_labels
                .iter()
                .enumerate()
                .all(|(index, label)| cells[index].replace(char::from(96), "") == *label)
        {
            continue;
        }

        let normalized = cells[value_cell_index].replace([char::from(96), ','], "");
        return normalized.parse().unwrap_or_else(|error| {
            panic!("invalid timeout cell in {path} under '{section_heading}': {error}")
        });
    }

    panic!("missing timeout row in {path} under '{section_heading}'");
}

#[test]
fn documented_search_timeouts_match_shipped_default_or_pinned_profile() {
    let shipped_default = i64::try_from(AppConfig::default().search.timeout_ms)
        .expect("shipped search timeout does not fit in i64");
    let mut fences = Vec::new();
    let mut skipped_non_toml = 0;
    for path in [
        "docs/config.md",
        "docs/codegg-integration.md",
        "docs/provider-setup.md",
        "architecture/overview.md",
    ] {
        let (mut path_fences, path_skipped) = extract_toml_fences(path);
        fences.append(&mut path_fences);
        skipped_non_toml += path_skipped;
    }

    let attempted_toml_fences = fences.len() + skipped_non_toml;
    let mut pinned_counts = [0usize; PINNED_SEARCH_TIMEOUTS.len()];
    for fence in &fences {
        let Some(search) = fence.value.get("search").and_then(toml::Value::as_table) else {
            continue;
        };
        let Some(timeout_value) = search.get("timeout_ms") else {
            continue;
        };
        let timeout_ms = timeout_value.as_integer().unwrap_or_else(|| {
            panic!(
                "non-integer [search].timeout_ms in {} under '{}'",
                fence.file, fence.heading
            )
        });

        if let Some((index, pinned)) = PINNED_SEARCH_TIMEOUTS
            .iter()
            .enumerate()
            .find(|(_, pinned)| pinned.file == fence.file && pinned.heading == fence.heading)
        {
            assert_eq!(
                timeout_ms, pinned.timeout_ms,
                "pinned [search].timeout_ms changed in {} under '{}' ({})",
                pinned.file, pinned.heading, pinned.reason
            );
            pinned_counts[index] += 1;
        } else {
            assert_eq!(
                timeout_ms, shipped_default,
                "[search].timeout_ms in {} under '{}' must match the shipped default",
                fence.file, fence.heading
            );
        }
    }

    for (index, pinned) in PINNED_SEARCH_TIMEOUTS.iter().enumerate() {
        assert_eq!(
            pinned_counts[index], 1,
            "expected exactly one pinned profile in {} under '{}' ({})",
            pinned.file, pinned.heading, pinned.reason
        );
    }

    assert_eq!(
        documented_table_timeout("docs/config.md", "Search Defaults", &["timeout_ms"], 1),
        shipped_default,
        "Search Defaults table must match the shipped search timeout"
    );
    assert_eq!(
        documented_table_timeout(
            "docs/codegg-integration.md",
            "Timeout Controls",
            &["Search", "timeout_ms"],
            2,
        ),
        shipped_default,
        "Timeout Controls Search row must match the shipped search timeout"
    );

    println!(
        "Inspected {attempted_toml_fences} TOML fences: {} valid TOML blocks; skipped {skipped_non_toml} non-TOML bodies.",
        fences.len()
    );
}

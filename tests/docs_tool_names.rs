use std::fs;

const FILES: &[&str] = &[
    "README.md",
    "docs/config.md",
    "docs/codegg-integration.md",
    "docs/tool-matrix.md",
    "docs/agent-workflows.md",
    "AGENTS.md",
    "architecture/mcp.md",
    "architecture/codegg-contract.md",
];

fn tool_names_from_server() -> Vec<String> {
    let source = fs::read_to_string("src/mcp/server.rs").expect("read server.rs");
    let mut names = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("name = \"") {
            if let Some(end) = rest.find('"') {
                names.push(rest[..end].to_string());
            }
        }
    }
    names.sort();
    names.dedup();
    names.retain(|name| !matches!(name.as_str(), "web_fetch" | "batch_fetch" | "repo_fetch"));
    names
}

const STALE_TOOL_COUNT_FILES: &[&str] = &[
    "README.md",
    "docs/config.md",
    "docs/codegg-integration.md",
    "docs/tool-matrix.md",
    "docs/agent-workflows.md",
    "AGENTS.md",
    "architecture/mcp.md",
    "architecture/codegg-contract.md",
    "skills/eggsearch-architecture/SKILL.md",
];

const STALE_TOOL_COUNT_PHRASES: &[&str] = &[
    "ten stable tools",
    "ten mcp tools",
    "10 tool definitions",
    "ten-tool",
];

fn read_all_docs() -> String {
    let mut combined = String::new();
    for &file in FILES {
        if let Ok(text) = fs::read_to_string(file) {
            combined.push_str(&text);
            combined.push('\n');
        }
    }
    combined
}

fn python_release_smoke_tools(source: &str) -> Vec<String> {
    let set = source
        .split("expected_tools = {")
        .nth(1)
        .expect("release-smoke.sh declares expected tools")
        .split('}')
        .next()
        .unwrap_or_default();
    set.lines()
        .filter_map(|line| {
            line.trim()
                .trim_end_matches(',')
                .strip_prefix('"')
                .and_then(|name| name.strip_suffix('"'))
                .map(str::to_owned)
        })
        .collect()
}

fn powershell_release_smoke_tool_sets(source: &str) -> Vec<Vec<String>> {
    source
        .lines()
        .filter_map(|line| {
            let values = line.split("$ExpectedTools = @(").nth(1)?;
            let values = values.split(')').next()?;
            Some(
                values
                    .split("'")
                    .skip(1)
                    .step_by(2)
                    .map(str::to_owned)
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn tool_names_in_docs() {
    let tools = tool_names_from_server();
    assert_eq!(
        tools.len(),
        9,
        "server.rs must expose exactly nine canonical tools, got: {tools:?}"
    );
    let text = read_all_docs();
    let mut missing = Vec::new();

    for tool in &tools {
        if !text.contains(tool.as_str()) {
            missing.push(tool.clone());
        }
    }

    if !missing.is_empty() {
        panic!("the following MCP tools are not mentioned in any scanned docs: {missing:?}");
    }
}

#[test]
fn stale_tool_count_phrases_are_absent_from_contract_docs_and_architecture_skill() {
    let mut failures = Vec::new();
    for file in STALE_TOOL_COUNT_FILES {
        let text = fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("must read {file} for stale-count guard: {error}"));
        for (index, line) in text.lines().enumerate() {
            let lowered = line.to_lowercase();
            for phrase in STALE_TOOL_COUNT_PHRASES {
                if lowered.contains(phrase) {
                    failures.push(format!(
                        "{file}:{}: stale tool-count phrase `{phrase}`",
                        index + 1
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "stale tool-count claims must not remain:\n{}",
        failures.join("\n")
    );
}

#[test]
fn release_smoke_tool_inventories_match_server() {
    let expected = tool_names_from_server();
    let posix = fs::read_to_string("packaging/release-smoke.sh").expect("read POSIX release smoke");
    let mut posix_tools = python_release_smoke_tools(&posix);
    posix_tools.sort();
    assert_eq!(posix_tools, expected);

    let powershell =
        fs::read_to_string("packaging/release-smoke.ps1").expect("read PowerShell release smoke");
    let mut powershell_sets = powershell_release_smoke_tool_sets(&powershell);
    assert_eq!(powershell_sets.len(), 2);
    for tools in &mut powershell_sets {
        tools.sort();
        assert_eq!(tools, &expected);
    }
}

#[test]
fn no_phantom_tool_names_in_docs() {
    let tools = tool_names_from_server();
    let text = read_all_docs();
    assert!(
        !text.contains("tool_search"),
        "`tool_search` is a CodeGG-native concept, not an eggsearch MCP tool"
    );
    let mut phantom = Vec::new();
    for token in text.split('`') {
        let token = token.trim();
        if token.is_empty() || !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let is_tool_like = token.ends_with("_search")
            || token.ends_with("_fetch")
            || token == "repo_map"
            || token == "provider_status"
            || token == "build_evidence_bundle";
        if is_tool_like
            && !tools.iter().any(|t| t == token)
            && !matches!(
                token,
                "generic_search" | "safe_search" | "web_fetch" | "batch_fetch" | "repo_fetch"
            )
        {
            phantom.push(token.to_string());
        }
    }
    phantom.sort();
    phantom.dedup();
    assert!(
        phantom.is_empty(),
        "phantom tool-like names in docs (not registered MCP tools): {phantom:?}"
    );
}

/// The callable aliases the crate registers but never advertises.
const CALLABLE_ALIASES: &[&str] = &["web_fetch", "batch_fetch", "repo_fetch"];

#[test]
fn the_crate_inventory_names_the_canonical_tools_and_the_aliases() {
    let source = fs::read_to_string("src/lib.rs").expect("read the crate root");
    let tools = tool_names_from_server();

    let start = source
        .find("nine canonical tools")
        .expect("the crate inventory states the canonical tool count");
    let inventory = &source[start..];
    let inventory = inventory.split(". ").next().unwrap_or("");

    let mut named: Vec<String> = Vec::new();
    for token in inventory.split('`') {
        let token = token.trim();
        if token.is_empty() || !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        named.push(token.to_string());
    }
    named.sort();
    named.dedup();
    let mut expected = tools.clone();
    expected.sort();
    assert_eq!(
        named, expected,
        "the crate inventory must name exactly the nine canonical tools"
    );

    for alias in CALLABLE_ALIASES {
        assert!(
            source.contains(&format!("`{alias}`")),
            "the crate inventory must name the callable alias `{alias}`"
        );
    }
}

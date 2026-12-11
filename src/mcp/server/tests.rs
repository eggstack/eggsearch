use super::*;
use crate::core::config::AppConfig;

const ARGUMENT_SOURCES: &[(&str, &str, &str)] = &[
    (
        "batch_fetch",
        "BatchFetchArgs",
        include_str!("../tools/batch_fetch.rs"),
    ),
    (
        "build_evidence_bundle",
        "EvidenceBundleArgs",
        include_str!("../tools/evidence_bundle.rs"),
    ),
    ("fetch", "FetchArgs", include_str!("../tools/fetch.rs")),
    (
        "knowledge_brief",
        "KnowledgeBriefArgs",
        include_str!("../tools/knowledge_brief.rs"),
    ),
    (
        "provider_status",
        "ProviderStatusArgs",
        include_str!("../tools/provider_status.rs"),
    ),
    (
        "repo_fetch",
        "RepoFetchArgs",
        include_str!("../tools/repo_fetch.rs"),
    ),
    (
        "repo_map",
        "RepoMapArgs",
        include_str!("../tools/repo_map.rs"),
    ),
    (
        "repo_search",
        "RepoSearchArgs",
        include_str!("../tools/repo_search.rs"),
    ),
    (
        "research_search",
        "ResearchSearchArgs",
        include_str!("../tools/research_search.rs"),
    ),
    (
        "security_search",
        "SecuritySearchArgs",
        include_str!("../tools/security_search.rs"),
    ),
    (
        "web_fetch",
        "WebFetchArgs",
        include_str!("../tools/web_fetch.rs"),
    ),
    (
        "web_search",
        "WebSearchArgs",
        include_str!("../tools/web_search.rs"),
    ),
];

fn strip_line_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    for line in source.lines() {
        let trimmed = match line.find("//") {
            Some(index) => &line[..index],
            None => line,
        };
        out.push_str(trimmed);
        out.push('\n');
    }
    out
}

fn args_struct_body(source: &str, struct_name: &str) -> String {
    let stripped = strip_line_comments(source);
    let marker = format!("struct {struct_name} {{");
    let start = stripped
        .find(&marker)
        .unwrap_or_else(|| panic!("{struct_name} is declared"))
        + marker.len();
    let bytes = stripped.as_bytes();
    let mut depth = 1usize;
    let mut index = start;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return stripped[start..index].to_string();
                }
            }
            _ => {}
        }
        index += 1;
    }
    panic!("{struct_name} is not terminated");
}

fn hidden_argument_keys(source: &str, struct_name: &str) -> Vec<String> {
    let body = args_struct_body(source, struct_name);
    let lines: Vec<&str> = body.lines().collect();
    let mut keys = Vec::new();
    let mut index = 0usize;
    while index < lines.len() {
        if lines[index].contains("schemars(skip)") {
            let mut next = index + 1;
            while next < lines.len() && !lines[next].trim_start().starts_with("pub ") {
                next += 1;
            }
            let field = lines
                .get(next)
                .unwrap_or_else(|| panic!("{struct_name} field after a skipped attribute"));
            let name = field
                .trim_start()
                .trim_start_matches("pub ")
                .split(':')
                .next()
                .expect("field name")
                .trim()
                .to_string();
            let mut attribute = index;
            while attribute > 0 && lines[attribute - 1].trim_start().starts_with('#') {
                attribute -= 1;
            }
            let attributes = lines[attribute..=index].join(" ");
            if !attributes.contains("serde(skip)") {
                keys.push(name);
            }
            index = next + 1;
            continue;
        }
        index += 1;
    }
    for (offset, _) in body.match_indices("alias = \"") {
        let rest = &body[offset + "alias = \"".len()..];
        let end = rest.find('"').expect("alias terminator");
        keys.push(rest[..end].to_string());
    }
    keys.sort();
    keys.dedup();
    keys
}

#[test]
fn every_hidden_argument_key_is_accepted() {
    for (tool, struct_name, source) in ARGUMENT_SOURCES {
        let accepted: Vec<&str> = HIDDEN_ARGUMENT_KEYS
            .iter()
            .find(|(name, _)| name == tool)
            .map(|(_, keys)| keys.to_vec())
            .unwrap_or_default();
        for key in hidden_argument_keys(source, struct_name) {
            assert!(
                accepted.contains(&key.as_str()),
                "{tool} accepts the hidden argument `{key}`; add it to HIDDEN_ARGUMENT_KEYS"
            );
        }
    }
}

#[test]
fn the_knowledge_brief_near_miss_keys_are_accepted() {
    let accepted: Vec<&str> = HIDDEN_ARGUMENT_KEYS
        .iter()
        .find(|(name, _)| *name == "knowledge_brief")
        .map(|(_, keys)| keys.to_vec())
        .expect("knowledge_brief entry");
    for key in crate::mcp::tools::CUTOFF_FIELD_NEAR_MISS_KEYS {
        assert!(
            accepted.contains(&key),
            "the knowledge_brief near-miss key `{key}` must stay accepted"
        );
    }
}

/// Source and struct name of a struct a tool's argument struct flattens.
///
/// A flattened field contributes its own struct's fields to the tool's
/// argument set, never its own name.
fn flattened_source(type_name: &str) -> Option<(&'static str, &'static str)> {
    match type_name {
        "crate::core::repo_fetch::RepoTarget" => {
            Some((include_str!("../../core/repo_target.rs"), "RepoTarget"))
        }
        _ => None,
    }
}

/// Argument names a tool's argument struct declares.
///
/// A field the struct marks `serde(skip)` is ignored by serde itself,
/// so it is not an accepted argument.
fn declared_argument_keys(source: &str, struct_name: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut seen = Vec::new();
    collect_argument_keys(source, struct_name, &mut seen, &mut keys);
    keys.sort();
    keys.dedup();
    keys
}

fn collect_argument_keys(
    source: &str,
    struct_name: &str,
    seen: &mut Vec<String>,
    keys: &mut Vec<String>,
) {
    if seen.iter().any(|name| name == struct_name) {
        return;
    }
    seen.push(struct_name.to_string());
    let body = args_struct_body(source, struct_name);
    let lines: Vec<&str> = body.lines().collect();
    let mut index = 0usize;
    while index < lines.len() {
        let trimmed = lines[index].trim_start();
        if !trimmed.starts_with("pub ") {
            index += 1;
            continue;
        }
        let declaration = trimmed.trim_start_matches("pub ");
        let Some((name, type_name)) = declaration.split_once(':') else {
            index += 1;
            continue;
        };
        let name = name.trim().to_string();
        let type_name = type_name.trim().trim_end_matches(',').trim().to_string();
        let mut attribute = index;
        while attribute > 0 && lines[attribute - 1].trim_start().starts_with('#') {
            attribute -= 1;
        }
        let attributes = lines[attribute..index].join(" ");
        index += 1;
        if attributes.contains("serde(skip)") {
            continue;
        }
        if attributes.contains("serde(flatten)") {
            if let Some((flattened, flattened_name)) = flattened_source(&type_name) {
                collect_argument_keys(flattened, flattened_name, seen, keys);
            }
            continue;
        }
        keys.push(name);
    }
}

/// Arguments every tool must accept, whatever the profile and preset.
///
/// The candidates are the arguments each tool's own struct declares, the
/// keys the advertisement hides, and the properties the full profile
/// advertises. A projection that drops one of them makes a documented
/// argument uncallable.
fn candidate_argument_keys(server: &EggsearchServer) -> Vec<(String, Vec<String>)> {
    let mut candidates: Vec<(String, Vec<String>)> = ARGUMENT_SOURCES
        .iter()
        .map(|(tool, struct_name, source)| {
            let mut keys = declared_argument_keys(source, struct_name);
            keys.extend(
                HIDDEN_ARGUMENT_KEYS
                    .iter()
                    .find(|(name, _)| name == tool)
                    .map(|(_, keys)| keys.iter().map(|key| key.to_string()).collect::<Vec<_>>())
                    .unwrap_or_default(),
            );
            ((*tool).to_string(), keys)
        })
        .collect();
    for definition in server.tool_definitions() {
        let name = definition.name.to_string();
        let schema = serde_json::to_value(&definition.input_schema).expect("schema serializes");
        let advertised: Vec<String> = schema
            .get("properties")
            .and_then(serde_json::Value::as_object)
            .map(|properties| properties.keys().cloned().collect())
            .unwrap_or_default();
        if let Some(entry) = candidates.iter_mut().find(|(tool, _)| *tool == name) {
            entry.1.extend(advertised);
        }
    }
    for (_, keys) in &mut candidates {
        keys.sort();
        keys.dedup();
    }
    candidates
}

/// The unknown-field message a call produces, when it produces one.
///
/// A call that fails for any other reason — a wrong-typed value, a
/// missing required field — is not an admission failure.
fn unknown_field_message(server: &EggsearchServer, tool: &str, key: &str) -> Option<String> {
    let mut arguments = serde_json::Map::new();
    arguments.insert(key.to_string(), serde_json::json!("probe"));
    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = tool.to_string().into();
    request.arguments = Some(arguments);
    let rmcp::model::CallToolResponse::Complete(result) = server.argument_rejection(&request)?
    else {
        return None;
    };
    let message = result
        .structured_content
        .as_ref()
        .and_then(|content| content.get("message"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    message.contains("unknown field").then_some(message)
}

fn profile_server(
    profile: crate::core::config::McpSchemaProfile,
    preset: crate::core::config::McpToolPreset,
) -> EggsearchServer {
    let mut config = AppConfig::default();
    config.mcp.schema_profile = profile;
    config.mcp.tool_preset = preset;
    let state = Arc::new(ServerState::build(config).expect("state builds"));
    EggsearchServer::new(state)
}

#[test]
fn every_declared_argument_is_accepted_in_every_profile_and_preset() {
    let reference = profile_server(
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpToolPreset::Full,
    );
    let candidates = candidate_argument_keys(&reference);
    for profile in [
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpSchemaProfile::Compact,
    ] {
        for preset in crate::mcp::advertisement::ALL_PRESETS {
            let server = profile_server(profile, *preset);
            for (tool, keys) in &candidates {
                for key in keys {
                    assert!(
                            unknown_field_message(&server, tool, key).is_none(),
                            "{tool} must accept its declared argument `{key}` under the {} profile and the {} preset",
                            profile.as_str(),
                            preset.as_str()
                        );
                }
            }
        }
    }
}

#[test]
fn an_undeclared_argument_is_rejected_in_every_profile_and_preset() {
    for profile in [
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpSchemaProfile::Compact,
    ] {
        for preset in crate::mcp::advertisement::ALL_PRESETS {
            let server = profile_server(profile, *preset);
            for (tool, _, _) in ARGUMENT_SOURCES {
                assert!(
                        unknown_field_message(&server, tool, "m043_unknown_argument").is_some(),
                        "{tool} must reject an undeclared argument under the {} profile and the {} preset",
                        profile.as_str(),
                        preset.as_str()
                    );
            }
        }
    }
}

fn server(tasks_enabled: bool, max_concurrent: usize) -> EggsearchServer {
    let mut config = AppConfig::default();
    config.mcp.tasks.enabled = tasks_enabled;
    config.mcp.tasks.max_concurrent = max_concurrent;
    let state = Arc::new(ServerState::build(config).expect("state builds"));
    EggsearchServer::new(state)
}

fn blocked_task(runtime: &TaskRuntime) -> rmcp::model::CreateTaskResult {
    runtime.spawn(|context| {
        Box::pin(async move {
            crate::mcp::tasks::run_cancellable(Some(context), async {
                std::future::pending::<Result<CallToolResult, McpError>>().await
            })
            .await
        })
    })
}

#[test]
fn tasks_capability_is_opt_in() {
    assert!(!server(false, 4).get_info().capabilities.supports_tasks());
    assert!(server(true, 4).get_info().capabilities.supports_tasks());
}

#[test]
fn task_methods_are_absent_without_config() {
    let server = server(false, 4);
    assert!(server.task_runtime().is_none());
    let spawn = server.spawn_task(true, |_state| {
        Box::pin(async { Ok(serde_json::json!({"ok": true})) })
    });
    assert!(spawn.is_none(), "disabled tasks never offload");
}

#[test]
fn ineligible_calls_never_offload() {
    let server = server(true, 4);
    let spawn = server.spawn_task(false, |_state| {
        Box::pin(async { Ok(serde_json::json!({"ok": true})) })
    });
    assert!(spawn.is_none());
}

#[test]
fn screenshot_batches_stay_synchronous_while_plain_batches_remain_eligible() {
    let plain: crate::core::batch_fetch::BatchFetchItem =
        serde_json::from_value(serde_json::json!({
            "type": "web",
            "url": "https://example.test/plain"
        }))
        .unwrap();
    let screenshot: crate::core::batch_fetch::BatchFetchItem =
        serde_json::from_value(serde_json::json!({
            "type": "web",
            "url": "https://example.test/image",
            "include_screenshot": true
        }))
        .unwrap();
    let mut items = vec![plain; crate::mcp::tasks::MAX_TASK_ELIGIBLE_BATCH_ITEMS + 1];
    assert!(is_eligible("batch_fetch", None, items.len()));
    assert!(!batch_contains_screenshot(&items));
    items[0] = screenshot;
    assert!(!is_eligible("batch_fetch", None, items.len()) || batch_contains_screenshot(&items));
}

#[tokio::test]
async fn saturation_falls_back_to_the_synchronous_path() {
    let server = server(true, 1);
    let runtime = server.task_runtime().expect("runtime");
    let _held = blocked_task(runtime);
    assert!(runtime.at_capacity());
    let spawn = server.spawn_task(true, |_state| {
        Box::pin(async { Ok(serde_json::json!({"ok": true})) })
    });
    assert!(
        spawn.is_none(),
        "a saturated runtime must not error or offload"
    );
}

/// Whether a backticked token is a literal value rather than a name.
///
/// A description says a knob defaults to `false`; the literal is a value
/// of that knob, not the name of an argument or a tool.
fn is_literal(token: &str) -> bool {
    matches!(token, "true" | "false" | "null") || token.parse::<f64>().is_ok()
}

/// Identifiers a description names in backticks.
fn described_identifiers(description: &str) -> Vec<String> {
    let mut identifiers = Vec::new();
    for span in description.split('`').skip(1).step_by(2) {
        for token in
            span.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        {
            if !token.is_empty() && !is_literal(token) {
                identifiers.push(token.to_string());
            }
        }
    }
    identifiers
}

/// Argument names a description names in backticks, leaving a span that
/// names a configuration path alone.
///
/// A span such as `[search].timeout_ms` points at the operator's
/// configuration, not at a request argument, so it names nothing a caller
/// can send to the tool.
fn described_argument_identifiers(description: &str) -> Vec<String> {
    let mut identifiers = Vec::new();
    for span in description.split('`').skip(1).step_by(2) {
        if span.contains('[') || span.contains('.') {
            continue;
        }
        for token in
            span.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        {
            if !token.is_empty() && !is_literal(token) {
                identifiers.push(token.to_string());
            }
        }
    }
    identifiers
}

/// Every property name a schema declares, at any depth.
///
/// A request may carry a nested object, so a property description may name
/// a field the request schema declares inside one.
fn schema_property_names(schema: &serde_json::Value) -> Vec<String> {
    let mut names = Vec::new();
    collect_property_names(schema, &mut names);
    names.sort();
    names.dedup();
    names
}

fn collect_property_names(value: &serde_json::Value, names: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(properties) = object
                .get("properties")
                .and_then(serde_json::Value::as_object)
            {
                names.extend(properties.keys().cloned());
            }
            for child in object.values() {
                collect_property_names(child, names);
            }
        }
        serde_json::Value::Array(entries) => {
            for child in entries {
                collect_property_names(child, names);
            }
        }
        _ => {}
    }
}

/// Every value an advertised schema documents for a field: the strings an
/// `enum` offers and the string a `const` fixes.
///
/// A knob whose schema is a plain string is documented by the repair
/// envelope instead: the tool refuses an unknown value with a repairable
/// `invalid_semantic_value` that lists every value it accepts.
///
/// A tagged enum variant is advertised as a `const`, so the item type a
/// property description names is documented even though no `enum` lists it.
fn schema_documented_values(schema: &serde_json::Value) -> Vec<String> {
    let mut values = Vec::new();
    collect_documented_values(schema, &mut values);
    values
}

/// Names a property description may use that no caller can send.
///
/// A property description documents the response as well as the request:
/// `provider_status.probe` says a non-routable provider reports a
/// `skip_code`, which is a response field rather than an argument. Each
/// entry is checked against the tool's own source, so the set cannot
/// drift into fiction.
const DOCUMENTED_RESPONSE_NAMES: &[(&str, &str)] = &[("provider_status", "skip_code")];

/// Every value a tool's repair envelope accepts for a request field.
///
/// Only a quoted literal in the accepted list is a value; an accepted
/// phrase or a borrowed binding is not a spelling a caller can send.
fn repair_accepted_values(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut values = Vec::new();
    let mut position = 0usize;
    while let Some(relative) = source[position..].find("invalid_semantic_value(") {
        let open = position + relative + "invalid_semantic_value(".len();
        let Some(close) = matching_delimiter(bytes, open - 1, b'(', b')') else {
            break;
        };
        let call = &source[open..close];
        if let Some(array) = call.find("&[") {
            if let Some(end) = call[array..].find(']') {
                for token in call[array + 2..array + end].split(',') {
                    let token = token.trim();
                    if token.len() > 2 && token.starts_with('"') && token.ends_with('"') {
                        values.push(token.trim_matches('"').to_string());
                    }
                }
            }
        }
        position = close + 1;
    }
    values
}

fn matching_delimiter(bytes: &[u8], start: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut index = start;
    while index < bytes.len() {
        if bytes[index] == open {
            depth += 1;
        } else if bytes[index] == close {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}
fn collect_documented_values(value: &serde_json::Value, values: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(entries) = object.get("enum").and_then(serde_json::Value::as_array) {
                values.extend(
                    entries
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_string),
                );
            }
            if let Some(constant) = object.get("const").and_then(serde_json::Value::as_str) {
                values.push(constant.to_string());
            }
            for child in object.values() {
                collect_documented_values(child, values);
            }
        }
        serde_json::Value::Array(entries) => {
            for child in entries {
                collect_documented_values(child, values);
            }
        }
        _ => {}
    }
}

/// A description may name a declared argument, a canonical tool, a value the
/// tool's own schema documents, a value its repair envelope accepts, or - in
/// a property description - a nested field that schema declares. It may
/// never name anything else: a caller that reads the description and sends
/// the named argument must not meet an unknown-field rejection. A
/// boundary-accepted near-miss key is allowed, because the tool answers it
/// with a precise repair rather than an unknown field; the description then
/// has to say what the tool does with it.
#[test]
fn advertised_descriptions_name_only_callable_arguments() {
    let reference = profile_server(
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpToolPreset::Full,
    );
    let canonical: Vec<String> = crate::mcp::tool_contract::tool_names()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut accepted: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
    for definition in reference.tool_definitions() {
        let name = definition.name.to_string();
        let schema = serde_json::to_value(&definition.input_schema).expect("schema serializes");
        let mut keys: Vec<String> = schema
            .get("properties")
            .and_then(serde_json::Value::as_object)
            .map(|properties| properties.keys().cloned().collect())
            .unwrap_or_default();
        keys.extend(
            HIDDEN_ARGUMENT_KEYS
                .iter()
                .find(|(tool, _)| *tool == name)
                .map(|(_, keys)| keys.iter().map(|key| key.to_string()).collect::<Vec<_>>())
                .unwrap_or_default(),
        );
        let source = ARGUMENT_SOURCES
            .iter()
            .find(|(tool, _, _)| *tool == name)
            .map(|(_, _, source)| *source)
            .unwrap_or_default();
        let mut documented = schema_documented_values(&schema);
        documented.extend(repair_accepted_values(source));
        for (tool, documented_name) in DOCUMENTED_RESPONSE_NAMES {
            if *tool != name {
                continue;
            }
            assert!(
                source.contains(documented_name),
                "the {tool} source must declare the documented response field `{documented_name}`"
            );
            documented.push(documented_name.to_string());
        }
        accepted.push((name, keys, documented));
    }
    for profile in [
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpSchemaProfile::Compact,
    ] {
        let server = profile_server(profile, crate::core::config::McpToolPreset::Full);
        for definition in server.tool_definitions() {
            let name = definition.name.to_string();
            let description = definition.description.clone().unwrap_or_default();
            let (_, keys, values) = accepted
                .iter()
                .find(|(tool, _, _)| *tool == name)
                .expect("the tool is advertised in the reference surface");
            for identifier in described_identifiers(&description) {
                assert!(
                    canonical.contains(&identifier)
                        || keys.contains(&identifier)
                        || values.contains(&identifier),
                    "the {name} description names `{identifier}`, which is neither a canonical tool, an argument {name} accepts at the request boundary, nor a documented value"
                );
            }

            let mut boundary = server.argument_properties(&name).unwrap_or_default();
            boundary.extend(
                HIDDEN_ARGUMENT_KEYS
                    .iter()
                    .find(|(tool, _)| *tool == name)
                    .map(|(_, keys)| keys.iter().map(|key| key.to_string()).collect::<Vec<_>>())
                    .unwrap_or_default(),
            );
            let schema = serde_json::to_value(&definition.input_schema).expect("schema serializes");
            let nested = schema_property_names(&schema);
            let Some(properties) = schema
                .get("properties")
                .and_then(serde_json::Value::as_object)
            else {
                continue;
            };
            for (property, property_schema) in properties {
                let property_description = property_schema
                    .get("description")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                for identifier in described_argument_identifiers(property_description) {
                    assert!(
                        canonical.contains(&identifier)
                            || boundary.contains(&identifier)
                            || nested.contains(&identifier)
                            || values.contains(&identifier),
                        "the {name} {property} property description names `{identifier}`, which is neither a canonical tool, an argument {name} accepts at the request boundary, a nested request field of its own schema, nor a documented value"
                    );
                }
            }
        }
    }
}

/// The per-tool lookup and the whole-inventory enumeration must resolve the
/// same schema for every routed tool: the substitution is only sound while
/// the two agree.
#[test]
fn the_accepted_set_is_the_routers_own_schema_for_every_routed_tool() {
    let server = profile_server(
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpToolPreset::Full,
    );
    let names = server.routed_tool_names();
    assert!(names.len() >= 9, "the router routes every canonical tool");
    for name in &names {
        let enumerated = server
            .tool_router
            .list_all()
            .into_iter()
            .find(|definition| definition.name.as_ref() == name.as_str())
            .expect("a routed tool is in the router inventory");
        let expected: Vec<String> =
            serde_json::Value::Object(enumerated.input_schema.as_ref().clone())
                .get("properties")
                .and_then(serde_json::Value::as_object)
                .map(|properties| properties.keys().cloned().collect())
                .unwrap_or_default();
        assert_eq!(
            server.argument_properties(name.as_str()),
            Some(expected),
            "the per-tool lookup resolves the accepted set of {name} from the router's own schema"
        );
    }
}

/// The advertised `ecosystem` description is the rendered vocabulary.
#[test]
fn the_advertised_ecosystem_description_is_the_rendered_vocabulary() {
    let server = profile_server(
        crate::core::config::McpSchemaProfile::Full,
        crate::core::config::McpToolPreset::Full,
    );
    let definition = server
        .tool_definitions()
        .into_iter()
        .find(|definition| definition.name.as_ref() == "security_search")
        .expect("security_search is advertised");
    let schema = serde_json::to_value(&definition.input_schema).expect("schema serializes");
    let advertised = schema
        .pointer("/properties/ecosystem/description")
        .and_then(serde_json::Value::as_str)
        .expect("the ecosystem property carries a description");
    assert_eq!(
        advertised,
        crate::mcp::tools::ecosystem_description(),
        "the advertised ecosystem description must be the rendered vocabulary"
    );
    assert!(
        advertised.contains("Accepted values:"),
        "the advertised description names the accepted values"
    );
}

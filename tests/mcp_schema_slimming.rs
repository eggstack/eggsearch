use std::sync::Arc;

use eggsearch::core::config::AppConfig;
use eggsearch::core::config::McpSchemaProfile;
use eggsearch::mcp::ServerState;

#[allow(dead_code)]
#[path = "support/advertised_surface.rs"]
mod advertised_surface;

const EXEMPT: &[(&str, &str)] = &[];

fn tool_definitions() -> Vec<rmcp::model::Tool> {
    let state = Arc::new(ServerState::build(AppConfig::default()).expect("default state"));
    let server = eggsearch::mcp::EggsearchServer::new(state);
    server.tool_definitions()
}

fn schema_for(name: &str) -> serde_json::Value {
    let tools = tool_definitions();
    let tool = tools
        .iter()
        .find(|t| t.name.as_ref() == name)
        .unwrap_or_else(|| panic!("tool {name} not found"));
    serde_json::to_value(&tool.input_schema).expect("schema serializes")
}

fn compact_tool_definitions() -> Vec<rmcp::model::Tool> {
    let mut config = AppConfig::default();
    config.mcp.schema_profile = McpSchemaProfile::Compact;
    let state = Arc::new(ServerState::build(config).expect("compact state"));
    let server = eggsearch::mcp::EggsearchServer::new(state);
    server.tool_definitions()
}

fn compact_tool_for(name: &str) -> rmcp::model::Tool {
    compact_tool_definitions()
        .into_iter()
        .find(|t| t.name.as_ref() == name)
        .unwrap_or_else(|| panic!("tool {name} not found"))
}

fn compact_schema_for(name: &str) -> serde_json::Value {
    serde_json::to_value(&compact_tool_for(name).input_schema).expect("schema serializes")
}

fn serialized_bytes(name: &str) -> usize {
    let tools = tool_definitions();
    let tool = tools
        .iter()
        .find(|t| t.name.as_ref() == name)
        .unwrap_or_else(|| panic!("tool {name} not found"));
    serde_json::to_string(&serde_json::to_value(tool).unwrap())
        .unwrap()
        .len()
}

fn prop_count(schema: &serde_json::Value) -> usize {
    schema
        .get("properties")
        .and_then(|p| p.as_object())
        .map(|o| o.len())
        .unwrap_or(0)
}

fn has_prop(schema: &serde_json::Value, prop: &str) -> bool {
    schema.get("properties").and_then(|p| p.get(prop)).is_some()
}

fn accepts_boolean(schema: &serde_json::Value) -> bool {
    schema.get("type").and_then(serde_json::Value::as_str) == Some("boolean")
        || schema
            .get("type")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|types| types.iter().any(|kind| kind.as_str() == Some("boolean")))
        || ["anyOf", "oneOf"]
            .iter()
            .filter_map(|key| schema.get(*key).and_then(serde_json::Value::as_array))
            .flatten()
            .any(accepts_boolean)
}

fn find_target_variant<'a>(
    value: &'a serde_json::Value,
    root: &'a serde_json::Value,
    kind: &str,
    active_refs: &mut Vec<String>,
) -> Option<&'a serde_json::Value> {
    match value {
        serde_json::Value::Object(object) => {
            if value
                .pointer("/properties/type/const")
                .and_then(serde_json::Value::as_str)
                == Some(kind)
            {
                if let Some(reference) = value.get("$ref").and_then(serde_json::Value::as_str) {
                    if let Some(pointer) = reference.strip_prefix('#') {
                        return root.pointer(pointer).or(Some(value));
                    }
                }
                return Some(value);
            }
            if let Some(reference) = value.get("$ref").and_then(serde_json::Value::as_str) {
                if let Some(pointer) = reference.strip_prefix('#') {
                    if !active_refs.iter().any(|active| active == reference) {
                        active_refs.push(reference.to_string());
                        let result = root.pointer(pointer).and_then(|target| {
                            find_target_variant(target, root, kind, active_refs)
                        });
                        active_refs.pop();
                        if result.is_some() {
                            return result;
                        }
                    }
                }
            }
            object
                .values()
                .find_map(|child| find_target_variant(child, root, kind, active_refs))
        }
        serde_json::Value::Array(values) => values
            .iter()
            .find_map(|child| find_target_variant(child, root, kind, active_refs)),
        _ => None,
    }
}

fn batch_variant<'a>(schema: &'a serde_json::Value, kind: &str) -> &'a serde_json::Value {
    find_target_variant(schema, schema, kind, &mut Vec::new())
        .unwrap_or_else(|| panic!("fetch schema has no {kind} variant"))
}

fn has_nonempty_array(
    value: &serde_json::Value,
    root: &serde_json::Value,
    active_refs: &mut Vec<String>,
) -> bool {
    match value {
        serde_json::Value::Object(object) => {
            if value.get("type").and_then(serde_json::Value::as_str) == Some("array")
                && value.get("minItems").and_then(serde_json::Value::as_u64) == Some(1)
            {
                return true;
            }
            if let Some(reference) = value.get("$ref").and_then(serde_json::Value::as_str) {
                if let Some(pointer) = reference.strip_prefix('#') {
                    if !active_refs.iter().any(|active| active == reference) {
                        active_refs.push(reference.to_string());
                        let found = root
                            .pointer(pointer)
                            .is_some_and(|target| has_nonempty_array(target, root, active_refs));
                        active_refs.pop();
                        if found {
                            return true;
                        }
                    }
                }
            }
            object
                .iter()
                .filter(|(key, _)| key.as_str() != "$ref")
                .any(|(_, child)| has_nonempty_array(child, root, active_refs))
        }
        serde_json::Value::Array(values) => values
            .iter()
            .any(|child| has_nonempty_array(child, root, active_refs)),
        _ => false,
    }
}

fn collect_enum_strings(value: &serde_json::Value, output: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(values) = object.get("enum").and_then(serde_json::Value::as_array) {
                output.extend(
                    values
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned),
                );
            }
            for child in object.values() {
                collect_enum_strings(child, output);
            }
        }
        serde_json::Value::Array(values) => {
            for child in values {
                collect_enum_strings(child, output);
            }
        }
        _ => {}
    }
}

fn contains_string(value: &serde_json::Value, needle: &str) -> bool {
    match value {
        serde_json::Value::String(text) => text.contains(needle),
        serde_json::Value::Object(object) => {
            object.values().any(|child| contains_string(child, needle))
        }
        serde_json::Value::Array(values) => {
            values.iter().any(|child| contains_string(child, needle))
        }
        _ => false,
    }
}

fn collect_unresolved_local_refs(
    value: &serde_json::Value,
    root: &serde_json::Value,
    path: &str,
    unresolved: &mut Vec<String>,
) {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(reference) = object.get("$ref").and_then(serde_json::Value::as_str) {
                if let Some(pointer) = reference.strip_prefix('#') {
                    if root.pointer(pointer).is_none() {
                        unresolved.push(format!("{path} -> {reference}"));
                    }
                }
            }
            for (key, child) in object {
                collect_unresolved_local_refs(child, root, &format!("{path}/{key}"), unresolved);
            }
        }
        serde_json::Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                collect_unresolved_local_refs(child, root, &format!("{path}/{index}"), unresolved);
            }
        }
        _ => {}
    }
}

#[test]
fn every_compact_schema_resolves_local_references() {
    let tools = compact_tool_definitions();
    assert_eq!(tools.len(), 9);
    for tool in tools {
        let schema = serde_json::to_value(tool.input_schema).expect("schema serializes");
        let mut unresolved = Vec::new();
        collect_unresolved_local_refs(&schema, &schema, "$", &mut unresolved);
        assert!(
            unresolved.is_empty(),
            "{} has unresolved compact schema references: {unresolved:?}",
            tool.name
        );
    }
}

#[test]
fn fetch_schema_advertises_single_and_nonempty_multi_target_inputs() {
    let full = schema_for("fetch");
    let compact = compact_schema_for("fetch");
    for schema in [&full, &compact] {
        assert!(has_prop(schema, "items"));
        for property in [
            "max_items",
            "max_chars_per_item",
            "max_total_chars",
            "timeout_ms",
            "continue_on_error",
            "offset",
            "limit",
            "response_detail",
        ] {
            assert!(
                has_prop(schema, property),
                "fetch must advertise {property}"
            );
        }
        let items = schema.pointer("/properties/items").expect("items schema");
        assert!(
            has_nonempty_array(items, schema, &mut Vec::new()),
            "items must accept a non-empty array: {items}"
        );
        let web = batch_variant(schema, "web");
        for property in ["offset", "limit"] {
            assert!(
                web.pointer(&format!("/properties/{property}")).is_some(),
                "document window must be scoped to each web fetch item: {web}"
            );
        }
        for property in [
            "url",
            "pdf",
            "render",
            "browser_profile",
            "include_screenshot",
        ] {
            assert!(
                web.pointer(&format!("/properties/{property}")).is_some(),
                "web fetch item must advertise {property}"
            );
        }
        let repo = batch_variant(schema, "repo");
        assert!(repo.pointer("/properties/offset").is_none());
        assert!(repo.pointer("/properties/limit").is_none());
        for property in ["owner", "repo", "path", "symbol", "prefer_local"] {
            assert!(
                repo.pointer(&format!("/properties/{property}")).is_some(),
                "repo fetch item must advertise {property}"
            );
        }
        assert!(!contains_string(schema, "web_fetch"));
        assert!(!contains_string(schema, "batch_fetch"));
    }
}

#[test]
fn build_variant_advertises_only_the_compiled_fetch_options() {
    let full = schema_for("fetch");
    let web = batch_variant(&full, "web");
    let repo = batch_variant(&full, "repo");
    for (option, feature_enabled) in [
        ("pdf", cfg!(feature = "pdf")),
        ("render", cfg!(feature = "browser")),
        ("browser_profile", cfg!(feature = "browser")),
        ("include_screenshot", cfg!(feature = "browser")),
    ] {
        assert_eq!(
            web.pointer(&format!("/properties/{option}")).is_some(),
            feature_enabled,
            "fetch web items must advertise {option} exactly when its feature is compiled in"
        );
    }
    assert!(
        repo.pointer("/properties/path").is_some(),
        "the repo selector is not feature gated"
    );
}

#[test]
fn fetch_schema_stays_within_the_measured_full_profile_budget() {
    let definition_bytes = serialized_bytes("fetch");
    let schema = schema_for("fetch");
    let input_schema_bytes = serde_json::to_string(&schema).unwrap().len();
    let defs = schema
        .get("$defs")
        .and_then(serde_json::Value::as_object)
        .map_or(0, serde_json::Map::len);
    assert!(
        definition_bytes <= 11_523,
        "fetch definition is {definition_bytes} bytes"
    );
    assert!(
        input_schema_bytes <= 10_402,
        "fetch input schema is {input_schema_bytes} bytes"
    );
    assert!(defs <= 15, "fetch schema has {defs} definitions");
}

#[test]
fn fetch_and_response_detail_properties_have_nonempty_descriptions() {
    let fetch = schema_for("fetch");
    let fetch_properties = fetch["properties"].as_object().expect("fetch properties");
    for property in [
        "continue_on_error",
        "items",
        "limit",
        "max_chars_per_item",
        "max_items",
        "max_total_chars",
        "offset",
        "response_detail",
        "timeout_ms",
    ] {
        let description = fetch_properties[property]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            !description.trim().is_empty(),
            "fetch.{property} has no description"
        );
    }
    for tool in [
        "fetch",
        "repo_search",
        "research_search",
        "security_search",
        "web_search",
    ] {
        let schema = schema_for(tool);
        let description = schema["properties"]["response_detail"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            description.contains("compact"),
            "{tool}.response_detail: {description}"
        );
    }
    let fetch_web = batch_variant(&fetch, "web");
    let cache_policy = fetch_web["properties"]["cache_policy"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(cache_policy.contains("cache_only"), "{cache_policy}");
    let repo_search = schema_for("repo_search");
    let include_local = repo_search["properties"]["include_local"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(
        include_local.contains("opt-in configuration"),
        "{include_local}"
    );
    let advertised = tool_definitions();
    let repo_search_description = advertised
        .iter()
        .find(|tool| tool.name.as_ref() == "repo_search")
        .and_then(|tool| tool.description.as_deref())
        .unwrap_or_default();
    assert!(
        repo_search_description.contains("opt-in configuration"),
        "{repo_search_description}"
    );
}

#[test]
fn response_detail_descriptions_state_actual_link_behavior() {
    assert_eq!(
        EXEMPT.len(),
        0,
        "response_detail must stay described; the exemption list stays empty"
    );
    let fetch = schema_for("fetch");
    let fetch_description = fetch["properties"]["response_detail"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(
        fetch_description.contains("compact"),
        "fetch.response_detail must name the compact default: {fetch_description}"
    );
    assert!(
        fetch_description.contains("brief"),
        "fetch.response_detail must state that brief keeps requested links: {fetch_description}"
    );
    assert!(
        fetch_description.contains("requested links"),
        "fetch.response_detail must state that requested links survive: {fetch_description}"
    );
    assert!(
        !fetch_description.contains("use standard for links"),
        "fetch.response_detail must not require standard for links: {fetch_description}"
    );
    for tool in [
        "repo_search",
        "research_search",
        "security_search",
        "web_search",
    ] {
        let schema = schema_for(tool);
        let description = schema["properties"]["response_detail"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            description.contains("compact"),
            "{tool}.response_detail must name the compact default: {description}"
        );
        assert!(
            description.contains("standard"),
            "{tool}.response_detail must name standard: {description}"
        );
        assert!(
            description.contains("retrieval"),
            "{tool}.response_detail must state what standard keeps: {description}"
        );
        assert!(
            !description.contains("links"),
            "{tool}.response_detail must not claim links: {description}"
        );
    }
}

#[test]
fn repo_search_descriptions_state_package_enrichment_pairing_and_derived_vocabulary() {
    use eggsearch::core::package::PackageEcosystem;

    let vocabulary = PackageEcosystem::accepted_vocabulary();
    let schema = schema_for("repo_search");
    let ecosystem = schema["properties"]["ecosystem"]["description"]
        .as_str()
        .unwrap_or_default();
    assert_eq!(
        ecosystem,
        format!(
            "Package ecosystem enrichment, not a search selector; pair with package. Accepted: {vocabulary}."
        )
    );
    let package = schema["properties"]["package"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(package.contains("enrichment, not a search selector"));
    assert!(package.contains("pair with ecosystem"));
    assert!(package.contains("non-empty query or owner+repo"));
    for property in ["version", "version_requirement", "package_namespace"] {
        let description = schema["properties"][property]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            description.contains("enrichment"),
            "repo_search.{property} must state enrichment: {description}"
        );
        assert!(
            description.contains("requires ecosystem and package"),
            "repo_search.{property} must state the pairing requirement: {description}"
        );
    }
    let advertised = tool_definitions();
    let full = advertised
        .iter()
        .find(|tool| tool.name.as_ref() == "repo_search")
        .and_then(|tool| tool.description.as_deref())
        .unwrap_or_default();
    for required in [
        "enrichment",
        "not a selector",
        "ecosystem+package pair together",
        "Needs non-empty query or owner+repo",
        "opt-in configuration",
    ] {
        assert!(
            full.contains(required),
            "full repo_search description missing {required}: {full}"
        );
    }
    assert!(
        !full.contains("crates_io") && !full.contains(&vocabulary),
        "full repo_search description must not hardcode an ecosystem list: {full}"
    );
    let compact = compact_tool_for("repo_search")
        .description
        .expect("compact repo_search description")
        .to_string();
    for required in [
        "symbol is not a selector",
        "enrichment, not selectors",
        "pair ecosystem+package",
        "Needs non-empty query or owner+repo",
        "Local search: opt-in",
    ] {
        assert!(
            compact.contains(required),
            "compact repo_search description missing {required}: {compact}"
        );
    }
    assert!(
        compact.contains(&format!("Ecosystems: {vocabulary}.")),
        "compact repo_search description must derive the code-owned vocabulary: {compact}"
    );
    for value in PackageEcosystem::accepted_values() {
        assert!(
            compact.contains(value),
            "compact repo_search description must name ecosystem {value}: {compact}"
        );
    }
}

#[tokio::test]
async fn advertised_package_pair_preconditions_reject_unpaired_fields_with_field_scoped_repairs() {
    let schema = schema_for("repo_search");
    let mut derived: Vec<String> = schema["properties"]
        .as_object()
        .expect("repo_search properties")
        .iter()
        .filter_map(|(name, property)| {
            property["description"]
                .as_str()
                .filter(|description| description.contains("requires ecosystem and package"))
                .map(|_| name.clone())
        })
        .collect();
    derived.sort();
    assert_eq!(
        derived,
        vec!["package_namespace", "version", "version_requirement"]
    );
    let state = Arc::new(ServerState::build(AppConfig::default()).expect("default state"));
    for field in &derived {
        let mut object = serde_json::Map::new();
        object.insert("query".to_string(), serde_json::json!("serde"));
        object.insert(field.clone(), serde_json::json!("1.0.0"));
        object.insert(
            "providers".to_string(),
            serde_json::json!(["__guard_no_live_provider__"]),
        );
        let args = serde_json::from_value::<eggsearch::mcp::tools::RepoSearchArgs>(
            serde_json::Value::Object(object),
        )
        .expect("repo_search args");
        let err = eggsearch::mcp::tools::run_repo_search(state.clone(), args)
            .await
            .expect_err("advertised package pair precondition must reject an unpaired field");
        let payload = err.error_payload();
        assert_eq!(payload["code"], "invalid_semantic_value", "{field}");
        assert_eq!(payload["repair"]["field"], "ecosystem", "{field}");
        assert_eq!(
            payload["repair"]["accepted"],
            serde_json::json!(["ecosystem", "package"]),
            "{field}"
        );
        let message = payload["message"].as_str().unwrap_or_default();
        assert!(message.contains(field.as_str()), "{field}: {message}");
        assert!(
            message.contains("'ecosystem'") && message.contains("'package'"),
            "{field}: {message}"
        );
    }
}

#[test]
fn every_advertised_request_property_is_described_or_explicitly_exempt() {
    let mut observed: Vec<(String, String)> = Vec::new();
    for tool in tool_definitions() {
        let name = tool.name.as_ref().to_string();
        let schema = serde_json::to_value(&tool.input_schema).expect("schema serializes");
        let Some(properties) = schema
            .get("properties")
            .and_then(serde_json::Value::as_object)
        else {
            continue;
        };
        for (property, value) in properties {
            let described = value
                .get("description")
                .and_then(serde_json::Value::as_str)
                .map(|text| !text.trim().is_empty())
                .unwrap_or(false);
            if !described {
                observed.push((name.clone(), property.clone()));
            }
        }
    }
    observed.sort();
    let exempt: Vec<(String, String)> = EXEMPT
        .iter()
        .map(|(tool, property)| (tool.to_string(), property.to_string()))
        .collect();
    assert_eq!(
        observed, exempt,
        "advertised request properties without a description changed; update the exemption list here and the description budget in the same change"
    );
}
#[test]
fn the_tool_matrix_exemption_sentence_names_the_exempt_properties() {
    let matrix = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/tool-matrix.md"),
    )
    .expect("the tool matrix is readable");
    let anchor = matrix
        .find("The only advertised request-level properties without descriptions are the explicit exemptions")
        .expect("the tool matrix states the exemption list");
    let start = matrix[..anchor]
        .rfind("\n\n")
        .map(|index| index + 2)
        .unwrap_or(0);
    let end = matrix[anchor..]
        .find("\n\n")
        .map(|index| anchor + index)
        .unwrap_or(matrix.len());
    let paragraph = &matrix[start..end];
    let listed = paragraph
        .split(" guard in ")
        .next()
        .expect("the exemption list precedes the guard reference")
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|token| token.contains('.'))
        .map(|token| token.to_string())
        .collect::<Vec<_>>();
    let mut documented = listed;
    documented.sort();
    let mut expected: Vec<String> = EXEMPT
        .iter()
        .map(|(tool, property)| format!("{tool}.{property}"))
        .collect();
    expected.sort();
    assert_eq!(
        documented, expected,
        "the tool matrix exemption sentence and the guard exemption list disagree; update the prose in docs/tool-matrix.md and the EXEMPT list in this file in the same change"
    );
}
#[test]
fn cutoff_override_and_character_budget_constraints_are_advertised() {
    let schema = schema_for("knowledge_brief");
    let description = schema
        .pointer("/properties/cutoff_override/description")
        .and_then(serde_json::Value::as_str)
        .expect("cutoff_override description");
    let cutoff = schema
        .pointer("/properties/cutoff_override")
        .expect("cutoff_override schema");
    let date_description = cutoff
        .pointer("/properties/date/description")
        .and_then(serde_json::Value::as_str)
        .expect("cutoff date description");
    for required in [
        "YYYY-MM-DD",
        "YYYY-MM",
        "YYYY",
        "day",
        "month",
        "year",
        "date",
        "precision",
        "source",
        "reason",
        "not provider-official",
        "unknown needs no date",
        "date only for day/month/year",
    ] {
        assert!(
            description.contains(required),
            "cutoff_override description lacks {required}"
        );
    }
    assert!(date_description.contains("YYYY-MM-DD"));
    assert!(date_description.contains("2025-06-01"));
    assert!(date_description.contains("optional/null"));
    let date_schema = cutoff
        .pointer("/properties/date")
        .expect("cutoff date schema");
    assert!(
        date_schema.to_string().contains("\"null\""),
        "cutoff date schema must accept null: {date_schema}"
    );
    let required: Vec<_> = cutoff
        .get("required")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect()
        })
        .unwrap_or_default();
    assert!(
        !required.contains(&"date"),
        "cutoff date must be optional: {required:?}"
    );
    for property in ["precision", "source", "reason"] {
        assert!(
            required.contains(&property),
            "cutoff {property} must be required: {required:?}"
        );
    }
    for property in ["source", "reason"] {
        assert!(
            cutoff
                .pointer(&format!("/properties/{property}/description"))
                .and_then(serde_json::Value::as_str)
                .is_some_and(|text| !text.is_empty()),
            "cutoff {property} description"
        );
    }
    let precision_description = cutoff
        .pointer("/properties/precision/description")
        .and_then(serde_json::Value::as_str)
        .expect("cutoff precision description");
    let precision = cutoff
        .pointer("/properties/precision")
        .expect("DatePrecision schema");
    assert_eq!(
        precision.get("type").and_then(serde_json::Value::as_str),
        Some("string")
    );
    let values: Vec<_> = precision["enum"]
        .as_array()
        .expect("precision enum")
        .iter()
        .map(|value| value.as_str().expect("precision string"))
        .collect();
    assert_eq!(values, ["day", "month", "year", "unknown"]);
    for value in ["day", "month", "year", "unknown"] {
        assert!(description.contains(value));
        assert!(precision_description.contains(value));
    }
    let model_id_description = schema
        .pointer("/properties/model_id/description")
        .and_then(serde_json::Value::as_str)
        .expect("model_id description");
    for required in ["case", "separators", "prefix", "near-miss candidates"] {
        assert!(
            model_id_description.contains(required),
            "model_id description lacks {required}"
        );
    }
    assert!(
        !model_id_description.contains("cutoff_override"),
        "the model_id description must not name another argument: {model_id_description}"
    );
    let cutoff_override_description = schema
        .pointer("/properties/cutoff_override/description")
        .and_then(serde_json::Value::as_str)
        .expect("cutoff_override description");
    for required in ["cutoff", "cutoff_date", "knowledge_cutoff"] {
        assert!(
            cutoff_override_description.contains(required),
            "cutoff_override description lacks the near-miss key {required}"
        );
    }
    assert!(
        !cutoff_override_description.contains("accepted as"),
        "the cutoff_override description must not claim the near-miss keys are accepted: {cutoff_override_description}"
    );
    assert!(
        cutoff_override_description.contains("rejected"),
        "the cutoff_override description must say the near-miss keys are rejected: {cutoff_override_description}"
    );
    let cutoff_policy_description = schema
        .pointer("/properties/cutoff_policy/description")
        .and_then(serde_json::Value::as_str)
        .expect("cutoff_policy description");
    for value in ["upper_bound", "published_only"] {
        assert!(cutoff_policy_description.contains(value));
    }
    let refresh_description = schema
        .pointer("/properties/refresh/description")
        .and_then(serde_json::Value::as_str)
        .expect("refresh description");
    for value in ["live", "prefer_live", "index"] {
        assert!(refresh_description.contains(value));
    }

    let mut request = rmcp::model::CallToolRequestParams::default();
    request.name = "knowledge_brief".into();
    request.arguments = serde_json::json!({
        "topic": "precision validation",
        "cutoff_override": {
            "date": "2025-06-01",
            "precision": "bogus",
            "source": "caller",
            "reason": "test"
        }
    })
    .as_object()
    .cloned();
    let server = eggsearch::mcp::EggsearchServer::new(Arc::new(
        ServerState::build(AppConfig::default()).expect("state"),
    ));
    assert!(server.argument_rejection(&request).is_none());
    let bad_precision: eggsearch::core::knowledge_delta::CutoffOverrideInput =
        serde_json::from_value(request.arguments.as_ref().unwrap()["cutoff_override"].clone())
            .expect("string precision passes serde preflight");
    let error = eggsearch::core::knowledge_delta::parse_caller_override(&bad_precision)
        .expect_err("runtime rejects unknown precision");
    assert_eq!(
        error.message(),
        "cutoff_override: precision must be day, month, year, or unknown"
    );

    let fetch_schema = schema_for("fetch");
    let description = fetch_schema
        .pointer("/properties/max_chars_per_item/description")
        .and_then(serde_json::Value::as_str)
        .expect("max_chars_per_item description");
    assert!(description.contains("Projected-content"));
    assert!(description.contains("include_links"));
    assert!(description.contains("requested links count"));
    assert!(description.contains("Only stable_id, label and status are outside"));
}

#[test]
fn full_and_compact_advertisements_are_smaller_than_the_ten_tool_baseline() {
    use sha2::Digest;

    let full = serde_json::to_string(&tool_definitions()).unwrap();
    let full_bytes = full.len();
    let full_sha256 = format!("{:x}", sha2::Sha256::digest(full.as_bytes()));
    let compact_bytes = serde_json::to_string(&compact_tool_definitions())
        .unwrap()
        .len();
    println!(
        "m011-tools-list bytes={full_bytes} sha256={full_sha256} compact_bytes={compact_bytes} delta_from_32862={}",
        full_bytes.saturating_sub(32_862)
    );
    assert_eq!(
        full_bytes,
        advertised_surface::SERIALIZED_FULL_ARRAY_BYTES,
        "serialized tools/list array byte count changed"
    );
    assert_eq!(
        full_sha256,
        advertised_surface::SERIALIZED_FULL_ARRAY_SHA256,
        "serialized tools/list array SHA-256 changed"
    );
    assert!(
        full_bytes <= advertised_surface::FULL_ARRAY_MAX_BYTES,
        "serialized tools/list array {full_bytes} exceeds the {}-byte ceiling (M044 added 204 bytes and M054 added 348 bytes of description truth to the full advertisement: the knowledge_brief index precondition, the bundle's prior-output mapping, the ecosystem vocabulary, the cutoff near-miss statement, the package-needs-ecosystem requirement, and the provider_status detail argument; M062-M069 added 641 bytes and re-derived this ceiling to measured + 17 bytes: M066 repo_search description +26 and eight property descriptions +537, M067 provider_status recipe_detail +43 serialized, and M064 knowledge_brief cutoff_override +35: description +31, date description +2, nullable date +9, optional date -7); M083 corrected both security_search descriptions at equal byte length, leaving this array unchanged and re-pinning only the SHA-256 and fingerprints; M088 added 68 bytes of description truth (fetch response_detail +16 so compact and brief keep requested links, and the four search response_detail descriptions +52 total at +13 each so standard keeps full retrieval detail), moving the array to 37,570 bytes and re-deriving this ceiling to 37,587 (measured + 17 bytes); the compact array stays at 22,111 bytes with its fingerprint unchanged because compact drops property descriptions)",
        advertised_surface::FULL_ARRAY_MAX_BYTES
    );
    assert!(
        compact_bytes < advertised_surface::COMPACT_ARRAY_MAX_BYTES,
        "compact serialized tools/list array {compact_bytes} must stay below the {}-byte ceiling (M054 added 139 bytes and the compact ceiling did not move; M062-M069 added 201 bytes from the compact repo_search description and the ceiling stays unchanged, leaving 3 bytes of headroom; M083 corrected the compact security_search description at equal byte length, leaving compact bytes unchanged; M088 left the compact array at 22,111 bytes and its fingerprint unchanged because compact drops property descriptions)",
        advertised_surface::COMPACT_ARRAY_MAX_BYTES
    );
}

#[test]
fn search_four_schema_bytes_stay_slim() {
    let names = [
        "web_search",
        "repo_search",
        "research_search",
        "security_search",
    ];
    let mut search_total = 0usize;
    for name in names {
        search_total += serialized_bytes(name);
    }
    println!("four-search-schema-bytes={search_total}");
    assert!(
        search_total <= advertised_surface::SEARCH_SCHEMA_SUM_MAX_BYTES,
        "four search tool definition objects total {search_total} bytes exceeds the {}-byte ceiling (pre-slim baseline 17723; 30% reduction target 12406; +318 for M020 offset addressing on research_search; +184 for explicit destructive/idempotent hints on the four search tools; +1244 for the M033 goal and research-domain vocabulary descriptions; +124 for the M044 ecosystem vocabulary and the package-needs-ecosystem requirement; M054 moved it by 0 bytes; M062-M069 added 563 bytes from the M066 repo_search description +26 and eight property descriptions +537, and re-derived this ceiling to measured + 18 bytes; M083 changed the security_search description at equal byte length, so this sum is unchanged; M088 changed the four search response_detail descriptions by +13 bytes each (+52 total), moving the sum to 15,096 bytes and re-deriving this ceiling to 15,114 (measured + 18 bytes))",
        advertised_surface::SEARCH_SCHEMA_SUM_MAX_BYTES
    );
    let total: usize = tool_definitions()
        .iter()
        .map(|t| {
            serde_json::to_string(&serde_json::to_value(t).unwrap())
                .unwrap()
                .len()
        })
        .sum();
    println!("all-tool-definitions bytes={total}");
    assert_eq!(
        total,
        advertised_surface::SUMMED_DEFINITION_BYTES,
        "summed per-tool definition object bytes changed"
    );
    assert!(
        total <= advertised_surface::SUMMED_DEFINITION_MAX_BYTES,
        "summed per-tool definition objects total {total} bytes exceeds the {}-byte ceiling (measured surface {}, plus the remaining 17 bytes; M044 added 204 bytes and M054 added 348 bytes of description truth to the full advertisement; M062-M069 added 641 bytes from the same M064/M066/M067 description changes as the serialized array and re-derived this ceiling to measured + 17 bytes; M083 changed the security_search description at equal byte length, so this sum is unchanged; M088 added 68 bytes (fetch +16 and four search +52), moving the summed definitions to 37,560 bytes and re-deriving this ceiling to 37,577 (measured + 17 bytes))",
        advertised_surface::SUMMED_DEFINITION_MAX_BYTES,
        advertised_surface::SUMMED_DEFINITION_BYTES
    );
}

#[test]
fn projected_bundle_arrays_keep_their_descriptions() {
    let schema = schema_for("build_evidence_bundle");
    for (field, description) in [
        (
            "sources",
            "Source cards from a search response's results array, verbatim.",
        ),
        (
            "fetches",
            "Fetched items from a fetch response's results array, verbatim.",
        ),
    ] {
        let property = &schema["properties"][field];
        assert_eq!(property["description"], description, "{field}");
        assert!(
            description.contains("results array"),
            "{field} must name the prior response array: {description}"
        );
        assert!(
            description.contains("verbatim"),
            "{field} must keep the verbatim requirement: {description}"
        );
        assert_eq!(property["type"], "array", "{field} stays an array");
        assert!(property["items"]["properties"].is_object(), "{field}");
        assert_ne!(
            property["items"]["additionalProperties"],
            serde_json::Value::Bool(false),
            "{field} keeps accepting nested passthrough fields"
        );
    }
}

#[test]
fn advertised_descriptions_state_the_index_precondition_and_the_prior_result_arrays() {
    let knowledge_brief = schema_for("knowledge_brief");
    for property in ["retain", "refresh", "related_topics"] {
        let description = knowledge_brief["properties"][property]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            description.contains("[knowledge_delta.index].enabled"),
            "knowledge_brief.{property} must state the index precondition: {description}"
        );
    }
    let retain = knowledge_brief["properties"]["retain"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(
        retain.contains("writes nothing"),
        "retain must state that the default live refresh writes nothing: {retain}"
    );
    let refresh = knowledge_brief["properties"]["refresh"]["description"]
        .as_str()
        .unwrap_or_default();
    for mode in ["live", "prefer_live", "index"] {
        assert!(
            refresh.contains(mode),
            "refresh must keep the {mode} mode: {refresh}"
        );
    }
    assert!(
        refresh.contains("no mode writes"),
        "refresh must state that no mode writes: {refresh}"
    );
    let related = knowledge_brief["properties"]["related_topics"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(
        related.contains("indexed topics"),
        "related_topics must state that it reads indexed topics: {related}"
    );
    assert!(
        related.contains("controls live retrieval"),
        "related_topics must keep the refresh-mode relationship: {related}"
    );

    let bundle = schema_for("build_evidence_bundle");
    let tool_description = tool_definitions()
        .into_iter()
        .find(|tool| tool.name.as_ref() == "build_evidence_bundle")
        .and_then(|tool| tool.description.map(|description| description.to_string()))
        .unwrap_or_default();
    assert!(
        tool_description
            .contains("pass prior output in `sources` or `fetches` (at least one required)"),
        "the bundle description must keep the at-least-one requirement: {tool_description}"
    );
    for (prior, field) in [
        ("a search response's results array as `sources`", "sources"),
        ("a fetch response's results array as `fetches`", "fetches"),
    ] {
        assert!(
            tool_description.contains(prior),
            "the bundle description must map {field} from the prior results array: {tool_description}"
        );
    }
    assert!(
        tool_description.contains("verbatim"),
        "the bundle description must keep the verbatim requirement: {tool_description}"
    );
    for field in ["sources", "fetches"] {
        let description = bundle["properties"][field]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            description.contains("results array"),
            "build_evidence_bundle.{field} must name the prior results array: {description}"
        );
    }
}

#[test]
fn the_advertised_counts_stay_nine_tools_and_eighteen_properties() {
    let tools = tool_definitions();
    let advertised: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(advertised.len(), 9, "nine canonical tools are advertised");
    assert_eq!(
        eggsearch::mcp::tool_contract::ALL_CONTRACTS.len(),
        9,
        "the contract registry keeps nine canonical tools"
    );
    let mut properties = 0;
    for name in ["knowledge_brief", "build_evidence_bundle"] {
        properties += prop_count(&schema_for(name));
    }
    assert_eq!(
        properties, 18,
        "knowledge_brief and build_evidence_bundle keep ten and eight advertised properties"
    );
    for alias in ["web_fetch", "batch_fetch", "repo_fetch"] {
        assert!(
            !advertised.contains(&alias),
            "{alias} stays an unadvertised compatibility alias"
        );
    }
}

#[test]
fn evidence_bundle_input_schema_stays_bounded() {
    let bytes = serialized_bytes("build_evidence_bundle");
    println!("evidence-bundle-definition-bytes={bytes}");
    assert!(
        bytes <= 3_000,
        "build_evidence_bundle definition {bytes} bytes exceeds the bounded passthrough projection"
    );
}

#[test]
fn search_tool_property_counts_stay_bounded() {
    let web = schema_for("web_search");
    let repo = schema_for("repo_search");
    let research = schema_for("research_search");
    let security = schema_for("security_search");
    assert!(
        prop_count(&web) <= 13,
        "web_search props {} exceeds 13",
        prop_count(&web)
    );
    assert!(
        prop_count(&repo) <= 23,
        "repo_search props {} exceeds 23",
        prop_count(&repo)
    );
    assert!(
        prop_count(&research) <= 16,
        "research_search props {} exceeds 16",
        prop_count(&research)
    );
    assert!(
        prop_count(&security) <= 18,
        "security_search props {} exceeds 18",
        prop_count(&security)
    );
}

#[test]
fn web_search_hides_infrastructure_controls() {
    let schema = schema_for("web_search");
    assert!(
        !has_prop(&schema, "providers"),
        "providers must stay hidden"
    );
    assert!(
        !has_prop(&schema, "timeout_ms"),
        "timeout_ms must stay hidden"
    );
    assert!(has_prop(&schema, "query"), "query must stay advertised");
    assert!(
        has_prop(&schema, "max_results"),
        "max_results must stay advertised"
    );
}

#[test]
fn compact_fetch_preserves_browser_render_modes() {
    let full = schema_for("fetch");
    let compact = compact_schema_for("fetch");
    for (name, schema) in [("full", &full), ("compact", &compact)] {
        let web = batch_variant(schema, "web");
        let screenshot = web
            .pointer("/properties/include_screenshot")
            .unwrap_or_else(|| panic!("{name} fetch web items expose include_screenshot"));
        assert!(
            accepts_boolean(screenshot),
            "{name} screenshot field must accept boolean: {screenshot}"
        );
    }
    let web = batch_variant(&compact, "web");
    assert!(
        web.pointer("/properties/render").is_some(),
        "compact fetch web items expose render"
    );
    let render_policy = compact
        .pointer("/$defs/RenderPolicy")
        .or_else(|| compact.pointer("/definitions/RenderPolicy"))
        .expect("render policy enum schema");
    let mut values = Vec::new();
    collect_enum_strings(render_policy, &mut values);
    assert_eq!(values, ["http_only", "auto", "browser"]);
}

#[test]
fn compact_fetch_explains_bounded_web_and_repo_targets() {
    let description = compact_tool_for("fetch")
        .description
        .expect("compact fetch description")
        .to_string();
    assert!(description.contains("bounded results"));
    assert!(description.contains("do not search or crawl"));
}

#[test]
fn fetch_advertises_per_target_controls_in_full_and_compact_schemas() {
    let full = schema_for("fetch");
    let compact = compact_schema_for("fetch");

    for schema in [&full, &compact] {
        let web = batch_variant(schema, "web");
        for property in ["pdf", "render", "browser_profile", "include_screenshot"] {
            let field = web.pointer(&format!("/properties/{property}"));
            assert!(field.is_some(), "web batch items must advertise {property}");
            if property == "include_screenshot" {
                assert!(
                    accepts_boolean(field.unwrap()),
                    "{property} must accept boolean"
                );
            }
        }
        let repo = batch_variant(schema, "repo");
        for property in [
            "symbol",
            "symbol_kind",
            "match_text",
            "expand_to_block",
            "max_block_lines",
            "prefer_local",
        ] {
            assert!(
                repo.pointer(&format!("/properties/{property}")).is_some(),
                "repo fetch items must advertise {property}"
            );
        }
        assert!(!contains_string(schema, "batch_fetch"));
    }
}

#[test]
fn repo_search_advertises_goal_and_sources() {
    let schema = schema_for("repo_search");
    assert!(has_prop(&schema, "goal"), "goal must be advertised");
    assert!(has_prop(&schema, "sources"), "sources must be advertised");
    for legacy in [
        "profile",
        "mode",
        "workflow",
        "providers",
        "timeout_ms",
        "include_docs",
        "include_registry",
        "include_issues",
        "include_releases",
        "include_examples",
        "include_pull_requests",
        "include_changelog",
        "include_migration_guides",
        "include_security_context",
    ] {
        assert!(
            !has_prop(&schema, legacy),
            "legacy {legacy} must stay hidden from ordinary schema"
        );
    }
    for kept in [
        "query",
        "host",
        "owner",
        "repo",
        "ecosystem",
        "package",
        "include_local",
    ] {
        assert!(has_prop(&schema, kept), "{kept} must stay advertised");
    }
}

#[test]
fn research_search_advertises_goal_and_include() {
    let schema = schema_for("research_search");
    assert!(has_prop(&schema, "goal"), "goal must be advertised");
    assert!(has_prop(&schema, "include"), "include must be advertised");
    for legacy in [
        "include_counterpoints",
        "include_primary_sources",
        "include_recent_discussion",
        "include_security_considerations",
        "providers",
        "timeout_ms",
        "workflow",
    ] {
        assert!(
            !has_prop(&schema, legacy),
            "legacy {legacy} must stay hidden"
        );
    }
}

#[test]
fn security_search_advertises_goal_and_include() {
    let schema = schema_for("security_search");
    assert!(has_prop(&schema, "goal"), "goal must be advertised");
    assert!(has_prop(&schema, "include"), "include must be advertised");
    let compact_schema = compact_schema_for("security_search");
    let goal_values = compact_schema["properties"]["goal"]["enum"]
        .as_array()
        .expect("compact security goal must advertise an enum")
        .iter()
        .map(|value| value.as_str().expect("goal enum value is a string"))
        .collect::<Vec<_>>();
    assert_eq!(
        goal_values,
        eggsearch::mcp::tools::canonical::SECURITY_GOAL_VALUES
    );
    for legacy in [
        "include_kev",
        "include_exploit_context",
        "include_defensive_guidance",
        "include_vendor_advisories",
        "providers",
        "timeout_ms",
        "workflow",
    ] {
        assert!(
            !has_prop(&schema, legacy),
            "legacy {legacy} must stay hidden"
        );
    }
}

#[test]
fn repo_map_hides_infrastructure_controls() {
    // `providers` was advertised but never read, so an agent could target a
    // self-hosted forge and silently receive another host's tree. `timeout_ms`
    // is the one tuning knob repo_map legitimately advertises.
    let schema = schema_for("repo_map");
    assert!(
        !has_prop(&schema, "providers"),
        "repo_map providers must stay hidden"
    );
    assert!(has_prop(&schema, "owner"), "owner must stay advertised");
    assert!(has_prop(&schema, "repo"), "repo must stay advertised");
    assert!(has_prop(&schema, "host"), "host must stay advertised");
    assert!(
        has_prop(&schema, "timeout_ms"),
        "repo_map timeout_ms is an advertised knob"
    );
}

#[test]
fn legacy_repo_fields_still_deserialize() {
    let json = r#"{
        "query": "Router::layer",
        "host": "github",
        "owner": "tokio-rs",
        "repo": "axum",
        "profile": "coding",
        "mode": "exact_error",
        "workflow": "error_investigation",
        "include_docs": true,
        "providers": ["github_code"],
        "timeout_ms": 5000
    }"#;
    let args: eggsearch::mcp::tools::RepoSearchArgs = serde_json::from_str(json).unwrap();
    assert_eq!(args.profile.as_deref(), Some("coding"));
    assert_eq!(args.mode.as_deref(), Some("exact_error"));
    assert_eq!(args.workflow.as_deref(), Some("error_investigation"));
    assert_eq!(args.include_docs, Some(true));
}

#[test]
fn canonical_repo_goal_still_deserializes() {
    let json = r#"{"query": "auth middleware", "goal": "security", "sources": ["docs", "issues"]}"#;
    let args: eggsearch::mcp::tools::RepoSearchArgs = serde_json::from_str(json).unwrap();
    assert_eq!(args.goal.as_deref(), Some("security"));
    assert_eq!(args.sources, vec!["docs", "issues"]);
}

#[test]
fn legacy_web_fields_still_deserialize() {
    let json = r#"{"query": "axum", "providers": ["duckduckgo"], "timeout_ms": 5000}"#;
    let args: eggsearch::mcp::tools::WebSearchArgs = serde_json::from_str(json).unwrap();
    assert_eq!(args.providers, vec!["duckduckgo"]);
    assert_eq!(args.timeout_ms, Some(5000));
}

#[test]
fn legacy_research_fields_still_deserialize() {
    let json = r#"{"query": "compare", "workflow": "library_comparison", "include_counterpoints": true, "providers": ["x"], "timeout_ms": 1000}"#;
    let args: eggsearch::mcp::tools::ResearchSearchArgs = serde_json::from_str(json).unwrap();
    assert_eq!(args.workflow.as_deref(), Some("library_comparison"));
    assert_eq!(args.include_counterpoints, Some(true));
}

#[test]
fn legacy_security_fields_still_deserialize() {
    let json = r#"{"query": "CVE-2024-0001", "workflow": "security_review", "include_kev": true, "providers": ["x"], "timeout_ms": 1000}"#;
    let args: eggsearch::mcp::tools::SecuritySearchArgs = serde_json::from_str(json).unwrap();
    assert_eq!(args.workflow.as_deref(), Some("security_review"));
    assert_eq!(args.include_kev, Some(true));
}

#[test]
fn repo_goal_conflict_reports_repair() {
    let r = eggsearch::mcp::tools::canonical::resolve_repo_semantics(
        Some("debug"),
        None,
        None,
        Some("security_review"),
    );
    let err = r.unwrap_err().to_string();
    assert!(err.contains("conflicting goal"), "got: {err}");
    assert!(err.contains("Repair"), "got: {err}");
}

#[test]
fn repo_unknown_goal_enumerates_canonical_values() {
    let r =
        eggsearch::mcp::tools::canonical::resolve_repo_semantics(Some("bogus"), None, None, None);
    let err = r.unwrap_err().to_string();
    assert!(err.contains("understand"), "got: {err}");
    assert!(err.contains("Repair"), "got: {err}");
}

#[test]
fn repo_sources_conflict_reports_repair() {
    let r = eggsearch::mcp::tools::canonical::resolve_repo_sources(
        &["docs".to_string()],
        Some(false),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let err = r.unwrap_err().to_string();
    assert!(err.contains("Repair"), "got: {err}");
}

#[test]
fn research_goal_conflict_reports_repair() {
    let r = eggsearch::mcp::tools::canonical::resolve_research_workflow(
        Some("architecture"),
        Some("security_review"),
    );
    let err = r.unwrap_err().to_string();
    assert!(err.contains("conflicting"), "got: {err}");
    assert!(err.contains("Repair"), "got: {err}");
}

#[test]
fn security_include_conflict_reports_repair() {
    let r = eggsearch::mcp::tools::canonical::resolve_security_includes(
        &["kev".to_string()],
        Some(false),
        None,
        None,
        None,
    );
    let err = r.unwrap_err().to_string();
    assert!(err.contains("Repair"), "got: {err}");
}

fn field_string_enum(schema: &serde_json::Value, field: &str) -> Vec<String> {
    schema
        .pointer(&format!("/properties/{field}/enum"))
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{field} must advertise a string enum in {schema}"))
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn sort_enum_values(mut values: Vec<String>) -> Vec<String> {
    values.sort_unstable();
    values
}

#[test]
fn every_compact_field_exists_in_the_full_schema() {
    let mut missing = Vec::new();
    for tool in tool_definitions() {
        let Some(fields) = eggsearch::mcp::tools::compact_fields(tool.name.as_ref()) else {
            continue;
        };
        let schema = serde_json::to_value(&tool.input_schema).expect("schema serializes");
        for field in fields {
            if !has_prop(&schema, field) {
                missing.push(format!("{}.{}", tool.name, field));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "compact fields missing from full schemas: {missing:?}"
    );
}

#[test]
fn goal_and_research_domain_enums_match_between_profiles_and_runtime() {
    use eggsearch::core::research::{ResearchDomain, RESEARCH_DOMAIN_VALUES};
    use eggsearch::mcp::tools::canonical::{
        parse_repo_goal, parse_research_goal, parse_security_goal, REPO_GOAL_VALUES,
        RESEARCH_GOAL_VALUES, SECURITY_GOAL_VALUES,
    };

    let cases = [
        ("repo_search", "goal", REPO_GOAL_VALUES),
        ("research_search", "goal", RESEARCH_GOAL_VALUES),
        ("security_search", "goal", SECURITY_GOAL_VALUES),
        ("research_search", "research_domain", RESEARCH_DOMAIN_VALUES),
    ];
    for (tool, field, expected) in cases {
        let full = schema_for(tool);
        let compact = compact_schema_for(tool);
        let full_values = field_string_enum(&full, field);
        let compact_values = field_string_enum(&compact, field);
        let expected = expected.iter().map(|value| (*value).to_owned()).collect();
        assert_eq!(
            sort_enum_values(full_values.clone()),
            sort_enum_values(compact_values),
            "{tool}.{field} differs by schema profile"
        );
        assert_eq!(
            sort_enum_values(full_values),
            sort_enum_values(expected),
            "{tool}.{field} differs from its vocabulary constant"
        );
    }

    for value in REPO_GOAL_VALUES {
        assert!(
            parse_repo_goal(value).is_some(),
            "repo goal {value} rejected"
        );
    }
    for value in RESEARCH_GOAL_VALUES {
        assert!(
            parse_research_goal(value).is_some(),
            "research goal {value} rejected"
        );
    }
    for value in SECURITY_GOAL_VALUES {
        assert!(
            parse_security_goal(value).is_some(),
            "security goal {value} rejected"
        );
    }
    for value in RESEARCH_DOMAIN_VALUES {
        assert!(
            ResearchDomain::parse(value).is_some(),
            "research domain {value} rejected"
        );
    }
}

use std::sync::Arc;

use rmcp::model::JsonObject;

fn schema_from_value(value: serde_json::Value) -> Arc<JsonObject> {
    match value {
        serde_json::Value::Object(map) => Arc::new(map),
        _ => Arc::new(JsonObject::new()),
    }
}

fn permissive_object_schema(
    description: &str,
    properties: serde_json::Value,
    required: &[&str],
) -> Arc<JsonObject> {
    let mut schema = serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": true,
    });
    if !description.is_empty() {
        schema["description"] = serde_json::Value::String(description.to_string());
    }
    schema_from_value(schema)
}

pub fn output_schema_for(tool: &str) -> Option<Arc<JsonObject>> {
    match tool {
        "fetch" => Some(permissive_object_schema(
            "Unified bounded fetch envelope with ordered per-item results and aggregate telemetry.",
            serde_json::json!({
                "results": {"type": "array"},
                "fetched": {"type": "integer"},
                "failed": {"type": "integer"},
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "telemetry": {"type": "object"},
                "item_from": {"type": "integer"},
                "item_to": {"type": "integer"},
                "item_total": {"type": "integer"},
                "next_offset": {"type": "integer"},
                "truncated": {"type": "boolean"},
                "total_chars_returned": {"type": "integer"},
                "total_payload_chars": {"type": "integer"},
                "response_detail": {"type": "string"},
            }),
            &["results"],
        )),
        "build_evidence_bundle" => Some(permissive_object_schema(
            "Deterministic evidence packaging envelope for handoff.",
            serde_json::json!({
                "sources": {"type": "array"},
                "fetches": {"type": "array"},
                "warnings": {"type": "array"},
            }),
            &[],
        )),
        "repo_fetch" => Some(permissive_object_schema(
            "Bounded repository file or span envelope.",
            serde_json::json!({
                "text": {"type": ["string", "null"]},
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "trust_markers": {"type": "object"},
            }),
            &[],
        )),
        "repo_map" => Some(permissive_object_schema(
            "Repository structure discovery envelope without file contents.",
            serde_json::json!({
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "structure_truncated": {"type": "boolean"},
            }),
            &[],
        )),
        "repo_search" => Some(permissive_object_schema(
            "Repository evidence envelope with grouped bundles.",
            serde_json::json!({
                "results": {"type": "array"},
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "next_actions": {"type": "array"},
                "retrieval_summary": {"type": "object"},
                "excerpt_economy": {"type": "object"},
            }),
            &[],
        )),
        "research_search" => Some(permissive_object_schema(
            "",
            serde_json::json!({
                "results": {"type": "array"},
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "next_actions": {"type": "array"},
                "excerpt_economy": {"type": "object"},
                "group_from": {"type": "integer"},
                "next_offset": {"type": "integer"},
                "total_groups": {"type": "integer"},
                "returned_groups": {"type": "integer"},
                "aggregate_scope": {"type": "string"},
            }),
            &[],
        )),
        "security_search" => Some(permissive_object_schema(
            "Security evidence envelope with applicability context.",
            serde_json::json!({
                "results": {"type": "array"},
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "next_actions": {"type": "array"},
                "excerpt_economy": {"type": "object"},
            }),
            &[],
        )),
        "web_search" => Some(permissive_object_schema(
            "Web source discovery envelope. Query/results with permissive routing metadata.",
            serde_json::json!({
                "query": {"type": "string"},
                "results": {"type": "array"},
                "providers_queried": {"type": "array"},
                "warnings": {"type": "array"},
                "structured_warnings": {"type": "array"},
                "next_actions": {"type": "array"},
                "excerpt_economy": {"type": "object"},
            }),
            &["query", "results"],
        )),
        "knowledge_brief" => Some(permissive_object_schema(
            "Cutoff-aware candidate developments. Temporal relationships describe dated evidence, not model ignorance.",
            serde_json::json!({
                "topic": {"type": "string"},
                "model_resolution": {"type": "object"},
                "deltas": {"type": "array"},
                "total_payload_chars": {"type": "integer"},
                "retrieval_summary": {"type": "object"},
                "coverage": {"type": "object"},
                "warnings": {"type": "array"},
                "truncated": {"type": "boolean"},
                "budget_exhausted": {"type": "boolean"},
                "next_actions": {"type": "array"},
            }),
            &["topic", "deltas"],
        )),
        "provider_status" => Some(permissive_object_schema(
            "Diagnostic provider and capability report envelope. Open-ended capability metadata is permissive.",
            serde_json::json!({
                "providers": {"type": "array"},
                "mode": {"type": "string"},
                "server_capabilities": {"type": "object"},
                "challenge_solver": {"type": "object"},
                "probe": {"type": "object"},
            }),
            &["providers"],
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_stable_tools_have_output_schemas() {
        for name in crate::mcp::tool_contract::tool_names() {
            assert!(
                output_schema_for(name).is_some(),
                "tool '{name}' must have an output schema or a documented exception"
            );
        }
    }

    #[test]
    fn output_schemas_are_objects() {
        for name in crate::mcp::tool_contract::tool_names() {
            let schema = output_schema_for(name).expect("schema exists");
            assert_eq!(
                schema.get("type").and_then(|v| v.as_str()),
                Some("object"),
                "tool '{name}' output schema must be an object"
            );
        }
    }

    #[test]
    fn output_schemas_stay_compact() {
        for name in crate::mcp::tool_contract::tool_names() {
            let schema = output_schema_for(name).expect("schema exists");
            let bytes = serde_json::to_string(&schema).unwrap().len();
            assert!(
                bytes <= 1200,
                "tool '{name}' output schema is {bytes} bytes, over 1200 budget"
            );
        }
    }
}

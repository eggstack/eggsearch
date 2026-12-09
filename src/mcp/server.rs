//! MCP server implementation using the `rmcp` crate.

use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResponse, CallToolResult, CancelTaskParams, GetTaskParams, GetTaskResult,
    Implementation, InitializeResult, ListToolsResult, PaginatedRequestParams, ServerCapabilities,
    ServerConfig, UpdateTaskParams,
};
use rmcp::service::RequestContext;
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, RoleServer, ServerHandler};

use crate::core::config::McpToolPreset;
use crate::mcp::advertisement;
use crate::mcp::progress::ProgressSink;
use crate::mcp::state::ServerState;
use crate::mcp::tasks::{
    complete_response, is_eligible, run_cancellable, task_response, TaskRuntime,
};
use crate::mcp::tools::{
    compact_fields, map_tool_outcome, map_tool_result,
    run_batch_fetch_with_host_scope_and_progress, run_build_evidence_bundle,
    run_fetch_with_host_scope_and_progress, run_knowledge_brief, run_provider_status_async,
    run_repo_fetch_with_host_scope, run_repo_map_with_host_scope, run_repo_search_with_host_scope,
    run_research_search_with_progress, run_security_search, run_web_fetch_outcome_with_progress,
    run_web_search, BatchFetchArgs, EvidenceBundleArgs, FetchArgs, KnowledgeBriefArgs,
    ProviderStatusArgs, RepoFetchArgs, RepoMapArgs, RepoSearchArgs, ResearchSearchArgs,
    SecuritySearchArgs, ToolError, ToolOutcome, WebFetchArgs, WebSearchArgs,
};

/// Argument keys a tool's own argument struct accepts that the advertised
/// schema omits.
///
/// The advertised schema hides the legacy aliases and the feature-gated
/// fields, so they never appear in the advertised properties. The
/// unknown-field boundary must still accept them: rejecting a documented
/// alias would turn a working call into a repairable error.
/// `every_hidden_argument_key_is_accepted` keeps this table in step with
/// the argument structs.
const HIDDEN_ARGUMENT_KEYS: &[(&str, &[&str])] = &[
    ("batch_fetch", &["urls"]),
    (
        "knowledge_brief",
        &[
            crate::mcp::tools::CUTOFF_FIELD_NEAR_MISS_KEYS[0],
            crate::mcp::tools::CUTOFF_FIELD_NEAR_MISS_KEYS[1],
            crate::mcp::tools::CUTOFF_FIELD_NEAR_MISS_KEYS[2],
        ],
    ),
    (
        "repo_fetch",
        &["response_detail", "test_fetch_url", "timeout_ms"],
    ),
    ("repo_map", &["providers"]),
    (
        "repo_search",
        &[
            "include_changelog",
            "include_docs",
            "include_examples",
            "include_issues",
            "include_migration_guides",
            "include_pull_requests",
            "include_registry",
            "include_releases",
            "include_security_context",
            "mode",
            "profile",
            "providers",
            "timeout_ms",
            "workflow",
        ],
    ),
    (
        "research_search",
        &[
            "domain",
            "include_counterpoints",
            "include_primary_sources",
            "include_recent_discussion",
            "include_security_considerations",
            "providers",
            "source_types",
            "sources",
            "timeout_ms",
            "workflow",
        ],
    ),
    (
        "security_search",
        &[
            "include_defensive_guidance",
            "include_exploit_context",
            "include_kev",
            "include_vendor_advisories",
            "providers",
            "timeout_ms",
            "workflow",
        ],
    ),
    (
        "web_fetch",
        &[
            "browser_profile",
            "include_screenshot",
            "max_length",
            "pdf",
            "prompt",
            "question",
            "render",
            "start_index",
        ],
    ),
    ("web_search", &["providers", "timeout_ms"]),
];

fn batch_contains_screenshot(items: &[crate::core::batch_fetch::BatchFetchItem]) -> bool {
    items.iter().any(|item| {
        matches!(
            item,
            crate::core::batch_fetch::BatchFetchItem::Web {
                include_screenshot: Some(true),
                ..
            }
        )
    })
}

#[derive(Clone)]
pub struct EggsearchServer {
    state: Arc<ServerState>,
    tool_router: ToolRouter<Self>,
    advertised_tools: Arc<Vec<rmcp::model::Tool>>,
    advertised_fingerprint: Arc<str>,
    tool_preset: McpToolPreset,
    instructions: Arc<str>,
    tasks: Option<Arc<TaskRuntime>>,
}

impl std::fmt::Debug for EggsearchServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EggsearchServer").finish()
    }
}

impl EggsearchServer {
    pub fn new(state: Arc<ServerState>) -> Self {
        let profile = state.config.mcp.schema_profile;
        let preset = state.config.mcp.tool_preset;
        let tool_router = Self::tool_router();
        let canonical_tools = tool_router
            .list_all()
            .into_iter()
            .filter(|tool| crate::mcp::tool_contract::is_known_tool(tool.name.as_ref()))
            .collect();
        let mut advertised_tools =
            apply_search_schema_enums(apply_contract_metadata(canonical_tools));
        if profile == crate::core::config::McpSchemaProfile::Compact {
            advertised_tools = apply_compact_profile(advertised_tools);
        } else {
            advertised_tools = apply_evidence_bundle_projection(advertised_tools);
        }
        let advertised_tools = advertisement::filter_tools(preset, advertised_tools);
        let advertised_tools = Arc::new(advertised_tools);
        let advertised_fingerprint: Arc<str> = contract_fingerprint(&advertised_tools).into();
        let instructions: Arc<str> = advertisement::instructions(preset).into();
        tracing::info!(
            "mcp advertisement preset={} schema_profile={} advertised={} hidden={}",
            preset.as_str(),
            profile.as_str(),
            advertised_tools.len(),
            advertisement::hidden_tools(preset).join(",")
        );
        let tasks = TaskRuntime::from_config(&state.config.mcp.tasks).map(Arc::new);
        Self {
            state,
            tool_router,
            advertised_tools,
            advertised_fingerprint,
            tool_preset: preset,
            instructions,
            tasks,
        }
    }

    pub fn task_runtime(&self) -> Option<&TaskRuntime> {
        self.tasks.as_deref()
    }

    pub fn tool_definitions(&self) -> Vec<rmcp::model::Tool> {
        self.advertised_tools.as_ref().clone()
    }

    /// Active advertisement preset resolved from process configuration.
    pub fn tool_preset(&self) -> McpToolPreset {
        self.tool_preset
    }

    /// Tool names registered for dispatch, independent of advertisement.
    ///
    /// The router is never filtered by a preset: hidden tools still
    /// execute when a caller names them explicitly.
    pub fn routed_tool_names(&self) -> Vec<String> {
        self.tool_router
            .list_all()
            .iter()
            .map(|tool| tool.name.to_string())
            .collect()
    }

    /// Deterministic content fingerprint of the public tool contract.
    ///
    /// Covers canonical names, descriptions, annotations, and advertised
    /// input/output schemas. Suitable for client-side caching of
    /// `tools/list` by content rather than by count.
    pub fn tool_fingerprint(&self) -> String {
        self.advertised_fingerprint.to_string()
    }

    /// Rejection envelope for arguments the named tool cannot interpret.
    ///
    /// Returns `None` when the arguments deserialize or the name is not
    /// routed, so an unknown tool name keeps the router's `-32602` error and
    /// every accepted call keeps its existing behaviour.
    pub fn argument_rejection(
        &self,
        request: &rmcp::model::CallToolRequestParams,
    ) -> Option<CallToolResponse> {
        let arguments = request.arguments.clone().unwrap_or_default();
        let payload = match request.name.as_ref() {
            "web_search" => self.argument_failure::<WebSearchArgs>("web_search", &arguments)?,
            "provider_status" => {
                self.argument_failure::<ProviderStatusArgs>("provider_status", &arguments)?
            }
            "repo_search" => self.argument_failure::<RepoSearchArgs>("repo_search", &arguments)?,
            "web_fetch" => self.argument_failure::<WebFetchArgs>("web_fetch", &arguments)?,
            "fetch" => self.argument_failure::<FetchArgs>("fetch", &arguments)?,
            "repo_fetch" => self.argument_failure::<RepoFetchArgs>("repo_fetch", &arguments)?,
            "security_search" => {
                self.argument_failure::<SecuritySearchArgs>("security_search", &arguments)?
            }
            "knowledge_brief" => {
                self.argument_failure::<KnowledgeBriefArgs>("knowledge_brief", &arguments)?
            }
            "research_search" => {
                self.argument_failure::<ResearchSearchArgs>("research_search", &arguments)?
            }
            "batch_fetch" => self.argument_failure::<BatchFetchArgs>("batch_fetch", &arguments)?,
            "repo_map" => self.argument_failure::<RepoMapArgs>("repo_map", &arguments)?,
            "build_evidence_bundle" => {
                self.argument_failure::<EvidenceBundleArgs>("build_evidence_bundle", &arguments)?
            }
            _ => return None,
        };
        Some(CallToolResult::structured_error(payload).into())
    }

    fn argument_failure<T: serde::de::DeserializeOwned>(
        &self,
        tool: &str,
        arguments: &rmcp::model::JsonObject,
    ) -> Option<serde_json::Value> {
        let mut accepted = self.argument_properties(tool)?;
        accepted.extend(
            HIDDEN_ARGUMENT_KEYS
                .iter()
                .find(|(name, _)| *name == tool)
                .map(|(_, keys)| keys.iter().map(|key| key.to_string()).collect::<Vec<_>>())
                .unwrap_or_default(),
        );
        accepted.sort();
        accepted.dedup();
        if let Some(field) = arguments
            .keys()
            .find(|field| !field.starts_with('_') && !accepted.contains(field))
        {
            let field: String = field
                .chars()
                .filter(|character| {
                    character.is_ascii_alphanumeric() || matches!(*character, '_' | '-' | '.')
                })
                .take(128)
                .collect();
            let field = if field.is_empty() { "unknown" } else { &field };
            let accepted_refs: Vec<&str> = accepted.iter().map(String::as_str).collect();
            let message = format!(
                "invalid arguments for `{tool}`: unknown field `{field}`; accepted fields: {}",
                accepted.join(", ")
            );
            return Some(
                crate::mcp::tools::ToolError::execution_with_repair(
                    crate::mcp::tools::ToolErrorCode::InvalidRequest,
                    message,
                    crate::mcp::tools::RepairHint::new(Some(field), &accepted_refs, None),
                )
                .error_payload(),
            );
        }
        let error =
            serde_json::from_value::<T>(serde_json::Value::Object(arguments.clone())).err()?;
        Some(crate::mcp::tools::argument_envelope::<T>(
            tool, arguments, &error,
        ))
    }

    fn argument_properties(&self, tool: &str) -> Option<Vec<String>> {
        let definition = self
            .advertised_tools
            .iter()
            .find(|definition| definition.name.as_ref() == tool)
            .cloned()
            .or_else(|| {
                self.tool_router
                    .list_all()
                    .into_iter()
                    .find(|definition| definition.name.as_ref() == tool)
            })?;
        let schema = serde_json::Value::Object(definition.input_schema.as_ref().clone());
        Some(
            schema
                .get("properties")?
                .as_object()?
                .keys()
                .cloned()
                .collect(),
        )
    }

    /// Single response seam: advertised pointers never name a hidden tool.
    fn respond(
        &self,
        result: Result<serde_json::Value, ToolError>,
    ) -> Result<CallToolResult, McpError> {
        map_tool_result(result.map(|value| advertisement::filter_payload(self.tool_preset, value)))
    }

    fn respond_response(
        &self,
        result: Result<serde_json::Value, ToolError>,
    ) -> Result<CallToolResponse, McpError> {
        let payload = result.map(|value| advertisement::filter_payload(self.tool_preset, value));
        complete_response(map_tool_result(payload)?)
    }

    fn respond_outcome(
        &self,
        result: Result<ToolOutcome, ToolError>,
    ) -> Result<CallToolResult, McpError> {
        map_tool_outcome(result.map(|mut outcome| {
            outcome.value = advertisement::filter_payload(self.tool_preset, outcome.value);
            outcome
        }))
    }

    fn respond_response_outcome(
        &self,
        result: Result<ToolOutcome, ToolError>,
    ) -> Result<CallToolResponse, McpError> {
        complete_response(self.respond_outcome(result)?)
    }

    fn spawn_task<F>(&self, eligible: bool, build: F) -> Option<rmcp::model::CreateTaskResult>
    where
        F: FnOnce(
                Arc<ServerState>,
            ) -> std::pin::Pin<
                Box<dyn std::future::Future<Output = Result<serde_json::Value, ToolError>> + Send>,
            > + Send
            + 'static,
    {
        let runtime = self.tasks.as_ref()?;
        if !eligible || runtime.at_capacity() {
            return None;
        }
        let preset = self.tool_preset;
        let state = self.state.clone();
        let runtime = runtime.clone();
        Some(runtime.spawn(move |context| {
            Box::pin(async move {
                let work = async move {
                    match build(state).await {
                        Ok(value) => {
                            map_tool_result(Ok(advertisement::filter_payload(preset, value)))
                        }
                        Err(error) => map_tool_result(Err(error)),
                    }
                };
                run_cancellable(Some(context), work).await
            })
        }))
    }
}

fn apply_compact_profile(mut tools: Vec<rmcp::model::Tool>) -> Vec<rmcp::model::Tool> {
    for tool in &mut tools {
        if let Some(description) = compact_description(tool.name.as_ref()) {
            tool.description = Some(description.into());
        }
        let mut schema = serde_json::Value::Object(tool.input_schema.as_ref().clone());
        compact_schema(tool.name.as_ref(), &mut schema);
        if let Some(object) = schema.as_object() {
            tool.input_schema = Arc::new(object.clone());
        }
        tool.output_schema = None;
    }
    tools
}

fn compact_description(name: &str) -> Option<&'static str> {
    Some(match name {
        "web_search" => "Search the public web for sources; use fetch to inspect a result.",
        "provider_status" => "Report routable providers by default; request diagnostic detail for the full capability matrix. Use only when availability is in question; it is not a normal first research step.",
        "repo_search" => "Discover repository evidence across source, docs, issues, releases, and packages. A `symbol` requires a non-empty `query` or `owner`+`repo`. Local search is opt-in.",
        "fetch" => "Fetch one or more selected web or repository targets with bounded results; do not search or crawl.",
        "security_search" => "Find vulnerability and advisory evidence. Requires at least one of `query`, `package`, `cve_id`, `ghsa_id`, `osv_id`, or `rustsec_id`; use `web_search` for background.",
        "research_search" => "Gather grouped evidence for complex research questions.",

        "repo_map" => "Describe a repository layout without file contents. Requires forge identity via `owner` and `repo`; a matching local checkout may enrich the result.",
        "build_evidence_bundle" => {
            "Package selected evidence for handoff; pass prior output in `sources` or `fetches` (at least one required). Does not search, fetch, or summarize."
        }
        _ => return None,
    })
}

fn compact_schema(name: &str, schema: &mut serde_json::Value) {
    const COMMON: &[&str] = &["response_detail"];
    let allowed = compact_fields(name).unwrap_or(COMMON);
    compact_schema_value(schema, allowed, name == "fetch", true);
    if name == "build_evidence_bundle" {
        project_evidence_bundle_schema(schema);
    }
}

fn apply_search_schema_enums(mut tools: Vec<rmcp::model::Tool>) -> Vec<rmcp::model::Tool> {
    for tool in &mut tools {
        let name = tool.name.as_ref();
        let mut schema = serde_json::Value::Object(tool.input_schema.as_ref().clone());
        match name {
            "repo_search" => set_search_schema_values(
                &mut schema,
                "goal",
                crate::mcp::tools::canonical::REPO_GOAL_VALUES,
                "Repository workflow goal.",
            ),
            "research_search" => {
                set_search_schema_values(
                    &mut schema,
                    "goal",
                    crate::mcp::tools::canonical::RESEARCH_GOAL_VALUES,
                    "Research workflow goal.",
                );
                set_search_schema_values(
                    &mut schema,
                    "research_domain",
                    crate::core::research::RESEARCH_DOMAIN_VALUES,
                    "Research domain.",
                );
            }
            "security_search" => set_search_schema_values(
                &mut schema,
                "goal",
                crate::mcp::tools::canonical::SECURITY_GOAL_VALUES,
                "Security workflow goal.",
            ),
            "provider_status" => {
                if let Some(field_schema) = schema.pointer_mut("/properties/response_detail") {
                    set_schema_description(
                        field_schema,
                        "Response detail accepts compact, standard, brief, or diagnostic; omitted defaults to compact.",
                    );
                }
            }
            _ => continue,
        }
        if let Some(object) = schema.as_object() {
            tool.input_schema = Arc::new(object.clone());
        }
    }
    tools
}

fn set_search_schema_values(
    schema: &mut serde_json::Value,
    field: &str,
    values: &[&str],
    label: &str,
) {
    if let Some(field_schema) = schema.pointer_mut(&format!("/properties/{field}")) {
        set_string_schema_enum(field_schema, values);
        set_schema_description(
            field_schema,
            format!("{label} Accepted values: {}.", values.join(", ")),
        );
    }
}

fn set_schema_description(schema: &mut serde_json::Value, description: impl Into<String>) {
    if let Some(object) = schema.as_object_mut() {
        object.insert(
            "description".into(),
            serde_json::Value::String(description.into()),
        );
    }
}

fn set_string_schema_enum(schema: &mut serde_json::Value, values: &[&str]) {
    match schema {
        serde_json::Value::Object(object) => {
            match object.get("type") {
                Some(serde_json::Value::String(kind)) if kind == "string" => {
                    object.insert(
                        "enum".into(),
                        serde_json::Value::Array(
                            values
                                .iter()
                                .map(|value| serde_json::Value::String((*value).into()))
                                .collect(),
                        ),
                    );
                }
                Some(serde_json::Value::Array(kinds))
                    if kinds.iter().any(|kind| kind.as_str() == Some("string")) =>
                {
                    let mut allowed: Vec<serde_json::Value> = values
                        .iter()
                        .map(|value| serde_json::Value::String((*value).into()))
                        .collect();
                    if kinds.iter().any(serde_json::Value::is_null) {
                        allowed.push(serde_json::Value::Null);
                    }
                    object.insert("enum".into(), serde_json::Value::Array(allowed));
                }
                _ => {}
            }
            for key in ["anyOf", "oneOf", "allOf"] {
                if let Some(variants) = object
                    .get_mut(key)
                    .and_then(serde_json::Value::as_array_mut)
                {
                    for variant in variants {
                        set_string_schema_enum(variant, values);
                    }
                }
            }
        }
        serde_json::Value::Array(variants) => {
            for value in variants {
                set_string_schema_enum(value, values);
            }
        }
        _ => {}
    }
}

fn apply_evidence_bundle_projection(mut tools: Vec<rmcp::model::Tool>) -> Vec<rmcp::model::Tool> {
    for tool in &mut tools {
        if tool.name.as_ref() != "build_evidence_bundle" {
            continue;
        }
        let mut schema = serde_json::Value::Object(tool.input_schema.as_ref().clone());
        project_evidence_bundle_schema(&mut schema);
        if let Some(object) = schema.as_object() {
            tool.input_schema = Arc::new(object.clone());
        }
    }
    tools
}

fn project_evidence_bundle_schema(schema: &mut serde_json::Value) {
    let Some(properties) = schema
        .get_mut("properties")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    properties.insert(
        "sources".into(),
        serde_json::json!({
            "type": "array",
            "description": "Source cards from a search response to include.",
            "items": {
                "type": "object",
                "properties": {
                    "id": {"type": "string"},
                    "url": {"type": "string"},
                    "title": {"type": "string"},
                    "snippet": {"type": "string"},
                    "providers": {"type": "array", "items": {"type": "string"}},
                    "trust": {"type": "string"},
                    "trust_markers": {"type": "object"},
                    "metadata": {"type": "object"},
                    "quality": {"type": "object"}
                }
            }
        }),
    );
    properties.insert(
        "fetches".into(),
        serde_json::json!({
            "type": "array",
            "description": "Fetched items from a fetch response to include.",
            "items": {
                "type": "object",
                "properties": {
                    "source_id": {"type": "string"},
                    "url": {"type": "string"},
                    "fetched": {"type": "boolean"},
                    "content_type": {"type": "string"},
                    "text": {"type": "string"},
                    "truncated": {"type": "boolean"},
                    "trust": {"type": "string"},
                    "warnings": {"type": "array", "items": {"type": "string"}}
                }
            }
        }),
    );
    let response_detail = schema.pointer("/$defs/ResponseDetail").cloned();
    if let Some(object) = schema.as_object_mut() {
        if let Some(response_detail) = response_detail {
            object.insert(
                "$defs".into(),
                serde_json::json!({"ResponseDetail": response_detail}),
            );
        } else {
            object.remove("$defs");
        }
    }
}

fn compact_schema_value(
    value: &mut serde_json::Value,
    allowed: &[&str],
    preserve_nested_fields: bool,
    root: bool,
) {
    match value {
        serde_json::Value::Object(object) => {
            let required = object
                .get("required")
                .and_then(serde_json::Value::as_array)
                .cloned()
                .unwrap_or_default();
            if let Some(properties) = object.get_mut("properties").and_then(|v| v.as_object_mut()) {
                properties.retain(|key, _| {
                    (!root && preserve_nested_fields)
                        || allowed.contains(&key.as_str())
                        || required.iter().any(|entry| entry.as_str() == Some(key))
                });
                for value in properties.values_mut() {
                    compact_schema_value(value, &[], preserve_nested_fields, false);
                }
            }
            object.remove("description");
            object.remove("title");
            object.insert("additionalProperties".into(), serde_json::Value::Bool(true));
            if let Some(defs) = object.get_mut("$defs").and_then(|v| v.as_object_mut()) {
                for value in defs.values_mut() {
                    compact_schema_value(value, &[], preserve_nested_fields, false);
                }
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                compact_schema_value(value, &[], preserve_nested_fields, false);
            }
        }
        _ => {}
    }
}

#[tool_router]
impl EggsearchServer {
    #[tool(
        name = "web_search",
        description = "Find candidate public web sources as source cards. Use for general research with `query`; inspect content with `fetch`. Returns source cards only, never page text or a synthesized answer.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn web_search(
        &self,
        Parameters(args): Parameters<WebSearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        self.respond(run_web_search(state, args).await)
    }

    #[tool(
        name = "provider_status",
        description = "Report configured providers, capabilities, and recipes for diagnostics. Use only when availability is in question; not a normal first research step.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn provider_status(
        &self,
        Parameters(args): Parameters<ProviderStatusArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        self.respond(run_provider_status_async(state, args).await)
    }

    #[tool(
        name = "repo_search",
        description = "Discover repository evidence across source, docs, issues, releases, and packages. A `symbol` requires a non-empty `query` or `owner`+`repo`. Local workspace search is opt-in configuration; native issue, release, and package search needs a configured provider. Use `fetch` with a repo item only after a concrete file/span is known.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn repo_search(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<RepoSearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        let host_scope = context.meta.0 .0.get("codegg/host-local-scope").cloned();
        self.respond(run_repo_search_with_host_scope(state, args, host_scope).await)
    }

    #[tool(
        name = "web_fetch",
        description = "Legacy direct-call compatibility alias for one HTTP(S) URL; accepts the existing WebFetchArgs shape and response. Use canonical `fetch` for discovery.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn web_fetch(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<WebFetchArgs>,
    ) -> Result<CallToolResponse, McpError> {
        let state = self.state.clone();
        let mut progress = ProgressSink::from_context(&context);
        self.respond_response_outcome(
            run_web_fetch_outcome_with_progress(state, args, &mut progress).await,
        )
    }

    #[tool(
        name = "fetch",
        description = "Fetch explicitly selected web URLs and repository targets, or return a bounded site URL inventory without fetching discovered targets. Repo items take a structured locator with optional symbol or line span. Site discovery does not traverse discovered URLs.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn fetch(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<FetchArgs>,
    ) -> Result<CallToolResponse, McpError> {
        let (batch_args, _) = args.clone().into_batch_parts();
        let item_count = batch_args.items.len();
        let eligible =
            is_eligible("fetch", None, item_count) && !batch_contains_screenshot(&batch_args.items);
        let host_scope = context.meta.0 .0.get("codegg/host-local-scope").cloned();
        let task_args = args.clone();
        let task_host_scope = host_scope.clone();
        if let Some(offloaded) = self.spawn_task(eligible, move |state| {
            Box::pin(async move {
                let mut sink = ProgressSink::disabled();
                run_fetch_with_host_scope_and_progress(state, task_args, task_host_scope, &mut sink)
                    .await
                    .map(|outcome| outcome.value)
            })
        }) {
            return task_response(offloaded);
        }
        let state = self.state.clone();
        let mut progress = ProgressSink::from_context(&context);
        self.respond_response_outcome(
            run_fetch_with_host_scope_and_progress(state, args, host_scope, &mut progress).await,
        )
    }

    #[tool(
        name = "repo_fetch",
        description = "Fetch a known repository file or span by structured locator. Use after `repo_search` with `owner`, `repo`, `path`; for arbitrary URLs use `fetch`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn repo_fetch(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<RepoFetchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        let host_scope = context.meta.0 .0.get("codegg/host-local-scope").cloned();
        self.respond(run_repo_fetch_with_host_scope(state, args, host_scope).await)
    }

    #[tool(
        name = "security_search",
        description = "Find vulnerability and advisory evidence with applicability context. Use for CVE/GHSA/advisory questions with `query`; for general background use `web_search`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn security_search(
        &self,
        Parameters(args): Parameters<SecuritySearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        self.respond(run_security_search(state, args).await)
    }

    #[tool(
        name = "knowledge_brief",
        description = "Rank candidate developments whose dated evidence is after a model cutoff. Use with `topic` and optional `model_id`; does not synthesize answers or claim a model lacks a fact.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn knowledge_brief(
        &self,
        Parameters(args): Parameters<KnowledgeBriefArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        self.respond(run_knowledge_brief(state, args).await)
    }

    #[tool(
        name = "research_search",
        description = "Gather multi-source evidence for complex architectural questions. Use when flat search is insufficient with `query`; does not synthesize answers or fetch pages.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn research_search(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<ResearchSearchArgs>,
    ) -> Result<CallToolResponse, McpError> {
        let eligible = is_eligible("research_search", args.depth.as_deref(), 0);
        let task_args = args.clone();
        if let Some(offloaded) = self.spawn_task(eligible, move |state| {
            Box::pin(async move {
                let mut sink = ProgressSink::disabled();
                run_research_search_with_progress(state, task_args, &mut sink).await
            })
        }) {
            return task_response(offloaded);
        }
        let state = self.state.clone();
        let mut progress = ProgressSink::from_context(&context);
        self.respond_response(run_research_search_with_progress(state, args, &mut progress).await)
    }

    #[tool(
        name = "batch_fetch",
        description = "Legacy direct-call compatibility alias for the existing batch request and response. Use canonical `fetch` for discovery.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn batch_fetch(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<BatchFetchArgs>,
    ) -> Result<CallToolResponse, McpError> {
        let item_count = args.items.len();
        let eligible =
            is_eligible("batch_fetch", None, item_count) && !batch_contains_screenshot(&args.items);
        let host_scope = context.meta.0 .0.get("codegg/host-local-scope").cloned();
        let task_args = args.clone();
        let task_host_scope = host_scope.clone();
        if let Some(offloaded) = self.spawn_task(eligible, move |state| {
            Box::pin(async move {
                let mut sink = ProgressSink::disabled();
                run_batch_fetch_with_host_scope_and_progress(
                    state,
                    task_args,
                    task_host_scope,
                    &mut sink,
                )
                .await
                .map(|outcome| outcome.value)
            })
        }) {
            return task_response(offloaded);
        }
        let state = self.state.clone();
        let mut progress = ProgressSink::from_context(&context);
        self.respond_response_outcome(
            run_batch_fetch_with_host_scope_and_progress(state, args, host_scope, &mut progress)
                .await,
        )
    }

    #[tool(
        name = "repo_map",
        description = "Describe a repository layout without file contents. Use to orient before `repo_search` with `owner`, `repo`; not a substitute for search or fetch.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn repo_map(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(args): Parameters<RepoMapArgs>,
    ) -> Result<CallToolResult, McpError> {
        let state = self.state.clone();
        let host_scope = context.meta.0 .0.get("codegg/host-local-scope").cloned();
        self.respond(run_repo_map_with_host_scope(state, args, host_scope).await)
    }

    #[tool(
        name = "build_evidence_bundle",
        description = "Package already-selected search and fetch evidence for handoff. Pass prior tool output verbatim in `sources` and `fetches`; nested metadata is accepted but not re-advertised. Does not search, fetch, or summarize.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn build_evidence_bundle(
        &self,
        Parameters(args): Parameters<EvidenceBundleArgs>,
    ) -> Result<CallToolResult, McpError> {
        self.respond(run_build_evidence_bundle(args))
    }
}

#[tool_handler]
impl ServerHandler for EggsearchServer {
    /// An argument that cannot be deserialized reaches the same repairable
    /// envelope as every other rejection, instead of a plain-text payload.
    async fn call_tool(
        &self,
        request: rmcp::model::CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        if let Some(rejection) = self.argument_rejection(&request) {
            return Ok(rejection);
        }
        let call = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        self.tool_router.call(call).await
    }

    fn get_info(&self) -> ServerConfig {
        let builder = ServerCapabilities::builder().enable_tools();
        let capabilities = if self.tasks.is_some() {
            builder.enable_tasks().build()
        } else {
            builder.build()
        };
        let implementation = Implementation::new("eggsearch", env!("CARGO_PKG_VERSION"));
        InitializeResult::new(capabilities)
            .with_instructions(self.instructions.as_ref())
            .with_server_info(implementation)
    }

    async fn get_task(
        &self,
        request: GetTaskParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, McpError> {
        match self.tasks.as_deref() {
            Some(runtime) => runtime.get_task(&request),
            None => Err(McpError::method_not_found::<rmcp::model::GetTaskMethod>()),
        }
    }

    async fn update_task(
        &self,
        request: UpdateTaskParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        match self.tasks.as_deref() {
            Some(runtime) => runtime.update_task(&request),
            None => Err(McpError::method_not_found::<rmcp::model::UpdateTaskMethod>()),
        }
    }

    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        match self.tasks.as_deref() {
            Some(runtime) => runtime.cancel_task(&request),
            None => Err(McpError::method_not_found::<rmcp::model::CancelTaskMethod>()),
        }
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let _ = &self.tool_router;
        let tools = self.tool_definitions();
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }
}

/// Apply canonical contract descriptions and annotations to tool metadata.
///
/// Annotations are static hints only. In particular `provider_status`
/// reports `open_world_hint=false` even though `probe=true` performs bounded
/// live liveness checks; annotations never vary by arguments and are not
/// permission controls.
///
/// Output schemas are attached from generated response types where the tool
/// returns a typed envelope, or from a permissive stable-envelope schema
/// where the runtime payload is an ad-hoc `json!` envelope with open-ended
/// metadata. Tools are sorted by name so `tools/list` is deterministic and
/// cacheable across transports and protocol eras.
fn apply_contract_metadata(tools: Vec<rmcp::model::Tool>) -> Vec<rmcp::model::Tool> {
    let mut tools: Vec<rmcp::model::Tool> = tools
        .into_iter()
        .map(|mut tool| {
            if let Some(contract) = crate::mcp::tool_contract::lookup(tool.name.as_ref()) {
                tool.description = Some(contract.description.into());
                tool.annotations = Some(contract.annotations());
            }
            if let Some(schema) = crate::mcp::output_schema::output_schema_for(tool.name.as_ref()) {
                tool.output_schema = Some(schema);
            }
            tool
        })
        .collect();
    tools.sort_by(|a, b| a.name.as_ref().cmp(b.name.as_ref()));
    tools
}

/// Deterministic content fingerprint of advertised tool contracts.
///
/// Hashes canonical names, descriptions, annotations, serialized
/// input/output schemas, and canonical discovery metadata (domain,
/// disclosure, purpose/use-when/not-for, keywords, aliases, related/next)
/// with FNV-1a. Changes only when the public contract changes. Exposed for
/// client-side `tools/list` caching and regression tests. Cache by this
/// fingerprint plus the server version, never by tool count; apply
/// hydration state after retrieving a cached base surface.
fn contract_fingerprint(tools: &[rmcp::model::Tool]) -> String {
    use std::hash::Hasher;
    let mut hasher = fnv1a64();
    for tool in tools {
        hash_str(&mut hasher, tool.name.as_ref());
        hash_str(&mut hasher, tool.description.as_deref().unwrap_or_default());
        if let Some(annotations) = &tool.annotations {
            hash_str(
                &mut hasher,
                &serde_json::to_string(annotations).unwrap_or_default(),
            );
        }
        hash_str(
            &mut hasher,
            &serde_json::to_string(&tool.input_schema).unwrap_or_default(),
        );
        hash_str(
            &mut hasher,
            &serde_json::to_string(&tool.output_schema).unwrap_or_default(),
        );
        if let Some(contract) = crate::mcp::tool_contract::lookup(tool.name.as_ref()) {
            hash_str(&mut hasher, contract.domain.as_str());
            hash_str(&mut hasher, contract.disclosure.as_str());
            hash_str(&mut hasher, contract.purpose);
            hash_str(&mut hasher, contract.use_when);
            hash_str(&mut hasher, contract.not_for);
            for keyword in contract.keywords {
                hash_str(&mut hasher, keyword);
            }
            for alias in contract.aliases {
                hash_str(&mut hasher, alias);
            }
            for related in contract.related_tools {
                hash_str(&mut hasher, related);
            }
            for next in contract.next_tools {
                hash_str(&mut hasher, next);
            }
        }
    }
    format!("{:016x}", hasher.finish())
}

fn fnv1a64() -> impl std::hash::Hasher {
    struct Fnv1a(u64);
    impl std::hash::Hasher for Fnv1a {
        fn write(&mut self, bytes: &[u8]) {
            const OFFSET: u64 = 0xcbf29ce484222325;
            const PRIME: u64 = 0x100000001b3;
            if self.0 == 0 {
                self.0 = OFFSET;
            }
            for b in bytes {
                self.0 ^= u64::from(*b);
                self.0 = self.0.wrapping_mul(PRIME);
            }
        }
        fn finish(&self) -> u64 {
            if self.0 == 0 {
                0xcbf29ce484222325
            } else {
                self.0
            }
        }
    }
    Fnv1a(0)
}

fn hash_str(hasher: &mut impl std::hash::Hasher, s: &str) {
    hasher.write(s.as_bytes());
    hasher.write_u8(0xff);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::AppConfig;

    const ARGUMENT_SOURCES: &[(&str, &str, &str)] = &[
        (
            "batch_fetch",
            "BatchFetchArgs",
            include_str!("tools/batch_fetch.rs"),
        ),
        (
            "build_evidence_bundle",
            "EvidenceBundleArgs",
            include_str!("tools/evidence_bundle.rs"),
        ),
        ("fetch", "FetchArgs", include_str!("tools/fetch.rs")),
        (
            "knowledge_brief",
            "KnowledgeBriefArgs",
            include_str!("tools/knowledge_brief.rs"),
        ),
        (
            "provider_status",
            "ProviderStatusArgs",
            include_str!("tools/provider_status.rs"),
        ),
        (
            "repo_fetch",
            "RepoFetchArgs",
            include_str!("tools/repo_fetch.rs"),
        ),
        ("repo_map", "RepoMapArgs", include_str!("tools/repo_map.rs")),
        (
            "repo_search",
            "RepoSearchArgs",
            include_str!("tools/repo_search.rs"),
        ),
        (
            "research_search",
            "ResearchSearchArgs",
            include_str!("tools/research_search.rs"),
        ),
        (
            "security_search",
            "SecuritySearchArgs",
            include_str!("tools/security_search.rs"),
        ),
        (
            "web_fetch",
            "WebFetchArgs",
            include_str!("tools/web_fetch.rs"),
        ),
        (
            "web_search",
            "WebSearchArgs",
            include_str!("tools/web_search.rs"),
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
        assert!(
            !is_eligible("batch_fetch", None, items.len()) || batch_contains_screenshot(&items)
        );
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
}

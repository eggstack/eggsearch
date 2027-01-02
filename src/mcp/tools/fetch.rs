use super::batch_fetch::{
    run_batch_fetch_with_item_windows_and_progress, BatchFetchArgs, ItemDocumentWindow,
};
use super::common::{ToolError, ToolOutcome};
use crate::core::batch_fetch::BatchFetchItem;
use crate::mcp::progress::ProgressSink;
use crate::mcp::state::ServerState;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

fn is_none_or_false(value: &Option<bool>) -> bool {
    !value.unwrap_or(false)
}

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum FetchItem {
    Web(FetchWebItem),
    Repo {
        #[serde(flatten)]
        args: super::repo_fetch::RepoFetchArgs,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Optional focus query over the bounded repository result.")]
        focus: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Maximum focused chunks to return.")]
        focus_max_chunks: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Maximum focused characters to return.")]
        focus_max_chars: Option<usize>,
    },
    Site {
        #[schemars(description = "Entry URL whose same origin bounds site URL discovery.")]
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Maximum discovered URLs (default 200, maximum 2000).")]
        limit: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Allow the requested host and its subdomains.")]
        include_subdomains: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Include links from one bounded entry-page read (default true).")]
        link_discovery: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(description = "Keep or drop query strings (default keep).")]
        normalize_query: Option<crate::core::batch_fetch::SiteQueryNormalization>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub(crate) struct FetchWebItem {
    #[schemars(description = "The URL to fetch. Must be a valid HTTP(S) URL.")]
    url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Extraction mode: text, markdown, or metadata_only.")]
    extract_mode: Option<crate::core::fetch::ExtractMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Whether to include extracted links.")]
    include_links: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "CSS selectors to include in document order.")]
    include_selectors: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "CSS selectors whose subtrees are excluded.")]
    exclude_selectors: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Bounded CSS-selector HTML attribute extractions.")]
    attributes: Option<Vec<crate::core::fetch::FetchAttributeRequest>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Maximum characters to extract for this item.")]
    max_chars: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Cache policy: default, bypass, refresh, or cache_only.")]
    cache_policy: Option<crate::core::fetch::FetchCachePolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Caller maximum acceptable cache age in seconds.")]
    max_cache_age_seconds: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Optional focus query. Does not follow links.")]
    focus: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Maximum focused chunks to return.")]
    focus_max_chunks: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Maximum focused characters to return.")]
    focus_max_chars: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[allow(missing_docs)]
    snapshot: Option<crate::core::fetch::FetchSnapshotRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(not(feature = "pdf"), schemars(skip))]
    #[schemars(description = "PDF-specific fetch options.")]
    pdf: Option<crate::core::fetch::PdfFetchOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(not(feature = "browser"), schemars(skip))]
    #[schemars(
        with = "Option<crate::core::fetch::RenderPolicy>",
        description = "Render policy: http_only, auto, or browser."
    )]
    render: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(not(feature = "browser"), schemars(skip))]
    #[schemars(description = "Named browser profile for persistent session reuse.")]
    browser_profile: Option<String>,
    #[serde(default, skip_serializing_if = "is_none_or_false")]
    #[cfg_attr(not(feature = "browser"), schemars(skip))]
    #[schemars(description = "Include a bounded viewport screenshot as MCP image content.")]
    include_screenshot: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Zero-based character offset into this web document.")]
    offset: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Maximum characters from this document offset.")]
    limit: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub(crate) struct NonEmptyFetchItems(#[schemars(length(min = 1))] Vec<FetchItem>);

#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
#[serde(untagged)]
pub(crate) enum FetchItems {
    One(Box<FetchItem>),
    Many(NonEmptyFetchItems),
}

impl<'de> Deserialize<'de> for FetchItems {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            One(Box<FetchItem>),
            Many(NonEmptyFetchItems),
        }

        let value = serde_json::Value::deserialize(deserializer)?;
        match &value {
            serde_json::Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    validate_fetch_item_shape(item, Some(index))
                        .map_err(serde::de::Error::custom)?;
                }
            }
            item => validate_fetch_item_shape(item, None).map_err(serde::de::Error::custom)?,
        }
        serde_json::from_value::<Repr>(value)
            .map(|repr| match repr {
                Repr::One(item) => FetchItems::One(item),
                Repr::Many(items) => FetchItems::Many(items),
            })
            .map_err(|_| {
                serde::de::Error::custom(format!(
                    "{FETCH_ITEM_SHAPE_MARKER}; {}",
                    accepted_fetch_item_shapes()
                ))
            })
    }
}

pub(crate) const FETCH_ITEM_SHAPE_MARKER: &str = "fetch item does not match an accepted shape";
pub(crate) const FETCH_ITEM_SHAPES: [&str; 3] = [
    r#"{"type":"web","url":"<url>"}"#,
    r#"{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}"#,
    r#"{"type":"site","url":"<url>"}"#,
];

pub(crate) fn accepted_fetch_item_shapes() -> String {
    format!(
        "accepted shapes: {}, {}, and {}",
        FETCH_ITEM_SHAPES[0], FETCH_ITEM_SHAPES[1], FETCH_ITEM_SHAPES[2]
    )
}

fn shape_error(prefix: &str, detail: &str) -> String {
    format!(
        "{prefix}{detail}; {FETCH_ITEM_SHAPE_MARKER}; {}",
        accepted_fetch_item_shapes()
    )
}

fn unknown_field_name(field: &str) -> String {
    let (field, _) = crate::core::sanitize::strip_control_chars(field);
    let field: String = field
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(*character, '_' | '-' | '.')
        })
        .take(128)
        .collect();
    if field.is_empty() {
        "unknown".to_string()
    } else {
        field
    }
}

fn fetch_item_field_error(field_path: &str, accepted: &[String], detail: &str) -> String {
    let accepted = accepted
        .iter()
        .map(|value| format!("`{value}`"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "fetch item field `{field_path}` {detail}; expected one of {accepted}; keep the rest of the item unchanged"
    )
}

fn accepted_item_field_values(kind: &str, field: &str) -> Vec<String> {
    let values: &[&str] = match field {
        "render" => &["http_only", "auto", "browser"],
        "extract_mode" => &["text", "markdown", "metadata_only"],
        "cache_policy" => &["default", "bypass", "refresh", "cache_only"],
        "response_detail" => &["brief", "compact", "standard", "diagnostic"],
        "normalize_query" => &["keep", "drop"],
        "pdf" => &["object with optional fields: pages:string; pdf_password:string; include_media:boolean; pdf_ocr:never|auto|always"],
        "snapshot" => &["object with optional compare, key, max_hunks, and max_diff_chars fields"],
        "attributes" => &["array of objects with selector and attribute strings"],
        "include_selectors" | "exclude_selectors" => &["array of strings"],
        "include_links" | "include_screenshot" | "include_subdomains" | "link_discovery"
        | "expand_to_block" | "prefer_local" => &["boolean"],
        "url" | "owner" | "repo" | "path" | "host" | "ref_name" | "commit_sha" | "focus"
        | "symbol" | "symbol_kind" | "match_text" | "test_fetch_url" | "browser_profile" => {
            &["string"]
        }
        _ if kind == "web" || kind == "repo" || kind == "site" => &["non-negative integer"],
        _ => &["valid value for this field"],
    };
    values.iter().map(|value| (*value).to_string()).collect()
}

fn fetch_item_field_accepts(value: &serde_json::Value, kind: &str, field: &str) -> bool {
    let mut item = serde_json::Map::new();
    item.insert(
        "type".to_string(),
        serde_json::Value::String(kind.to_string()),
    );
    let required_fields: &[&str] = match kind {
        "web" | "site" => &["url"],
        "repo" => &["owner", "repo", "path"],
        _ => return false,
    };
    for required in required_fields {
        let value = if required == &field {
            value
                .get(*required)
                .cloned()
                .unwrap_or(serde_json::Value::Null)
        } else {
            serde_json::Value::String("example".to_string())
        };
        item.insert((*required).to_string(), value);
    }
    if field != "type" && !required_fields.contains(&field) {
        if let Some(value) = value.get(field) {
            item.insert(field.to_string(), value.clone());
        }
    }
    serde_json::from_value::<FetchItem>(serde_json::Value::Object(item)).is_ok()
}

fn validate_fetch_item_shape(
    value: &serde_json::Value,
    index: Option<usize>,
) -> Result<(), String> {
    const WEB_FIELDS: &[&str] = &[
        "type",
        "url",
        "extract_mode",
        "include_links",
        "include_selectors",
        "exclude_selectors",
        "attributes",
        "max_chars",
        "cache_policy",
        "max_cache_age_seconds",
        "focus",
        "focus_max_chunks",
        "focus_max_chars",
        "snapshot",
        "pdf",
        "render",
        "browser_profile",
        "include_screenshot",
        "offset",
        "limit",
    ];
    const REPO_FIELDS: &[&str] = &[
        "type",
        "owner",
        "repo",
        "path",
        "host",
        "ref_name",
        "commit_sha",
        "line_start",
        "line_end",
        "context_before",
        "context_after",
        "max_chars",
        "focus",
        "focus_max_chunks",
        "focus_max_chars",
        "symbol",
        "symbol_kind",
        "match_text",
        "expand_to_block",
        "max_block_lines",
        "prefer_local",
        "timeout_ms",
        "test_fetch_url",
        "response_detail",
    ];
    const SITE_FIELDS: &[&str] = &[
        "type",
        "url",
        "limit",
        "include_subdomains",
        "link_discovery",
        "normalize_query",
    ];

    let prefix = index
        .map(|index| format!("items[{index}]: "))
        .unwrap_or_default();
    let Some(object) = value.as_object() else {
        return Ok(());
    };
    let Some(kind) = object.get("type").and_then(|kind| kind.as_str()) else {
        let detail = if object.contains_key("type") {
            "fetch item has an unknown `type` tag; accepted values are `web`, `repo`, and `site`"
        } else {
            "fetch item is missing the required `type` tag"
        };
        return Err(shape_error(&prefix, detail));
    };
    let fields = match kind {
        "web" => WEB_FIELDS,
        "repo" => REPO_FIELDS,
        "site" => SITE_FIELDS,
        _ => {
            return Err(shape_error(
                &prefix,
                "fetch item has an unknown `type` tag; accepted values are `web`, `repo`, and `site`",
            ));
        }
    };
    if let Some(field) = object
        .keys()
        .find(|field| !fields.contains(&field.as_str()))
    {
        let field = unknown_field_name(field);
        let field_path = format!("items[{}].{field}", index.unwrap_or(0));
        let accepted = fields
            .iter()
            .map(|value| (*value).to_string())
            .collect::<Vec<_>>();
        return Err(fetch_item_field_error(&field_path, &accepted, "is unknown"));
    }
    for field in object.keys().filter(|field| field.as_str() != "type") {
        if !fetch_item_field_accepts(value, kind, field) {
            let field_path = format!(
                "items[{}].{}",
                index.unwrap_or(0),
                unknown_field_name(field)
            );
            let accepted = accepted_item_field_values(kind, field);
            return Err(fetch_item_field_error(&field_path, &accepted, "is invalid"));
        }
    }
    match kind {
        "repo" => {
            for field in ["owner", "repo", "path"] {
                let present = object
                    .get(field)
                    .and_then(|field| field.as_str())
                    .is_some_and(|text| !text.trim().is_empty());
                if !present {
                    return Err(format!(
                        r#"{prefix}repo item is missing the required `{field}` field; accepted shape: {{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}} (optional: host, ref_name, commit_sha, line_start, line_end, context_before, context_after, max_chars, focus, focus_max_chunks, focus_max_chars, symbol, symbol_kind, match_text, expand_to_block, max_block_lines, prefer_local)"#
                    ));
                }
            }
        }
        "web" | "site" => {
            let present = object
                .get("url")
                .and_then(|url| url.as_str())
                .is_some_and(|text| !text.trim().is_empty());
            if !present {
                let shape = if kind == "web" {
                    r#"{"type":"web","url":"https://example.com"}"#
                } else {
                    r#"{"type":"site","url":"https://example.com/"}"#
                };
                return Err(format!(
                    "{prefix}{kind} item is missing the required `url` field; accepted shape: {shape}"
                ));
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}

impl FetchItems {
    fn into_vec(self) -> Vec<FetchItem> {
        match self {
            Self::One(item) => vec![*item],
            Self::Many(items) => items.0,
        }
    }
}

impl FetchItem {
    fn into_batch_parts(self) -> (BatchFetchItem, Option<ItemDocumentWindow>) {
        match self {
            Self::Web(item) => {
                let window =
                    (item.offset.is_some() || item.limit.is_some()).then_some(ItemDocumentWindow {
                        offset: item.offset,
                        limit: item.limit,
                    });
                (
                    BatchFetchItem::Web {
                        url: item.url,
                        extract_mode: item.extract_mode,
                        include_links: item.include_links,
                        include_selectors: item.include_selectors,
                        exclude_selectors: item.exclude_selectors,
                        attributes: item.attributes,
                        max_chars: item.max_chars,
                        cache_policy: item.cache_policy,
                        max_cache_age_seconds: item.max_cache_age_seconds,
                        focus: item.focus,
                        focus_max_chunks: item.focus_max_chunks,
                        focus_max_chars: item.focus_max_chars,
                        snapshot: item.snapshot,
                        pdf: item.pdf,
                        render: item.render,
                        browser_profile: item.browser_profile,
                        include_screenshot: item.include_screenshot,
                    },
                    window,
                )
            }
            Self::Repo {
                args,
                focus,
                focus_max_chunks,
                focus_max_chars,
            } => (
                BatchFetchItem::Repo {
                    host: args.host,
                    target: args.target,
                    focus,
                    focus_max_chunks,
                    focus_max_chars,
                },
                None,
            ),
            Self::Site {
                url,
                limit,
                include_subdomains,
                link_discovery,
                normalize_query,
            } => (
                BatchFetchItem::Site {
                    url,
                    limit,
                    include_subdomains,
                    link_discovery,
                    normalize_query,
                },
                None,
            ),
        }
    }
}

pub(super) const COMPACT_FIELDS: &[&str] = &[
    "items",
    "max_items",
    "max_chars_per_item",
    "max_total_chars",
    "timeout_ms",
    "continue_on_error",
    "offset",
    "limit",
    "response_detail",
];

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub(crate) struct FetchArgs {
    #[schemars(description = "Item object or non-empty array; item types `web`, `repo`, `site`.")]
    pub items: FetchItems,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Maximum items (default 8, hard cap 20).")]
    pub max_items: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Projected-content cap (default 12,000): text/outline; requested links count when include_links is set. Only stable_id, label and status are outside."
    )]
    pub max_chars_per_item: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Total character budget (default 50,000, hard cap 120,000).")]
    pub max_total_chars: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Fetch timeout in ms (default 8,000); must be greater than zero.")]
    pub timeout_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Continue after item failures (default true); false stops later items."
    )]
    pub continue_on_error: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Zero-based item offset; half-open [offset, offset + limit), not a character offset."
    )]
    pub offset: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Maximum items in the half-open window (default max_items, cap 20); item_from/item_to are its bounds and item_total counts all request items."
    )]
    pub limit: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Response projection (default compact); compact and brief keep requested links."
    )]
    pub response_detail: Option<crate::mcp::projection::ResponseDetail>,
}

impl FetchArgs {
    pub(crate) fn into_batch_parts(self) -> (BatchFetchArgs, Vec<Option<ItemDocumentWindow>>) {
        let mut items = Vec::new();
        let mut windows = Vec::new();
        for item in self.items.into_vec() {
            let (item, window) = item.into_batch_parts();
            items.push(item);
            windows.push(window);
        }
        (
            BatchFetchArgs {
                items,
                max_items: self.max_items,
                max_chars_per_item: self.max_chars_per_item,
                max_total_chars: self.max_total_chars,
                timeout_ms: self.timeout_ms,
                continue_on_error: self.continue_on_error,
                offset: self.offset,
                limit: self.limit,
                response_detail: self.response_detail,
            },
            windows,
        )
    }
}

pub(crate) async fn run_fetch_with_host_scope_and_progress(
    state: Arc<ServerState>,
    args: FetchArgs,
    host_local_scope: Option<serde_json::Value>,
    progress: &mut ProgressSink,
) -> Result<ToolOutcome, ToolError> {
    let (batch_args, windows) = args.into_batch_parts();
    run_batch_fetch_with_item_windows_and_progress(
        state,
        batch_args,
        windows,
        host_local_scope,
        progress,
    )
    .await
}

pub(crate) async fn run_fetch(
    state: Arc<ServerState>,
    args: FetchArgs,
) -> Result<serde_json::Value, ToolError> {
    let mut progress = ProgressSink::disabled();
    run_fetch_with_host_scope_and_progress(state, args, None, &mut progress)
        .await
        .map(|outcome| outcome.value)
}

#[cfg(test)]
mod tests {
    use super::{run_fetch, FetchArgs, FetchItem, FetchItems};

    #[test]
    fn a_rejected_item_shape_publishes_the_accepted_shapes_for_repair() {
        let value = serde_json::json!({
            "items": "{\"type\": \"web\", \"url\": \"https://example.com\"}"
        });
        let arguments = value.as_object().expect("object").clone();
        let error = serde_json::from_value::<FetchArgs>(value).expect_err("string items rejected");
        let envelope =
            crate::mcp::tools::argument_envelope::<FetchArgs>("fetch", &arguments, &error);
        assert_eq!(envelope["code"], "invalid_request");
        assert_eq!(envelope["field"], "items");
        let accepted = envelope["repair"]["accepted"]
            .as_array()
            .expect("accepted shapes array");
        assert_eq!(accepted.len(), super::FETCH_ITEM_SHAPES.len());
        for shape in super::FETCH_ITEM_SHAPES {
            assert!(accepted.iter().any(|item| item == shape));
        }
    }
    use crate::core::batch_fetch::BatchFetchItem;
    use crate::core::config::AppConfig;
    use crate::mcp::state::ServerState;
    use std::sync::Arc;

    #[test]
    fn fetch_items_accept_scalar_and_ordered_mixed_array() {
        let scalar: FetchArgs = serde_json::from_value(serde_json::json!({
            "items": {"type": "web", "url": "https://example.com", "offset": 12, "limit": 34}
        }))
        .expect("single item deserializes");
        let scalar_for_windows = scalar.clone();
        let scalar_items = scalar.items.into_vec();
        assert_eq!(scalar_items.len(), 1);
        match &scalar_items[0] {
            FetchItem::Web(item) => {
                assert_eq!(item.offset, Some(12));
                assert_eq!(item.limit, Some(34));
            }
            FetchItem::Repo { .. } | FetchItem::Site { .. } => {
                panic!("single item must remain a web target")
            }
        }

        let (_, scalar_windows) = scalar_for_windows.into_batch_parts();
        let scalar_window = scalar_windows[0].expect("web item window");
        assert_eq!(scalar_window.offset, Some(12));
        assert_eq!(scalar_window.limit, Some(34));

        let array: FetchArgs = serde_json::from_value(serde_json::json!({
            "items": [
                {"type": "web", "url": "https://example.com"},
                {"type": "repo", "owner": "owner", "repo": "repo", "path": "src/lib.rs"},
                {"type": "site", "url": "https://example.com/docs/", "limit": 200, "normalize_query": "drop"}
            ]
        }))
        .expect("mixed item array deserializes");
        let (batch, windows) = array.into_batch_parts();
        assert_eq!(batch.items.len(), 3);
        assert!(matches!(&batch.items[0], BatchFetchItem::Web { .. }));
        assert!(matches!(&batch.items[1], BatchFetchItem::Repo { .. }));
        assert!(matches!(
            &batch.items[2],
            BatchFetchItem::Site {
                limit: Some(200),
                normalize_query: Some(crate::core::batch_fetch::SiteQueryNormalization::Drop),
                ..
            }
        ));
        assert!(windows.iter().all(|window| window.is_none()));
    }

    #[test]
    fn fetch_items_reject_unknown_fields_and_accept_known_fields_for_each_variant() {
        for (item, field) in [
            (
                serde_json::json!({"type": "web", "url": "https://example.com", "unknown_web": true}),
                "unknown_web",
            ),
            (
                serde_json::json!({"type": "repo", "owner": "owner", "repo": "repo", "path": "src/lib.rs", "unknown_repo": true}),
                "unknown_repo",
            ),
            (
                serde_json::json!({"type": "site", "url": "https://example.com", "unknown_site": true}),
                "unknown_site",
            ),
        ] {
            let error = serde_json::from_value::<FetchArgs>(serde_json::json!({"items": [item]}))
                .expect_err("unknown item field must be rejected");
            let message = error.to_string();
            assert!(message.contains("items[0]"), "{message}");
            assert!(
                message.contains(&format!("items[0].{field}"))
                    && message.contains("expected one of"),
                "{message}"
            );
        }

        let accepted: FetchArgs = serde_json::from_value(serde_json::json!({
            "items": [
                {"type": "web", "url": "https://example.com", "include_links": true, "offset": 2, "limit": 10},
                {"type": "repo", "owner": "owner", "repo": "repo", "path": "src/lib.rs", "focus": "Router", "focus_max_chunks": 2},
                {"type": "site", "url": "https://example.com/docs/", "limit": 20, "include_subdomains": true, "link_discovery": false, "normalize_query": "drop"}
            ]
        }))
        .expect("known fields for all fetch item variants are accepted");
        assert_eq!(accepted.items.into_vec().len(), 3);
    }

    #[test]
    fn fetch_rejects_unknown_or_malformed_targets_during_deserialization() {
        for value in [
            serde_json::json!({"items": {"type": "filesystem", "path": "/tmp/file"}}),
            serde_json::json!({"items": {"type": "web"}}),
            serde_json::json!({"items": {"type": "repo", "owner": "owner", "repo": "repo"}}),
            serde_json::json!({
                "items": {"type": "web", "url": "https://example.com", "max_chars": "many"}
            }),
        ] {
            let error = serde_json::from_value::<FetchArgs>(value)
                .expect_err("malformed fetch target must fail before dispatch");
            assert!(!error.to_string().contains("Repr"), "{error}");
        }
    }

    #[test]
    fn fetch_item_tag_errors_name_accepted_shapes_for_scalar_and_array() {
        let cases = [
            (
                serde_json::json!({"url": "https://example.com/"}),
                "missing the required `type` tag",
            ),
            (
                serde_json::json!({"type": "filesystem"}),
                "unknown `type` tag",
            ),
        ];
        let valid_web = serde_json::json!({"type": "web", "url": "https://example.com/"});
        for (item, expected) in cases {
            let scalar_error = serde_json::from_value::<FetchArgs>(serde_json::json!({
                "items": item.clone()
            }))
            .expect_err("invalid item tag must fail");
            let scalar_message = scalar_error.to_string();
            assert!(scalar_message.contains(expected), "{scalar_message}");
            assert!(
                scalar_message.contains(r#"{"type":"web","url":"<url>"}"#),
                "{scalar_message}"
            );
            assert!(
                scalar_message.contains(
                    r#"{"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"}"#
                ),
                "{scalar_message}"
            );
            assert!(!scalar_message.contains("Repr"), "{scalar_message}");
            if expected.contains("unknown") {
                assert!(
                    scalar_message.contains("accepted values are `web`, `repo`, and `site`"),
                    "{scalar_message}"
                );
            }

            let array_error = serde_json::from_value::<FetchArgs>(serde_json::json!({
                "items": [valid_web.clone(), item]
            }))
            .expect_err("invalid array item tag must fail");
            let array_message = array_error.to_string();
            assert!(array_message.contains("items[1]"), "{array_message}");
            assert!(array_message.contains(expected), "{array_message}");
            assert!(!array_message.contains("Repr"), "{array_message}");
        }
    }

    #[test]
    fn fetch_locator_errors_name_the_missing_field() {
        let error = serde_json::from_value::<FetchArgs>(serde_json::json!({
            "items": [{"type": "repo", "owner": "owner", "path": "src/lib.rs"}]
        }))
        .expect_err("repo item without repo must fail");
        let message = error.to_string();
        assert_eq!(
            message,
            r#"items[0]: repo item is missing the required `repo` field; accepted shape: {"type":"repo","owner":"<owner>","repo":"<repo>","path":"<path>"} (optional: host, ref_name, commit_sha, line_start, line_end, context_before, context_after, max_chars, focus, focus_max_chunks, focus_max_chars, symbol, symbol_kind, match_text, expand_to_block, max_block_lines, prefer_local)"#
        );

        let error = serde_json::from_value::<FetchArgs>(serde_json::json!({
            "items": {"type": "web"}
        }))
        .expect_err("web item without url must fail");
        assert_eq!(
            error.to_string(),
            r#"web item is missing the required `url` field; accepted shape: {"type":"web","url":"https://example.com"}"#
        );
    }
    #[tokio::test]
    async fn a_web_item_with_a_zero_document_limit_names_the_character_window() {
        let args: FetchArgs = serde_json::from_value(serde_json::json!({
            "items": {"type": "web", "url": "https://example.com/", "limit": 0}
        }))
        .expect("fetch item arguments deserialize");
        let state = Arc::new(ServerState::build(AppConfig::default()).expect("state builds"));
        let error = run_fetch(state, args)
            .await
            .expect_err("a zero document-window limit is rejected");
        let payload = error.error_payload();
        let accepted = serde_json::json!(["an integer greater than 0"]);
        assert_eq!(payload["code"], "invalid_semantic_value");
        assert_eq!(
            payload["message"],
            "web item limit must be > 0; a document window is a half-open character range"
        );
        assert_eq!(payload["accepted"], accepted);
        assert_eq!(payload["repair"]["field"], "items[0].limit");
        assert_eq!(payload["repair"]["accepted"], accepted);
    }

    #[tokio::test]
    async fn fetch_rejects_empty_arrays_before_io() {
        let args: FetchArgs = serde_json::from_value(serde_json::json!({"items": []}))
            .expect("empty list has valid JSON shape");
        assert!(matches!(args.items, FetchItems::Many(_)));
        let state = Arc::new(ServerState::build(AppConfig::default()).expect("state builds"));
        let error = run_fetch(state, args)
            .await
            .expect_err("empty list rejected");
        assert!(
            error.to_string().contains("items must not be empty"),
            "{error}"
        );
        let payload = error.error_payload();
        assert_eq!(payload["code"], "invalid_semantic_value");
        assert_eq!(payload["field"], "items");
        assert_eq!(payload["repair"]["field"], "items");
        let accepted = payload["accepted"].as_array().expect("accepted shapes");
        assert_eq!(accepted.len(), 3, "{payload}");
        assert!(
            accepted
                .iter()
                .any(|shape| shape == r#"{"type":"web","url":"<url>"}"#),
            "{payload}"
        );
    }
}

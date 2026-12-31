#[cfg(feature = "browser")]
use crate::mcp::state::ServerState;
#[cfg(feature = "browser")]
use std::sync::Arc;

/// Stable machine-readable tool error code.
///
/// Codes are part of the repairable error contract. Agents may match on
/// `code` to decide whether a retry with repaired arguments is worthwhile.
/// Codes are stable; new codes are additive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolErrorCode {
    InvalidSemanticValue,
    ConflictingArguments,
    CapabilityUnavailable,
    ProviderUnavailable,
    PolicyDenied,
    BudgetInvalid,
    LocatorInvalid,
    ManualInteractionRequired,
    UpstreamFailed,
    InvalidRequest,
    PlanMismatch,
    DocumentUnavailable,
    InvalidSnapshotKey,
    DocumentsNotCompiledIn,
    Internal,
}

impl ToolErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidSemanticValue => "invalid_semantic_value",
            Self::ConflictingArguments => "conflicting_arguments",
            Self::CapabilityUnavailable => "capability_unavailable",
            Self::ProviderUnavailable => "provider_unavailable",
            Self::PolicyDenied => "policy_denied",
            Self::BudgetInvalid => "budget_invalid",
            Self::LocatorInvalid => "locator_invalid",
            Self::ManualInteractionRequired => "manual_interaction_required",
            Self::UpstreamFailed => "upstream_failed",
            Self::InvalidRequest => "invalid_request",
            Self::PlanMismatch => "plan_mismatch",
            Self::DocumentUnavailable => "document_unavailable",
            Self::InvalidSnapshotKey => "invalid_snapshot_key",
            Self::DocumentsNotCompiledIn => "documents_not_compiled_in",
            Self::Internal => "internal",
        }
    }
}

/// Bounded machine-readable repair hint for repairable tool errors.
///
/// `accepted` is capped at 20 entries; each string field is length-bounded
/// by the constructor. Hints never carry hidden reasoning.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RepairHint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(default)]
    pub accepted: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_value: Option<String>,
}

impl RepairHint {
    fn bound_str(s: &str, cap: usize) -> String {
        s.chars().take(cap).collect()
    }

    pub fn new(field: Option<&str>, accepted: &[&str], suggested_value: Option<&str>) -> Self {
        Self {
            field: field
                .map(|f| Self::bound_str(f.trim(), 128))
                .filter(|f| !f.is_empty()),
            accepted: accepted
                .iter()
                .take(20)
                .map(|a| Self::bound_str(a.trim(), 128))
                .filter(|a| !a.is_empty())
                .collect(),
            suggested_value: suggested_value
                .map(|s| Self::bound_str(s.trim(), 256))
                .filter(|s| !s.is_empty()),
        }
    }
}

/// Recoverable semantic failure detail. Boxed inside `ToolError::Execution`
/// to keep `Result<_, ToolError>` below Clippy's large-error threshold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolErrorExecution {
    pub code: ToolErrorCode,
    pub message: String,
    pub data: Option<serde_json::Value>,
    pub repair: Option<RepairHint>,
}

/// Error from a tool call.
///
/// - `Validation` is the legacy semantic-failure variant. It is preserved
///   for compatibility and maps to a repairable `isError` tool result, not
///   to JSON-RPC `invalid_params`. New code should use `Execution`.
/// - `InvalidRequest` is a true protocol/input-shape failure that prevents
///   interpreting the invocation. It maps to JSON-RPC `invalid_params`.
/// - `Execution` is a recoverable semantic failure the caller can repair
///   and retry. It maps to an MCP tool error (`isError: true`) with a
///   stable `code` and bounded `repair` hint.
/// - `Internal` is a server-side/runtime failure. It maps to JSON-RPC
///   `internal_error` and never leaks stack traces.
#[derive(Debug)]
#[must_use = "tool errors must be returned to the MCP caller"]
pub enum ToolError {
    Validation(String),
    InvalidRequest(String),
    Execution(Box<ToolErrorExecution>),
    Internal {
        message: String,
        data: Option<serde_json::Value>,
    },
}

pub(crate) fn validate_snapshot_request(
    request: &crate::core::fetch::FetchSnapshotRequest,
    item_index: Option<usize>,
) -> Result<(), ToolError> {
    crate::fetch::snapshot::validate_request(request).map_err(|message| {
        let prefix = item_index
            .map(|index| format!("item {index}: "))
            .unwrap_or_default();
        let (code, field) = if message.starts_with("invalid_snapshot_key:") {
            (ToolErrorCode::InvalidSnapshotKey, "snapshot.key")
        } else {
            (ToolErrorCode::InvalidSemanticValue, "snapshot")
        };
        ToolError::execution_with_repair(
            code,
            format!("{prefix}{message}"),
            RepairHint::new(Some(field), &[], None),
        )
    })
}

pub(crate) fn line_snapshot_request(
    snapshot: Option<crate::core::fetch::FetchSnapshotRequest>,
) -> Result<Option<crate::core::fetch::FetchSnapshotRequest>, ToolError> {
    let request =
        snapshot.filter(|request| request.compare == crate::core::fetch::SnapshotCompare::Line);
    if let Some(request) = request.as_ref() {
        validate_snapshot_request(request, None)?;
    }
    Ok(request)
}

pub(crate) enum AddressError {
    PlanMismatch {
        field: &'static str,
        supplied: usize,
        effective: usize,
    },
    DocumentUnavailable {
        field: &'static str,
        accepted: &'static [&'static str],
    },
}

pub(crate) fn addressing_rejected(error: AddressError) -> ToolError {
    match error {
        AddressError::PlanMismatch {
            field,
            supplied,
            effective,
        } => ToolError::execution_with_repair(
            ToolErrorCode::PlanMismatch,
            format!(
                "addressing requires the request plan the server serves; {field}={supplied} is clamped to {effective}"
            ),
            RepairHint::new(Some(field), &[], Some(&effective.to_string())),
        ),
        AddressError::DocumentUnavailable { field, accepted } => ToolError::execution_with_repair(
            ToolErrorCode::DocumentUnavailable,
            format!("this request produces no addressable document; change {field}"),
            RepairHint::new(Some(field), accepted, None),
        ),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct AddressWindow {
    pub from: usize,
    pub to: usize,
    pub total: usize,
}

impl AddressWindow {
    pub(crate) fn resolve(total: usize, offset: Option<usize>, limit: usize) -> Self {
        let from = offset.unwrap_or(0).min(total);
        let to = from.saturating_add(limit).min(total);
        Self { from, to, total }
    }

    pub(crate) fn len(self) -> usize {
        self.to.saturating_sub(self.from)
    }

    pub(crate) fn next_offset(self) -> Option<usize> {
        (self.to < self.total).then_some(self.to)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AddressKeys {
    from: &'static str,
    to: Option<&'static str>,
    total: Option<&'static str>,
}

pub(crate) const TEXT_ADDRESS_KEYS: AddressKeys = AddressKeys {
    from: "text_from",
    to: Some("text_to"),
    total: Some("text_total"),
};

pub(crate) const ITEM_ADDRESS_KEYS: AddressKeys = AddressKeys {
    from: "item_from",
    to: Some("item_to"),
    total: Some("item_total"),
};

pub(crate) const GROUP_ADDRESS_KEYS: AddressKeys = AddressKeys {
    from: "group_from",
    to: None,
    total: None,
};

pub(crate) fn with_addressing_keys(
    mut payload: serde_json::Value,
    keys: AddressKeys,
    window: AddressWindow,
) -> serde_json::Value {
    let Some(object) = payload.as_object_mut() else {
        return payload;
    };
    object.insert(keys.from.to_string(), serde_json::Value::from(window.from));
    if let Some(to) = keys.to {
        object.insert(to.to_string(), serde_json::Value::from(window.to));
    }
    if let Some(total) = keys.total {
        object.insert(total.to_string(), serde_json::Value::from(window.total));
    }
    if let Some(next) = window.next_offset() {
        object.insert("next_offset".to_string(), serde_json::Value::from(next));
    }
    payload
}

pub(crate) fn slice_chars(text: &str, from: usize, to: usize) -> &str {
    if to <= from {
        return "";
    }
    let start = text
        .char_indices()
        .nth(from)
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    let end = text
        .char_indices()
        .nth(to)
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    &text[start..end]
}

impl ToolError {
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
            data: None,
        }
    }

    pub fn internal_with_data(message: impl Into<String>, data: serde_json::Value) -> Self {
        Self::Internal {
            message: message.into(),
            data: Some(data),
        }
    }

    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::InvalidRequest(message.into())
    }

    pub fn execution(code: ToolErrorCode, message: impl Into<String>) -> Self {
        Self::Execution(Box::new(ToolErrorExecution {
            code,
            message: message.into(),
            data: None,
            repair: None,
        }))
    }

    pub fn execution_with_repair(
        code: ToolErrorCode,
        message: impl Into<String>,
        repair: RepairHint,
    ) -> Self {
        Self::Execution(Box::new(ToolErrorExecution {
            code,
            message: message.into(),
            data: None,
            repair: Some(repair),
        }))
    }

    pub fn execution_with_data(
        code: ToolErrorCode,
        message: impl Into<String>,
        data: serde_json::Value,
    ) -> Self {
        Self::Execution(Box::new(ToolErrorExecution {
            code,
            message: message.into(),
            data: Some(data),
            repair: None,
        }))
    }

    pub fn invalid_semantic_value(field: &str, raw: &str, accepted: &[&str]) -> Self {
        let message = format!(
            "invalid {field} '{raw}'; accepted values: {}",
            accepted.join(", ")
        );
        Self::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            message,
            RepairHint::new(Some(field), accepted, None),
        )
    }

    pub fn zero_budget_rejection(field: &str) -> Self {
        Self::invalid_semantic_value(field, "0", &["an integer greater than 0"])
    }

    pub fn conflicting_arguments(message: impl Into<String>, field: Option<&str>) -> Self {
        Self::execution_with_repair(
            ToolErrorCode::ConflictingArguments,
            message,
            RepairHint::new(field, &[], None),
        )
    }

    pub fn capability_unavailable(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::CapabilityUnavailable, message)
    }

    pub fn provider_unavailable(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::ProviderUnavailable, message)
    }

    pub fn policy_denied(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::PolicyDenied, message)
    }

    pub fn budget_invalid(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::BudgetInvalid, message)
    }

    pub fn plan_mismatch(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::PlanMismatch, message)
    }

    pub fn document_unavailable(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::DocumentUnavailable, message)
    }

    pub fn locator_invalid(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::LocatorInvalid, message)
    }

    pub fn upstream_failed(message: impl Into<String>) -> Self {
        Self::execution(ToolErrorCode::UpstreamFailed, message)
    }

    pub fn code(&self) -> ToolErrorCode {
        match self {
            Self::Validation(_) => ToolErrorCode::InvalidSemanticValue,
            Self::InvalidRequest(_) => ToolErrorCode::InvalidRequest,
            Self::Execution(inner) => inner.code,
            Self::Internal { .. } => ToolErrorCode::Internal,
        }
    }

    fn inferred_code_for_legacy(message: &str) -> ToolErrorCode {
        let lower = message.to_ascii_lowercase();
        if lower.contains("conflicting") {
            ToolErrorCode::ConflictingArguments
        } else if range_rejection(message).is_some() {
            ToolErrorCode::InvalidSemanticValue
        } else if lower.contains("budget")
            || lower.contains("must be > 0")
            || lower.contains("must not exceed")
            || lower.contains("max_")
        {
            ToolErrorCode::BudgetInvalid
        } else if lower.contains("unknown host")
            || lower.contains("unknown provider")
            || lower.contains("unsupported provider")
            || lower.contains("provider")
        {
            ToolErrorCode::ProviderUnavailable
        } else if lower.contains("not enabled")
            || lower.contains("disabled")
            || lower.contains("unavailable")
            || lower.contains("not compiled")
        {
            ToolErrorCode::CapabilityUnavailable
        } else if lower.contains("denied") || lower.contains("not allowed") {
            ToolErrorCode::PolicyDenied
        } else if lower.starts_with("invalid query:") {
            ToolErrorCode::InvalidSemanticValue
        } else if lower.contains("locator")
            || lower.contains("url scheme")
            || lower.contains("url must")
            || lower.contains("path")
            || lower.contains("ref ")
            || lower.contains("commit")
        {
            ToolErrorCode::LocatorInvalid
        } else if lower.contains("manual_interaction") || lower.contains("browser") {
            ToolErrorCode::ManualInteractionRequired
        } else if lower.contains("all providers failed") || lower.contains("upstream") {
            ToolErrorCode::UpstreamFailed
        } else {
            ToolErrorCode::InvalidSemanticValue
        }
    }

    pub fn error_payload(&self) -> serde_json::Value {
        match self {
            Self::Validation(message) => {
                let code = Self::inferred_code_for_legacy(message);
                let repair = validation_repair(message);
                let mut payload = serde_json::json!({
                    "code": code.as_str(),
                    "message": message,
                });
                if let Some(field) = &repair.field {
                    payload["field"] = serde_json::json!(field);
                }
                if !repair.accepted.is_empty() {
                    payload["accepted"] = serde_json::json!(repair.accepted);
                }
                payload["repair"] = serde_json::to_value(repair).unwrap_or(serde_json::Value::Null);
                payload
            }
            Self::InvalidRequest(message) => serde_json::json!({
                "code": ToolErrorCode::InvalidRequest.as_str(),
                "message": message,
            }),
            Self::Execution(inner) => {
                let mut payload = serde_json::json!({
                    "code": inner.code.as_str(),
                    "message": inner.message,
                });
                if let Some(data) = &inner.data {
                    payload["data"] = data.clone();
                }
                if let Some(repair) = &inner.repair {
                    if let Some(field) = &repair.field {
                        payload["field"] = serde_json::json!(field);
                    }
                    if !repair.accepted.is_empty() {
                        payload["accepted"] = serde_json::json!(repair.accepted);
                    }
                    payload["repair"] =
                        serde_json::to_value(repair).unwrap_or(serde_json::Value::Null);
                }
                payload
            }
            Self::Internal { message, data } => {
                let mut payload = serde_json::json!({
                    "code": ToolErrorCode::Internal.as_str(),
                    "message": message,
                });
                if let Some(data) = data {
                    payload["data"] = data.clone();
                }
                payload
            }
        }
    }
}

/// The request field and accepted interval a legacy range message names.
fn strip_validation_prefix(message: &str) -> &str {
    let trimmed = message.trim();
    let trimmed = trimmed
        .strip_prefix("invalid request: ")
        .or_else(|| trimmed.strip_prefix("invalid query: "))
        .unwrap_or(trimmed);
    let mut rest = trimmed;
    while let Some(after) = rest.strip_prefix("item ") {
        let Some((index, tail)) = after.split_once(": ") else {
            break;
        };
        if index.is_empty() || !index.chars().all(|character| character.is_ascii_digit()) {
            break;
        }
        rest = tail;
    }
    rest
}

fn range_rejection(message: &str) -> Option<(String, Vec<String>)> {
    let trimmed = strip_validation_prefix(message);
    let (field, rest) = trimmed.split_once(' ')?;
    let mut characters = field.chars();
    let starts = characters.next()?;
    if !(starts.is_ascii_alphabetic() || starts == '_') {
        return None;
    }
    if !characters.all(|character| character.is_ascii_alphanumeric() || character == '_') {
        return None;
    }
    let accepted = if rest.starts_with("must be > 0") {
        "an integer greater than 0".to_string()
    } else if let Some(bound) = rest.strip_prefix("must be >= ") {
        format!("an integer of at least {bound}")
    } else if let Some(bound) = rest.strip_prefix("must be <= ") {
        format!("a value no greater than {bound}")
    } else if let Some(bound) = rest.strip_prefix("must be between ") {
        match bound.split_once(" and ") {
            Some((lower, upper)) => {
                format!("an integer from {} through {}", lower.trim(), upper.trim())
            }
            None => format!("an integer between {bound}"),
        }
    } else if let Some(bound) = rest.strip_prefix("must not exceed ") {
        format!("a value no greater than {bound}")
    } else {
        return None;
    };
    Some((field.to_string(), vec![accepted]))
}

fn invalid_value_repair(message: &str) -> Option<RepairHint> {
    let rest = strip_validation_prefix(message).strip_prefix("invalid ")?;
    let (field, after_field) = rest.split_once(" '")?;
    let (_, accepted_part) = after_field.split_once("'; accepted values: ")?;
    let end = ["; ", ". Repair", " (aliases:"]
        .iter()
        .filter_map(|marker| accepted_part.find(marker))
        .min()
        .unwrap_or(accepted_part.len());
    let field = field.trim().strip_suffix(" entry").unwrap_or(field.trim());
    if field.is_empty()
        || !field
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        return None;
    }
    let accepted: Vec<&str> = accepted_part[..end]
        .split(", ")
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 128)
        .take(20)
        .collect();
    if accepted.is_empty() {
        return None;
    }
    Some(RepairHint::new(Some(field), &accepted, None))
}

fn validation_repair(message: &str) -> RepairHint {
    const SECURITY_FIELDS: &[&str] = &[
        "query",
        "package",
        "cve_id",
        "ghsa_id",
        "osv_id",
        "rustsec_id",
    ];
    let lower = strip_validation_prefix(message).to_ascii_lowercase();
    let raw_lower = message.to_ascii_lowercase();
    if lower.contains("items must not be empty") {
        RepairHint::new(Some("items"), &super::fetch::FETCH_ITEM_SHAPES, None)
    } else if lower.contains("security_search requires a non-empty query") {
        RepairHint::new(Some("query"), SECURITY_FIELDS, None)
    } else if lower.contains("date_range and freshness are mutually exclusive") {
        RepairHint::new(Some("date_range"), &["date_range", "freshness"], None)
    } else if lower.contains("appears in both include_domains and exclude_domains") {
        RepairHint::new(
            Some("include_domains"),
            &["include_domains", "exclude_domains"],
            None,
        )
    } else if lower.contains("invalid include_domains entry:") {
        RepairHint::new(Some("include_domains"), &["lowercase hostnames"], None)
    } else if lower.contains("invalid exclude_domains entry:") {
        RepairHint::new(Some("exclude_domains"), &["lowercase hostnames"], None)
    } else if lower.contains("include_domains must contain <=") {
        RepairHint::new(Some("include_domains"), &["at most 32 entries"], None)
    } else if lower.contains("exclude_domains must contain <=") {
        RepairHint::new(Some("exclude_domains"), &["at most 32 entries"], None)
    } else if lower.contains("invalid language:") {
        RepairHint::new(
            Some("language"),
            &["a 2-32 character language tag (for example en or en-US)"],
            None,
        )
    } else if lower.contains("invalid region:") {
        RepairHint::new(
            Some("region"),
            &["a 2-32 character region code (for example US or GB)"],
            None,
        )
    } else if lower.contains("invalid date '") && lower.contains("expected yyyy-mm-dd") {
        RepairHint::new(Some("date_range"), &["YYYY-MM-DD"], None)
    } else if lower.contains("date_range start must be <= end") {
        RepairHint::new(
            Some("date_range"),
            &["a start date at or before the end date"],
            None,
        )
    } else if lower.contains("url scheme must be http or https") {
        RepairHint::new(Some("url"), &["http://", "https://"], None)
    } else if lower.contains("unknown host") {
        RepairHint::new(
            Some("host"),
            crate::core::code_metadata::CodeHost::accepted_alias_values(),
            None,
        )
    } else if lower.contains("unknown provider") || lower.contains("unsupported provider") {
        RepairHint::new(
            Some("providers"),
            crate::core::provider::KNOWN_PROVIDER_IDS,
            None,
        )
    } else if lower.starts_with("owner must not be empty") {
        RepairHint::new(Some("owner"), &["non-empty owner"], None)
    } else if lower.starts_with("repo must not be empty") {
        RepairHint::new(Some("repo"), &["non-empty repo"], None)
    } else if lower.contains("invalid freshness '") {
        RepairHint::new(Some("freshness"), FRESHNESS_VALUES, None)
    } else if lower.contains("desired_source_types must have <=") {
        RepairHint::new(Some("desired_source_types"), &["at most 12 entries"], None)
    } else if lower.contains("focus requires extracted content") {
        RepairHint::new(Some("extract_mode"), &["text", "markdown"], None)
    } else if lower.contains("invalid render policy '") {
        RepairHint::new(Some("render"), &["http_only", "auto", "browser"], None)
    } else if lower.contains("is not supported for repo_fetch") {
        RepairHint::new(
            Some("host"),
            crate::core::code_metadata::CodeHost::accepted_alias_values(),
            None,
        )
    } else if lower.contains("providers is not supported by repo_map") {
        RepairHint::new(Some("providers"), &["omit providers"], None)
    } else if lower.contains("repo must not contain '/' when owner is provided") {
        RepairHint::new(
            Some("repo"),
            &["a repository name without '/' when owner is set"],
            None,
        )
    } else if let Some(repair) = invalid_value_repair(message) {
        repair
    } else if let Some((field, accepted)) = range_rejection(message) {
        let accepted: Vec<&str> = accepted.iter().map(String::as_str).collect();
        RepairHint::new(Some(&field), &accepted, None)
    } else if lower.contains("query must not be empty") || raw_lower.starts_with("invalid query:") {
        RepairHint::new(Some("query"), &["non-empty query"], None)
    } else {
        RepairHint::new(None, &[], None)
    }
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(msg) | Self::InvalidRequest(msg) => {
                write!(f, "{msg}")
            }
            Self::Execution(inner) => write!(f, "{}", inner.message),
            Self::Internal { message: msg, .. } => {
                write!(f, "{msg}")
            }
        }
    }
}

/// Longest serde message carried into a rejection envelope.
const MAX_ARGUMENT_MESSAGE_CHARS: usize = 512;

/// Name of the argument serde rejected, when the message carries one.
fn named_argument(message: &str) -> Option<String> {
    let marker = "fetch item field `";
    if let Some(position) = message.find(marker) {
        let rest = &message[position + marker.len()..];
        if let Some(end) = rest.find('`') {
            let token = rest[..end].trim();
            if !token.is_empty() && token.len() <= 128 {
                return Some(token.to_string());
            }
        }
    }
    for marker in ["missing field `", "unknown field `", "invalid field `"] {
        if let Some(position) = message.find(marker) {
            let rest = &message[position + marker.len()..];
            if let Some(end) = rest.find('`') {
                let token = rest[..end].trim();
                if !token.is_empty() && token.len() <= 128 {
                    return Some(token.to_string());
                }
            }
        }
    }
    if message.contains("missing") {
        let start = message.find('`')?;
        let rest = &message[start + 1..];
        let end = rest.find('`')?;
        let token = rest[..end].trim();
        if !token.is_empty() && token.len() <= 128 {
            return Some(token.to_string());
        }
    }
    None
}

/// Values serde listed as accepted, when the message enumerates them.
fn accepted_arguments(message: &str) -> Vec<String> {
    let accepted = if let Some(position) = message.find("expected one of ") {
        let accepted = &message[position + "expected one of ".len()..];
        let end = accepted.find("`;").map_or(accepted.len(), |end| end + 1);
        &accepted[..end]
    } else if let Some(position) = message.find("valid values: ") {
        let accepted = &message[position + "valid values: ".len()..];
        let end = accepted.find(" at line ").unwrap_or(accepted.len());
        &accepted[..end]
    } else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_backticks = false;
    for character in accepted.chars() {
        if character == '`' {
            in_backticks = !in_backticks;
            current.push(character);
        } else if character == ',' && !in_backticks {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(character);
        }
    }
    parts.push(current);
    parts
        .iter()
        .map(|part| {
            part.trim()
                .trim_start_matches("or ")
                .trim_matches('`')
                .trim()
        })
        .filter(|part| !part.is_empty() && part.len() <= 128)
        .take(20)
        .map(str::to_owned)
        .collect()
}

/// Rejection envelope for arguments that do not deserialize into `T`.
///
/// Every rejected call reports one shape — `code`, `message`, `field`,
/// `accepted`, and `repair` — so a caller repairs the call instead of
/// matching prose. `field` takes the identifier serde named, and otherwise
/// comes from re-deserializing with each supplied key removed: that probe is
/// bounded by the number of supplied arguments and only runs on a failure.
pub fn argument_envelope<T: serde::de::DeserializeOwned>(
    tool: &str,
    arguments: &serde_json::Map<String, serde_json::Value>,
    error: &serde_json::Error,
) -> serde_json::Value {
    let raw = error.to_string();
    let batch_missing_items = tool == "batch_fetch" && raw.contains("missing field `items`");
    let batch_item_shape_error =
        tool == "batch_fetch" && raw.contains("internally tagged enum BatchFetchItem");
    let described = if batch_item_shape_error {
        format!(
            "{}; each item is a tagged object with `type: \"web\"`, `type: \"repo\"`, or `type: \"site\"`; {}",
            super::fetch::FETCH_ITEM_SHAPE_MARKER,
            super::fetch::accepted_fetch_item_shapes()
        )
    } else {
        raw.clone()
    };
    let mut raw_message = format!("invalid arguments for `{tool}`: {described}");
    if batch_missing_items {
        raw_message.push_str("; ");
        raw_message.push_str(&super::fetch::accepted_fetch_item_shapes());
    }
    let message: String = raw_message
        .chars()
        .take(MAX_ARGUMENT_MESSAGE_CHARS)
        .collect();
    let mut accepted = accepted_arguments(&raw);
    if accepted.is_empty()
        && (raw.contains(super::fetch::FETCH_ITEM_SHAPE_MARKER)
            || batch_missing_items
            || batch_item_shape_error)
    {
        accepted = super::fetch::FETCH_ITEM_SHAPES
            .iter()
            .map(|shape| (*shape).to_string())
            .collect();
    }
    let signature = raw
        .split([':', ','])
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    let field = named_argument(&raw).or_else(|| {
        arguments.keys().find_map(|key| {
            let mut trial = arguments.clone();
            trial.remove(key);
            let clears = match serde_json::from_value::<T>(serde_json::Value::Object(trial)) {
                Ok(_) => true,
                Err(error) => !signature.is_empty() && !error.to_string().contains(&signature),
            };
            clears.then(|| key.clone())
        })
    });
    let accepted_refs: Vec<&str> = accepted.iter().map(String::as_str).collect();
    ToolError::execution_with_repair(
        ToolErrorCode::InvalidRequest,
        message,
        RepairHint::new(field.as_deref(), &accepted_refs, None),
    )
    .error_payload()
}

/// Central MCP error/result conversion seam.
///
/// - `Ok(value)` becomes a native structured success (`structuredContent`
///   plus a text fallback for older clients).
/// - `InvalidRequest` becomes JSON-RPC `invalid_params` (the invocation
///   shape cannot be interpreted).
/// - `Validation` and `Execution` become repairable MCP tool errors
///   (`isError: true`) with a stable `code` and bounded `repair` hint.
/// - `Internal` becomes JSON-RPC `internal_error` without stack traces.
pub fn map_tool_result(
    result: Result<serde_json::Value, ToolError>,
) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
    match result {
        Ok(mut value) => {
            crate::core::source_card::dedupe_card_identifiers(&mut value);
            Ok(rmcp::model::CallToolResult::structured(value))
        }
        Err(ToolError::InvalidRequest(message)) => {
            Err(rmcp::ErrorData::invalid_params(message, None))
        }
        Err(e @ ToolError::Validation(_)) | Err(e @ ToolError::Execution(_)) => Ok(
            rmcp::model::CallToolResult::structured_error(e.error_payload()),
        ),
        Err(ToolError::Internal { message, data }) => {
            Err(rmcp::ErrorData::internal_error(message, data))
        }
    }
}

#[derive(Debug)]
pub(crate) struct ImageAttachment {
    pub association: Option<String>,
    pub png: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct ToolOutcome {
    pub value: serde_json::Value,
    pub images: Vec<ImageAttachment>,
}

pub(crate) fn map_tool_outcome(
    result: Result<ToolOutcome, ToolError>,
) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use rmcp::model::ContentBlock;

    match result {
        Ok(outcome) => {
            let mut value = outcome.value;
            crate::core::source_card::dedupe_card_identifiers(&mut value);
            let mut mapped = rmcp::model::CallToolResult::structured(value);
            for image in outcome.images {
                if let Some(association) = image.association {
                    mapped.content.push(ContentBlock::text(association));
                }
                mapped
                    .content
                    .push(ContentBlock::image(STANDARD.encode(image.png), "image/png"));
            }
            Ok(mapped)
        }
        Err(error) => map_tool_result(Err(error)),
    }
}

#[cfg(feature = "browser")]
pub(crate) fn browser_manual_interaction_error(
    origin: &str,
    message: &str,
    profile_name: Option<&str>,
    next_action: Option<&str>,
) -> ToolError {
    let mut data = serde_json::json!({
        "code": "browser_manual_interaction_required",
        "message": message,
        "origin": origin,
        "manual_interaction_required": true,
    });
    if let Some(name) = profile_name {
        data["profile_name"] = serde_json::Value::String(name.to_string());
    }
    if let Some(action) = next_action {
        data["next_action"] = serde_json::Value::String(action.to_string());
    }
    let error_msg = format!("manual_interaction_required: {origin}: {message}");
    ToolError::execution_with_data(ToolErrorCode::ManualInteractionRequired, error_msg, data)
}

#[cfg(feature = "browser")]
pub(crate) fn browser_profile_requires_attention_error(
    origin: &str,
    profile_name: &str,
) -> ToolError {
    let next_action = format!("eggsearch browser-login {origin} --profile {profile_name}");
    let data = serde_json::json!({
        "code": "browser_profile_requires_attention",
        "message": format!("browser profile '{profile_name}' requires manual login for origin {origin}"),
        "origin": origin,
        "profile_name": profile_name,
        "manual_interaction_required": true,
        "next_action": next_action,
    });
    let error_msg = format!(
        "browser_profile_requires_attention: profile '{profile_name}' requires manual login for {origin}; \
         reopen with: {next_action}"
    );
    ToolError::execution_with_data(ToolErrorCode::ManualInteractionRequired, error_msg, data)
}

#[cfg(not(feature = "browser"))]
pub(crate) fn browser_not_compiled_error() -> ToolError {
    let message = "browser rendering is not compiled into this build; rebuild with                    --features browser or use an official release";
    let data = serde_json::json!({
        "code": "browser_not_compiled_in",
        "message": message,
        "manual_interaction_required": false,
    });
    ToolError::execution_with_data(
        ToolErrorCode::CapabilityUnavailable,
        message.to_string(),
        data,
    )
}

#[cfg(feature = "browser")]
pub(crate) fn browser_disabled_error() -> ToolError {
    let message = "browser rendering is disabled; set [fetch.browser].enabled = true,                    or use render = \"http_only\"";
    let data = serde_json::json!({
        "code": "browser_disabled",
        "message": message,
        "manual_interaction_required": false,
    });
    ToolError::execution_with_data(
        ToolErrorCode::CapabilityUnavailable,
        message.to_string(),
        data,
    )
}

#[cfg(feature = "browser")]
pub(crate) fn browser_unavailable_error(reason: &str) -> ToolError {
    let data = serde_json::json!({
        "code": "browser_unavailable",
        "message": reason,
        "manual_interaction_required": false,
    });
    ToolError::execution_with_data(
        ToolErrorCode::CapabilityUnavailable,
        reason.to_string(),
        data,
    )
}

#[cfg(feature = "browser")]
pub(crate) fn browser_deadline_exceeded_error() -> ToolError {
    let data = serde_json::json!({
        "code": "browser_deadline_exceeded",
        "message": "insufficient time remaining for browser rendering",
        "manual_interaction_required": false,
    });
    ToolError::execution_with_data(
        ToolErrorCode::BudgetInvalid,
        "insufficient time remaining for browser rendering".to_string(),
        data,
    )
}

pub(crate) const SYMBOL_KIND_VALUES: &[&str] = &[
    "function",
    "fn",
    "method",
    "struct",
    "enum",
    "trait",
    "class",
    "interface",
    "module",
    "mod",
    "constant",
    "const",
    "static",
    "type",
    "typealias",
    "macro",
];

pub(crate) const FRESHNESS_VALUES: &[&str] = &["any", "day", "week", "month", "year"];

pub(crate) fn parse_code_host_arg(
    host: Option<&str>,
) -> Result<Option<crate::core::code_metadata::CodeHost>, ToolError> {
    use crate::core::code_metadata::CodeHost;

    let Some(host) = host else {
        return Ok(None);
    };

    let parsed = CodeHost::parse_alias(host).ok_or_else(|| {
        ToolError::execution_with_repair(
            ToolErrorCode::ProviderUnavailable,
            format!(
                "unknown host '{}'; accepted values: {}",
                host.trim().to_ascii_lowercase(),
                CodeHost::accepted_aliases()
            ),
            RepairHint::new(Some("host"), CodeHost::accepted_alias_values(), None),
        )
    })?;

    Ok(Some(parsed))
}

pub(crate) fn parse_symbol_kind_arg(
    symbol_kind: Option<&str>,
) -> Result<Option<crate::core::code_evidence::SymbolKind>, ToolError> {
    use crate::core::code_evidence::SymbolKind;

    let Some(raw) = symbol_kind else {
        return Ok(None);
    };

    let parsed = match raw.to_ascii_lowercase().as_str() {
        "function" | "fn" => Some(SymbolKind::Function),
        "method" => Some(SymbolKind::Method),
        "struct" => Some(SymbolKind::Struct),
        "enum" => Some(SymbolKind::Enum),
        "trait" => Some(SymbolKind::Trait),
        "class" => Some(SymbolKind::Class),
        "interface" => Some(SymbolKind::Interface),
        "module" | "mod" => Some(SymbolKind::Module),
        "constant" | "const" | "static" => Some(SymbolKind::Constant),
        "type" | "typealias" => Some(SymbolKind::TypeAlias),
        "macro" => Some(SymbolKind::Macro),
        _ => None,
    };

    parsed.map(Some).ok_or_else(|| {
        ToolError::execution_with_repair(
            ToolErrorCode::InvalidSemanticValue,
            format!(
                "invalid symbol_kind '{raw}'; accepted values: {}",
                SYMBOL_KIND_VALUES.join(", ")
            ),
            RepairHint::new(Some("symbol_kind"), SYMBOL_KIND_VALUES, None),
        )
    })
}

/// Strictly parse a single string argument into an enum-like value.
/// Returns `Ok(Some(value))` when `raw` is `Some` and parses
/// successfully, `Ok(None)` when `raw` is `None`, and `Err` when
/// `raw` is `Some` but does not match a known value. The `accepted`
/// list is shown in the error message.
pub(crate) fn parse_strict_enum_arg<T, F>(
    field: &str,
    raw: Option<&str>,
    parse: F,
    accepted: &[&str],
) -> Result<Option<T>, ToolError>
where
    F: FnOnce(&str) -> Option<T>,
{
    let Some(raw) = raw else {
        return Ok(None);
    };
    match parse(raw) {
        Some(value) => Ok(Some(value)),
        None => {
            let values: Vec<&str> = accepted
                .iter()
                .copied()
                .filter(|v| !v.starts_with("(aliases"))
                .collect();
            let hints: Vec<&str> = accepted
                .iter()
                .copied()
                .filter(|v| v.starts_with("(aliases"))
                .collect();
            let mut msg = format!(
                "invalid {field} '{raw}'; accepted values: {}",
                values.join(", ")
            );
            if !hints.is_empty() {
                msg.push_str("; ");
                msg.push_str(&hints.join(" "));
            }
            Err(ToolError::execution_with_repair(
                ToolErrorCode::InvalidSemanticValue,
                msg,
                RepairHint::new(Some(field), &values, None),
            ))
        }
    }
}

pub(crate) fn parse_strict_freshness(
    raw: Option<&str>,
) -> Result<Option<crate::core::query::Freshness>, ToolError> {
    use crate::core::query::Freshness;
    let Some(raw) = raw else {
        return Ok(None);
    };
    serde_json::from_value::<Freshness>(serde_json::Value::String(raw.to_string()))
        .map(Some)
        .map_err(|e| {
            ToolError::execution_with_repair(
                ToolErrorCode::InvalidSemanticValue,
                format!("invalid freshness '{raw}': {e}"),
                RepairHint::new(Some("freshness"), FRESHNESS_VALUES, None),
            )
        })
}

pub(crate) fn skip_reason_to_attempt(
    skip: &crate::meta::provider_diagnostics::ProviderSkipReason,
    query_fingerprint: &str,
) -> crate::core::retrieval_status::RetrievalAttempt {
    use crate::core::evidence_role::EvidenceRole;
    use crate::core::provider::ProviderSkipCode;
    use crate::core::retrieval_status::{RetrievalAttempt, RetrievalAttemptOutcome};

    let outcome = match skip.skip_code {
        Some(ProviderSkipCode::CooldownActive) => RetrievalAttemptOutcome::SkippedByPolicy,
        Some(ProviderSkipCode::NotBuilt) => RetrievalAttemptOutcome::SkippedCapabilityUnavailable,
        Some(ProviderSkipCode::DisabledByUser) => RetrievalAttemptOutcome::SkippedByPolicy,
        Some(ProviderSkipCode::MissingApiKey)
        | Some(ProviderSkipCode::MissingSearxngConfig)
        | Some(ProviderSkipCode::MissingBaseUrl)
        | Some(ProviderSkipCode::InvalidBaseUrl)
        | Some(ProviderSkipCode::MissingLocalBackend)
        | Some(ProviderSkipCode::CredentialNotConfigured)
        | Some(ProviderSkipCode::CredentialEnvMissing)
        | Some(ProviderSkipCode::CredentialInvalid) => {
            RetrievalAttemptOutcome::SkippedCapabilityUnavailable
        }
        _ => RetrievalAttemptOutcome::SkippedByPolicy,
    };

    RetrievalAttempt {
        provider_id: skip.provider_id.clone(),
        subquery_id: None,
        operation_id: None,
        intended_roles: vec![EvidenceRole::UnknownOrWeakContext],
        outcome,
        result_count: 0,
        error_class: None,
        deadline_interrupted: false,
        truncated: false,
        truncation_evidence: Default::default(),
        query_fingerprint: Some(query_fingerprint.to_string()),
        duration_ms: None,
    }
}

pub(crate) fn merge_selection_stage_attempts(
    routing_decision: &crate::meta::provider_diagnostics::ProviderRoutingDecision,
    response_retrieval_summary: &mut Option<
        crate::core::retrieval_status::ResponseRetrievalSummary,
    >,
    query: &str,
) {
    if routing_decision.skipped_providers.is_empty() {
        return;
    }

    let query_fingerprint = crate::core::retrieval_status::query_fingerprint_from_query(query);
    let selection_attempts: Vec<crate::core::retrieval_status::RetrievalAttempt> = routing_decision
        .skipped_providers
        .iter()
        .map(|skip| skip_reason_to_attempt(skip, &query_fingerprint))
        .collect();

    if let Some(ref mut summary) = response_retrieval_summary {
        let selection_dims =
            crate::core::evidence_postprocess::build_retrieval_summary_from_attempts(
                &selection_attempts,
            );
        for dim in selection_dims.dimensions {
            summary.dimensions.push(dim);
        }
        summary.has_failures = summary.has_failures || selection_dims.has_failures;
        summary.has_absences = summary.has_absences || selection_dims.has_absences;
        summary.has_truncation = summary.has_truncation || selection_dims.has_truncation;
        if let Some(sel_attempted) = selection_dims.attempted_job_count {
            summary.attempted_job_count =
                Some(summary.attempted_job_count.unwrap_or(0) + sel_attempted);
        }
        if let Some(sel_completed) = selection_dims.completed_job_count {
            summary.completed_job_count =
                Some(summary.completed_job_count.unwrap_or(0) + sel_completed);
        }
        if let Some(sel_failed) = selection_dims.failed_job_count {
            summary.failed_job_count = Some(summary.failed_job_count.unwrap_or(0) + sel_failed);
        }
    } else {
        *response_retrieval_summary = Some(
            crate::core::evidence_postprocess::build_retrieval_summary_from_attempts(
                &selection_attempts,
            ),
        );
    }
}

#[cfg(feature = "browser")]
pub(crate) async fn run_browser_fetch(
    state: &ServerState,
    url: &str,
    sanitize_output: bool,
    policy: &crate::fetch::browser::RenderPolicy,
    profile_dir: Option<&std::path::Path>,
    capture: bool,
) -> Result<crate::fetch::browser::BrowserFetchOutcome, crate::fetch::browser::BrowserFetchError> {
    // Bound costly headless renders globally and per origin to prevent concurrent calls launching one Chromium each.
    let _global_permit = match state.browser_global_semaphore() {
        Some(sem) => Some(sem.acquire_owned().await.map_err(|_| {
            crate::fetch::browser::BrowserFetchError::LaunchFailed(
                "browser concurrency limiter closed".to_string(),
            )
        })?),
        None => None,
    };
    let _origin_permit = match state.origin_controller.as_ref() {
        Some(controller) => {
            let key = url::Url::parse(url)
                .ok()
                .and_then(|parsed| crate::fetch::origin::OriginKey::from_url(&parsed))
                .ok_or_else(|| {
                    crate::fetch::browser::BrowserFetchError::LaunchFailed(
                        "cannot derive origin key for browser render".to_string(),
                    )
                })?;
            Some(controller.acquire_browser(&key).await.map_err(|e| {
                crate::fetch::browser::BrowserFetchError::LaunchFailed(e.to_string())
            })?)
        }
        None => None,
    };
    let shared = state.browser_lifecycle().ok_or_else(|| {
        crate::fetch::browser::BrowserFetchError::LaunchFailed(
            "browser lifecycle unavailable".to_string(),
        )
    })?;
    let config = shared.config();
    let request_lifecycle = if let Some(path) = profile_dir {
        let headed = state.browser_headed_discovery().cloned().ok_or_else(|| {
            crate::fetch::browser::BrowserFetchError::LaunchFailed(
                state.browser_unavailable_reason(true),
            )
        })?;
        Arc::new(
            crate::fetch::browser::BrowserLifecycle::for_persistent_profile(
                Some(headed),
                config.clone(),
                path.to_path_buf(),
            ),
        )
    } else {
        shared.clone()
    };
    #[cfg(all(feature = "mock", feature = "browser"))]
    let result = if let Some(browser_fetch_override) = &state.browser_fetch_override {
        browser_fetch_override(crate::mcp::state::MockBrowserRequest {
            url: url.to_string(),
            capture,
        })
    } else {
        crate::fetch::browser::browser_fetch_outcome(
            &request_lifecycle,
            url,
            &config,
            sanitize_output,
            policy,
            capture,
        )
        .await
    };
    #[cfg(not(all(feature = "mock", feature = "browser")))]
    let result = crate::fetch::browser::browser_fetch_outcome(
        &request_lifecycle,
        url,
        &config,
        sanitize_output,
        policy,
        capture,
    )
    .await;
    if profile_dir.is_some() {
        request_lifecycle.close().await;
    }
    result
}

mod cache_projection;
pub(crate) use cache_projection::{
    cached_document_response, derive_from_raw_hit, derived_cache_entry, derived_key_for_content,
};

pub(crate) fn repo_fetch_error_with_locator(
    error: &ToolError,
    host: Option<&str>,
    target: &crate::core::repo_fetch::RepoTarget,
) -> String {
    let message = error.to_string();
    if !message.contains("HTTP error: 404") {
        return message;
    }
    if message.contains("; repo locator ") {
        return message;
    }
    let host = host
        .and_then(crate::core::code_metadata::CodeHost::parse_alias)
        .map(crate::core::fetch_locator::code_host_to_string)
        .unwrap_or_else(|| "github".to_string());
    let revision = target
        .commit_sha
        .as_deref()
        .or(target.ref_name.as_deref())
        .unwrap_or("default-ref");
    format!(
        "{message}; repo locator {host}:{}/{}@{revision}:{} was not found; use repo_map to inspect the repository and discover valid paths before retrying",
        target.owner, target.repo, target.path
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_validation_messages_carry_field_scoped_repair() {
        let cases: &[(&str, &str, &[&str])] = &[
            (
                "invalid depth 'extreme'; accepted values: quick, standard, deep",
                "depth",
                &["quick", "standard", "deep"],
            ),
            (
                "invalid research_domain 'bogus'; accepted values: general, software_architecture, api_design, distributed_systems, security, performance, language_ecosystem, machine_learning, infrastructure; (aliases: architecture, api, distributed, ml, infra)",
                "research_domain",
                &[
                    "general",
                    "software_architecture",
                    "api_design",
                    "distributed_systems",
                    "security",
                    "performance",
                    "language_ecosystem",
                    "machine_learning",
                    "infrastructure",
                ],
            ),
            (
                "invalid ecosystem 'bogus_eco'; accepted values: crates_io, pypi, npm, go, maven, nuget, rubygems, packagist, oci, github_actions; (aliases: cargo, python, node, gradle, ruby, etc.)",
                "ecosystem",
                &[
                    "crates_io",
                    "pypi",
                    "npm",
                    "go",
                    "maven",
                    "nuget",
                    "rubygems",
                    "packagist",
                    "oci",
                    "github_actions",
                ],
            ),
            (
                "invalid severity_min 'catastrophic'; accepted values: critical, high, medium, low (aliases: crit, important, moderate, med, minor)",
                "severity_min",
                &["critical", "high", "medium", "low"],
            ),
            (
                "item 0: invalid symbol_kind 'funciton'; accepted values: function, fn, method, struct, enum, trait, class, interface, module, mod, constant, const, static, type, typealias, macro",
                "symbol_kind",
                SYMBOL_KIND_VALUES,
            ),
            (
                "invalid freshness 'hour': invalid freshness `hour`; valid values: any, day, week, month, year",
                "freshness",
                FRESHNESS_VALUES,
            ),
            (
                "invalid include entry 'bogus'; accepted values: counterpoints, primary_sources, recent_discussion, security_considerations. Repair: omit include or use only the listed tokens.",
                "include",
                &[
                    "counterpoints",
                    "primary_sources",
                    "recent_discussion",
                    "security_considerations",
                ],
            ),
            (
                "invalid include entry 'bogus'; accepted values: kev, exploit_context, defensive_guidance, vendor_advisories. Repair: omit include or use only the listed tokens.",
                "include",
                &[
                    "kev",
                    "exploit_context",
                    "defensive_guidance",
                    "vendor_advisories",
                ],
            ),
            (
                "invalid workflow 'nope'; accepted values: general, api_evaluation, library_comparison, migration_planning, security_review, performance_investigation, ecosystem_survey, architecture_decision. Repair: use goal instead (understand, architecture, debug, migration, security, dependency, performance, compare, pre_change, post_change), or omit workflow.",
                "workflow",
                &[
                    "general",
                    "api_evaluation",
                    "library_comparison",
                    "migration_planning",
                    "security_review",
                    "performance_investigation",
                    "ecosystem_survey",
                    "architecture_decision",
                ],
            ),
            (
                "invalid workflow 'nope'; accepted values: api_comprehension, repository_architecture, error_investigation, version_migration, security_review, dependency_evaluation, performance_investigation, comparative_research, pre_change_evidence, post_change_review. Repair: omit workflow (security_search defaults to security_review) or use goal (understand, architecture, debug, migration, security, dependency, performance, compare, pre_change, post_change).",
                "workflow",
                &[
                    "api_comprehension",
                    "repository_architecture",
                    "error_investigation",
                    "version_migration",
                    "security_review",
                    "dependency_evaluation",
                    "performance_investigation",
                    "comparative_research",
                    "pre_change_evidence",
                    "post_change_review",
                ],
            ),
            (
                "invalid sources entry 'bogus_source'; accepted values: code, docs, registry, issues, pull_requests, releases, examples, changelog, migration_guides, security. Repair: omit sources or use only the listed tokens.",
                "sources",
                &[
                    "code",
                    "docs",
                    "registry",
                    "issues",
                    "pull_requests",
                    "releases",
                    "examples",
                    "changelog",
                    "migration_guides",
                    "security",
                ],
            ),
            (
                "invalid profile 'x'; accepted values: generic, coding, security, research. Repair: omit profile and use goal instead (understand, architecture, debug, migration, security, dependency, performance, compare, pre_change, post_change).",
                "profile",
                &["generic", "coding", "security", "research"],
            ),
            (
                "invalid mode 'fancy'; accepted values: default, exact_error. Repair: omit mode and use goal 'debug' for error investigation.",
                "mode",
                &["default", "exact_error"],
            ),
            (
                "invalid request: desired_source_types must have <= 12 entries",
                "desired_source_types",
                &["at most 12 entries"],
            ),
            (
                "item 2: focus requires extracted content; it is not valid with extract_mode = \"metadata_only\"",
                "extract_mode",
                &["text", "markdown"],
            ),
            (
                "item 1: invalid render policy 'web'; expected http_only, auto, or browser",
                "render",
                &["http_only", "auto", "browser"],
            ),
            (
                "providers is not supported by repo_map; the tree is always fetched from the single host named by `host`. Remove `providers` or set `host` to the intended forge.",
                "providers",
                &["omit providers"],
            ),
            (
                "item 0: host 'unknown' is not supported for repo_fetch; use github, gitlab, codeberg, gitea, or forgejo",
                "host",
                &["github", "gh", "gitlab", "gl", "codeberg", "cb", "gitea", "forgejo"],
            ),
            (
                "invalid request: repo must not contain '/' when owner is provided",
                "repo",
                &["a repository name without '/' when owner is set"],
            ),
            (
                "item 0: unknown host 'bitbucket'; accepted values: github (gh), gitlab (gl), codeberg (cb), gitea, forgejo",
                "host",
                &["github", "gh", "gitlab", "gl", "codeberg", "cb", "gitea", "forgejo"],
            ),
            (
                "item 0: owner must not be empty",
                "owner",
                &["non-empty owner"],
            ),
            (
                "item 0: max_cache_age_seconds must be <= 604800",
                "max_cache_age_seconds",
                &["a value no greater than 604800"],
            ),
            (
                "invalid request: max_chars must be > 0",
                "max_chars",
                &["an integer greater than 0"],
            ),
        ];
        for (message, field, accepted) in cases {
            let payload = ToolError::Validation((*message).to_string()).error_payload();
            assert_eq!(payload["field"], *field, "{message}");
            assert_eq!(payload["repair"]["field"], *field, "{message}");
            let accepted_json = serde_json::json!(accepted);
            assert_eq!(payload["accepted"], accepted_json, "{message}");
            assert_eq!(payload["repair"]["accepted"], accepted_json, "{message}");
        }
    }

    #[test]
    fn selection_stage_skip_attempts_use_the_request_fingerprint() {
        use crate::core::provider::ProviderSkipCode;
        use crate::core::retrieval_status::query_fingerprint_from_query;
        use crate::meta::provider_diagnostics::ProviderSkipReason;

        let skip = ProviderSkipReason {
            provider_id: "duckduckgo".to_string(),
            reason_code: "disabled".to_string(),
            reason: "disabled by user".to_string(),
            failure_class: None,
            cooldown_until: None,
            skip_code: Some(ProviderSkipCode::DisabledByUser),
        };
        let query = "rust async cancellation";
        let fingerprint = query_fingerprint_from_query(query);
        let provider_fingerprint = query_fingerprint_from_query("duckduckgo");
        let attempt = skip_reason_to_attempt(&skip, &fingerprint);
        assert_eq!(
            attempt.query_fingerprint.as_deref(),
            Some(fingerprint.as_str())
        );
        assert_ne!(
            attempt.query_fingerprint.as_deref(),
            Some(provider_fingerprint.as_str())
        );
    }
}

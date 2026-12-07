use serde::{Deserialize, Serialize};

mod brief_fields;
mod warning_views;
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum ResponseDetail {
    Compact,
    Standard,
    Brief,
    #[default]
    Diagnostic,
}

pub const DEFAULT_BRIEF_MAX_CHARS: usize = 8_000;
const MIN_BRIEF_TEXT_CHARS: usize = 512;
const BRIEF_NOTICE_RESERVE: usize = 512;

impl ResponseDetail {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Standard => "standard",
            Self::Brief => "brief",
            Self::Diagnostic => "diagnostic",
        }
    }

    pub fn from_opt(opt: Option<ResponseDetail>) -> Self {
        opt.unwrap_or(Self::Diagnostic)
    }

    pub fn from_opt_for_profile(
        opt: Option<ResponseDetail>,
        profile: crate::core::config::McpSchemaProfile,
    ) -> Self {
        opt.unwrap_or(match profile {
            crate::core::config::McpSchemaProfile::Full => Self::Compact,
            crate::core::config::McpSchemaProfile::Compact => Self::Brief,
        })
    }

    pub fn parse_raw(raw: Option<&str>) -> Result<Option<Self>, String> {
        match raw {
            None => Ok(None),
            Some(s) => match s.to_ascii_lowercase().as_str() {
                "compact" => Ok(Some(Self::Compact)),
                "standard" => Ok(Some(Self::Standard)),
                "brief" => Ok(Some(Self::Brief)),
                "diagnostic" => Ok(Some(Self::Diagnostic)),
                _ => Err(format!(
                    "invalid response_detail '{s}'; accepted values: brief, compact, standard, diagnostic"
                )),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectionLimits {
    pub brief_max_chars: usize,
    pub excerpt_budget_chars: usize,
}

impl Default for ProjectionLimits {
    fn default() -> Self {
        Self {
            brief_max_chars: DEFAULT_BRIEF_MAX_CHARS,
            excerpt_budget_chars: crate::mcp::excerpt_economy::DEFAULT_EXCERPT_BUDGET_CHARS,
        }
    }
}

pub fn project(tool: &str, value: serde_json::Value, detail: ResponseDetail) -> serde_json::Value {
    project_with_limits(tool, value, detail, ProjectionLimits::default())
}

pub fn project_with_budget(
    tool: &str,
    value: serde_json::Value,
    detail: ResponseDetail,
    max_chars: usize,
) -> serde_json::Value {
    project_with_limits(
        tool,
        value,
        detail,
        ProjectionLimits {
            brief_max_chars: max_chars,
            ..ProjectionLimits::default()
        },
    )
}

/// Cap a priority-ordered array and publish how many entries it dropped.
///
/// Lower `priority` is higher priority; a stable sort keeps the producer's
/// order within one priority. The omitted field is written only when
/// something was dropped, so an untouched response keeps its shape.
fn cap_prioritized_array(
    value: &mut serde_json::Value,
    field: &str,
    cap: usize,
    omitted_field: &str,
) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    let Some(array) = object
        .get_mut(field)
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    if array.len() <= cap {
        return;
    }
    array.sort_by_key(|item| {
        item.get("priority")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX)
    });
    let omitted = array.len() - cap;
    array.truncate(cap);
    object.insert(omitted_field.into(), omitted.into());
}
pub fn project_with_limits(
    tool: &str,
    value: serde_json::Value,
    detail: ResponseDetail,
    limits: ProjectionLimits,
) -> serde_json::Value {
    if detail == ResponseDetail::Diagnostic {
        return value;
    }
    let mut projected = match detail {
        ResponseDetail::Brief => project_brief(tool, value, limits),
        ResponseDetail::Diagnostic => value,
        ResponseDetail::Compact => economy_project(
            tool,
            match tool {
                "web_search" => project_web_search(value, true),
                "repo_search" => project_repo_search(value, true),
                "research_search" => project_research_search(value, true),
                "security_search" => project_security_search(value, true),
                "web_fetch" => project_web_fetch(value, true),
                "repo_fetch" => project_repo_fetch(value, true),
                "repo_map" => project_repo_map(value, true),
                "fetch" | "batch_fetch" => project_batch_fetch(value, true),
                "build_evidence_bundle" => value,
                _ => value,
            },
            limits.excerpt_budget_chars,
        ),
        ResponseDetail::Standard => match tool {
            "web_search" => project_web_search(value, false),
            "repo_search" => project_repo_search(value, false),
            "research_search" => project_research_search(value, false),
            "security_search" => project_security_search(value, false),
            "web_fetch" => project_web_fetch(value, false),
            "repo_fetch" => project_repo_fetch(value, false),
            "repo_map" => project_repo_map(value, false),
            "fetch" | "batch_fetch" => project_batch_fetch(value, false),
            "build_evidence_bundle" => value,
            _ => value,
        },
    };
    if detail != ResponseDetail::Diagnostic {
        cap_prioritized_array(
            &mut projected,
            "suggested_fetches",
            crate::meta::repo_mapper::MAX_SUGGESTED_FETCHES,
            "suggested_fetches_omitted",
        );
        cap_prioritized_array(
            &mut projected,
            "next_actions",
            crate::core::workflow::MAX_NEXT_ACTIONS,
            "next_actions_omitted",
        );
    }
    if matches!(tool, "fetch" | "batch_fetch") {
        refresh_batch_fetch_payload_counts(&mut projected);
    }
    if detail == ResponseDetail::Standard {
        collapse_retrieval_dimensions(&mut projected);
    }
    warning_views::deduplicate_warning_views(&mut projected);
    projected
}

/// Collapses per-dimension retrieval telemetry to counts plus one line each.
///
/// The full per-dimension tables stay in the diagnostic detail. The standard
/// detail keeps the dimension count and each dimension's coarse state.
fn collapse_retrieval_dimensions(value: &mut serde_json::Value) {
    let Some(summary) = value
        .get_mut("retrieval_summary")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return;
    };
    let Some(dimensions) = summary
        .get_mut("dimensions")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return;
    };
    let count = dimensions.len();
    for dimension in dimensions.iter_mut() {
        let Some(map) = dimension.as_object_mut() else {
            continue;
        };
        let mut reduced = serde_json::Map::new();
        for key in [
            "evidence_role",
            "state",
            "attempt_outcome",
            "result_count",
            "error_class",
            "truncated",
        ] {
            if let Some(entry) = map.get(key) {
                reduced.insert(key.to_string(), entry.clone());
            }
        }
        *map = reduced;
    }
    summary.insert(
        "dimension_count".to_string(),
        serde_json::Value::from(count),
    );
}

fn refresh_batch_fetch_payload_counts(value: &mut serde_json::Value) {
    let has_payload_telemetry = value.get("total_payload_chars").is_some()
        || value
            .get("results")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|results| {
                results
                    .iter()
                    .any(|result| result.get("payload_chars").is_some())
            });
    if !has_payload_telemetry {
        return;
    }
    let total_payload_chars = {
        let Some(results) = value
            .get_mut("results")
            .and_then(serde_json::Value::as_array_mut)
        else {
            return;
        };
        let mut total = 0usize;
        for result in results {
            let payload_chars = result
                .get("response")
                .filter(|response| !response.is_null())
                .and_then(|response| serde_json::to_string(response).ok())
                .map(|serialized| serialized.chars().count())
                .unwrap_or(0);
            if let Some(object) = result.as_object_mut() {
                object.insert("payload_chars".to_string(), payload_chars.into());
            }
            total = total.saturating_add(payload_chars);
        }
        total
    };
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "total_payload_chars".to_string(),
            total_payload_chars.into(),
        );
    }
}

fn economy_project(
    tool: &str,
    mut value: serde_json::Value,
    excerpt_budget_chars: usize,
) -> serde_json::Value {
    if matches!(
        tool,
        "web_search" | "repo_search" | "research_search" | "security_search"
    ) {
        crate::mcp::excerpt_economy::apply(&mut value, excerpt_budget_chars);
    }
    value
}

fn project_brief(
    tool: &str,
    value: serde_json::Value,
    limits: ProjectionLimits,
) -> serde_json::Value {
    if tool == "build_evidence_bundle" || tool == "knowledge_brief" {
        return value;
    }
    let max_chars = limits.brief_max_chars;
    let mut projected = project_with_limits(tool, value, ResponseDetail::Compact, limits);
    reduce_brief_fields(&mut projected);
    let applicability_total = add_applicability_summary(&mut projected);
    let provider_failure_total = add_provider_failure_summary(&mut projected);
    if let Some(object) = projected.as_object_mut() {
        object.insert(
            "response_detail".into(),
            serde_json::Value::String("brief".into()),
        );
    }
    let primary_key = ["results", "groups", "vulnerabilities", "items"]
        .into_iter()
        .find(|key| {
            projected
                .get(*key)
                .and_then(|value| value.as_array())
                .is_some()
        });
    let original_count = primary_key
        .and_then(|key| projected.get(key))
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);
    let inherited_omitted = projected
        .get("omitted_count")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0) as usize;
    let mut clipped = projected
        .get("output_truncated")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let mut omitted = 0usize;
    let mut omitted_labels: Vec<String> = Vec::new();
    let mut per_text_limit = max_chars;
    loop {
        clipped |= clip_brief_strings(&mut projected, per_text_limit);
        if brief_serialized_chars(&projected) > max_chars && per_text_limit > MIN_BRIEF_TEXT_CHARS {
            per_text_limit = (per_text_limit / 2).max(MIN_BRIEF_TEXT_CHARS);
            continue;
        }
        let removal_target = if brief_serialized_chars(&projected) > max_chars {
            max_chars.saturating_sub(BRIEF_NOTICE_RESERVE)
        } else {
            max_chars
        };
        loop {
            let size = brief_serialized_chars(&projected);
            if size <= removal_target {
                break;
            }
            let Some(key) = primary_key else {
                break;
            };
            let Some(values) = projected
                .get_mut(key)
                .and_then(serde_json::Value::as_array_mut)
            else {
                break;
            };
            let removable = values
                .iter()
                .rposition(|item| !brief_record_is_failure(item));
            let Some(index) = removable else {
                if matches!(tool, "fetch" | "batch_fetch") {
                    let removed_failure = projected
                        .get_mut(key)
                        .and_then(serde_json::Value::as_array_mut)
                        .and_then(|values| {
                            values
                                .iter()
                                .rposition(brief_record_is_failure)
                                .map(|index| (index, values.remove(index)))
                        });
                    if let Some((position, member)) = removed_failure {
                        let member_index = member
                            .get("index")
                            .and_then(serde_json::Value::as_u64)
                            .unwrap_or(position as u64);
                        record_failed_batch_member(&mut projected, member_index);
                        omitted += 1;
                        clipped = true;
                        continue;
                    }
                }
                let removed_applicability = projected
                    .get_mut("applicability")
                    .and_then(serde_json::Value::as_array_mut)
                    .and_then(|items| (!items.is_empty()).then(|| items.pop()).flatten())
                    .is_some();
                if removed_applicability {
                    clipped = true;
                    let retained = projected
                        .get("applicability")
                        .and_then(serde_json::Value::as_array)
                        .map_or(0, Vec::len);
                    if let Some(summary) = projected
                        .get_mut("applicability_summary")
                        .and_then(serde_json::Value::as_object_mut)
                    {
                        summary.insert(
                            "omitted".into(),
                            applicability_total.saturating_sub(retained).into(),
                        );
                    }
                    continue;
                }
                let removed_provider_failure = projected
                    .get_mut("providers_failed")
                    .and_then(serde_json::Value::as_array_mut)
                    .and_then(Vec::pop)
                    .is_some();
                if removed_provider_failure {
                    clipped = true;
                    let retained = projected
                        .get("providers_failed")
                        .and_then(serde_json::Value::as_array)
                        .map_or(0, Vec::len);
                    if let Some(summary) = projected
                        .get_mut("providers_failed_summary")
                        .and_then(serde_json::Value::as_object_mut)
                    {
                        summary.insert(
                            "omitted".into(),
                            provider_failure_total.saturating_sub(retained).into(),
                        );
                    }
                    continue;
                }
                break;
            };
            let label = values[index]
                .get("label")
                .and_then(serde_json::Value::as_str)
                .or_else(|| values[index].get("url").and_then(serde_json::Value::as_str))
                .or_else(|| {
                    values[index]
                        .get("title")
                        .and_then(serde_json::Value::as_str)
                })
                .map(str::to_string)
                .unwrap_or_else(|| format!("item {index}"));
            values.remove(index);
            omitted += 1;
            omitted_labels.push(label);
        }
        let retained_count = primary_key
            .and_then(|key| projected.get(key))
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        if let Some(object) = projected.as_object_mut() {
            object.insert("returned_count".into(), retained_count.into());
            object.insert("omitted_count".into(), omitted.into());
            object.insert(
                "output_truncated".into(),
                serde_json::Value::Bool(clipped || omitted > 0),
            );
        }
        if brief_serialized_chars(&projected) <= max_chars || per_text_limit == 0 {
            break;
        }
        per_text_limit = (per_text_limit / 2).min(per_text_limit.saturating_sub(1));
    }
    if !omitted_labels.is_empty() {
        let headroom = max_chars.saturating_sub(brief_serialized_chars(&projected));
        let first = omitted_labels
            .first()
            .map(|label| label.chars().take(64).collect::<String>())
            .unwrap_or_default();
        let message = if headroom >= 160 {
            Some(format!(
                "brief budget {max_chars} chars omitted {} item(s) after clipping; first: {first}",
                omitted_labels.len()
            ))
        } else if headroom >= 48 {
            Some(format!(
                "brief budget {max_chars} omitted {}",
                omitted_labels.len()
            ))
        } else {
            None
        };
        if let Some(mut message) = message {
            let cap = headroom.saturating_sub(8);
            if message.chars().count() > cap {
                message = message.chars().take(cap).collect();
            }
            if !message.is_empty() {
                push_brief_warning(&mut projected, message, max_chars);
            }
        }
    }
    if matches!(tool, "fetch" | "batch_fetch") {
        recompute_brief_fetch_chars(&mut projected);
    }
    for optional in [
        "next_actions",
        "suggested_fetches",
        "providers_queried",
        "routing_summary",
        "workflow_coverage",
        "capability_enforcement",
        "response_detail",
        "query",
    ] {
        if brief_serialized_chars(&projected) > max_chars {
            if let Some(object) = projected.as_object_mut() {
                clipped |= object.remove(optional).is_some();
                object.insert(
                    "output_truncated".into(),
                    serde_json::Value::Bool(clipped || omitted > 0),
                );
            }
        }
    }
    if brief_serialized_chars(&projected) > max_chars {
        if let Some(object) = projected.as_object_mut() {
            clipped |= object.remove("excerpt_economy").is_some();
            object.insert(
                "output_truncated".into(),
                serde_json::Value::Bool(clipped || omitted > 0),
            );
        }
    }
    let retained_count = primary_key
        .and_then(|key| projected.get(key))
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);
    if let Some(object) = projected.as_object_mut() {
        object.insert("returned_count".into(), retained_count.into());
        object.insert(
            "omitted_count".into(),
            (inherited_omitted + omitted.max(original_count.saturating_sub(retained_count))).into(),
        );
        object.insert(
            "output_truncated".into(),
            serde_json::Value::Bool(clipped || omitted > 0),
        );
        let retained = object
            .get("applicability")
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        if let Some(summary) = object
            .get_mut("applicability_summary")
            .and_then(serde_json::Value::as_object_mut)
        {
            summary.insert(
                "omitted".into(),
                applicability_total.saturating_sub(retained).into(),
            );
        }
        let retained_provider_failures = object
            .get("providers_failed")
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        if let Some(summary) = object
            .get_mut("providers_failed_summary")
            .and_then(serde_json::Value::as_object_mut)
        {
            summary.insert(
                "omitted".into(),
                provider_failure_total
                    .saturating_sub(retained_provider_failures)
                    .into(),
            );
        }
    }
    projected
}

fn add_applicability_summary(value: &mut serde_json::Value) -> usize {
    let Some(items) = value
        .get("applicability")
        .and_then(serde_json::Value::as_array)
    else {
        return 0;
    };
    let total = items.len();
    let mut summary = serde_json::Map::new();
    for (key, aliases) in [
        ("affected", ["affected", "applicable"]),
        ("not_affected", ["not_affected", "unaffected"]),
        ("unknown", ["unknown", "unknown"]),
    ] {
        let count = items
            .iter()
            .filter(|item| {
                item.get("status")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|status| aliases.contains(&status))
            })
            .count();
        summary.insert(key.into(), count.into());
    }
    summary.insert("total".into(), total.into());
    summary.insert("omitted".into(), 0usize.into());
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "applicability_summary".into(),
            serde_json::Value::Object(summary),
        );
    }
    total
}

fn add_provider_failure_summary(value: &mut serde_json::Value) -> usize {
    let Some(failures) = value
        .get("providers_failed")
        .and_then(serde_json::Value::as_array)
    else {
        return 0;
    };
    let total = failures.len();
    if total > 0 {
        let mut error_classes = serde_json::Map::new();
        for failure in failures {
            let class = failure
                .get("error_class")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("unknown");
            let count = error_classes
                .get(class)
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            error_classes.insert(class.into(), (count + 1).into());
        }
        if let Some(object) = value.as_object_mut() {
            object.insert(
                "providers_failed_summary".into(),
                serde_json::json!({
                    "total": total,
                    "omitted": 0,
                    "error_classes": error_classes
                }),
            );
        }
    }
    total
}

fn record_failed_batch_member(value: &mut serde_json::Value, index: u64) {
    if let Some(object) = value.as_object_mut() {
        let indices = object
            .entry("failed_member_indices")
            .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        if let Some(indices) = indices.as_array_mut() {
            indices.push(index.into());
            indices.sort_by_key(|value| value.as_u64().unwrap_or(u64::MAX));
        }
    }
}

fn push_brief_warning(value: &mut serde_json::Value, message: String, max_chars: usize) {
    let warning = crate::core::warning::AgentWarning::new(
        crate::core::warning::WarningCode::FetchContentTruncated,
        message.clone(),
    );
    let structured = serde_json::to_value(&warning).ok();
    {
        let Some(object) = value.as_object_mut() else {
            return;
        };
        let Some(warnings) = object
            .get_mut("warnings")
            .and_then(serde_json::Value::as_array_mut)
        else {
            return;
        };
        warnings.push(serde_json::Value::String(message));
    }
    if brief_serialized_chars(value) > max_chars {
        if let Some(warnings) = value
            .get_mut("warnings")
            .and_then(serde_json::Value::as_array_mut)
        {
            warnings.pop();
        }
        return;
    }
    let Some(entry) = structured else {
        return;
    };
    let cost = serde_json::to_string(&entry)
        .map(|encoded| encoded.chars().count().saturating_add(1))
        .unwrap_or(usize::MAX);
    if brief_serialized_chars(value)
        .saturating_add(cost)
        .saturating_add(1)
        > max_chars
    {
        return;
    }
    if let Some(structured_warnings) = value
        .get_mut("structured_warnings")
        .and_then(serde_json::Value::as_array_mut)
    {
        structured_warnings.push(entry);
    }
}

fn recompute_brief_fetch_chars(value: &mut serde_json::Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    let mut total = 0usize;
    if let Some(results) = object
        .get_mut("results")
        .and_then(serde_json::Value::as_array_mut)
    {
        for result in results.iter_mut() {
            let Some(item) = result.as_object_mut() else {
                continue;
            };
            let statement_chars = item
                .get("response")
                .and_then(|response| response.get("text"))
                .and_then(serde_json::Value::as_str)
                .map(|text| text.chars().count());
            match statement_chars {
                Some(chars) => {
                    item.insert("chars_returned".into(), chars.into());
                    total = total.saturating_add(chars);
                }
                None => {
                    let existing = item
                        .get("chars_returned")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0) as usize;
                    total = total.saturating_add(existing);
                }
            }
        }
    }
    object.insert("total_chars_returned".into(), total.into());
}

fn brief_serialized_chars(value: &serde_json::Value) -> usize {
    serde_json::to_string(value).map_or(usize::MAX, |encoded| encoded.chars().count())
}

fn brief_record_is_failure(value: &serde_json::Value) -> bool {
    value.get("ok").and_then(serde_json::Value::as_bool) == Some(false)
        || value.get("fetched").and_then(serde_json::Value::as_bool) == Some(false)
        || value.get("error").is_some_and(|error| !error.is_null())
        || value.get("error_class").is_some()
        || value.get("failed").and_then(serde_json::Value::as_bool) == Some(true)
}

fn reduce_brief_fields(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(object) => {
            object.retain(|key, _| brief_fields::FIELDS.contains(&key.as_str()));
            for (key, child) in object.iter_mut() {
                if !matches!(key.as_str(), "change" | "input_template") {
                    reduce_brief_fields(child);
                }
            }
        }
        serde_json::Value::Array(values) => {
            for child in values {
                reduce_brief_fields(child);
            }
        }
        _ => {}
    }
}

fn clip_brief_strings(value: &mut serde_json::Value, max_chars: usize) -> bool {
    let mut changed = false;
    match value {
        serde_json::Value::Object(object) => {
            for (key, child) in object.iter_mut() {
                if key == "input_template" {
                    continue;
                }
                if key == "warnings" {
                    if let Some(warnings) = child.as_array_mut() {
                        for warning in warnings {
                            if let Some(text) = warning.as_str() {
                                let warning_limit = max_chars.min(96);
                                if text.chars().count() > warning_limit {
                                    *warning = serde_json::Value::String(clip_warning_text(
                                        text,
                                        warning_limit,
                                    ));
                                    changed = true;
                                }
                            }
                        }
                    }
                }
                if matches!(key.as_str(), "snippet" | "text" | "message" | "error") {
                    if let Some(text) = child.as_str() {
                        if text.chars().count() > max_chars {
                            *child = serde_json::Value::String(clip_framed_text(text, max_chars));
                            changed = true;
                        }
                    }
                }
                changed |= clip_brief_strings(child, max_chars);
            }
        }
        serde_json::Value::Array(values) => {
            for child in values {
                changed |= clip_brief_strings(child, max_chars);
            }
        }
        _ => {}
    }
    changed
}

fn clip_warning_text(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return text
            .split_once(':')
            .map_or_else(String::new, |(code, _)| code.to_string());
    }
    let prefix = text.split_once(':').map_or(text, |(code, _)| code);
    if prefix.chars().count() <= max_chars {
        prefix.to_string()
    } else {
        prefix.chars().take(max_chars).collect()
    }
}

pub(crate) fn clip_framed_text(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let start = "<<<EXTERNAL_UNTRUSTED";
    let end = "<<<END>>>";
    if let Some(header_end) = text.find(">>>") {
        if text.starts_with(start) && text.rfind(end).is_some() {
            let header_end = header_end + 3;
            let header = &text[..header_end];
            let body_end = text.rfind(end).unwrap_or(text.len());
            let body = text[header_end..body_end].trim_matches('\n');
            let body_chars = max_chars.saturating_sub(header.chars().count() + end.len() + 2);
            let clipped: String = body.chars().take(body_chars).collect();
            return format!("{header}\n{clipped}\n{end}");
        }
    }
    let clipped: String = text.chars().take(max_chars).collect();
    clipped
}

fn retrieval_status_minimal(summary: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "has_failures": summary.get("has_failures").and_then(|v| v.as_bool()).unwrap_or(false),
        "has_absences": summary.get("has_absences").and_then(|v| v.as_bool()).unwrap_or(false),
        "has_truncation": summary.get("has_truncation").and_then(|v| v.as_bool()).unwrap_or(false),
        "attempted_job_count": summary.get("attempted_job_count").cloned().unwrap_or(serde_json::Value::Null),
        "completed_job_count": summary.get("completed_job_count").cloned().unwrap_or(serde_json::Value::Null),
        "failed_job_count": summary.get("failed_job_count").cloned().unwrap_or(serde_json::Value::Null),
    })
}

fn conflict_indicator(conflicts: &serde_json::Value) -> serde_json::Value {
    let count = conflicts.as_array().map(|a| a.len()).unwrap_or(0);
    serde_json::json!({
        "has_conflicts": count > 0,
        "conflict_count": count,
    })
}

fn routing_summary(routing: &serde_json::Value) -> serde_json::Value {
    let selected = routing
        .get("selected_providers")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let skipped = routing
        .get("skipped_providers")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    serde_json::json!({
        "selected_count": selected,
        "skipped_count": skipped,
        "degraded": routing.get("degraded").and_then(|v| v.as_bool()).unwrap_or(false),
        "partial": routing.get("partial").and_then(|v| v.as_bool()).unwrap_or(false),
    })
}

fn capability_summary(cap: &serde_json::Value) -> serde_json::Value {
    let count = |key: &str| {
        cap.get(key)
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0)
    };
    serde_json::json!({
        "enforced_count": count("enforced"),
        "approximated_count": count("approximated"),
        "not_enforced_count": count("not_enforced"),
    })
}

fn trim_card_excerpts(card: &mut serde_json::Value, keep: usize) {
    if let Some(obj) = card.as_object_mut() {
        if let Some(excerpts) = obj.get_mut("excerpts").and_then(|v| v.as_array_mut()) {
            if excerpts.len() > keep {
                excerpts.truncate(keep);
                obj.insert(
                    "excerpts_truncated".to_string(),
                    serde_json::Value::Bool(true),
                );
            }
        }
    }
}

fn trim_results_excerpts(results: &mut [serde_json::Value], keep: usize) -> bool {
    let mut trimmed = false;
    for card in results.iter_mut() {
        let before = card
            .get("excerpts")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        trim_card_excerpts(card, keep);
        let after = card
            .get("excerpts")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        if after < before {
            trimmed = true;
        }
    }
    trimmed
}

fn trim_groups_excerpts(groups: &mut [serde_json::Value], keep: usize) -> bool {
    let mut trimmed = false;
    for group in groups.iter_mut() {
        if let Some(results) = group.get_mut("results").and_then(|v| v.as_array_mut()) {
            if trim_results_excerpts(results, keep) {
                trimmed = true;
            }
        }
    }
    trimmed
}

fn stamp_detail(
    mut value: serde_json::Value,
    detail: &str,
    extra: serde_json::Value,
) -> serde_json::Value {
    if let Some(obj) = value.as_object_mut() {
        obj.insert(
            "response_detail".to_string(),
            serde_json::Value::String(detail.to_string()),
        );
        if let Some(pobj) = extra.as_object() {
            for (k, v) in pobj {
                obj.insert(k.clone(), v.clone());
            }
        }
    }
    value
}

fn project_web_search(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let mut excerpts_trimmed = false;
    if compact {
        if let Some(results) = value.get_mut("results").and_then(|v| v.as_array_mut()) {
            excerpts_trimmed = trim_results_excerpts(results, 1);
        }
    }
    if let Some(obj) = value.as_object_mut() {
        let routing = obj.remove("routing_decision");
        if compact {
            let retrieval = obj.remove("retrieval_summary");
            let conflicts = obj
                .remove("conflict_metadata")
                .unwrap_or(serde_json::Value::Null);
            let capability = obj.remove("capability_enforcement");
            obj.remove("workflow_coverage");
            obj.remove("evidence_role_summary");
            obj.remove("derived_intent_reasons");
            if let Some(r) = retrieval {
                obj.insert("retrieval_status".to_string(), retrieval_status_minimal(&r));
            }
            obj.insert(
                "conflict_indicator".to_string(),
                conflict_indicator(&conflicts),
            );
            if let Some(r) = routing.as_ref() {
                obj.insert("routing_summary".to_string(), routing_summary(r));
            }
            if let Some(c) = capability {
                if !c.is_null() {
                    obj.insert("capability_summary".to_string(), capability_summary(&c));
                }
            }
        } else if let Some(r) = routing {
            obj.insert("routing_summary".to_string(), routing_summary(&r));
        }
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(
        value,
        mode,
        serde_json::json!({"projection_excerpts_trimmed": excerpts_trimmed}),
    )
}

fn project_repo_search(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let mut excerpts_trimmed = false;
    if compact {
        if let Some(groups) = value.get_mut("groups").and_then(|v| v.as_array_mut()) {
            excerpts_trimmed = trim_groups_excerpts(groups, 1);
        }
    }
    if let Some(obj) = value.as_object_mut() {
        if compact {
            let retrieval = obj.remove("retrieval_summary");
            let conflicts = obj
                .remove("conflict_metadata")
                .unwrap_or(serde_json::Value::Null);
            obj.remove("resolved_hints");
            obj.remove("telemetry");
            obj.remove("package_resolution");
            obj.remove("security_context");
            obj.remove("error_context");
            obj.remove("workflow_coverage");
            obj.remove("evidence_role_summary");
            if let Some(r) = retrieval {
                obj.insert("retrieval_status".to_string(), retrieval_status_minimal(&r));
            }
            obj.insert(
                "conflict_indicator".to_string(),
                conflict_indicator(&conflicts),
            );
        } else if let Some(telem) = obj.get_mut("telemetry").and_then(|v| v.as_object_mut()) {
            telem.remove("routing_decision");
        }
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(
        value,
        mode,
        serde_json::json!({"projection_excerpts_trimmed": excerpts_trimmed}),
    )
}

fn project_research_search(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let mut excerpts_trimmed = false;
    if compact {
        if let Some(groups) = value.get_mut("groups").and_then(|v| v.as_array_mut()) {
            excerpts_trimmed = trim_groups_excerpts(groups, 1);
        }
    }
    let conflicts2_count = value
        .get("conflicts")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    if let Some(obj) = value.as_object_mut() {
        if compact {
            let retrieval = obj.remove("retrieval_summary");
            let conflicts = obj
                .remove("conflict_metadata")
                .unwrap_or(serde_json::Value::Null);
            obj.remove("subqueries");
            obj.remove("telemetry");
            obj.remove("workflow_context");
            obj.remove("source_quality");
            obj.remove("workflow_coverage");
            obj.remove("evidence_role_summary");
            if let Some(r) = retrieval {
                obj.insert("retrieval_status".to_string(), retrieval_status_minimal(&r));
            }
            let mut indicator = conflict_indicator(&conflicts);
            if conflicts2_count > 0 {
                indicator["has_conflicts"] = serde_json::Value::Bool(true);
                let prev = indicator
                    .get("conflict_count")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                indicator["conflict_count"] =
                    serde_json::Value::from(prev + conflicts2_count as u64);
            }
            obj.insert("conflict_indicator".to_string(), indicator);
        } else if let Some(telem) = obj.get_mut("telemetry").and_then(|v| v.as_object_mut()) {
            telem.remove("routing_decision");
        }
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(
        value,
        mode,
        serde_json::json!({"projection_excerpts_trimmed": excerpts_trimmed}),
    )
}

fn project_security_search(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let mut excerpts_trimmed = false;
    if compact {
        if let Some(groups) = value.get_mut("groups").and_then(|v| v.as_array_mut()) {
            excerpts_trimmed = trim_groups_excerpts(groups, 1);
        }
    }
    if let Some(vulns) = value
        .get_mut("vulnerabilities")
        .and_then(|v| v.as_array_mut())
    {
        if compact {
            for vuln in vulns.iter_mut() {
                if let Some(obj) = vuln.as_object_mut() {
                    obj.remove("references");
                    obj.remove("details");
                }
            }
        }
    }
    if let Some(obj) = value.as_object_mut() {
        if compact {
            let routing = obj.remove("routing_decision");
            let capability = obj.remove("capability_enforcement");
            let retrieval = obj.remove("retrieval_summary");
            let conflicts = obj
                .remove("conflict_metadata")
                .unwrap_or(serde_json::Value::Null);
            obj.remove("workflow_coverage");
            obj.remove("evidence_role_summary");
            obj.remove("security_evidence_summary");
            if let Some(r) = retrieval {
                obj.insert("retrieval_status".to_string(), retrieval_status_minimal(&r));
            }
            obj.insert(
                "conflict_indicator".to_string(),
                conflict_indicator(&conflicts),
            );
            if let Some(r) = routing {
                obj.insert("routing_summary".to_string(), routing_summary(&r));
            }
            if let Some(c) = capability {
                if !c.is_null() {
                    obj.insert("capability_summary".to_string(), capability_summary(&c));
                }
            }
        } else if let Some(r) = obj.remove("routing_decision") {
            obj.insert("routing_summary".to_string(), routing_summary(&r));
        }
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(
        value,
        mode,
        serde_json::json!({"projection_excerpts_trimmed": excerpts_trimmed}),
    )
}

/// Whether a fetch item answers with structure the caller asked for.
///
/// An addressed read, a focused read, and a repository span each return a
/// window of a larger document, so the structured representation is the answer
/// rather than a duplicate of it.
fn item_asks_for_structure(item: &serde_json::Value) -> bool {
    ["focus", "focus_scope", "doc_id", "selected_span"]
        .iter()
        .any(|key| {
            item.get(*key)
                .map(|value| !value.is_null())
                .unwrap_or(false)
        })
}

/// Whether a fetch item's document carries content its text does not.
///
/// A container document keeps its parts: the text field is empty and the parts
/// are the content, so dropping the document would drop the answer.
/// Strips the body a fetch item already carries in its text.
///
/// The document's blocks and chunks restate the item's text, so keeping them
/// publishes the same content twice. The structure around them — the kind, the
/// outline, the metadata, the addressable parts — is not in the text and stays.
fn strip_duplicated_body(item: &mut serde_json::Value) {
    let Some(document) = item.get_mut("document") else {
        return;
    };
    let Some(map) = document.as_object_mut() else {
        return;
    };
    map.remove("blocks");
    map.remove("chunks");
}

fn document_carries_own_content(item: &serde_json::Value) -> bool {
    item.get("document")
        .and_then(|document| document.get("parts"))
        .and_then(serde_json::Value::as_array)
        .is_some_and(|parts| !parts.is_empty())
}

fn project_web_fetch(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let keeps_structure = item_asks_for_structure(&value);
    let content_bearing = document_carries_own_content(&value);
    if let Some(obj) = value.as_object_mut() {
        if obj
            .get("links_truncated")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
        {
            mark_links_truncated(obj, "max_links");
        }
        obj.remove("raw_text");
        obj.remove("raw_text_chars_returned");
        obj.remove("raw_text_truncated");
        obj.remove("raw_text_cap");
        obj.remove("raw_body");
        obj.remove("response_headers");
        obj.remove("fetch_transform");
        if compact {
            obj.remove("description");
            let links_requested = obj.get("links_seen").is_some_and(|value| !value.is_null());
            if links_requested {
                let links_truncated = obj
                    .get_mut("links")
                    .and_then(serde_json::Value::as_array_mut)
                    .is_some_and(|links| {
                        if links.len() > crate::fetch::extract::MAX_LINKS {
                            links.truncate(crate::fetch::extract::MAX_LINKS);
                            true
                        } else {
                            false
                        }
                    });
                if links_truncated {
                    mark_links_truncated(obj, "max_links");
                }
            } else if let Some(links) = obj.remove("links") {
                let seen = obj
                    .get("links_seen")
                    .and_then(|v| v.as_u64())
                    .unwrap_or_else(|| links.as_array().map_or(0, |links| links.len()) as u64);
                obj.insert("links_seen".to_string(), serde_json::Value::from(seen));
                obj.insert(
                    "links_omitted_in_compact".to_string(),
                    serde_json::Value::Bool(true),
                );
            }
            obj.remove("browser_profile");
            obj.remove("origin_backoff_ms");
            obj.remove("retry_after_ms");
        }
    }
    if !keeps_structure && !content_bearing {
        strip_duplicated_body(&mut value);
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(value, mode, serde_json::json!({}))
}

/// Whether a repository item answers with structure the caller asked for.
///
/// An explicit line range, a symbol, or a matched span is a window of a
/// larger file, so the structured lines are the answer rather than a copy of
/// it. A whole-file read returns the same bytes as text and as lines, so the
/// lines go and the text stays.
fn repo_item_asks_for_structure(value: &serde_json::Value) -> bool {
    if ["line_start", "line_end", "symbol", "symbol_kind"]
        .iter()
        .any(|key| value.get(*key).is_some_and(|value| !value.is_null()))
    {
        return true;
    }
    value
        .get("selected_span")
        .and_then(|span| span.get("selection_kind"))
        .and_then(serde_json::Value::as_str)
        .is_some_and(|kind| kind != "whole_file_bounded")
}

pub(crate) fn fit_web_fetch_content_to_char_budget(
    mut value: serde_json::Value,
    max_chars: usize,
) -> serde_json::Value {
    let original_links_len = value
        .get("links")
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);
    let hard_link_truncated = value
        .get("links_truncated")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let mut low = 0usize;
    let mut high = original_links_len;
    let mut best = None;
    while low <= high {
        let middle = low + (high - low) / 2;
        let mut candidate = value.clone();
        if let Some(links) = candidate
            .get_mut("links")
            .and_then(serde_json::Value::as_array_mut)
        {
            links.truncate(middle);
        }
        if web_fetch_content_chars(&candidate) <= max_chars {
            best = Some(middle);
            low = middle.saturating_add(1);
        } else if middle == 0 {
            break;
        } else {
            high = middle - 1;
        }
    }
    let retained_links = best.unwrap_or(0);
    if let Some(links) = value
        .get_mut("links")
        .and_then(serde_json::Value::as_array_mut)
    {
        links.truncate(retained_links);
    }
    let links_budget_truncated = retained_links < original_links_len;
    if let Some(object) = value.as_object_mut() {
        if links_budget_truncated {
            mark_links_truncated(object, "budget");
        } else if hard_link_truncated {
            mark_links_truncated(object, "max_links");
        }
    }
    let mut content_truncated = links_budget_truncated;
    if web_fetch_content_chars(&value) > max_chars {
        content_truncated |= truncate_web_fetch_outline(&mut value, max_chars);
    }
    if web_fetch_content_chars(&value) > max_chars {
        content_truncated |= truncate_web_fetch_text(&mut value, max_chars);
    }
    if web_fetch_content_chars(&value) > max_chars {
        if let Some(object) = value.as_object_mut() {
            content_truncated |= object.remove("links").is_some();
        }
    }
    if web_fetch_content_chars(&value) > max_chars {
        if let Some(object) = value.as_object_mut() {
            content_truncated |= object.remove("text").is_some();
        }
    }
    if web_fetch_content_chars(&value) > max_chars {
        if let Some(document) = value
            .get_mut("document")
            .and_then(serde_json::Value::as_object_mut)
        {
            content_truncated |= document.remove("outline").is_some();
        }
    }
    if content_truncated {
        if let Some(object) = value.as_object_mut() {
            object.insert("truncated".into(), serde_json::Value::Bool(true));
        }
    }
    value
}

fn mark_links_truncated(object: &mut serde_json::Map<String, serde_json::Value>, reason: &str) {
    object.insert("links_truncated".into(), serde_json::Value::Bool(true));
    let existing_budget_reason = object
        .get("links_truncated_reason")
        .and_then(serde_json::Value::as_str)
        == Some("budget");
    if reason == "budget" || !existing_budget_reason {
        object.insert(
            "links_truncated_reason".into(),
            serde_json::Value::String(reason.into()),
        );
    }
}

fn web_fetch_content_chars(value: &serde_json::Value) -> usize {
    let mut content = serde_json::Map::new();
    if let Some(text) = value.get("text") {
        content.insert("text".into(), text.clone());
    }
    if let Some(outline) = value.pointer("/document/outline") {
        content.insert("document".into(), serde_json::json!({"outline": outline}));
    }
    if let Some(links) = value.get("links") {
        content.insert("links".into(), links.clone());
    }
    if content.is_empty() {
        return 0;
    }
    serde_json::to_string(&serde_json::Value::Object(content))
        .map(|serialized| serialized.chars().count())
        .unwrap_or(usize::MAX)
}

fn truncate_web_fetch_outline(value: &mut serde_json::Value, max_chars: usize) -> bool {
    let mut truncated = false;
    while web_fetch_content_chars(value) > max_chars {
        let has_entries = value
            .pointer("/document/outline")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|outline| !outline.is_empty());
        let Some(document) = value
            .get_mut("document")
            .and_then(serde_json::Value::as_object_mut)
        else {
            break;
        };
        if has_entries {
            if let Some(outline) = document
                .get_mut("outline")
                .and_then(serde_json::Value::as_array_mut)
            {
                outline.pop();
                truncated = true;
                continue;
            }
        }
        if document.remove("outline").is_none() {
            break;
        }
        truncated = true;
    }
    truncated
}

fn web_fetch_text_segments(text: &str) -> Option<(&str, &str, &str)> {
    if !text.starts_with("<<<EXTERNAL_UNTRUSTED field=") {
        return None;
    }
    let header_end = text.find(">>>\n")?.saturating_add(4);
    let remainder = &text[header_end..];
    let suffix = "\n<<<END>>>";
    let body = remainder.strip_suffix(suffix)?;
    Some((&text[..header_end], body, &remainder[body.len()..]))
}

fn web_fetch_text_chars(text: &str) -> usize {
    web_fetch_text_segments(text)
        .map(|(_, body, _)| body.chars().count())
        .unwrap_or_else(|| text.chars().count())
}

fn clip_web_fetch_text(text: &str, limit: usize) -> String {
    if let Some((prefix, body, suffix)) = web_fetch_text_segments(text) {
        let end = body
            .char_indices()
            .nth(limit)
            .map_or(body.len(), |(index, _)| index);
        return format!("{prefix}{}{suffix}", &body[..end]);
    }
    let end = text
        .char_indices()
        .nth(limit)
        .map_or(text.len(), |(index, _)| index);
    text[..end].to_string()
}

fn truncate_web_fetch_text(value: &mut serde_json::Value, max_chars: usize) -> bool {
    let Some(original) = value
        .get("text")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
    else {
        return false;
    };
    let max_text_chars = web_fetch_text_chars(&original);
    let mut low = 0usize;
    let mut high = max_text_chars;
    let mut best = None;
    while low <= high {
        let middle = low + (high - low) / 2;
        let candidate_text = clip_web_fetch_text(&original, middle);
        let mut candidate = value.clone();
        candidate["text"] = serde_json::Value::String(candidate_text.clone());
        if web_fetch_content_chars(&candidate) <= max_chars {
            best = Some((middle, candidate_text));
            low = middle.saturating_add(1);
        } else if middle == 0 {
            break;
        } else {
            high = middle - 1;
        }
    }
    let text_fitted = best.is_some();
    let (retained_chars, shortened) = match best {
        Some((retained_chars, shortened)) => (retained_chars, shortened),
        None => (0, String::new()),
    };
    if let Some(object) = value.as_object_mut() {
        if text_fitted {
            object.insert("text".into(), serde_json::Value::String(shortened));
        } else {
            object.remove("text");
        }
        if let Some(document) = object
            .get_mut("document")
            .and_then(serde_json::Value::as_object_mut)
        {
            if document.contains_key("text_chars_returned") {
                document.insert("text_chars_returned".into(), retained_chars.into());
            }
            document.insert("text_truncated".into(), serde_json::Value::Bool(true));
        }
        if let Some(markers) = object
            .get_mut("trust_markers")
            .and_then(serde_json::Value::as_object_mut)
        {
            markers.insert("text_sanitized".into(), serde_json::Value::Bool(true));
            markers.insert("text_truncated".into(), serde_json::Value::Bool(true));
        }
    }
    true
}

fn project_repo_fetch(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let keeps_structure = repo_item_asks_for_structure(&value);
    if let Some(obj) = value.as_object_mut() {
        if compact {
            obj.remove("code_context");
            obj.remove("fetched_url");
            obj.remove("raw_url");
        }
        if !keeps_structure {
            obj.remove("lines");
        }
    }
    if !keeps_structure {
        strip_duplicated_body(&mut value);
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(value, mode, serde_json::json!({}))
}

fn project_repo_map(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let mut entries_truncated = false;
    if compact {
        if let Some(obj) = value.as_object_mut() {
            for key in ["entries", "root_entries"] {
                if let Some(arr) = obj.get_mut(key).and_then(|v| v.as_array_mut()) {
                    if arr.len() > 50 {
                        arr.truncate(50);
                        entries_truncated = true;
                    }
                }
            }
            obj.remove("telemetry");
            for key in [
                "language_distribution",
                "test_relationships",
                "build_configs",
            ] {
                obj.remove(key);
            }
        }
    } else if let Some(obj) = value.as_object_mut() {
        obj.remove("telemetry");
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(
        value,
        mode,
        serde_json::json!({"projection_entries_truncated": entries_truncated}),
    )
}

fn project_batch_fetch(mut value: serde_json::Value, compact: bool) -> serde_json::Value {
    let detail = if compact {
        ResponseDetail::Compact
    } else {
        ResponseDetail::Standard
    };
    if let Some(results) = value.get_mut("results").and_then(|v| v.as_array_mut()) {
        for result in results.iter_mut() {
            let item_type = match result.get("item_type").and_then(|value| value.as_str()) {
                Some("repo") => crate::core::batch_fetch::BatchFetchItemType::Repo,
                Some("site") => crate::core::batch_fetch::BatchFetchItemType::Site,
                _ => crate::core::batch_fetch::BatchFetchItemType::Web,
            };
            if let Some(payload) = result.get_mut("response") {
                if !payload.is_null() {
                    let taken = payload.take();
                    *payload = project_batch_fetch_item_response(
                        taken,
                        item_type,
                        detail,
                        DEFAULT_BRIEF_MAX_CHARS,
                    );
                }
            }
        }
    }
    let mode = if compact { "compact" } else { "standard" };
    stamp_detail(value, mode, serde_json::json!({}))
}

pub(crate) fn project_batch_fetch_item_response(
    value: serde_json::Value,
    item_type: crate::core::batch_fetch::BatchFetchItemType,
    detail: ResponseDetail,
    brief_max_chars: usize,
) -> serde_json::Value {
    if detail == ResponseDetail::Diagnostic
        || item_type == crate::core::batch_fetch::BatchFetchItemType::Site
    {
        return value;
    }
    let compact = matches!(detail, ResponseDetail::Compact | ResponseDetail::Brief);
    let mut projected = if item_type == crate::core::batch_fetch::BatchFetchItemType::Repo {
        project_repo_fetch(value, compact)
    } else {
        project_web_fetch(value, compact)
    };
    if detail == ResponseDetail::Brief {
        reduce_brief_fields(&mut projected);
        clip_brief_strings(&mut projected, brief_max_chars);
    }
    projected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_defaults_to_diagnostic() {
        assert_eq!(ResponseDetail::from_opt(None), ResponseDetail::Diagnostic);
    }

    #[test]
    fn parse_accepts_all_modes_case_insensitive() {
        assert_eq!(
            ResponseDetail::parse_raw(Some("compact")).unwrap(),
            Some(ResponseDetail::Compact)
        );
        assert_eq!(
            ResponseDetail::parse_raw(Some("STANDARD")).unwrap(),
            Some(ResponseDetail::Standard)
        );
        assert_eq!(ResponseDetail::parse_raw(None).unwrap(), None);
        assert!(ResponseDetail::parse_raw(Some("verbose")).is_err());
    }

    #[test]
    fn diagnostic_is_passthrough() {
        let v = serde_json::json!({"query": "x", "routing_decision": {"a": 1}});
        let out = project("web_search", v.clone(), ResponseDetail::Diagnostic);
        assert_eq!(out, v);
    }

    #[test]
    fn fetch_proxy_route_survives_compact_and_brief_projection() {
        let route = serde_json::json!({
            "kind": "proxy",
            "scheme": "http",
        });
        let response = serde_json::json!({"url": "https://example.com/", "route": route});
        for detail in [
            ResponseDetail::Standard,
            ResponseDetail::Compact,
            ResponseDetail::Brief,
        ] {
            let projected = project("web_fetch", response.clone(), detail);
            assert_eq!(projected["route"]["kind"], "proxy");
            assert_eq!(projected["route"]["scheme"], "http");

            let batch = serde_json::json!({
                "results": [{"item_type": "web", "response": response.clone()}]
            });
            let projected = project("fetch", batch, detail);
            assert_eq!(
                projected["results"][0]["response"]["route"]["kind"],
                "proxy"
            );
            assert_eq!(
                projected["results"][0]["response"]["route"]["scheme"],
                "http"
            );
        }
    }
}

#[cfg(test)]
mod next_action_projection_tests {
    use super::*;

    fn repo_map_payload() -> serde_json::Value {
        serde_json::json!({
            "owner": "test-owner",
            "repo": "test-repo",
            "next_actions": [{
                "tool": "fetch",
                "reason_code": "fetch_important_file",
                "priority": 1,
                "input_template": {"items": {"type": "repo", "owner": "test-owner", "repo": "test-repo", "path": "README.md"}},
                "source_ids": []
            }],
            "suggested_fetches": [{"url": "https://example.test/README.md", "reason": "README"}]
        })
    }

    #[test]
    fn repo_map_keeps_both_pointer_shapes_in_economy_projections() {
        for detail in [ResponseDetail::Compact, ResponseDetail::Brief] {
            let out = project("repo_map", repo_map_payload(), detail);
            assert!(
                out["next_actions"].is_array(),
                "next_actions must survive the economy projection: {out}"
            );
            assert!(
                out["suggested_fetches"].is_array(),
                "suggested_fetches stays available: {out}"
            );
        }
    }
}

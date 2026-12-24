pub(super) type WarningIdentity = (String, Vec<String>, Vec<String>, Vec<String>, String);

pub(super) fn warning_identity(warning: &serde_json::Value) -> Option<WarningIdentity> {
    match warning {
        serde_json::Value::String(text) => {
            let (code, message) = text
                .split_once(": ")
                .filter(|(code, _)| {
                    let code = code.trim();
                    !code.is_empty()
                        && code
                            .chars()
                            .all(|character| character.is_ascii_alphanumeric() || character == '_')
                })
                .map(|(code, message)| (code.trim().to_ascii_lowercase(), message.to_string()))
                .unwrap_or_else(|| ("fetch_warning".to_string(), text.clone()));
            Some((code, Vec::new(), Vec::new(), Vec::new(), message))
        }
        serde_json::Value::Object(object) => {
            let code = object
                .get("code")
                .and_then(serde_json::Value::as_str)
                .map(|code| code.trim().to_ascii_lowercase())
                .unwrap_or_default();
            let message = object.get("message")?.as_str()?.to_string();
            let mut provider_ids: Vec<String> = object
                .get("provider_ids")
                .and_then(serde_json::Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(|provider| provider.trim().to_ascii_lowercase())
                        .filter(|provider| !provider.is_empty())
                        .collect()
                })
                .unwrap_or_else(|| {
                    object
                        .get("provider_id")
                        .and_then(serde_json::Value::as_str)
                        .map(|provider| provider.trim().to_ascii_lowercase())
                        .filter(|provider| !provider.is_empty())
                        .map(|provider| vec![provider])
                        .unwrap_or_default()
                });
            provider_ids.sort();
            provider_ids.dedup();
            let result_ids = entity_ids(object, "result_ids", "result_id");
            let source_ids = entity_ids(object, "source_ids", "source_id");
            Some((code, provider_ids, result_ids, source_ids, message))
        }
        _ => None,
    }
}

fn entity_ids(
    object: &serde_json::Map<String, serde_json::Value>,
    plural: &str,
    singular: &str,
) -> Vec<String> {
    let mut ids: Vec<String> = object
        .get(plural)
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_else(|| {
            object
                .get(singular)
                .and_then(serde_json::Value::as_str)
                .filter(|value| !value.is_empty())
                .map(|value| vec![value.to_string()])
                .unwrap_or_default()
        });
    ids.sort();
    ids.dedup();
    ids
}

pub(super) fn deduplicate_warning_array(value: &mut serde_json::Value, count_duplicates: bool) {
    let Some(warnings) = value.as_array_mut() else {
        return;
    };
    let mut deduplicated: Vec<serde_json::Value> = Vec::with_capacity(warnings.len());
    let mut identities: Vec<(WarningIdentity, usize)> = Vec::with_capacity(warnings.len());
    for warning in std::mem::take(warnings) {
        let Some(identity) = warning_identity(&warning) else {
            deduplicated.push(warning);
            continue;
        };
        if let Some(index) = identities
            .iter()
            .find(|(existing, _)| existing == &identity)
            .map(|(_, index)| *index)
        {
            if count_duplicates && warning.is_object() {
                let previous_count = deduplicated[index]
                    .get("count")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(1)
                    .max(1);
                let incoming_count = warning
                    .get("count")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(1)
                    .max(1);
                if let Some(object) = deduplicated[index].as_object_mut() {
                    object.insert(
                        "count".to_string(),
                        previous_count.saturating_add(incoming_count).into(),
                    );
                }
            }
        } else {
            identities.push((identity, deduplicated.len()));
            deduplicated.push(warning);
        }
    }
    *warnings = deduplicated;
}

pub(super) fn deduplicate_warning_views(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(warnings) = object.get_mut("warnings") {
                deduplicate_warning_array(warnings, false);
            }
            if let Some(warnings) = object.get_mut("structured_warnings") {
                deduplicate_warning_array(warnings, true);
            }
            for child in object.values_mut() {
                deduplicate_warning_views(child);
            }
        }
        serde_json::Value::Array(values) => {
            for child in values {
                deduplicate_warning_views(child);
            }
        }
        _ => {}
    }
}

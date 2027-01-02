use super::brief_serialized_chars;

fn brief_warning_shape_is_object(tool: &str) -> bool {
    matches!(
        tool,
        "web_search" | "repo_search" | "research_search" | "security_search" | "repo_map"
    )
}

fn brief_warning_view(tool: &str, message: &str) -> serde_json::Value {
    if brief_warning_shape_is_object(tool) {
        serde_json::json!({"provider_id": "_system", "message": message})
    } else {
        serde_json::Value::String(message.to_string())
    }
}

fn brief_warning_typed(message: &str) -> Option<serde_json::Value> {
    let warning = crate::core::warning::AgentWarning::new(
        crate::core::warning::WarningCode::FetchContentTruncated,
        message.to_string(),
    );
    serde_json::to_value(&warning).ok()
}

fn ensure_brief_array(
    object: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<bool> {
    match object.get(key) {
        Some(serde_json::Value::Array(_)) => Some(false),
        Some(_) => None,
        None => {
            object.insert(key.to_string(), serde_json::Value::Array(Vec::new()));
            Some(true)
        }
    }
}

fn brief_array_push(
    object: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
    value: serde_json::Value,
) -> bool {
    object
        .get_mut(key)
        .and_then(serde_json::Value::as_array_mut)
        .map(|array| {
            array.push(value);
            true
        })
        .unwrap_or(false)
}

fn brief_array_pop(
    object: &mut serde_json::Map<String, serde_json::Value>,
    key: &str,
    created: bool,
) {
    let now_empty = object
        .get_mut(key)
        .and_then(serde_json::Value::as_array_mut)
        .map(|array| {
            array.pop();
            array.is_empty()
        })
        .unwrap_or(false);
    if created && now_empty {
        object.remove(key);
    }
}

pub(super) fn try_push_brief_warning_pair(
    value: &mut serde_json::Value,
    tool: &str,
    message: &str,
    max_chars: usize,
) -> bool {
    let Some(entry) = brief_warning_typed(message) else {
        return false;
    };
    let view = brief_warning_view(tool, message);
    let Some(object) = value.as_object_mut() else {
        return false;
    };
    let Some(warnings_created) = ensure_brief_array(object, "warnings") else {
        return false;
    };
    let Some(structured_created) = ensure_brief_array(object, "structured_warnings") else {
        brief_array_pop(object, "warnings", warnings_created);
        return false;
    };
    if !brief_array_push(object, "warnings", view)
        || !brief_array_push(object, "structured_warnings", entry)
    {
        brief_array_pop(object, "structured_warnings", structured_created);
        brief_array_pop(object, "warnings", warnings_created);
        return false;
    }
    if brief_serialized_chars(value) <= max_chars {
        return true;
    }
    if let Some(object) = value.as_object_mut() {
        brief_array_pop(object, "structured_warnings", structured_created);
        brief_array_pop(object, "warnings", warnings_created);
    }
    false
}

pub(super) fn push_brief_warning(
    value: &mut serde_json::Value,
    tool: &str,
    message: String,
    max_chars: usize,
) {
    let view = brief_warning_view(tool, &message);
    let Some(object) = value.as_object_mut() else {
        return;
    };
    let Some(warnings_created) = ensure_brief_array(object, "warnings") else {
        return;
    };
    if !brief_array_push(object, "warnings", view) {
        if warnings_created {
            object.remove("warnings");
        }
        return;
    }
    if brief_serialized_chars(value) > max_chars {
        if let Some(object) = value.as_object_mut() {
            brief_array_pop(object, "warnings", warnings_created);
        }
        return;
    }
    let Some(entry) = brief_warning_typed(&message) else {
        return;
    };
    let Some(object) = value.as_object_mut() else {
        return;
    };
    let Some(structured_created) = ensure_brief_array(object, "structured_warnings") else {
        return;
    };
    if !brief_array_push(object, "structured_warnings", entry) {
        if structured_created {
            object.remove("structured_warnings");
        }
        return;
    }
    if brief_serialized_chars(value) > max_chars {
        if let Some(object) = value.as_object_mut() {
            brief_array_pop(object, "structured_warnings", structured_created);
        }
    }
}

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
    let Some(warnings) = object
        .get_mut("warnings")
        .and_then(serde_json::Value::as_array_mut)
    else {
        return false;
    };
    warnings.push(view);
    let typed_pushed = object
        .get_mut("structured_warnings")
        .and_then(serde_json::Value::as_array_mut)
        .map(|structured| {
            structured.push(entry);
            true
        })
        .unwrap_or(false);
    if typed_pushed && brief_serialized_chars(value) <= max_chars {
        return true;
    }
    if let Some(object) = value.as_object_mut() {
        if typed_pushed {
            if let Some(structured) = object
                .get_mut("structured_warnings")
                .and_then(serde_json::Value::as_array_mut)
            {
                structured.pop();
            }
        }
        if let Some(warnings) = object
            .get_mut("warnings")
            .and_then(serde_json::Value::as_array_mut)
        {
            warnings.pop();
        }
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
        warnings.push(view);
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
    let Some(entry) = brief_warning_typed(&message) else {
        return;
    };
    if let Some(structured_warnings) = value
        .get_mut("structured_warnings")
        .and_then(serde_json::Value::as_array_mut)
    {
        structured_warnings.push(entry);
        if brief_serialized_chars(value) > max_chars {
            if let Some(structured_warnings) = value
                .get_mut("structured_warnings")
                .and_then(serde_json::Value::as_array_mut)
            {
                structured_warnings.pop();
            }
        }
    }
}

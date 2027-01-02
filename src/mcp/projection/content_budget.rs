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

pub(super) fn mark_links_truncated(
    object: &mut serde_json::Map<String, serde_json::Value>,
    reason: &str,
) {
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

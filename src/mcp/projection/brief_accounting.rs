use serde_json::Value;

use super::{
    brief_fields, brief_record_is_failure, recompute_brief_fetch_chars, BRIEF_NOTICE_RESERVE,
    MIN_BRIEF_TEXT_CHARS,
};

pub(super) fn reduce_brief_fields(value: &mut Value) {
    match value {
        Value::Object(object) => {
            object.retain(|key, _| brief_fields::FIELDS.contains(&key.as_str()));
            for (key, child) in object.iter_mut() {
                if brief_fields::PASSTHROUGH.contains(&key.as_str()) {
                    continue;
                }
                if key == "document" {
                    reduce_brief_document(child);
                    continue;
                }
                reduce_brief_fields(child);
            }
        }
        Value::Array(values) => {
            for child in values {
                reduce_brief_fields(child);
            }
        }
        _ => {}
    }
}

fn reduce_brief_document(value: &mut Value) {
    let Value::Object(document) = value else {
        reduce_brief_fields(value);
        return;
    };
    document.remove("blocks");
    document.remove("chunks");
    document.retain(|key, _| key == "metadata" || brief_fields::FIELDS.contains(&key.as_str()));
    for (key, child) in document.iter_mut() {
        if key == "declared_dates" {
            continue;
        }
        if key == "parts" {
            reduce_brief_document_parts(child);
            continue;
        }
        reduce_brief_fields(child);
    }
}

fn reduce_brief_document_parts(value: &mut Value) {
    let Some(parts) = value.as_array_mut() else {
        reduce_brief_fields(value);
        return;
    };
    for part in parts {
        let Some(object) = part.as_object_mut() else {
            reduce_brief_fields(part);
            continue;
        };
        object.retain(|key, _| key == "index" || brief_fields::FIELDS.contains(&key.as_str()));
        for child in object.values_mut() {
            reduce_brief_fields(child);
        }
    }
}

pub(super) fn clip_brief_strings(value: &mut Value, max_chars: usize) -> bool {
    clip_brief_strings_at(value, max_chars, true)
}

fn clip_brief_strings_at(value: &mut Value, max_chars: usize, root: bool) -> bool {
    let mut changed = false;
    match value {
        Value::Object(object) => {
            let mut string_warning_pairs: Vec<(String, String)> = Vec::new();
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
                                    let original = text.to_string();
                                    let (reduced, truncated) =
                                        clip_warning_text(text, warning_limit);
                                    *warning = Value::String(reduced.clone());
                                    changed |= truncated;
                                    if root {
                                        string_warning_pairs.push((original, reduced));
                                    }
                                }
                            }
                        }
                    }
                }
                if matches!(key.as_str(), "snippet" | "text" | "message" | "error") {
                    if let Some(text) = child.as_str() {
                        if text.chars().count() > max_chars {
                            *child = Value::String(clip_framed_text(text, max_chars));
                            changed = true;
                        }
                    }
                }
                changed |= clip_brief_strings_at(child, max_chars, false);
            }
            if root && !string_warning_pairs.is_empty() {
                if let Some(structured) = object
                    .get_mut("structured_warnings")
                    .and_then(Value::as_array_mut)
                {
                    for (original, reduced) in string_warning_pairs {
                        for entry in structured.iter_mut() {
                            let Some(entry) = entry.as_object_mut() else {
                                continue;
                            };
                            let matches = entry.get("message").and_then(Value::as_str).is_some_and(
                                |message| {
                                    message == original
                                        || message == reduced
                                        || (original.starts_with(message)
                                            && message.starts_with(&reduced))
                                },
                            );
                            if matches {
                                entry.insert("message".into(), Value::String(reduced.clone()));
                            }
                        }
                    }
                }
            }
            changed
        }
        Value::Array(values) => {
            for child in values {
                changed |= clip_brief_strings_at(child, max_chars, false);
            }
            changed
        }
        _ => false,
    }
}

fn warning_code_prefix(text: &str) -> Option<&str> {
    let end = text
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '-'))
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    if end == 0 || !text.get(end..).is_some_and(|rest| rest.starts_with(": ")) {
        return None;
    }
    text.get(..end)
}

fn clip_warning_text(text: &str, max_chars: usize) -> (String, bool) {
    if let Some(code) = warning_code_prefix(text) {
        if code.chars().count() <= max_chars {
            return (code.to_string(), false);
        }
        return (code.chars().take(max_chars).collect(), true);
    }
    if text.chars().count() <= max_chars {
        return (text.to_string(), false);
    }
    (text.chars().take(max_chars).collect(), true)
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
            let header = text.get(..header_end).unwrap_or(text);
            let body_end = text.rfind(end).unwrap_or(text.len());
            let body = text
                .get(header_end..body_end)
                .unwrap_or_default()
                .trim_matches('\n');
            let body_chars = max_chars.saturating_sub(header.chars().count() + end.len() + 2);
            let clipped: String = body.chars().take(body_chars).collect();
            return format!("{header}\n{clipped}\n{end}");
        }
    }
    let clipped: String = text.chars().take(max_chars).collect();
    clipped
}

pub(super) struct BriefBudgetState<'a> {
    pub(super) tool: &'a str,
    pub(super) primary_key: Option<&'a str>,
    pub(super) inherited_omitted: usize,
    pub(super) original_count: usize,
}

impl BriefBudgetState<'_> {
    pub(super) fn refresh(&self, projected: &mut Value, omitted: usize, clipped: bool) {
        if matches!(self.tool, "fetch" | "batch_fetch") {
            recompute_brief_fetch_chars(projected);
        }
        let retained_count = self
            .primary_key
            .and_then(|key| projected.get(key))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        if let Some(object) = projected.as_object_mut() {
            object.insert("returned_count".into(), retained_count.into());
            object.insert(
                "omitted_count".into(),
                (self.inherited_omitted
                    + omitted.max(self.original_count.saturating_sub(retained_count)))
                .into(),
            );
            object.insert(
                "output_truncated".into(),
                Value::Bool(clipped || omitted > 0),
            );
        }
    }

    pub(super) fn removal_target(&self, max_chars: usize) -> usize {
        if max_chars > BRIEF_NOTICE_RESERVE.saturating_add(MIN_BRIEF_TEXT_CHARS) {
            max_chars.saturating_sub(BRIEF_NOTICE_RESERVE)
        } else {
            max_chars
        }
    }

    pub(super) fn remove_primary_record(&self, projected: &mut Value) -> Option<String> {
        let key = self.primary_key?;
        let values = projected.get_mut(key)?.as_array_mut()?;
        let index = values
            .iter()
            .rposition(|item| !brief_record_is_failure(item))?;
        let label = brief_record_label(&values[index], index);
        values.remove(index);
        Some(label)
    }

    pub(super) fn trim_outline_tail(&self, projected: &mut Value) -> bool {
        for key in ["results", "groups", "vulnerabilities", "entries", "items"] {
            let Some(records) = projected.get_mut(key).and_then(Value::as_array_mut) else {
                continue;
            };
            for record in records.iter_mut().rev() {
                let Some(object) = record.as_object_mut() else {
                    continue;
                };
                if pop_object_outline(object) {
                    return true;
                }
            }
        }
        false
    }
}

fn pop_object_outline(object: &mut serde_json::Map<String, Value>) -> bool {
    if let Some(response) = object.get_mut("response").and_then(Value::as_object_mut) {
        if let Some(document) = response.get_mut("document").and_then(Value::as_object_mut) {
            if document
                .get_mut("outline")
                .and_then(Value::as_array_mut)
                .and_then(|outline| outline.pop())
                .is_some()
            {
                return true;
            }
        }
    }
    if let Some(document) = object.get_mut("document").and_then(Value::as_object_mut) {
        if document
            .get_mut("outline")
            .and_then(Value::as_array_mut)
            .and_then(|outline| outline.pop())
            .is_some()
        {
            return true;
        }
    }
    false
}

fn brief_record_label(value: &Value, index: usize) -> String {
    value
        .get("label")
        .and_then(Value::as_str)
        .or_else(|| value.get("url").and_then(Value::as_str))
        .or_else(|| value.get("title").and_then(Value::as_str))
        .map(str::to_string)
        .unwrap_or_else(|| format!("item {index}"))
}

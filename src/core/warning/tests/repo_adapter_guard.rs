use super::REPO_ADAPTER_NON_PREFIX_MESSAGES;

pub(super) struct RepoAdapterWarningCall {
    pub(super) line: usize,
    pub(super) provider: String,
    pub(super) templates: Vec<String>,
}

fn repo_adapter_line_number(source: &str, byte_index: usize) -> usize {
    source[..byte_index]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

fn repo_adapter_is_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn repo_adapter_is_identifier(text: &str) -> bool {
    repo_adapter_ident_end(text, 0) == Some(text.len())
}

fn repo_adapter_ident_end(text: &str, start: usize) -> Option<usize> {
    let first = text.get(start..)?.chars().next()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    let mut end = start + first.len_utf8();
    while let Some(ch) = text.get(end..)?.chars().next() {
        if !repo_adapter_is_ident_char(ch) {
            break;
        }
        end += ch.len_utf8();
    }
    Some(end)
}

fn repo_adapter_keyword(text: &str, keyword: &str) -> bool {
    text.strip_prefix(keyword).is_some_and(|rest| {
        rest.chars()
            .next()
            .is_none_or(|ch| !repo_adapter_is_ident_char(ch))
    })
}

fn repo_adapter_skip_block_comment(source: &str, start: usize, line: usize) -> usize {
    let mut cursor = start + 2;
    let mut depth = 1usize;
    while cursor < source.len() {
        let rest = &source[cursor..];
        if rest.starts_with("/*") {
            depth += 1;
            cursor += 2;
        } else if rest.starts_with("*/") {
            depth -= 1;
            cursor += 2;
            if depth == 0 {
                return cursor;
            }
        } else {
            let ch = rest.chars().next().expect("comment character exists");
            cursor += ch.len_utf8();
        }
    }
    panic!("unterminated block comment near src/meta/adapter/repo.rs:{line}");
}

fn repo_adapter_skip_string(source: &str, start: usize, line: usize) -> usize {
    let mut cursor = start + 1;
    let mut escaped = false;
    while cursor < source.len() {
        let ch = source[cursor..]
            .chars()
            .next()
            .expect("string character exists");
        if escaped {
            escaped = false;
            cursor += ch.len_utf8();
            continue;
        }
        if ch == '\\' {
            escaped = true;
            cursor += 1;
            continue;
        }
        if ch == '"' {
            return cursor + 1;
        }
        cursor += ch.len_utf8();
    }
    panic!("unterminated string literal near src/meta/adapter/repo.rs:{line}");
}

fn repo_adapter_raw_string_end(source: &str, start: usize) -> Option<usize> {
    let rest = source.get(start..)?;
    let bytes = rest.as_bytes();
    if bytes.first() != Some(&b'r') {
        return None;
    }
    let mut hashes = 0usize;
    let mut quote = 1usize;
    while bytes.get(quote) == Some(&b'#') {
        hashes += 1;
        quote += 1;
    }
    if bytes.get(quote) != Some(&b'"') {
        return None;
    }
    let content_start = start + quote + 1;
    let closing = format!("\"{}", "#".repeat(hashes));
    match source.get(content_start..)?.find(&closing) {
        Some(offset) => Some(content_start + offset + closing.len()),
        None => panic!("unterminated raw string literal in src/meta/adapter/repo.rs"),
    }
}

fn repo_adapter_skip_char_or_lifetime(source: &str, start: usize, line: usize) -> usize {
    let rest = &source[start + 1..];
    let first = rest.chars().next().unwrap_or_else(|| {
        panic!("unterminated character literal near src/meta/adapter/repo.rs:{line}")
    });
    if first == '\\' {
        let mut escaped = false;
        for (offset, ch) in rest.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == '\'' {
                return start + 1 + offset + ch.len_utf8();
            }
        }
        panic!("unterminated character literal near src/meta/adapter/repo.rs:{line}");
    }
    let first_len = first.len_utf8();
    if rest[first_len..].starts_with('\'') {
        return start + 1 + first_len + 1;
    }
    let mut end = start + 1 + first_len;
    for (offset, ch) in rest[first_len..].char_indices() {
        if repo_adapter_is_ident_char(ch) {
            end = start + 1 + first_len + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    end
}

fn repo_adapter_skip_literal_or_comment(source: &str, index: usize, line: usize) -> Option<usize> {
    let rest = source.get(index..)?;
    if rest.starts_with("//") {
        return Some(
            rest.find('\n')
                .map_or(source.len(), |offset| index + offset + 1),
        );
    }
    if rest.starts_with("/*") {
        return Some(repo_adapter_skip_block_comment(source, index, line));
    }
    let ch = rest.chars().next()?;
    if ch == 'r' {
        if let Some(end) = repo_adapter_raw_string_end(source, index) {
            return Some(end);
        }
    }
    if ch == '"' {
        return Some(repo_adapter_skip_string(source, index, line));
    }
    if ch == '\'' {
        return Some(repo_adapter_skip_char_or_lifetime(source, index, line));
    }
    None
}

fn repo_adapter_skip_trivia(source: &str, mut index: usize) -> usize {
    loop {
        let Some(rest) = source.get(index..) else {
            return index;
        };
        let Some(ch) = rest.chars().next() else {
            return index;
        };
        if ch.is_whitespace() {
            index += ch.len_utf8();
            continue;
        }
        if rest.starts_with("//") {
            index = rest
                .find('\n')
                .map_or(source.len(), |offset| index + offset + 1);
            continue;
        }
        if rest.starts_with("/*") {
            index = repo_adapter_skip_block_comment(source, index, 0);
            continue;
        }
        return index;
    }
}

fn repo_adapter_find_matching_delimiter(
    source: &str,
    open: usize,
    open_ch: char,
    close_ch: char,
    line: usize,
) -> usize {
    let mut depth = 0usize;
    let mut index = open;
    while index < source.len() {
        if let Some(next) = repo_adapter_skip_literal_or_comment(source, index, line) {
            index = next;
            continue;
        }
        let ch = source[index..]
            .chars()
            .next()
            .expect("delimiter character exists");
        if ch == open_ch {
            depth += 1;
        } else if ch == close_ch {
            depth -= 1;
            if depth == 0 {
                return index;
            }
        }
        index += ch.len_utf8();
    }
    panic!("unclosed {open_ch:?} near src/meta/adapter/repo.rs:{line}");
}

fn repo_adapter_find_char_outside(source: &str, start: usize, needle: char, line: usize) -> usize {
    let mut index = start;
    while index < source.len() {
        if let Some(next) = repo_adapter_skip_literal_or_comment(source, index, line) {
            index = next;
            continue;
        }
        let ch = source[index..]
            .chars()
            .next()
            .expect("source character exists");
        if ch == needle {
            return index;
        }
        index += ch.len_utf8();
    }
    panic!("missing {needle:?} near src/meta/adapter/repo.rs:{line}");
}

fn repo_adapter_split_args(inner: &str, line: usize) -> Vec<String> {
    let mut args = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    let mut parentheses = 0usize;
    let mut brackets = 0usize;
    let mut braces = 0usize;
    while index < inner.len() {
        if let Some(next) = repo_adapter_skip_literal_or_comment(inner, index, line) {
            index = next;
            continue;
        }
        let ch = inner[index..]
            .chars()
            .next()
            .expect("argument character exists");
        match ch {
            '(' => parentheses += 1,
            ')' => {
                assert!(
                    parentheses > 0,
                    "unbalanced ')' in SearchWarning::new arguments near src/meta/adapter/repo.rs:{line}"
                );
                parentheses -= 1;
            }
            '[' => brackets += 1,
            ']' => {
                assert!(
                    brackets > 0,
                    "unbalanced ']' in SearchWarning::new arguments near src/meta/adapter/repo.rs:{line}"
                );
                brackets -= 1;
            }
            '{' => braces += 1,
            '}' => {
                assert!(
                    braces > 0,
                    "unbalanced '}}' in SearchWarning::new arguments near src/meta/adapter/repo.rs:{line}"
                );
                braces -= 1;
            }
            ',' if parentheses == 0 && brackets == 0 && braces == 0 => {
                let argument = inner[start..index].trim();
                assert!(
                    !argument.is_empty(),
                    "empty SearchWarning::new argument near src/meta/adapter/repo.rs:{line}"
                );
                args.push(argument.to_string());
                start = index + 1;
            }
            _ => {}
        }
        index += ch.len_utf8();
    }
    assert!(
        parentheses == 0 && brackets == 0 && braces == 0,
        "unbalanced delimiter in SearchWarning::new arguments near src/meta/adapter/repo.rs:{line}"
    );
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        args.push(tail.to_string());
    }
    args
}

fn repo_adapter_decode_string_literal(text: &str, start: usize, line: usize) -> (String, usize) {
    assert!(
        text.get(start..).is_some_and(|rest| rest.starts_with('"')),
        "expected string literal near src/meta/adapter/repo.rs:{line}"
    );
    let mut decoded = String::new();
    let mut index = start + 1;
    while index < text.len() {
        let ch = text[index..]
            .chars()
            .next()
            .expect("string character exists");
        if ch == '"' {
            return (decoded, index + 1);
        }
        if ch == '\\' {
            let escape_index = index + 1;
            let escape = text[escape_index..].chars().next().unwrap_or_else(|| {
                panic!("unterminated escape near src/meta/adapter/repo.rs:{line}")
            });
            index = escape_index + escape.len_utf8();
            match escape {
                'n' => decoded.push('\n'),
                'r' => decoded.push('\r'),
                't' => decoded.push('\t'),
                '0' => decoded.push('\0'),
                '\\' => decoded.push('\\'),
                '"' => decoded.push('"'),
                '\'' => decoded.push('\''),
                '\n' => {
                    while index < text.len() {
                        let whitespace = text[index..].chars().next().expect("whitespace exists");
                        if whitespace.is_whitespace() {
                            index += whitespace.len_utf8();
                        } else {
                            break;
                        }
                    }
                }
                'u' => {
                    let rest = &text[index..];
                    assert!(
                        rest.starts_with('{'),
                        "malformed unicode escape near src/meta/adapter/repo.rs:{line}"
                    );
                    let close = rest.find('}').unwrap_or_else(|| {
                        panic!("unterminated unicode escape near src/meta/adapter/repo.rs:{line}")
                    });
                    let digits = &rest[1..close];
                    let scalar = u32::from_str_radix(digits, 16).unwrap_or_else(|_| {
                        panic!("invalid unicode escape near src/meta/adapter/repo.rs:{line}")
                    });
                    let decoded_char = char::from_u32(scalar).unwrap_or_else(|| {
                        panic!("invalid unicode scalar near src/meta/adapter/repo.rs:{line}")
                    });
                    decoded.push(decoded_char);
                    index += close + 1;
                }
                'x' => {
                    let hex = text.get(index..index + 2).unwrap_or_else(|| {
                        panic!("short hex escape near src/meta/adapter/repo.rs:{line}")
                    });
                    let byte = u8::from_str_radix(hex, 16).unwrap_or_else(|_| {
                        panic!("invalid hex escape near src/meta/adapter/repo.rs:{line}")
                    });
                    decoded.push(char::from(byte));
                    index += 2;
                }
                other => panic!(
                    "unsupported string escape \\{other} near src/meta/adapter/repo.rs:{line}"
                ),
            }
            continue;
        }
        decoded.push(ch);
        index += ch.len_utf8();
    }
    panic!("unterminated string literal near src/meta/adapter/repo.rs:{line}");
}

fn repo_adapter_find_variable_initializer(
    source: &str,
    before: usize,
    name: &str,
    call_line: usize,
) -> (usize, String) {
    let prefix = &source[..before];
    let mut binding = None;
    let mut index = 0usize;
    while index < prefix.len() {
        let byte = prefix.as_bytes()[index];
        if matches!(byte, b'/' | b'"' | b'\'' | b'r') {
            if let Some(next) = repo_adapter_skip_literal_or_comment(source, index, call_line) {
                index = next;
                continue;
            }
        }
        let ch = prefix[index..]
            .chars()
            .next()
            .expect("binding character exists");
        if ch.is_ascii_alphabetic() || ch == '_' {
            let end = repo_adapter_ident_end(prefix, index).expect("identifier ends");
            if &prefix[index..end] == "let" {
                let mut after = repo_adapter_skip_trivia(prefix, end);
                if repo_adapter_keyword(&prefix[after..], "mut") {
                    after = repo_adapter_skip_trivia(prefix, after + 3);
                }
                if let Some(ident_end) = repo_adapter_ident_end(prefix, after) {
                    if &prefix[after..ident_end] == name {
                        let equals = repo_adapter_skip_trivia(prefix, ident_end);
                        if prefix[equals..].starts_with('=') && !prefix[equals..].starts_with("==")
                        {
                            binding = Some((index, equals + 1));
                        }
                    }
                }
            }
            index = end;
            continue;
        }
        index += ch.len_utf8();
    }
    let (binding_start, initializer_start) = binding.unwrap_or_else(|| {
        panic!(
            "repo adapter warning message variable {name:?} at src/meta/adapter/repo.rs:{call_line} has no preceding binding"
        )
    });
    let mut index = initializer_start;
    let mut parentheses = 0usize;
    let mut brackets = 0usize;
    let mut braces = 0usize;
    while index < prefix.len() {
        let byte = prefix.as_bytes()[index];
        if matches!(byte, b'/' | b'"' | b'\'' | b'r') {
            if let Some(next) = repo_adapter_skip_literal_or_comment(source, index, call_line) {
                index = next;
                continue;
            }
        }
        let ch = prefix[index..]
            .chars()
            .next()
            .expect("initializer character exists");
        match ch {
            '(' => parentheses += 1,
            ')' => parentheses = parentheses.saturating_sub(1),
            '[' => brackets += 1,
            ']' => brackets = brackets.saturating_sub(1),
            '{' => braces += 1,
            '}' => braces = braces.saturating_sub(1),
            ';' if parentheses == 0 && brackets == 0 && braces == 0 => {
                let initializer = prefix[initializer_start..index].trim();
                assert!(
                    !initializer.is_empty(),
                    "empty initializer for repo adapter warning variable {name:?} near src/meta/adapter/repo.rs:{call_line}"
                );
                return (binding_start, initializer.to_string());
            }
            _ => {}
        }
        index += ch.len_utf8();
    }
    panic!(
        "unterminated initializer for repo adapter warning variable {name:?} near src/meta/adapter/repo.rs:{call_line}"
    );
}

fn repo_adapter_parse_if_expression(
    source: &str,
    call_start: usize,
    expression: &str,
    line: usize,
    seen_variables: &mut Vec<String>,
    depth: usize,
) -> Vec<String> {
    let open_rel = repo_adapter_find_char_outside(&expression[2..], 0, '{', line);
    let open = 2 + open_rel;
    let close = repo_adapter_find_matching_delimiter(expression, open, '{', '}', line);
    let mut templates = repo_adapter_parse_message_expression(
        source,
        call_start,
        &expression[open + 1..close],
        line,
        seen_variables,
        depth + 1,
    );
    let after_close = &expression[close + 1..];
    let after_trimmed = after_close.trim_start();
    assert!(
        repo_adapter_keyword(after_trimmed, "else"),
        "conditional repo adapter warning expression lacks else near src/meta/adapter/repo.rs:{line}"
    );
    let after_else = after_trimmed[4..].trim_start();
    let else_offset = expression.len() - after_else.len();
    if repo_adapter_keyword(after_else, "if") {
        templates.extend(repo_adapter_parse_message_expression(
            source,
            call_start,
            after_else,
            line,
            seen_variables,
            depth + 1,
        ));
    } else if after_else.starts_with('{') {
        let else_close =
            repo_adapter_find_matching_delimiter(expression, else_offset, '{', '}', line);
        let tail = expression[else_close + 1..].trim();
        assert!(
            tail.is_empty(),
            "unsupported suffix after conditional repo adapter warning message near src/meta/adapter/repo.rs:{line}"
        );
        templates.extend(repo_adapter_parse_message_expression(
            source,
            call_start,
            &expression[else_offset + 1..else_close],
            line,
            seen_variables,
            depth + 1,
        ));
    } else {
        panic!(
            "unsupported else arm in conditional repo adapter warning near src/meta/adapter/repo.rs:{line}"
        );
    }
    templates
}

fn repo_adapter_parse_message_expression(
    source: &str,
    call_start: usize,
    expression: &str,
    line: usize,
    seen_variables: &mut Vec<String>,
    depth: usize,
) -> Vec<String> {
    assert!(
        depth <= 8,
        "repo adapter warning message expression nests too deeply near src/meta/adapter/repo.rs:{line}"
    );
    let expression = expression.trim();
    assert!(
        !expression.is_empty(),
        "empty repo adapter warning message expression near src/meta/adapter/repo.rs:{line}"
    );
    if expression.starts_with('"') {
        let (literal, end) = repo_adapter_decode_string_literal(expression, 0, line);
        let suffix = expression[end..].trim();
        if suffix.is_empty()
            || suffix
                .strip_prefix(".to_string()")
                .is_some_and(|rest| rest.trim().is_empty())
        {
            return vec![literal];
        }
        panic!(
            "unsupported repo adapter warning string suffix {suffix:?} near src/meta/adapter/repo.rs:{line}"
        );
    }
    if let Some(rest) = expression.strip_prefix("format!") {
        let rest = rest.trim_start();
        assert!(
            rest.starts_with('('),
            "format! warning message is not a direct call near src/meta/adapter/repo.rs:{line}"
        );
        let open = expression.len() - rest.len();
        let close = repo_adapter_find_matching_delimiter(expression, open, '(', ')', line);
        let tail = expression[close + 1..].trim();
        assert!(
            tail.is_empty(),
            "unsupported suffix after format! warning message near src/meta/adapter/repo.rs:{line}"
        );
        let args = repo_adapter_split_args(&expression[open + 1..close], line);
        let first = args.first().unwrap_or_else(|| {
            panic!("format! warning message has no template near src/meta/adapter/repo.rs:{line}")
        });
        let first = first.trim();
        assert!(
            first.starts_with('"'),
            "format! warning template is not a string literal near src/meta/adapter/repo.rs:{line}"
        );
        let (literal, end) = repo_adapter_decode_string_literal(first, 0, line);
        assert!(
            first[end..].trim().is_empty(),
            "format! warning template has an unsupported suffix near src/meta/adapter/repo.rs:{line}"
        );
        return vec![literal];
    }
    if repo_adapter_keyword(expression, "if") {
        return repo_adapter_parse_if_expression(
            source,
            call_start,
            expression,
            line,
            seen_variables,
            depth,
        );
    }
    if repo_adapter_is_identifier(expression) {
        assert!(
            !seen_variables.iter().any(|seen| seen == expression),
            "repo adapter warning variable binding cycle for {expression:?} near src/meta/adapter/repo.rs:{line}"
        );
        let (binding_start, initializer) =
            repo_adapter_find_variable_initializer(source, call_start, expression, line);
        seen_variables.push(expression.to_string());
        let templates = repo_adapter_parse_message_expression(
            source,
            binding_start,
            &initializer,
            line,
            seen_variables,
            depth + 1,
        );
        seen_variables.pop();
        return templates;
    }
    panic!(
        "unsupported repo adapter warning message expression {expression:?} near src/meta/adapter/repo.rs:{line}"
    );
}

pub(super) fn repo_adapter_warning_calls(source: &str) -> Vec<RepoAdapterWarningCall> {
    let mut calls = Vec::new();
    let mut index = 0usize;
    while index < source.len() {
        let byte = source.as_bytes()[index];
        if matches!(byte, b'/' | b'"' | b'\'' | b'r') {
            let line = repo_adapter_line_number(source, index);
            if let Some(next) = repo_adapter_skip_literal_or_comment(source, index, line) {
                index = next;
                continue;
            }
        }
        if source[index..].starts_with("SearchWarning::new") {
            let before_ok = source[..index]
                .chars()
                .next_back()
                .is_none_or(|ch| !repo_adapter_is_ident_char(ch));
            let token_end = index + "SearchWarning::new".len();
            let after_ok = source[token_end..]
                .chars()
                .next()
                .is_none_or(|ch| !repo_adapter_is_ident_char(ch));
            if before_ok && after_ok {
                let line = repo_adapter_line_number(source, index);
                let open = repo_adapter_skip_trivia(source, token_end);
                assert!(
                    source[open..].starts_with('('),
                    "SearchWarning::new near src/meta/adapter/repo.rs:{line} is not a direct call"
                );
                let close = repo_adapter_find_matching_delimiter(source, open, '(', ')', line);
                let args = repo_adapter_split_args(&source[open + 1..close], line);
                assert_eq!(
                    args.len(),
                    2,
                    "SearchWarning::new near src/meta/adapter/repo.rs:{line} must have provider and message arguments"
                );
                let mut seen_variables = Vec::new();
                let templates = repo_adapter_parse_message_expression(
                    source,
                    index,
                    &args[1],
                    line,
                    &mut seen_variables,
                    0,
                );
                assert!(
                    !templates.is_empty(),
                    "SearchWarning::new near src/meta/adapter/repo.rs:{line} produced no message templates"
                );
                calls.push(RepoAdapterWarningCall {
                    line,
                    provider: args[0].trim().to_string(),
                    templates,
                });
                index = close + 1;
                continue;
            }
        }
        let ch = source[index..]
            .chars()
            .next()
            .expect("source character exists");
        index += ch.len_utf8();
    }
    calls
}

pub(super) fn repo_adapter_message_prefix(template: &str, line: usize) -> Option<String> {
    if REPO_ADAPTER_NON_PREFIX_MESSAGES.contains(&template) {
        return None;
    }
    let Some((prefix, description)) = template.split_once(": ") else {
        panic!(
            "repo adapter warning message {template:?} near src/meta/adapter/repo.rs:{line} has no typed prefix separator"
        );
    };
    let valid = prefix
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_lowercase())
        && prefix
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        && !description.trim().is_empty();
    assert!(
        valid,
        "repo adapter warning message {template:?} near src/meta/adapter/repo.rs:{line} cannot be classified as a typed prefix or pinned non-prefix message"
    );
    Some(prefix.to_string())
}

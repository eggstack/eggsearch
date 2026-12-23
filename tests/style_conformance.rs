//! Enforce the mechanical production Rust style contract owned by the eggsearch-dev skill.
//! Metrics exclude test-only code and ratchet against their current ceilings.

use std::path::{Path, PathBuf};

/// The production ceiling for call sites of a method named unwrap.
const MAX_UNWRAP_SITES: usize = 257;
/// The production ceiling for call sites of a method named expect.
const MAX_EXPECT_SITES: usize = 99;
/// The production ceiling for the panic and unreachable macro sites.
const MAX_PANIC_SITES: usize = 18;
/// The production ceiling for subscripts: a bracket that follows an operand.
const MAX_INDEX_SITES: usize = 845;
/// The production ceiling for the numeric as conversions.
const MAX_CAST_SITES: usize = 211;
/// The production ceiling for the documentation-policy exemptions.
const MAX_MISSING_DOCS_EXEMPTIONS: usize = 112;

const TEST_ONLY_DIR: &str = "/tests/";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn is_test_only(path: &Path) -> bool {
    let text = path.to_string_lossy();
    if text.contains(TEST_ONLY_DIR) {
        return true;
    }
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    name == "tests.rs" || name.ends_with("_tests.rs") || name.starts_with("test_")
}

fn production_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.join("src")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                    continue;
                }
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
                && !is_test_only(&path)
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Strip inline and separate-file `cfg(test)` modules, matching braces in the source as written.
fn strip_test_modules(source: &str) -> String {
    const ATTR: &str = "#[cfg(test)]";
    let mut text = source.to_string();
    loop {
        let Some(start) = text.find(ATTR) else {
            break;
        };
        let after = start + ATTR.len();
        let rest = &text[after..];
        let Some(mod_at) = rest.find("mod ") else {
            break;
        };
        let brace_at = after + mod_at + "mod ".len();
        let Some(open_at) = text[brace_at..].find('{') else {
            let end = text[after..]
                .find('\n')
                .map(|n| after + n)
                .unwrap_or(text.len());
            text.replace_range(start..end, &" ".repeat(end - start));
            continue;
        };
        let open = brace_at + open_at;
        let mut depth = 0usize;
        let mut end = open;
        for (offset, ch) in text[open..].char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    end = open + offset;
                    break;
                }
            }
        }
        text.replace_range(start..=end, &" ".repeat(end - start + 1));
    }
    text
}

fn strip_comments_and_strings(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let mut depth = 1usize;
            i += 2;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        if c == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if c == b'\'' && bytes.get(i + 1) == Some(&b'\\') {
            i += 3;
            out.push(' ');
            continue;
        }
        if c == b'\'' && bytes.get(i + 2) == Some(&b'\'') {
            i += 3;
            out.push(' ');
            continue;
        }
        out.push(c as char);
        i += 1;
    }
    out
}

fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Count call or macro sites for a whole identifier token.
fn count_sites(code: &str, name: &str) -> usize {
    let bytes = code.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i + name.len() <= bytes.len() {
        if &bytes[i..i + name.len()] == name.as_bytes() {
            let before_ok = i == 0 || !is_word_byte(bytes[i - 1]);
            let after = i + name.len();
            let after_ok =
                after >= bytes.len() || (!is_word_byte(bytes[after]) && bytes[after] != b'\'');
            let opens = bytes.get(after) == Some(&b'(')
                || (bytes.get(after) == Some(&b'!')
                    && bytes[after + 1..].iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'('));
            if before_ok && after_ok && opens {
                count += 1;
            }
            i = after;
            continue;
        }
        i += 1;
    }
    count
}

/// The keywords that cannot end an expression, so a bracket after one of them
/// opens an array literal or a type, not a subscript.
const NON_EXPRESSION_KEYWORDS: &[&str] = &[
    "as", "await", "box", "const", "else", "enum", "extern", "false", "fn", "for", "if", "impl",
    "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct",
    "trait", "true", "type", "unsafe", "use", "where", "while", "yield",
];

fn previous_word(code: &str, at: usize) -> &str {
    let bytes = code.as_bytes();
    let mut end = at;
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && is_word_byte(bytes[start - 1]) {
        start -= 1;
    }
    &code[start..end]
}

fn previous_significant(code: &str, at: usize) -> Option<char> {
    code[..at].chars().rev().find(|c| !c.is_whitespace())
}

fn count_index_sites(code: &str) -> usize {
    let bytes = code.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'[' {
            i += 1;
            continue;
        }
        let Some(prev) = previous_significant(code, i) else {
            i += 1;
            continue;
        };
        let operand =
            prev.is_alphanumeric() || prev == '_' || prev == ')' || prev == ']' || prev == '?';
        if operand && !NON_EXPRESSION_KEYWORDS.contains(&previous_word(code, i)) {
            count += 1;
        }
        i += 1;
    }
    count
}

fn count_cast_sites(code: &str) -> usize {
    const TYPES: &[&str] = &[
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
        "f32", "f64",
    ];
    let bytes = code.as_bytes();
    let mut count = 0usize;
    let mut i = 0usize;
    while i + 2 <= bytes.len() {
        if &bytes[i..i + 2] != b"as" {
            i += 1;
            continue;
        }
        let before_ok = i == 0 || !is_word_byte(bytes[i - 1]);
        let after = i + 2;
        let mut j = after;
        while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\n' || bytes[j] == b'\t') {
            j += 1;
        }
        let word_end = {
            let mut e = j;
            while e < bytes.len() && is_word_byte(bytes[e]) {
                e += 1;
            }
            e
        };
        let word = &code[j..word_end];
        let after_ok = word_end >= bytes.len() || !is_word_byte(bytes[word_end]);
        if before_ok && after_ok && TYPES.contains(&word) {
            count += 1;
        }
        i = after;
    }
    count
}

struct Metrics {
    unwrap: usize,
    expect: usize,
    panic: usize,
    index: usize,
    cast: usize,
}

fn measure(code: &str) -> Metrics {
    Metrics {
        unwrap: count_sites(code, "unwrap"),
        expect: count_sites(code, "expect"),
        panic: count_sites(code, "panic") + count_sites(code, "unreachable"),
        index: count_index_sites(code),
        cast: count_cast_sites(code),
    }
}

fn production_code(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for path in production_files(root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        let code = strip_comments_and_strings(&strip_test_modules(&source));
        out.push((rel(root, &path), code));
    }
    out
}

#[test]
fn production_source_carries_no_unfinished_marker() {
    let root = repo_root();
    let mut failures = Vec::new();
    for path in production_files(&root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        let code = strip_comments_and_strings(&strip_test_modules(&source));
        for marker in ["todo", "unimplemented", "dbg"] {
            let count = count_sites(&code, marker);
            if count > 0 {
                failures.push(format!(
                    "{}: {} {marker} site(s) in production source",
                    rel(&root, &path),
                    count
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "production source must not carry an unfinished marker:\n{}",
        failures.join("\n")
    );
}

fn missing_docs_exemptions(source: &str) -> usize {
    let code: String = strip_comments_and_strings(source)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let needle = "allow(missing_docs)";
    let mut count = 0usize;
    let mut rest = code.as_str();
    while let Some(at) = rest.find(needle) {
        count += 1;
        rest = &rest[at + needle.len()..];
    }
    count
}

#[test]
fn the_stable_facade_carries_no_documentation_exemption() {
    let root = repo_root();
    let path = root.join("src").join("sdk.rs");
    let source = std::fs::read_to_string(&path).expect("readable source");
    let count = missing_docs_exemptions(&source);
    assert_eq!(
        count, 0,
        "the stable native facade must not exempt itself from the crate documentation policy"
    );
}

#[test]
fn documentation_policy_exemptions_stay_within_their_ratchet() {
    let root = repo_root();
    let mut total = 0usize;
    let mut per_file = Vec::new();
    for path in production_files(&root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        let count = missing_docs_exemptions(&source);
        total += count;
        if count > 0 {
            per_file.push((rel(&root, &path), count));
        }
    }
    assert!(
        total <= MAX_MISSING_DOCS_EXEMPTIONS,
        "documentation-policy exemptions {total} exceed the ratchet of {MAX_MISSING_DOCS_EXEMPTIONS}: {per_file:?}"
    );
}

#[test]
fn production_style_dimensions_stay_within_their_ratchet() {
    let root = repo_root();
    let mut unwrap = 0usize;
    let mut expect = 0usize;
    let mut panic = 0usize;
    let mut index = 0usize;
    let mut cast = 0usize;
    for (_path, code) in production_code(&root) {
        let metrics = measure(&code);
        unwrap += metrics.unwrap;
        expect += metrics.expect;
        panic += metrics.panic;
        index += metrics.index;
        cast += metrics.cast;
    }
    let mut failures = Vec::new();
    if unwrap > MAX_UNWRAP_SITES {
        failures.push(format!(
            "production unwrap sites {unwrap} exceed the ratchet of {MAX_UNWRAP_SITES}"
        ));
    }
    if expect > MAX_EXPECT_SITES {
        failures.push(format!(
            "production expect sites {expect} exceed the ratchet of {MAX_EXPECT_SITES}"
        ));
    }
    if panic > MAX_PANIC_SITES {
        failures.push(format!(
            "production panic sites {panic} exceed the ratchet of {MAX_PANIC_SITES}"
        ));
    }
    if index > MAX_INDEX_SITES {
        failures.push(format!(
            "production subscript sites {index} exceed the ratchet of {MAX_INDEX_SITES}"
        ));
    }
    if cast > MAX_CAST_SITES {
        failures.push(format!(
            "production numeric cast sites {cast} exceed the ratchet of {MAX_CAST_SITES}"
        ));
    }
    assert!(
        failures.is_empty(),
        "the production style dimensions must not regress:\n{}",
        failures.join("\n")
    );
}

#[test]
fn style_conformance_guard_detects_a_seeded_violation() {
    let planted = "fn f(v: Option<u8>) -> u8 {\n    let a = v.unwrap();\n    let b = a as u32;\n    let c = [1u8, 2];\n    let d = c[0];\n    todo!();\n}\n";
    let code = strip_comments_and_strings(planted);
    let metrics = measure(&code);
    assert_eq!(metrics.unwrap, 1);
    assert_eq!(metrics.cast, 1);
    assert_eq!(metrics.index, 1);
    assert_eq!(count_sites(&code, "todo"), 1);
    let exempt = "#[allow(missing_docs)]\npub fn f() {}\n";
    assert!(strip_comments_and_strings(exempt).contains("missing_docs"));
}

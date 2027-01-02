//! Guard for the comment house style.
//!
//! The house style is owned by `skills/eggsearch-dev/SKILL.md`. This guard
//! enforces the parts that can be checked mechanically: no planning-artifact
//! reference, no decorative separator, no append-only marker, and a ratchet on
//! the size of the corpus.

use std::path::{Path, PathBuf};

const MAX_INLINE_COMMENT_LINES: usize = 522;
const MAX_DOC_NARRATION_LINES: usize = 785;
const MAX_INLINE_COMMENT_LINES_PER_FILE: usize = 44;

const SLASH: u8 = b"/"[0];
const STAR: u8 = b"*"[0];
const QUOTE: u8 = b"\""[0];
const BACKSLASH: u8 = b"\\"[0];
const NEWLINE: u8 = b"\n"[0];
const HASH: u8 = b"#"[0];
const LOWER_R: u8 = b"r"[0];
const LOWER_B: u8 = b"b"[0];
const UPPER_M: u8 = b"M"[0];
const UNDERSCORE: u8 = b"_"[0];
const DASH: u8 = b"-"[0];
const EQUALS: u8 = b"="[0];
const TILDE: u8 = b"~"[0];

#[derive(Clone, Copy, PartialEq, Eq)]
enum CommentKind {
    Inline,
    OuterDoc,
    InnerDoc,
}

struct Comment {
    line: usize,
    kind: CommentKind,
    text: String,
}

fn is_ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == UNDERSCORE
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![
        root.join("src"),
        root.join("tests"),
        root.join("benches"),
        root.join("fuzz"),
        root.join("bindings"),
    ];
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
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn push_line_comment(out: &mut Vec<Comment>, line: usize, raw: &str) {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("/") {
        out.push(Comment {
            line,
            kind: CommentKind::OuterDoc,
            text: rest.trim().to_string(),
        });
    } else if let Some(rest) = trimmed.strip_prefix("!") {
        out.push(Comment {
            line,
            kind: CommentKind::InnerDoc,
            text: rest.trim().to_string(),
        });
    } else {
        out.push(Comment {
            line,
            kind: CommentKind::Inline,
            text: trimmed.to_string(),
        });
    }
}

fn comment_lines(source: &str) -> Vec<Comment> {
    let bytes = source.as_bytes();
    let mut out: Vec<Comment> = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    while i < bytes.len() {
        let c = bytes[i];
        if c == NEWLINE {
            line += 1;
            i += 1;
            continue;
        }
        if c == SLASH && bytes.get(i + 1) == Some(&SLASH) {
            let start = i + 2;
            let mut j = start;
            while j < bytes.len() && bytes[j] != NEWLINE {
                j += 1;
            }
            push_line_comment(&mut out, line, &source[start..j]);
            i = j;
            continue;
        }
        if c == SLASH && bytes.get(i + 1) == Some(&STAR) {
            let mut j = i + 2;
            let mut depth = 1usize;
            while j < bytes.len() {
                if bytes[j] == SLASH && bytes.get(j + 1) == Some(&STAR) {
                    depth += 1;
                    j += 2;
                    continue;
                }
                if bytes[j] == STAR && bytes.get(j + 1) == Some(&SLASH) {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                j += 1;
            }
            let text = &source[i..j.min(source.len())];
            for (k, l) in text.split("\n").enumerate() {
                let l = l.trim();
                let l = l.trim_start_matches("/").trim_start_matches("*").trim();
                out.push(Comment {
                    line: line + k,
                    kind: CommentKind::Inline,
                    text: l.to_string(),
                });
            }
            line += text.matches("\n").count();
            i = j;
            continue;
        }
        if (c == LOWER_R || c == LOWER_B) && (i == 0 || !is_ident_byte(bytes[i - 1])) {
            let mut j = i;
            if c == LOWER_B {
                j += 1;
            }
            if bytes.get(j) != Some(&LOWER_R) {
                i += 1;
                continue;
            }
            j += 1;
            let mut hashes = 0usize;
            while bytes.get(j) == Some(&HASH) {
                hashes += 1;
                j += 1;
            }
            if bytes.get(j) != Some(&QUOTE) {
                i += 1;
                continue;
            }
            j += 1;
            while j < bytes.len() {
                if bytes[j] == BACKSLASH {
                    j += 2;
                    continue;
                }
                if bytes[j] == QUOTE {
                    let mut k = j + 1;
                    let mut h = 0usize;
                    while h < hashes && bytes.get(k) == Some(&HASH) {
                        h += 1;
                        k += 1;
                    }
                    if h == hashes {
                        j = k;
                        break;
                    }
                }
                if bytes[j] == NEWLINE {
                    line += 1;
                }
                j += 1;
            }
            i = j;
            continue;
        }
        if c == QUOTE {
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] == BACKSLASH {
                    j += 2;
                    continue;
                }
                if bytes[j] == QUOTE {
                    j += 1;
                    break;
                }
                if bytes[j] == NEWLINE {
                    line += 1;
                }
                j += 1;
            }
            i = j;
            continue;
        }
        if c == 39 {
            match bytes.get(i + 1).copied() {
                Some(92) => {
                    let mut j = i + 2;
                    while j < bytes.len() && bytes[j] != 39 {
                        if bytes[j] == NEWLINE {
                            line += 1;
                        }
                        j += 1;
                    }
                    i = (j + 1).min(bytes.len());
                }
                Some(n) if is_ident_byte(n) => {
                    if bytes.get(i + 2) == Some(&39) {
                        i += 3;
                    } else {
                        i += 1;
                    }
                }
                _ => {
                    i += 1;
                }
            }
            continue;
        }
        i += 1;
    }
    out
}

fn has_milestone_id(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if bytes[i] == UPPER_M
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2].is_ascii_digit()
            && bytes[i + 3].is_ascii_digit()
        {
            let before_ok = i == 0 || !is_ident_byte(bytes[i - 1]);
            let after_ok = i + 4 >= bytes.len() || !is_ident_byte(bytes[i + 4]);
            if before_ok && after_ok {
                return true;
            }
            i += 4;
            continue;
        }
        i += 1;
    }
    false
}

fn has_token(text: &str, token: &str) -> bool {
    let bytes = text.as_bytes();
    let t = token.as_bytes();
    let mut i = 0usize;
    while i + t.len() <= bytes.len() {
        if &bytes[i..i + t.len()] == t {
            let before_ok = i == 0 || !is_ident_byte(bytes[i - 1]);
            let after = i + t.len();
            let after_ok = after >= bytes.len() || !is_ident_byte(bytes[after]);
            if before_ok && after_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn planning_artifact_reference(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("plans/") {
        return Some("a plans/ path".to_string());
    }
    if lower.contains("closure/") {
        return Some("a closure-record path".to_string());
    }
    if lower.contains("roadmap") {
        return Some("a roadmap reference".to_string());
    }
    if has_milestone_id(text) {
        return Some("a milestone identifier".to_string());
    }
    None
}

fn is_decorative_separator(text: &str) -> bool {
    let t = text.trim();
    t.len() >= 3
        && t.bytes()
            .all(|b| b == DASH || b == EQUALS || b == STAR || b == UNDERSCORE || b == TILDE)
}

fn append_only_marker(text: &str) -> Option<String> {
    for marker in ["TODO", "FIXME", "XXX", "HACK"] {
        if has_token(text, marker) {
            return Some(marker.to_string());
        }
    }
    let lower = text.to_ascii_lowercase();
    for phrase in ["keep in sync", "update this", "also update"] {
        if lower.contains(phrase) {
            return Some(phrase.to_string());
        }
    }
    None
}

fn doc_narration_lines(comments: &[Comment]) -> usize {
    let mut total = 0usize;
    let mut run = 0usize;
    let mut prev_line = 0usize;
    let mut prev_kind: Option<CommentKind> = None;
    for c in comments {
        let is_doc = matches!(c.kind, CommentKind::OuterDoc | CommentKind::InnerDoc);
        if is_doc && c.line == prev_line + 1 && prev_kind == Some(c.kind) {
            run += 1;
        } else {
            if run >= 4 {
                total += run;
            }
            run = if is_doc { 1 } else { 0 };
        }
        prev_line = c.line;
        prev_kind = Some(c.kind);
    }
    if run >= 4 {
        total += run;
    }
    total
}

#[test]
fn comments_carry_no_planning_artifact_reference() {
    let root = repo_root();
    let mut failures = Vec::new();
    for path in rust_files(&root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        for c in comment_lines(&source) {
            if let Some(why) = planning_artifact_reference(&c.text) {
                failures.push(format!(
                    "{}:{} carries {}: {}",
                    rel(&root, &path),
                    c.line,
                    why,
                    c.text
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "comments must not reference planning artifacts:\n{}",
        failures.join("\n")
    );
}

#[test]
fn comments_carry_no_decorative_separator() {
    let root = repo_root();
    let mut failures = Vec::new();
    for path in rust_files(&root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        for c in comment_lines(&source) {
            if is_decorative_separator(&c.text) {
                failures.push(format!(
                    "{}:{} is a decorative separator",
                    rel(&root, &path),
                    c.line
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "comments must not be decorative separators:\n{}",
        failures.join("\n")
    );
}

#[test]
fn comments_carry_no_append_only_marker() {
    let root = repo_root();
    let mut failures = Vec::new();
    for path in rust_files(&root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        for c in comment_lines(&source) {
            if let Some(marker) = append_only_marker(&c.text) {
                failures.push(format!(
                    "{}:{} carries the marker {}",
                    rel(&root, &path),
                    c.line,
                    marker
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "comments must not carry an append-only marker:\n{}",
        failures.join("\n")
    );
}

#[test]
fn comment_corpus_stays_within_its_ratchet() {
    let root = repo_root();
    let mut total_inline = 0usize;
    let mut total_narration = 0usize;
    let mut per_file: Vec<(String, usize)> = Vec::new();
    for path in rust_files(&root) {
        let source = std::fs::read_to_string(&path).expect("readable source");
        let comments = comment_lines(&source);
        let inline = comments
            .iter()
            .filter(|c| c.kind == CommentKind::Inline)
            .count();
        total_inline += inline;
        total_narration += doc_narration_lines(&comments);
        if inline > MAX_INLINE_COMMENT_LINES_PER_FILE {
            per_file.push((rel(&root, &path), inline));
        }
    }
    eprintln!(
        "MEASURE inline={} narration={} per_file_max={:?}",
        total_inline, total_narration, per_file
    );
    assert!(
        total_inline <= MAX_INLINE_COMMENT_LINES,
        "inline comment lines {} exceed the ratchet of {}",
        total_inline,
        MAX_INLINE_COMMENT_LINES
    );
    assert!(
        total_narration <= MAX_DOC_NARRATION_LINES,
        "doc narration lines {} exceed the ratchet of {}",
        total_narration,
        MAX_DOC_NARRATION_LINES
    );
    assert!(
        per_file.is_empty(),
        "files exceed the per-file inline comment ceiling of {}: {:?}",
        MAX_INLINE_COMMENT_LINES_PER_FILE,
        per_file
    );
}

#[test]
fn comment_house_style_guard_detects_a_seeded_violation() {
    let planted = "fn f() {\n    // see plans/implementation/x.md for the story\n    // --------\n    // TODO revisit\n}\n";
    let comments = comment_lines(planted);
    assert_eq!(comments.len(), 3);
    assert!(planning_artifact_reference(&comments[0].text).is_some());
    assert!(is_decorative_separator(&comments[1].text));
    assert!(append_only_marker(&comments[2].text).is_some());
    let clean =
        "fn f() {\n    // The loader path must stay read-only; see architecture/fetch.md\n}\n";
    let comments = comment_lines(clean);
    assert_eq!(comments.len(), 1);
    assert!(planning_artifact_reference(&comments[0].text).is_none());
    assert!(!is_decorative_separator(&comments[0].text));
    assert!(append_only_marker(&comments[0].text).is_none());
}

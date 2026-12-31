//! Selects deterministic symbol, text, or explicit-range spans for `repo_fetch`.
//! See `architecture/local-workspace.md`.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::core::code_evidence::SymbolKind;

/// Confidence level for the span selection.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SpanConfidence {
    /// Exact match (e.g. explicit line range or exact symbol definition).
    Exact,
    /// Strong match (e.g. symbol definition found with high confidence).
    Strong,
    /// Weak match (e.g. brace-matched block in an unsupported language).
    Weak,
    /// Unrecoverable or unclassified confidence.
    #[default]
    Unknown,
}

/// How the span was selected.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SpanSelectionKind {
    /// Caller provided explicit line range, no expansion.
    ExplicitRange,
    /// Caller provided explicit line range, expanded to enclosing block.
    ExpandedExplicitRange,
    /// Matched a symbol definition/declaration.
    SymbolDefinition,
    /// Matched a symbol reference (not a definition).
    SymbolReference,
    /// Matched via free-text match_text search.
    MatchText,
    /// No inputs provided; whole file bounded by max_block_lines.
    #[default]
    WholeFileBounded,
}

/// A selected span of lines with metadata about how it was chosen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SelectedSpan {
    /// Start line (1-indexed, inclusive).
    pub line_start: u32,
    /// End line (1-indexed, inclusive).
    pub line_end: u32,
    /// How this span was selected.
    pub selection_kind: SpanSelectionKind,
    /// Symbol name that was matched (if any).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Kind of the matched symbol (if known).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_kind: Option<SymbolKind>,
    /// Confidence in the selection.
    pub confidence: SpanConfidence,
    /// Human-readable reasons explaining the selection.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<String>,
    /// Whether the span was expanded from an explicit range to a block.
    pub expanded: bool,
    /// Whether the block was truncated by max_block_lines.
    pub truncated_by_max_block_lines: bool,
}

static RUST_FN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)").unwrap());
static RUST_STRUCT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub\s+)?struct\s+(\w+)").unwrap());
static RUST_ENUM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub\s+)?enum\s+(\w+)").unwrap());
static RUST_TRAIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub\s+)?trait\s+(\w+)").unwrap());
static RUST_IMPL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"impl(?:<[^>]*>)?\s+(?:dyn\s+)?(\w+)").unwrap());
static RUST_MOD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub\s+)?mod\s+(\w+)").unwrap());
static RUST_MACRO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"macro_rules!\s+(\w+)").unwrap());
static RUST_CONST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+(\w+)").unwrap());
static RUST_TYPE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:pub\s+)?type\s+(\w+)").unwrap());

static PYTHON_DEF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:async\s+)?def\s+(\w+)").unwrap());
static PYTHON_CLASS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"class\s+(\w+)").unwrap());

static JS_FUNCTION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:export\s+)?(?:async\s+)?function\s+(\w+)").unwrap());
static JS_CLASS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:export\s+)?class\s+(\w+)").unwrap());
static JS_INTERFACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:export\s+)?interface\s+(\w+)").unwrap());
static JS_TYPE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:export\s+)?type\s+(\w+)").unwrap());
static JS_CONST_ARROW_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:export\s+)?(?:const|let|var)\s+(\w+)\s*=\s*(?:async\s+)?(?:\(|[a-zA-Z_$])")
        .unwrap()
});

static GO_FUNC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"func\s+(?:\([^)]*\)\s+)?(\w+)").unwrap());
static GO_TYPE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"type\s+(\w+)\s+(?:struct|interface)").unwrap());

static JAVA_KW_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:public|private|protected|internal)\s+(?:static\s+)?(?:class|interface|enum)\s+(\w+)",
    )
    .unwrap()
});
static CPP_STRUCT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:typedef\s+)?(?:struct|class)\s+(\w+)").unwrap());

static MARKDOWN_HEADING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*)").unwrap());
static TOML_TABLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([^\]]+)\]").unwrap());

/// Select a code span; missing explicit matches return `None`, while no inputs select a bounded whole file.
#[allow(clippy::too_many_arguments)]
pub fn select_span(
    all_lines: &[String],
    language: Option<&str>,
    symbol: Option<&str>,
    _symbol_kind: Option<SymbolKind>,
    match_text: Option<&str>,
    explicit_line_start: Option<u32>,
    explicit_line_end: Option<u32>,
    expand_to_block: bool,
    max_block_lines: Option<usize>,
) -> Option<SelectedSpan> {
    if all_lines.is_empty() {
        return None;
    }

    let total = all_lines.len() as u32;

    if explicit_line_start.is_some() || explicit_line_end.is_some() {
        let start = explicit_line_start.unwrap_or(1);
        let end = explicit_line_end.unwrap_or(total);
        let s = start.clamp(1, total);
        let e = end.clamp(s, total);
        if !expand_to_block {
            return Some(SelectedSpan {
                line_start: s,
                line_end: e,
                selection_kind: SpanSelectionKind::ExplicitRange,
                symbol: None,
                symbol_kind: None,
                confidence: SpanConfidence::Exact,
                reasons: vec![format!("explicit line range {s}-{e}")],
                expanded: false,
                truncated_by_max_block_lines: false,
            });
        }

        let midpoint = ((s.saturating_add(e)) / 2).saturating_sub(1) as usize;
        let midpoint = midpoint.min(all_lines.len().saturating_sub(1));
        let lang = language.unwrap_or("");
        let (block_start, block_end) = expand_to_enclosing_block(all_lines, midpoint, lang);
        let requested_start = usize::try_from(s.saturating_sub(1)).unwrap_or(usize::MAX);
        let requested_end = usize::try_from(e.saturating_sub(1)).unwrap_or(usize::MAX);
        let block_start = block_start.min(requested_start);
        let block_end = block_end.max(requested_end);
        let mut reasons = vec![format!(
            "explicit range {s}-{e} expanded to enclosing block"
        )];
        let confidence = SpanConfidence::Strong;
        let (ls, le, truncated) =
            clamp_and_truncate(block_start, block_end, max_block_lines, &mut reasons);
        return Some(SelectedSpan {
            line_start: ls,
            line_end: le,
            selection_kind: SpanSelectionKind::ExpandedExplicitRange,
            symbol: None,
            symbol_kind: None,
            confidence,
            reasons,
            expanded: true,
            truncated_by_max_block_lines: truncated,
        });
    }

    let mut symbol_not_found = false;
    if let Some(sym) = symbol {
        let lang = language.unwrap_or("");
        if let Some((line_idx, kind, conf, mut reasons)) = find_symbol_line(all_lines, sym, lang) {
            let (block_start, block_end) = expand_to_enclosing_block(all_lines, line_idx, lang);
            let sel_kind = if kind == SymbolKind::Unknown {
                SpanSelectionKind::SymbolReference
            } else {
                SpanSelectionKind::SymbolDefinition
            };
            let selection_kind = sel_kind;
            if selection_kind == SpanSelectionKind::SymbolDefinition {
                reasons.insert(
                    0,
                    format!("symbol '{}' definition found at line {}", sym, line_idx + 1),
                );
            } else {
                reasons.insert(
                    0,
                    format!("symbol '{}' reference found at line {}", sym, line_idx + 1),
                );
            }
            let (ls, le, truncated) =
                clamp_and_truncate(block_start, block_end, max_block_lines, &mut reasons);
            return Some(SelectedSpan {
                line_start: ls,
                line_end: le,
                selection_kind,
                symbol: Some(sym.to_string()),
                symbol_kind: Some(kind),
                confidence: conf,
                reasons,
                expanded: true,
                truncated_by_max_block_lines: truncated,
            });
        }
        symbol_not_found = true;
    }

    if let Some(text) = match_text {
        if let Some((line_idx, mut reasons)) = find_match_text_line(all_lines, text) {
            reasons.insert(
                0,
                format!("match_text '{}' found at line {}", text, line_idx + 1),
            );
            let context = max_block_lines.unwrap_or(10).min(20) / 2;
            let start = line_idx.saturating_sub(context);
            let end = (line_idx + context).min(all_lines.len().saturating_sub(1));
            let (ls, le, truncated) = clamp_and_truncate(start, end, max_block_lines, &mut reasons);
            reasons.push(format!("context window: lines {ls}-{le} around match"));
            return Some(SelectedSpan {
                line_start: ls,
                line_end: le,
                selection_kind: SpanSelectionKind::MatchText,
                symbol: None,
                symbol_kind: None,
                confidence: SpanConfidence::Strong,
                reasons,
                expanded: true,
                truncated_by_max_block_lines: truncated,
            });
        }
    }

    if symbol_not_found || match_text.is_some() {
        return None;
    }
    let mut reasons = vec!["whole file (no symbol or match_text provided)".to_string()];
    let (ls, le, truncated) = clamp_and_truncate(
        0,
        all_lines.len().saturating_sub(1),
        max_block_lines,
        &mut reasons,
    );
    Some(SelectedSpan {
        line_start: ls,
        line_end: le,
        selection_kind: SpanSelectionKind::WholeFileBounded,
        symbol: None,
        symbol_kind: None,
        confidence: SpanConfidence::Unknown,
        reasons,
        expanded: false,
        truncated_by_max_block_lines: truncated,
    })
}

fn clamp_and_truncate(
    block_start: usize,
    block_end: usize,
    max_block_lines: Option<usize>,
    reasons: &mut Vec<String>,
) -> (u32, u32, bool) {
    let (lo, hi) = if block_start <= block_end {
        (block_start, block_end)
    } else {
        (block_end, block_start)
    };
    let ls = u32::try_from(lo).unwrap_or(u32::MAX).saturating_add(1);
    let mut le = u32::try_from(hi).unwrap_or(u32::MAX).saturating_add(1);
    let mut truncated = false;
    if let Some(max) = max_block_lines {
        let max = u32::try_from(max).unwrap_or(u32::MAX);
        if le.saturating_sub(ls).saturating_add(1) > max {
            le = ls.saturating_add(max.saturating_sub(1));
            truncated = true;
            reasons.push(format!("truncated to {max} lines"));
        }
    }
    (ls, le, truncated)
}

fn find_symbol_line(
    all_lines: &[String],
    symbol: &str,
    language: &str,
) -> Option<(usize, SymbolKind, SpanConfidence, Vec<String>)> {
    let lang = classify_language(language);

    for (line_idx, line) in all_lines.iter().enumerate() {
        let trimmed = line.trim_start();
        // Skip pure comments for definition matching but not doc comments.
        if trimmed.starts_with("//") && !trimmed.starts_with("///") && !trimmed.starts_with("//!") {
            continue;
        }

        if let Some(result) = try_match_symbol_in_line(line, symbol, lang) {
            let (kind, conf, mut reasons) = result;
            reasons.push(format!(
                "matched {} pattern on line {}",
                kind_name(kind),
                line_idx + 1
            ));
            return Some((line_idx, kind, conf, reasons));
        }
    }
    None
}

fn classify_language(lang: &str) -> LanguageFamily {
    let lower = lang.to_lowercase();
    match lower.as_str() {
        "rust" | "rs" => LanguageFamily::Rust,
        "python" | "py" => LanguageFamily::Python,
        "javascript" | "js" | "typescript" | "ts" | "tsx" | "jsx" => LanguageFamily::JavaScript,
        "go" => LanguageFamily::Go,
        "java" => LanguageFamily::Java,
        "kotlin" | "kt" => LanguageFamily::Kotlin,
        "scala" | "sc" | "sbt" => LanguageFamily::Scala,
        "c" | "cpp" | "cc" | "cxx" | "c++" | "h" | "hpp" => LanguageFamily::Cpp,
        "csharp" | "cs" => LanguageFamily::CSharp,
        "ruby" | "rb" => LanguageFamily::Ruby,
        "php" => LanguageFamily::Php,
        "swift" => LanguageFamily::Swift,
        "markdown" | "md" => LanguageFamily::Markdown,
        "toml" => LanguageFamily::Toml,
        "yaml" | "yml" => LanguageFamily::Yaml,
        "json" => LanguageFamily::Json,
        "xml" | "html" | "htm" => LanguageFamily::Xml,
        "css" | "scss" | "less" => LanguageFamily::Css,
        _ => LanguageFamily::Unknown,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LanguageFamily {
    Rust,
    Python,
    JavaScript,
    Go,
    Java,
    Kotlin,
    Scala,
    Cpp,
    CSharp,
    Ruby,
    Php,
    Swift,
    Markdown,
    Toml,
    Yaml,
    Json,
    Xml,
    Css,
    Unknown,
}

fn try_match_symbol_in_line(
    line: &str,
    symbol: &str,
    lang: LanguageFamily,
) -> Option<(SymbolKind, SpanConfidence, Vec<String>)> {
    match lang {
        LanguageFamily::Rust => try_match_rust(line, symbol),
        LanguageFamily::Python => try_match_python(line, symbol),
        LanguageFamily::JavaScript => try_match_javascript(line, symbol),
        LanguageFamily::Go => try_match_go(line, symbol),
        LanguageFamily::Java
        | LanguageFamily::Kotlin
        | LanguageFamily::Scala
        | LanguageFamily::Cpp
        | LanguageFamily::CSharp
        | LanguageFamily::Ruby
        | LanguageFamily::Php
        | LanguageFamily::Swift => try_match_generic_brace(line, symbol),
        LanguageFamily::Markdown => None,
        LanguageFamily::Toml
        | LanguageFamily::Yaml
        | LanguageFamily::Json
        | LanguageFamily::Xml
        | LanguageFamily::Css
        | LanguageFamily::Unknown => None,
    }
}

fn try_match_rust(line: &str, symbol: &str) -> Option<(SymbolKind, SpanConfidence, Vec<String>)> {
    let checks: &[(&Regex, SymbolKind, &str)] = &[
        (&RUST_FN_RE, SymbolKind::Function, "rust fn"),
        (&RUST_STRUCT_RE, SymbolKind::Struct, "rust struct"),
        (&RUST_ENUM_RE, SymbolKind::Enum, "rust enum"),
        (&RUST_TRAIT_RE, SymbolKind::Trait, "rust trait"),
        (&RUST_IMPL_RE, SymbolKind::Struct, "rust impl"),
        (&RUST_MOD_RE, SymbolKind::Module, "rust mod"),
        (&RUST_MACRO_RE, SymbolKind::Macro, "rust macro_rules"),
        (&RUST_CONST_RE, SymbolKind::Constant, "rust const/static"),
        (&RUST_TYPE_RE, SymbolKind::TypeAlias, "rust type"),
    ];

    for (re, kind, label) in checks {
        if let Some(caps) = re.captures(line) {
            if let Some(name_match) = caps.get(1) {
                if name_match.as_str() == symbol {
                    let conf = if *kind == SymbolKind::Function
                        || *kind == SymbolKind::Struct
                        || *kind == SymbolKind::Enum
                        || *kind == SymbolKind::Trait
                    {
                        SpanConfidence::Exact
                    } else {
                        SpanConfidence::Strong
                    };
                    return Some((*kind, conf, vec![label.to_string()]));
                }
            }
        }
    }
    None
}

fn try_match_python(line: &str, symbol: &str) -> Option<(SymbolKind, SpanConfidence, Vec<String>)> {
    if let Some(caps) = PYTHON_CLASS_RE.captures(line) {
        if let Some(m) = caps.get(1) {
            if m.as_str() == symbol {
                return Some((
                    SymbolKind::Class,
                    SpanConfidence::Exact,
                    vec!["python class".to_string()],
                ));
            }
        }
    }
    if let Some(caps) = PYTHON_DEF_RE.captures(line) {
        if let Some(m) = caps.get(1) {
            if m.as_str() == symbol {
                return Some((
                    SymbolKind::Function,
                    SpanConfidence::Exact,
                    vec!["python def".to_string()],
                ));
            }
        }
    }
    None
}

fn try_match_javascript(
    line: &str,
    symbol: &str,
) -> Option<(SymbolKind, SpanConfidence, Vec<String>)> {
    let checks: &[(&Regex, SymbolKind, &str)] = &[
        (&JS_FUNCTION_RE, SymbolKind::Function, "js function"),
        (&JS_CLASS_RE, SymbolKind::Class, "js class"),
        (&JS_INTERFACE_RE, SymbolKind::Interface, "ts interface"),
        (&JS_TYPE_RE, SymbolKind::TypeAlias, "ts type"),
        (&JS_CONST_ARROW_RE, SymbolKind::Function, "js const arrow"),
    ];

    for (re, kind, label) in checks {
        if let Some(caps) = re.captures(line) {
            if let Some(m) = caps.get(1) {
                if m.as_str() == symbol {
                    let conf = if *kind == SymbolKind::Function || *kind == SymbolKind::Class {
                        SpanConfidence::Exact
                    } else {
                        SpanConfidence::Strong
                    };
                    return Some((*kind, conf, vec![label.to_string()]));
                }
            }
        }
    }
    None
}

fn try_match_go(line: &str, symbol: &str) -> Option<(SymbolKind, SpanConfidence, Vec<String>)> {
    if let Some(caps) = GO_TYPE_RE.captures(line) {
        if let Some(m) = caps.get(1) {
            if m.as_str() == symbol {
                return Some((
                    SymbolKind::Struct,
                    SpanConfidence::Exact,
                    vec!["go type".to_string()],
                ));
            }
        }
    }
    if let Some(caps) = GO_FUNC_RE.captures(line) {
        if let Some(m) = caps.get(1) {
            if m.as_str() == symbol {
                return Some((
                    SymbolKind::Function,
                    SpanConfidence::Exact,
                    vec!["go func".to_string()],
                ));
            }
        }
    }
    None
}

fn try_match_generic_brace(
    line: &str,
    symbol: &str,
) -> Option<(SymbolKind, SpanConfidence, Vec<String>)> {
    if let Some(caps) = JAVA_KW_RE.captures(line) {
        if let Some(m) = caps.get(1) {
            if m.as_str() == symbol {
                return Some((
                    SymbolKind::Class,
                    SpanConfidence::Strong,
                    vec!["generic class/interface".to_string()],
                ));
            }
        }
    }
    if let Some(caps) = CPP_STRUCT_RE.captures(line) {
        if let Some(m) = caps.get(1) {
            if m.as_str() == symbol {
                return Some((
                    SymbolKind::Struct,
                    SpanConfidence::Weak,
                    vec!["generic struct/class".to_string()],
                ));
            }
        }
    }
    None
}

fn kind_name(kind: SymbolKind) -> &'static str {
    kind.as_str()
}

fn find_match_text_line(all_lines: &[String], match_text: &str) -> Option<(usize, Vec<String>)> {
    let needle = match_text.to_ascii_lowercase();
    for (idx, line) in all_lines.iter().enumerate() {
        if line.to_ascii_lowercase().contains(&needle) {
            return Some((idx, vec![]));
        }
    }
    None
}

/// Includes immediately preceding doc comments, attributes, and decorators.
fn expand_to_enclosing_block(
    all_lines: &[String],
    line_idx: usize,
    language: &str,
) -> (usize, usize) {
    let lang = classify_language(language);
    match lang {
        LanguageFamily::Rust => expand_brace_block_with_attrs(all_lines, line_idx),
        LanguageFamily::Python => expand_indentation_block(all_lines, line_idx),
        LanguageFamily::JavaScript => expand_statement_block(all_lines, line_idx),
        LanguageFamily::Go => expand_brace_block(all_lines, line_idx),
        LanguageFamily::Java
        | LanguageFamily::Kotlin
        | LanguageFamily::Scala
        | LanguageFamily::Cpp
        | LanguageFamily::CSharp
        | LanguageFamily::Ruby
        | LanguageFamily::Php
        | LanguageFamily::Swift => expand_brace_block(all_lines, line_idx),
        LanguageFamily::Markdown => expand_markdown_heading(all_lines, line_idx),
        LanguageFamily::Toml => expand_toml_table(all_lines, line_idx),
        LanguageFamily::Yaml => expand_yaml_key(all_lines, line_idx),
        _ => expand_brace_block(all_lines, line_idx),
    }
}

/// Includes immediately preceding Rust attributes and doc comments.
fn expand_brace_block_with_attrs(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    let (mut start, end) = expand_brace_block(all_lines, line_idx);

    while start > 0 {
        let prev = start - 1;
        let trimmed = all_lines[prev].trim();
        if trimmed.starts_with("#[")
            || trimmed.starts_with("#![")
            || trimmed.starts_with("///")
            || trimmed.starts_with("//!")
        {
            start = prev;
        } else {
            break;
        }
    }

    (start, end)
}

fn expand_brace_block(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let total = all_lines.len();

    let mut depth: i32 = 0;
    let mut start = line_idx;
    for i in (0..=line_idx).rev() {
        let line = &all_lines[i];
        for ch in line.chars().rev() {
            match ch {
                '}' => depth += 1,
                '{' => {
                    depth -= 1;
                    if depth < 0 {
                        start = i;
                        break;
                    }
                }
                _ => {}
            }
        }
        if depth < 0 {
            break;
        }
    }

    let mut depth: i32 = 0;
    let mut end = start;
    for (i, line) in all_lines.iter().enumerate().skip(start) {
        for ch in line.chars() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i;
                        break;
                    }
                }
                _ => {}
            }
        }
        if depth == 0 {
            break;
        }
    }

    if depth != 0 {
        end = total.saturating_sub(1);
    }

    (start, end)
}

fn is_python_block_header(trimmed: &str) -> bool {
    trimmed.starts_with("def ")
        || trimmed.starts_with("async def ")
        || trimmed.starts_with("class ")
}

/// Includes immediately preceding Python decorators.
fn expand_indentation_block(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let target_line = all_lines.get(line_idx).map_or("", String::as_str);
    let target_indent = count_indent(target_line);
    let target_header =
        is_python_block_header(target_line.trim()).then_some((line_idx, target_indent));
    let mut header = target_header;
    if header.is_none() {
        let mut min_indent = target_indent;
        for i in (0..line_idx).rev() {
            let Some(line) = all_lines.get(i) else {
                continue;
            };
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let indent = count_indent(line);
            if is_python_block_header(trimmed) && indent < min_indent {
                header = Some((i, indent));
                break;
            }
            min_indent = min_indent.min(indent);
        }
    }

    if let Some((header_idx, header_indent)) = header {
        let mut start = header_idx;
        while start > 0 {
            let prev = start - 1;
            let Some(line) = all_lines.get(prev) else {
                break;
            };
            let trimmed = line.trim();
            if trimmed.starts_with('@') || trimmed.starts_with('#') {
                start = prev;
            } else {
                break;
            }
        }

        let mut end = header_idx;
        for (i, line) in all_lines.iter().enumerate().skip(header_idx + 1) {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if count_indent(line) <= header_indent {
                break;
            }
            end = i;
        }
        return (start, end);
    }

    let base_indent = target_indent;

    let mut start = line_idx;
    for i in (0..line_idx).rev() {
        let line = &all_lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('@') || trimmed.starts_with('#') {
            start = i;
            continue;
        }
        let indent = count_indent(line);
        if indent > base_indent {
            continue;
        }
        start = i + 1;
        break;
    }

    while start > 0 {
        let prev = start - 1;
        let trimmed = all_lines[prev].trim();
        if trimmed.starts_with('@') || trimmed.starts_with('#') {
            start = prev;
        } else {
            break;
        }
    }

    let mut end = line_idx;
    let mut last_content = line_idx;
    for (i, line) in all_lines.iter().enumerate().skip(line_idx + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = count_indent(line);
        if indent <= base_indent {
            end = last_content;
            return (start, end);
        }
        last_content = i;
        end = i;
    }

    if end < start {
        end = start;
    }

    (start, end)
}

/// Falls back to statement boundaries for arrow expressions without braces.
fn expand_statement_block(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let file_has_braces = all_lines.iter().any(|l| l.contains('{') || l.contains('}'));

    if file_has_braces {
        return expand_brace_block(all_lines, line_idx);
    }

    let mut start = line_idx;
    for i in (0..line_idx).rev() {
        let trimmed = all_lines[i].trim();
        if trimmed.is_empty()
            || trimmed.ends_with(';')
            || trimmed.ends_with('}')
            || trimmed.ends_with('{')
        {
            break;
        }
        start = i;
    }

    let current_trimmed = all_lines[line_idx].trim();
    if current_trimmed.ends_with(';')
        || current_trimmed.ends_with('}')
        || current_trimmed.ends_with('{')
    {
        return (start, line_idx);
    }

    let mut end = line_idx;
    for (i, line) in all_lines.iter().enumerate().skip(line_idx + 1) {
        let trimmed = line.trim();
        if trimmed.ends_with(';') || trimmed == "}" || trimmed == "{" {
            end = i;
            break;
        }
        if trimmed.is_empty() {
            break;
        }
        end = i;
    }

    (start, end)
}

fn count_indent(line: &str) -> usize {
    let mut indent = 0usize;
    for c in line.chars() {
        if c == ' ' {
            indent += 1;
        } else if c == '\t' {
            indent += 4;
        } else {
            break;
        }
    }
    indent
}

/// A section ends before the next heading of the same or higher level.
fn expand_markdown_heading(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let total = all_lines.len();

    let current_level = {
        let caps = MARKDOWN_HEADING_RE.captures(&all_lines[line_idx]);
        caps.and_then(|c| c.get(1))
            .map(|g| g.as_str().len())
            .unwrap_or(6)
    };

    let start = line_idx;

    let mut end = total.saturating_sub(1);
    for (i, line) in all_lines.iter().enumerate().skip(line_idx + 1) {
        if let Some(caps) = MARKDOWN_HEADING_RE.captures(line) {
            let level = caps.get(1).map(|g| g.as_str().len()).unwrap_or(6);
            if level <= current_level {
                end = i - 1;
                break;
            }
        }
    }

    (start, end)
}

fn expand_toml_table(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let total = all_lines.len();

    let mut start = line_idx;
    for i in (0..=line_idx).rev() {
        let trimmed = all_lines[i].trim();
        if TOML_TABLE_RE.is_match(trimmed) {
            start = i;
            break;
        }
    }

    let mut end = total.saturating_sub(1);
    for (i, line) in all_lines.iter().enumerate().skip(start + 1) {
        let trimmed = line.trim();
        if TOML_TABLE_RE.is_match(trimmed) {
            end = i - 1;
            break;
        }
    }

    while end > start && all_lines[end].trim().is_empty() {
        end -= 1;
    }

    (start, end)
}

fn expand_yaml_key(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let mut start = line_idx;
    for i in (0..=line_idx).rev() {
        let line = &all_lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = count_indent(line);
        let original_indent = count_indent(&all_lines[line_idx]);
        if indent < original_indent {
            start = i;
            break;
        }
        if indent == original_indent && i < line_idx {
            start = i + 1;
            break;
        }
    }

    let base_indent = count_indent(&all_lines[start]);

    let mut end = start;
    let mut last_content = start;
    for (i, line) in all_lines.iter().enumerate().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let indent = count_indent(line);
        if indent <= base_indent {
            end = last_content;
            return (start, end);
        }
        last_content = i;
        end = i;
    }

    while end > start && all_lines[end].trim().is_empty() {
        end -= 1;
    }

    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(s: &str) -> Vec<String> {
        s.lines().map(String::from).collect()
    }

    #[test]
    fn clamp_and_truncate_saturates_line_numbers_and_ranges() {
        let mut reasons = Vec::new();
        assert_eq!(
            clamp_and_truncate(usize::MAX, usize::MAX, None, &mut reasons),
            (u32::MAX, u32::MAX, false)
        );

        let mut reasons = Vec::new();
        assert_eq!(
            clamp_and_truncate(10, 5, Some(3), &mut reasons),
            (6, 8, true)
        );
    }

    #[test]
    fn explicit_range_expansion_handles_extreme_line_numbers() {
        let input: Vec<String> = (1..=50).map(|i| format!("line {i}")).collect();
        let span = select_span(
            &input,
            None,
            None,
            None,
            None,
            Some(u32::MAX),
            Some(u32::MAX),
            true,
            None,
        )
        .expect("span should be selected without overflow");
        assert_eq!(
            span.selection_kind,
            SpanSelectionKind::ExpandedExplicitRange
        );
        assert!(span.line_start >= 1);
        assert!(span.line_end <= 50);
    }

    #[test]
    fn single_bound_explicit_ranges_select_to_file_end_and_from_file_start() {
        let input: Vec<String> = (1..=10).map(|i| format!("line {i}")).collect();
        let tail = select_span(&input, None, None, None, None, Some(4), None, false, None)
            .expect("start-only range");
        assert_eq!(tail.selection_kind, SpanSelectionKind::ExplicitRange);
        assert_eq!((tail.line_start, tail.line_end), (4, 10));
        let head = select_span(&input, None, None, None, None, None, Some(3), false, None)
            .expect("end-only range");
        assert_eq!(head.selection_kind, SpanSelectionKind::ExplicitRange);
        assert_eq!((head.line_start, head.line_end), (1, 3));
    }

    #[test]
    fn rust_fn_with_attrs_and_docs() {
        let input = lines(
            "#[cfg(test)]\n\
             /// A test helper.\n\
             /// Does important things.\n\
             fn helper() {\n\
             \x20   let x = 1;\n\
             \x20   let y = 2;\n\
             }\n\
             \n\
             fn other() {}",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("helper"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1); // #[cfg(test)]
        assert_eq!(span.line_end, 7); // }
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
        assert_eq!(span.symbol.as_deref(), Some("helper"));
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
        assert_eq!(span.confidence, SpanConfidence::Exact);
        assert!(span.expanded);
    }

    #[test]
    fn rust_struct_expansion() {
        let input = lines(
            "/// My struct.\n\
             #[derive(Debug)]\n\
             struct Foo {\n\
             \x20   field: i32,\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("Foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1); // doc comment
        assert_eq!(span.line_end, 5); // }
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Struct));
    }

    #[test]
    fn rust_impl_method() {
        let input = lines(
            "impl MyStruct {\n\
             \x20   fn method(&self) {\n\
             \x20       let x = 1;\n\
             \x20   }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("method"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 2); // fn method
        assert_eq!(span.line_end, 4); // }
        assert_eq!(span.symbol.as_deref(), Some("method"));
    }

    #[test]
    fn rust_trait_expansion() {
        let input = lines(
            "/// Trait docs.\n\
             trait Foo {\n\
             \x20   fn bar(&self);\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("Foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Trait));
    }

    #[test]
    fn rust_macro_rules() {
        let input = lines(
            "macro_rules! my_macro {\n\
             \x20   ($($t:tt)*) => {\n\
             \x20       // ...\n\
             \x20   };\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("my_macro"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 5);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Macro));
    }

    #[test]
    fn rust_const_expansion() {
        let input = lines("const MAX_SIZE: usize = 1024;");
        let span = select_span(
            &input,
            Some("rust"),
            Some("MAX_SIZE"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 1);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Constant));
    }

    #[test]
    fn symbol_matching_is_case_sensitive() {
        assert!(try_match_rust("fn Foo() {}", "foo").is_none());
        assert!(try_match_python("def Foo():", "foo").is_none());
        assert!(try_match_javascript("function Foo() {}", "foo").is_none());
        assert!(try_match_generic_brace("class Foo {}", "foo").is_none());
    }

    #[test]
    fn python_class_expansion() {
        let input = lines(
            "@dataclass\n\
             class User:\n\
             \x20   name: str\n\
             \x20   age: int\n\
             \n\
             \x20   def greet(self) -> str:\n\
             \x20       return f\"Hello, {self.name}\"",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("User"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1); // @dataclass
        assert_eq!(span.line_end, 7); // return ...
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Class));
    }

    #[test]
    fn python_def_expansion() {
        let input = lines(
            "def hello():\n\
             \x20   print('hi')\n\
             \x20   return True\n\
             \n\
             def world():\n\
             \x20   print('world')",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("hello"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn python_async_def() {
        let input = lines(
            "async def fetch_data():\n\
             \x20   async with aiohttp.get(url) as resp:\n\
             \x20       return await resp.json()",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("fetch_data"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn python_multi_decorator() {
        let input = lines(
            "@staticmethod\n\
             @retry(max_attempts=3)\n\
             def fetchData():\n\
             \x20   return requests.get(url)",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("fetchData"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1); // @staticmethod
        assert_eq!(span.line_end, 4); // return ...
    }

    #[test]
    fn python_nested_indentation() {
        let input = lines(
            "class Outer:\n\
             \x20   def method(self):\n\
             \x20       if True:\n\
             \x20           x = 1\n\
             \x20           y = 2\n\
             \x20   def other(self):\n\
             \x20       pass",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("method"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 2);
        assert_eq!(span.line_end, 5);
    }

    #[test]
    fn js_function_expansion() {
        let input = lines(
            "export function handler(req, res) {\n\
             \x20   const data = req.body;\n\
             \x20   res.send(data);\n\
             }",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("handler"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn js_arrow_function_const() {
        let input = lines(
            "const handleClick = (event) => {\n\
             \x20   event.preventDefault();\n\
             \x20   console.log('clicked');\n\
             };",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("handleClick"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn ts_interface_expansion() {
        let input = lines(
            "export interface Config {\n\
             \x20   host: string;\n\
             \x20   port: number;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("typescript"),
            Some("Config"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Interface));
    }

    #[test]
    fn js_class_expansion() {
        let input = lines(
            "class EventEmitter {\n\
             \x20   constructor() {\n\
             \x20       this.listeners = [];\n\
             \x20   }\n\
             \n\
             \x20   on(event, fn) {\n\
             \x20       this.listeners.push(fn);\n\
             \x20   }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("EventEmitter"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 9);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Class));
    }

    #[test]
    fn js_arrow_function_no_braces() {
        let input = lines(
            "const add = (a, b) => a + b;\n\
             \n\
             const result = add(1, 2);",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("add"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 1);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn js_arrow_function_no_braces_among_statements() {
        let input = lines(
            "const x = 1;\n\
             const add = (a, b) => a + b;\n\
             const y = 2;",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("add"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 2);
        assert_eq!(span.line_end, 2);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn js_arrow_function_no_braces_multiline() {
        let input = lines(
            "const pipe = (f, g) =>\n\
             \x20 (x) => g(f(x));\n\
             \n\
             export default pipe;",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("pipe"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 2);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn js_const_var_in_block() {
        let input = lines(
            "function setup() {\n\
             \x20   const handler = (e) => e.target.value;\n\
             \x20   return handler;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("javascript"),
            Some("handler"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
    }

    #[test]
    fn go_func_expansion() {
        let input = lines(
            "func serve(addr string) error {\n\
             \x20   ln, err := net.Listen(\"tcp\", addr)\n\
             \x20   if err != nil {\n\
             \x20       return err\n\
             \x20   }\n\
             \x20   return http.Serve(ln, nil)\n\
             }",
        );
        let span = select_span(
            &input,
            Some("go"),
            Some("serve"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 7);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn go_type_struct_expansion() {
        let input = lines(
            "type Server struct {\n\
             \x20   addr string\n\
             \x20   port int\n\
             }",
        );
        let span = select_span(
            &input,
            Some("go"),
            Some("Server"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Struct));
    }

    #[test]
    fn go_method_expansion() {
        let input = lines(
            "func (s *Server) Listen() error {\n\
             \x20   ln, err := net.Listen(\"tcp\", s.addr)\n\
             \x20   return err\n\
             }",
        );
        let span = select_span(
            &input,
            Some("go"),
            Some("Listen"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    }

    #[test]
    fn markdown_heading_section() {
        let input = lines(
            "# Title\n\
             Some intro.\n\
             \n\
             ## Section A\n\
             Content A.\n\
             More content.\n\
             \n\
             ## Section B\n\
             Content B.",
        );
        let span = select_span(
            &input,
            Some("markdown"),
            None,
            None,
            None,
            Some(4), // "## Section A"
            Some(4),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 4);
        assert_eq!(span.line_end, 7); // before "## Section B"
        assert_eq!(
            span.selection_kind,
            SpanSelectionKind::ExpandedExplicitRange
        );
    }

    #[test]
    fn markdown_heading_to_eof() {
        let input = lines(
            "# Title\n\
             \n\
             ## Last Section\n\
             Content here.\n\
             More content.",
        );
        let span = select_span(
            &input,
            Some("markdown"),
            None,
            None,
            None,
            Some(3),
            Some(3),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 3);
        assert_eq!(span.line_end, 5);
    }

    #[test]
    fn markdown_nested_heading_level() {
        let input = lines(
            "# Top\n\
             content\n\
             ## Sub A\n\
             sub content\n\
             ## Sub B\n\
             more content\n\
             # Top Two\n\
             other",
        );
        let span = select_span(
            &input,
            Some("markdown"),
            None,
            None,
            None,
            Some(3),
            Some(3),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 3);
        assert_eq!(span.line_end, 4);
    }

    #[test]
    fn match_text_fallback() {
        let input = lines(
            "line one\n\
             line two\n\
             the answer is 42 here\n\
             line four",
        );
        let span = select_span(
            &input,
            Some("rust"),
            None,
            None,
            Some("answer is 42"),
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
        assert_eq!(span.confidence, SpanConfidence::Strong);
        assert!(span.expanded);
    }

    #[test]
    fn match_text_case_insensitive() {
        let input = lines("Hello World\nfoo bar");
        let span = select_span(
            &input,
            None,
            None,
            None,
            Some("hello world"),
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 2);
        assert!(span.expanded);
    }

    #[test]
    fn max_block_lines_truncation() {
        let input = lines(
            "fn big() {\n\
             \x20   let a = 1;\n\
             \x20   let b = 2;\n\
             \x20   let c = 3;\n\
             \x20   let d = 4;\n\
             \x20   let e = 5;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("big"),
            None,
            None,
            None,
            None,
            true,
            Some(3),
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3); // 1 + 3 - 1 = 3
        assert!(span.truncated_by_max_block_lines);
        assert!(span.reasons.iter().any(|r| r.contains("truncated")));
    }

    #[test]
    fn max_block_lines_no_truncation_when_within_limit() {
        let input = lines(
            "fn small() {\n\
             \x20   let x = 1;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("small"),
            None,
            None,
            None,
            None,
            true,
            Some(10),
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
        assert!(!span.truncated_by_max_block_lines);
    }

    #[test]
    fn whole_file_respects_max_block_lines() {
        let input = lines("a\nb\nc\nd\ne");
        let span = select_span(&input, None, None, None, None, None, None, true, Some(3)).unwrap();
        assert_eq!(span.selection_kind, SpanSelectionKind::WholeFileBounded);
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
        assert!(span.truncated_by_max_block_lines);
    }

    #[test]
    fn explicit_range_no_expansion() {
        let input = lines(
            "fn foo() {\n\
             \x20   let a = 1;\n\
             \x20   let b = 2;\n\
             \x20   let c = 3;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            None,
            None,
            None,
            Some(2),
            Some(3),
            false,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 2);
        assert_eq!(span.line_end, 3);
        assert_eq!(span.selection_kind, SpanSelectionKind::ExplicitRange);
        assert!(!span.expanded);
        assert_eq!(span.confidence, SpanConfidence::Exact);
    }

    #[test]
    fn explicit_range_with_expansion() {
        let input = lines(
            "fn foo() {\n\
             \x20   let a = 1;\n\
             \x20   let b = 2;\n\
             \x20   let c = 3;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            None,
            None,
            None,
            Some(2),
            Some(3),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 5);
        assert_eq!(
            span.selection_kind,
            SpanSelectionKind::ExpandedExplicitRange
        );
        assert!(span.expanded);
    }

    #[test]
    fn explicit_python_range_expands_to_enclosing_block() {
        let input = lines(
            "class Outer:\n\
             \x20   def method(self):\n\
             \x20       if True:\n\
             \x20           x = 1\n\
             \x20           y = 2\n\
             \x20   def other(self):\n\
             \x20       pass",
        );
        let span = select_span(
            &input,
            Some("python"),
            None,
            None,
            None,
            Some(4),
            Some(5),
            true,
            None,
        )
        .unwrap();
        assert_eq!(
            span.selection_kind,
            SpanSelectionKind::ExpandedExplicitRange
        );
        assert_eq!(span.line_start, 2);
        assert_eq!(span.line_end, 5);

        let preserved = select_span(
            &input,
            Some("python"),
            None,
            None,
            None,
            Some(1),
            Some(4),
            true,
            None,
        )
        .unwrap();
        assert!(preserved.line_start <= 1);
        assert_eq!(preserved.line_start, 1);
        assert_eq!(preserved.line_end, 5);
    }

    #[test]
    fn explicit_range_clamped_to_file_bounds() {
        let input = lines("a\nb\nc");
        let span = select_span(
            &input,
            None,
            None,
            None,
            None,
            Some(0),
            Some(99),
            false,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn missing_symbol_returns_whole_file() {
        let input = lines(
            "fn foo() {\n\
             \x20   let x = 1;\n\
             }",
        );
        let result = select_span(
            &input,
            Some("rust"),
            Some("nonexistent"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn missing_match_text_returns_whole_file() {
        let input = lines("hello\nworld");
        let result = select_span(
            &input,
            None,
            None,
            None,
            Some("zzz not found"),
            None,
            None,
            true,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn no_inputs_returns_whole_file() {
        let input = lines("line 1\nline 2\nline 3");
        let span = select_span(&input, None, None, None, None, None, None, true, None).unwrap();
        assert_eq!(span.selection_kind, SpanSelectionKind::WholeFileBounded);
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn symbol_not_found_falls_through_to_match_text() {
        let input = lines(
            "fn foo() {\n\
             \x20   let x = 42;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("nonexistent"),
            None,
            Some("let x = 42"),
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn empty_file_returns_none() {
        let input: Vec<String> = vec![];
        let result = select_span(
            &input,
            Some("rust"),
            Some("foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn toml_table_expansion() {
        let input = lines(
            "[package]\n\
             name = \"foo\"\n\
             version = \"1.0\"\n\
             \n\
             [dependencies]\n\
             serde = \"1\"",
        );
        let span = select_span(
            &input,
            Some("toml"),
            None,
            None,
            None,
            Some(1),
            Some(1),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn toml_nested_table() {
        let input = lines(
            "[package]\n\
             name = \"foo\"\n\
             \n\
             [dependencies]\n\
             serde = \"1\"",
        );
        let span = select_span(
            &input,
            Some("toml"),
            None,
            None,
            None,
            Some(2),
            Some(2),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 2);
    }

    #[test]
    fn yaml_key_expansion() {
        let input = lines(
            "server:\n\
             \x20  host: localhost\n\
             \x20  port: 8080\n\
             \n\
             logging:\n\
             \x20  level: info",
        );
        let span = select_span(
            &input,
            Some("yaml"),
            None,
            None,
            None,
            Some(1),
            Some(1),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn yaml_nested_key() {
        let input = lines(
            "server:\n\
             \x20  host: localhost\n\
             \x20  port: 8080\n\
             logging:\n\
             \x20  level: info",
        );
        let span = select_span(
            &input,
            Some("yaml"),
            None,
            None,
            None,
            Some(2),
            Some(2),
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 3);
    }

    #[test]
    fn java_class_expansion() {
        let input = lines(
            "public class Server {\n\
             \x20   private int port;\n\
             \n\
             \x20   public void start() {\n\
             \x20       // ...\n\
             \x20   }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("java"),
            Some("Server"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 7);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Class));
        assert_eq!(span.confidence, SpanConfidence::Strong);
    }

    #[test]
    fn unknown_language_returns_none_for_symbol() {
        let input = lines(
            "fn foo() {\n\
             \x20   let x = 1;\n\
             }",
        );
        let result = select_span(
            &input,
            Some("unknown_lang"),
            Some("foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn rust_nested_braces() {
        let input = lines(
            "fn outer() {\n\
             \x20   if true {\n\
             \x20       fn inner() {\n\
             \x20           let x = 1;\n\
             \x20       }\n\
             \x20   }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("inner"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 3);
        assert_eq!(span.line_end, 5);
    }

    #[test]
    fn rust_enum_expansion() {
        let input = lines(
            "#[derive(Clone)]\n\
             enum Color {\n\
             \x20   Red,\n\
             \x20   Green,\n\
             \x20   Blue,\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("Color"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 6);
        assert_eq!(span.symbol_kind, Some(SymbolKind::Enum));
    }

    #[test]
    fn selected_span_serializes_snake_case() {
        let span = SelectedSpan {
            line_start: 1,
            line_end: 10,
            selection_kind: SpanSelectionKind::SymbolDefinition,
            symbol: Some("foo".to_string()),
            symbol_kind: Some(SymbolKind::Function),
            confidence: SpanConfidence::Exact,
            reasons: vec!["test".to_string()],
            expanded: true,
            truncated_by_max_block_lines: false,
        };
        let json = serde_json::to_value(&span).unwrap();
        assert_eq!(json["selection_kind"], "symbol_definition");
        assert_eq!(json["confidence"], "exact");
        assert_eq!(json["symbol"], "foo");
        assert_eq!(json["symbol_kind"], "function");
        assert_eq!(json["expanded"], true);
        assert_eq!(json["truncated_by_max_block_lines"], false);
    }

    #[test]
    fn selected_span_default_unknown() {
        let span = SelectedSpan {
            line_start: 1,
            line_end: 1,
            selection_kind: SpanSelectionKind::default(),
            symbol: None,
            symbol_kind: None,
            confidence: SpanConfidence::default(),
            reasons: vec![],
            expanded: false,
            truncated_by_max_block_lines: false,
        };
        assert_eq!(span.selection_kind, SpanSelectionKind::WholeFileBounded);
        assert_eq!(span.confidence, SpanConfidence::Unknown);
    }

    #[test]
    fn scala_class_expansion() {
        let input = lines(
            "class Foo {\n\
             \x20 def bar(): Unit = {\n\
             \x20   println(\"hello\")\n\
             \x20 }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("scala"),
            Some("Foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 5);
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    }

    #[test]
    fn scala_class_with_methods() {
        let input = lines(
            "class Server {\n\
             \x20 def start(): Unit = {\n\
             \x20   println(\"hello\")\n\
             \x20 }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("scala"),
            Some("Server"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    }

    #[test]
    fn python_comment_above_def() {
        let input = lines(
            "# This function computes the answer\n\
             # It is very important\n\
             def compute():\n\
             \x20 return 42",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("compute"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    }

    #[test]
    fn python_decorator_and_comment_above_def() {
        let input = lines(
            "# Module-level helper\n\
             @staticmethod\n\
             # A decorated function\n\
             def helper():\n\
             \x20 pass",
        );
        let span = select_span(
            &input,
            Some("python"),
            Some("helper"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 5);
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    }

    #[test]
    fn match_text_respects_max_block_lines() {
        let input = lines(
            "line 1\n\
             line 2\n\
             line 3\n\
             line 4\n\
             the needle is here\n\
             line 6\n\
             line 7\n\
             line 8\n\
             line 9\n\
             line 10",
        );
        let span = select_span(
            &input,
            None,
            None,
            None,
            Some("needle is here"),
            None,
            None,
            true,
            Some(4),
        )
        .unwrap();
        assert_eq!(span.line_start, 3);
        assert_eq!(span.line_end, 6);
        assert!(span.truncated_by_max_block_lines);
    }

    #[test]
    fn malformed_unbalanced_braces_do_not_panic() {
        let input = lines(
            "fn foo() {\n\
             \x20\x20let x = 1;\n\
             \x20\x20let y = 2;\n\
             \x20\x20// missing closing brace\n\
             \x20\x20let z = 3;",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(span.is_some(), "unbalanced braces should not return None");
        let span = span.unwrap();
        assert!(
            span.line_start >= 1,
            "line_start should be >= 1, got {}",
            span.line_start
        );
        assert!(
            span.line_end <= input.len() as u32,
            "line_end should be <= total lines, got {}",
            span.line_end
        );
    }

    #[test]
    fn malformed_only_closing_braces() {
        let input = lines(
            "fn foo() {\n\
             \x20\x20let x = 1;\n\
             }\n\
             }\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("foo"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(
            span.is_some(),
            "extra closing braces should not return None"
        );
        let span = span.unwrap();
        assert!(span.line_start >= 1);
        assert!(span.line_end <= input.len() as u32);
    }

    #[test]
    fn malformed_empty_file_returns_none() {
        let input: Vec<String> = vec![];
        let span = select_span(&input, None, None, None, None, None, None, false, None);
        assert!(span.is_none(), "empty file should return None");
    }

    #[test]
    fn utf8_multibyte_preserves_line_boundaries() {
        let input = lines(
            "fn hello() {\n\
             \x20\x20println!(\"\u{1f600}\");\n\
             \x20\x20let \u{00e9} = 42;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("hello"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.line_end, 4);
        assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    }

    #[test]
    fn utf8_cjk_characters_in_match_text() {
        let input = lines(
            "// \u{4f60}\u{597d}\u{4e16}\u{754c}\n\
             fn greet() {\n\
             \x20\x20println!(\"hello\");\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            None,
            None,
            Some("\u{4f60}\u{597d}"),
            None,
            None,
            true,
            None,
        );
        assert!(span.is_some(), "UTF-8 match text should be found");
        let span = span.unwrap();
        assert_eq!(span.line_start, 1);
        assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
    }

    #[test]
    fn missing_symbol_returns_none() {
        let input = lines(
            "fn foo() {\n\
             \x20\x20let x = 1;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("nonexistent_function"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(
            span.is_none(),
            "missing symbol should return None, not a span"
        );
    }

    #[test]
    fn missing_symbol_with_match_text_fallback() {
        let input = lines(
            "fn foo() {\n\
             \x20\x20let x = 1;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("nonexistent"),
            None,
            Some("let x"),
            None,
            None,
            true,
            None,
        );
        assert!(
            span.is_some(),
            "missing symbol with match_text fallback should return a span"
        );
        let span = span.unwrap();
        assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
    }

    #[test]
    fn max_block_lines_truncates_large_block() {
        let input = lines(
            "fn big() {\n\
             \x20\x20let a = 1;\n\
             \x20\x20let b = 2;\n\
             \x20\x20let c = 3;\n\
             \x20\x20let d = 4;\n\
             \x20\x20let e = 5;\n\
             \x20\x20let f = 6;\n\
             \x20\x20let g = 7;\n\
             \x20\x20let h = 8;\n\
             \x20\x20let i = 9;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("big"),
            None,
            None,
            None,
            None,
            true,
            Some(3), // max 3 lines
        )
        .unwrap();
        let line_count = span.line_end - span.line_start + 1;
        assert!(
            line_count <= 3,
            "should truncate to max_block_lines=3, got {line_count} lines"
        );
        assert!(span.truncated_by_max_block_lines);
    }

    #[test]
    fn symbol_in_comment_not_matched_as_definition() {
        let input = lines(
            "// fn helper() {}\n\
             fn actual() {\n\
             \x20\x20let x = 1;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("helper"),
            None,
            None,
            None,
            None,
            true,
            None,
        );
        assert!(
            span.is_none(),
            "symbol in comment should not match as definition"
        );
    }

    #[test]
    fn doc_comment_above_fn_is_included_in_expansion() {
        let input = lines(
            "/// This is a doc comment.\n\
             /// It describes the function.\n\
             fn documented() {\n\
             \x20\x20let x = 1;\n\
             }",
        );
        let span = select_span(
            &input,
            Some("rust"),
            Some("documented"),
            None,
            None,
            None,
            None,
            true,
            None,
        )
        .unwrap();
        assert_eq!(span.line_start, 1, "doc comments should be included");
        assert_eq!(span.line_end, 5);
    }
}

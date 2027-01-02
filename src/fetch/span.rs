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

fn markdown_heading_levels(all_lines: &[String]) -> Vec<Option<usize>> {
    let mut levels = Vec::with_capacity(all_lines.len());
    let mut fence: Option<(u8, usize)> = None;
    for line in all_lines {
        if let Some((marker, min_len)) = fence {
            if is_markdown_closing_fence(line, marker, min_len) {
                fence = None;
            }
            levels.push(None);
            continue;
        }
        if let Some(opened) = markdown_fence_opening(line) {
            fence = Some(opened);
            levels.push(None);
            continue;
        }
        let level = MARKDOWN_HEADING_RE
            .captures(line)
            .and_then(|caps| caps.get(1))
            .map(|group| group.as_str().len());
        levels.push(level);
    }
    levels
}

fn markdown_fence_opening(line: &str) -> Option<(u8, usize)> {
    let bytes = line.as_bytes();
    let mut indent = 0usize;
    while indent < bytes.len() && indent < 4 && bytes[indent] == b' ' {
        indent += 1;
    }
    if indent >= 4 {
        return None;
    }
    let marker = *bytes.get(indent)?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let mut end = indent;
    while end < bytes.len() && bytes[end] == marker {
        end += 1;
    }
    if end - indent < 3 {
        return None;
    }
    if marker == b'`' && bytes[end..].contains(&b'`') {
        return None;
    }
    Some((marker, end - indent))
}

fn is_markdown_closing_fence(line: &str, marker: u8, min_len: usize) -> bool {
    let bytes = line.as_bytes();
    let mut indent = 0usize;
    while indent < bytes.len() && indent < 4 && bytes[indent] == b' ' {
        indent += 1;
    }
    if indent >= 4 {
        return false;
    }
    let mut end = indent;
    while end < bytes.len() && bytes[end] == marker {
        end += 1;
    }
    end - indent >= min_len
        && bytes[end..]
            .iter()
            .all(|byte| *byte == b' ' || *byte == b'\t')
}

/// A section ends before the next heading of the same or higher level.
fn expand_markdown_heading(all_lines: &[String], line_idx: usize) -> (usize, usize) {
    if all_lines.is_empty() {
        return (0, 0);
    }

    let total = all_lines.len();
    let line_idx = line_idx.min(total.saturating_sub(1));
    let levels = markdown_heading_levels(all_lines);
    let (start, current_level) = match levels.get(line_idx).copied().flatten() {
        Some(level) => (line_idx, level),
        None => levels
            .iter()
            .enumerate()
            .take(line_idx)
            .rev()
            .find_map(|(idx, level)| level.map(|level| (idx, level)))
            .unwrap_or((line_idx, 6)),
    };

    let mut end = total.saturating_sub(1);
    for (i, level) in levels.iter().enumerate().skip(start + 1) {
        if let Some(level) = *level {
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

    let original_indent = count_indent(&all_lines[line_idx]);
    let mut start = line_idx;
    for i in (0..line_idx).rev() {
        let line = &all_lines[i];
        if line.trim().is_empty() {
            continue;
        }
        if count_indent(line) < original_indent {
            start = i;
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
#[path = "span_expansion_tests.rs"]
mod expansion_tests;

#[cfg(test)]
#[path = "span_selection_tests.rs"]
mod selection_tests;

//! Classifies fetched content for extraction and rendering.
//! See `architecture/fetch.md`.

use crate::core::document::{DocumentFormat, DocumentKind};
use crate::core::fetch::FetchRepresentation;

/// Detects a supported document format from a content type or URL extension.
pub fn detect_document_format(content_type: Option<&str>, url: &str) -> Option<DocumentFormat> {
    if let Some(content_type) = content_type {
        let content_type = content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let from_type = match content_type.as_str() {
            "text/csv" | "application/csv" | "text/tab-separated-values" | "application/tsv" => {
                Some(DocumentFormat::Csv)
            }
            "application/epub+zip" => Some(DocumentFormat::Epub),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
                Some(DocumentFormat::Docx)
            }
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                Some(DocumentFormat::Xlsx)
            }
            "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
                Some(DocumentFormat::Pptx)
            }
            _ => None,
        };
        if from_type.is_some() {
            return from_type;
        }
        if content_type.starts_with("text/")
            || matches!(
                content_type.as_str(),
                "application/pdf"
                    | "application/json"
                    | "application/ld+json"
                    | "application/xml"
                    | "application/xhtml+xml"
                    | "text/html"
            )
        {
            return None;
        }
    }
    let path = url::Url::parse(url).ok()?.path().to_ascii_lowercase();
    let extension = path.rsplit('.').next()?;
    match extension {
        "csv" | "tsv" => Some(DocumentFormat::Csv),
        "epub" => Some(DocumentFormat::Epub),
        "docx" => Some(DocumentFormat::Docx),
        "xlsx" => Some(DocumentFormat::Xlsx),
        "pptx" => Some(DocumentFormat::Pptx),
        _ => None,
    }
}

/// Result of content classification.
#[derive(Clone, Debug)]
pub struct DetectedContent {
    /// The classified document kind.
    pub kind: DocumentKind,
    /// Detected programming language or content type (e.g. "rust", "python", "json").
    pub language: Option<String>,
    /// Whether this content should use line-preserving rendering.
    pub line_preserving: bool,
}

/// Classify content by Content-Type, URL extension, then byte heuristics.
pub fn classify(content_type: Option<&str>, url: &str, body: &[u8]) -> DetectedContent {
    if let Some(ct) = content_type {
        if let Some(kind) = detect_from_content_type(ct) {
            let language = language_from_content_type(ct);
            let line_preserving = matches!(
                kind,
                DocumentKind::Code
                    | DocumentKind::Json
                    | DocumentKind::Toml
                    | DocumentKind::Yaml
                    | DocumentKind::Diff
                    | DocumentKind::Patch
                    | DocumentKind::Markdown
            );
            return DetectedContent {
                kind,
                language,
                line_preserving,
            };
        }
    }

    if let Some(kind) = detect_from_url(url) {
        let language = language_from_url(url);
        let line_preserving = matches!(
            kind,
            DocumentKind::Code
                | DocumentKind::Json
                | DocumentKind::Toml
                | DocumentKind::Yaml
                | DocumentKind::Diff
                | DocumentKind::Patch
                | DocumentKind::Markdown
        );
        return DetectedContent {
            kind,
            language,
            line_preserving,
        };
    }

    let language = detect_language_from_bytes(body);
    let is_code = language.is_some();
    DetectedContent {
        kind: if is_code {
            DocumentKind::Code
        } else {
            DocumentKind::PlainText
        },
        language,
        line_preserving: is_code,
    }
}

/// Normalize a Content-Type header to its lower-case media type without parameters.
pub(crate) fn normalized_media_type(content_type: Option<&str>) -> String {
    content_type
        .map(|ct| {
            ct.split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase()
        })
        .unwrap_or_default()
}

/// Whether a normalized media type names HTML or XHTML.
pub(crate) fn is_html_media_type(media_type: &str) -> bool {
    matches!(media_type, "text/html" | "application/xhtml+xml")
}

/// Returns `true` when the Content-Type names a Markdown representation.
pub fn is_markdown_content_type(content_type: &str) -> bool {
    matches!(
        normalized_media_type(Some(content_type)).as_str(),
        "text/markdown" | "text/x-markdown"
    )
}

fn detect_from_content_type(ct: &str) -> Option<DocumentKind> {
    let ct_lower = ct.to_lowercase();
    let ct_base = ct_lower.split(';').next()?.trim();

    match ct_base {
        "text/markdown" | "text/x-markdown" => Some(DocumentKind::Markdown),
        "application/pdf" => Some(DocumentKind::Pdf),
        "application/json" | "application/ld+json" => Some(DocumentKind::Json),
        _ if ct_base.ends_with("+json") => Some(DocumentKind::Json),
        "text/toml" | "application/toml" => Some(DocumentKind::Toml),
        "text/x-yaml" | "text/yaml" | "application/x-yaml" | "application/yaml" => {
            Some(DocumentKind::Yaml)
        }
        "text/x-diff" | "text/x-patch" => Some(DocumentKind::Diff),
        "text/csv" | "text/tab-separated-values" | "application/csv" | "application/tsv" => {
            Some(DocumentKind::Csv)
        }
        "application/xml"
        | "text/xml"
        | "application/rss+xml"
        | "application/atom+xml"
        | "application/soap+xml" => Some(DocumentKind::Xml),
        "text/x-rust"
        | "text/x-c"
        | "text/x-c++"
        | "text/x-java"
        | "text/x-python"
        | "text/x-shellscript"
        | "text/x-ruby"
        | "text/x-php"
        | "text/x-go"
        | "text/x-kotlin"
        | "text/x-scala"
        | "text/x-sql"
        | "text/x-swift"
        | "text/x-lua"
        | "text/x-typescript"
        | "text/javascript"
        | "text/x-csrc"
        | "application/javascript"
        | "application/x-javascript"
        | "application/typescript"
        | "application/x-sh" => Some(DocumentKind::Code),
        "text/plain" => None,                      // needs further heuristics
        _ if ct_base.starts_with("text/") => None, // unknown text type, needs heuristics
        _ => None,
    }
}

fn language_from_content_type(ct: &str) -> Option<String> {
    let ct_base = ct.split(';').next()?.trim().to_lowercase();
    match ct_base.as_str() {
        "text/x-rust" => Some("rust".to_string()),
        "text/x-c" | "text/x-csrc" => Some("c".to_string()),
        "text/x-c++" => Some("c++".to_string()),
        "text/x-java" => Some("java".to_string()),
        "text/x-python" => Some("python".to_string()),
        "text/x-shellscript" | "application/x-sh" => Some("bash".to_string()),
        "text/x-ruby" => Some("ruby".to_string()),
        "text/x-php" => Some("php".to_string()),
        "text/x-go" => Some("go".to_string()),
        "text/x-kotlin" => Some("kotlin".to_string()),
        "text/x-scala" => Some("scala".to_string()),
        "text/x-sql" => Some("sql".to_string()),
        "text/x-swift" => Some("swift".to_string()),
        "text/x-lua" => Some("lua".to_string()),
        "text/x-typescript" | "application/typescript" => Some("typescript".to_string()),
        "text/javascript" | "application/javascript" | "application/x-javascript" => {
            Some("javascript".to_string())
        }
        "text/x-yaml" | "text/yaml" | "application/x-yaml" | "application/yaml" => {
            Some("yaml".to_string())
        }
        "text/toml" | "application/toml" => Some("toml".to_string()),
        "application/json" | "application/ld+json" => Some("json".to_string()),
        _ if ct_base.ends_with("+json") => Some("json".to_string()),
        _ if ct_base.ends_with("+yaml") => Some("yaml".to_string()),
        _ if ct_base.ends_with("+toml") => Some("toml".to_string()),
        _ => None,
    }
}

fn detect_from_url(url: &str) -> Option<DocumentKind> {
    let path = url::Url::parse(url).ok()?.path().to_string();
    let ext = path.rsplit('.').next()?.to_lowercase();

    match ext.as_str() {
        "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "go" | "c" | "h" | "cpp" | "cc" | "cxx"
        | "hpp" | "java" | "kt" | "kts" | "scala" | "sh" | "bash" | "zsh" | "fish" | "sql"
        | "html" | "htm" | "css" | "scss" | "less" | "lua" | "rb" | "php" | "swift" | "m"
        | "mm" | "r" | "dart" | "ex" | "exs" | "erl" | "hs" | "ml" | "fs" | "clj" | "vim"
        | "el" | "lisp" => Some(DocumentKind::Code),

        "json" | "jsonl" | "geojson" | "ndjson" => Some(DocumentKind::Json),
        "toml" => Some(DocumentKind::Toml),
        "yaml" | "yml" => Some(DocumentKind::Yaml),

        "diff" | "patch" => Some(DocumentKind::Diff),

        "md" | "mdx" | "markdown" | "mkd" => Some(DocumentKind::Markdown),

        "ipynb" => Some(DocumentKind::Notebook),

        "csv" | "tsv" => Some(DocumentKind::Csv),

        "xml" | "rss" | "atom" => Some(DocumentKind::Xml),

        "adoc" | "asciidoc" => Some(DocumentKind::AsciiDoc),

        "rst" => Some(DocumentKind::Rst),

        "log" | "txt" | "text" | "cfg" | "conf" | "ini" | "env" => None,

        "pdf" => Some(DocumentKind::Pdf),

        _ => None,
    }
}

fn language_from_url(url: &str) -> Option<String> {
    let path = url::Url::parse(url).ok()?.path().to_string();
    let ext = path.rsplit('.').next()?.to_lowercase();

    match ext.as_str() {
        "rs" => Some("rust".to_string()),
        "py" => Some("python".to_string()),
        "js" | "jsx" => Some("javascript".to_string()),
        "ts" | "tsx" => Some("typescript".to_string()),
        "go" => Some("go".to_string()),
        "c" | "h" => Some("c".to_string()),
        "cpp" | "cc" | "cxx" | "hpp" => Some("c++".to_string()),
        "java" => Some("java".to_string()),
        "kt" | "kts" => Some("kotlin".to_string()),
        "scala" => Some("scala".to_string()),
        "sh" | "bash" | "zsh" | "fish" => Some("bash".to_string()),
        "sql" => Some("sql".to_string()),
        "html" | "htm" => Some("html".to_string()),
        "css" | "scss" | "less" => Some("css".to_string()),
        "lua" => Some("lua".to_string()),
        "rb" => Some("ruby".to_string()),
        "php" => Some("php".to_string()),
        "swift" => Some("swift".to_string()),
        "r" => Some("r".to_string()),
        "dart" => Some("dart".to_string()),
        "ex" | "exs" => Some("elixir".to_string()),
        "erl" => Some("erlang".to_string()),
        "hs" => Some("haskell".to_string()),
        "ml" => Some("ocaml".to_string()),
        "json" | "jsonl" | "geojson" | "ndjson" => Some("json".to_string()),
        "toml" => Some("toml".to_string()),
        "yaml" | "yml" => Some("yaml".to_string()),
        "md" | "mdx" | "markdown" | "mkd" => Some("markdown".to_string()),
        "xml" => Some("xml".to_string()),
        "diff" | "patch" => Some("diff".to_string()),
        _ => None,
    }
}

fn detect_language_from_bytes(bytes: &[u8]) -> Option<String> {
    let sample_len = bytes.len().min(8192);
    let sample = &bytes[..sample_len];

    let text = String::from_utf8_lossy(sample);
    let lines: Vec<&str> = text.lines().take(200).collect();

    if lines.is_empty() {
        return None;
    }

    let mut shebang_lang: Option<String> = None;
    let mut import_count = 0;
    let mut fn_def_count = 0;
    let mut struct_count = 0;
    let mut brace_depth = 0;
    let mut _has_long_lines = false;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if i == 0 && trimmed.starts_with("#!") {
            let mut parts = trimmed.trim_start_matches("#!").split_whitespace();
            let command = parts.next().unwrap_or_default();
            let from_env = command.rsplit('/').next() == Some("env");
            let interpreter = if from_env {
                parts
                    .find(|part| !part.starts_with('-'))
                    .unwrap_or_default()
            } else {
                command
            };
            let name = interpreter.rsplit('/').next().unwrap_or_default();
            let lower = name.to_ascii_lowercase();
            shebang_lang = if lower.starts_with("python") {
                Some("python".to_string())
            } else if lower == "node" || lower == "nodejs" {
                Some("javascript".to_string())
            } else if matches!(
                lower.as_str(),
                "sh" | "bash" | "zsh" | "fish" | "dash" | "ksh"
            ) {
                Some("bash".to_string())
            } else if lower.starts_with("ruby") {
                Some("ruby".to_string())
            } else if lower.starts_with("perl") {
                Some("perl".to_string())
            } else if from_env && !lower.is_empty() {
                Some(lower)
            } else {
                None
            };
        }

        if trimmed.starts_with("use ")
            || trimmed.starts_with("import ")
            || trimmed.starts_with("from ") && trimmed.contains("import")
            || trimmed.starts_with("require(")
            || trimmed.starts_with("include!")
        {
            import_count += 1;
        }

        if trimmed.starts_with("fn ")
            || trimmed.starts_with("func ")
            || trimmed.starts_with("def ")
            || trimmed.starts_with("function ")
            || trimmed.starts_with("pub fn ")
            || trimmed.starts_with("async fn ")
        {
            fn_def_count += 1;
        }

        if trimmed.starts_with("struct ")
            || trimmed.starts_with("class ")
            || trimmed.starts_with("pub struct ")
            || trimmed.starts_with("enum ")
            || trimmed.starts_with("trait ")
            || trimmed.starts_with("interface ")
        {
            struct_count += 1;
        }

        for c in trimmed.chars() {
            match c {
                '{' => brace_depth += 1,
                '}' => brace_depth -= 1,
                _ => {}
            }
        }

        if trimmed.len() > 120 && !trimmed.starts_with('#') {
            _has_long_lines = true;
        }
    }

    if let Some(lang) = shebang_lang {
        return Some(lang);
    }

    let total_signals = import_count + fn_def_count + struct_count;

    if total_signals >= 2 || (fn_def_count >= 2 && brace_depth > 0) {
        if text.contains("fn main()")
            || text.contains("fn ") && text.contains("-> ") && text.contains("Option<")
        {
            return Some("rust".to_string());
        }
        if text.contains("def ")
            && text.contains(":")
            && (text.contains("self") || text.contains("__init__"))
        {
            return Some("python".to_string());
        }
        if text.contains("func ") && text.contains(":=") {
            return Some("go".to_string());
        }
        if text.contains("class ") && text.contains("extends") {
            return Some("typescript".to_string());
        }
        if text.contains("public class ") || text.contains("private ") {
            return Some("java".to_string());
        }
        return Some("code".to_string());
    }

    None
}

/// Extraction shape included in cache identity to keep differently classified bytes separate.
#[derive(Clone, Debug, Default, Hash, Eq, PartialEq)]
pub enum ExtractionClassification {
    /// Legacy key builder without a computed extraction classification.
    #[default]
    Unspecified,
    /// Browser-rendered content uses HTML extraction and browser metadata.
    Browser {
        /// URL- or byte-derived language hint carried in response metadata.
        detected_language: Option<String>,
    },
    /// Container document extraction for the detected format.
    Document {
        /// Detected container or tabular format.
        format: DocumentFormat,
        /// Whether a CSV extractor selects the tab-separated shape.
        tsv: bool,
    },
    /// PDF extraction.
    Pdf,
    /// HTML extraction with its URL- or byte-derived language hint.
    Html {
        /// URL- or byte-derived language hint carried in response metadata.
        detected_language: Option<String>,
    },
    /// Non-HTML text extraction with the detected renderer shape.
    Text {
        /// Classified document kind.
        kind: DocumentKind,
        /// Language hint used by the renderer and response metadata.
        language: Option<String>,
        /// Whether the line-preserving renderer is selected.
        line_preserving: bool,
        /// Origin representation selected for the response.
        representation: Option<FetchRepresentation>,
    },
    /// Content rejected before extraction.
    Unsupported,
}

pub(crate) fn extraction_classification(
    content_type: Option<&str>,
    final_url: &str,
    body: &[u8],
    browser: bool,
) -> ExtractionClassification {
    if browser {
        let detected = classify(content_type, final_url, body);
        return ExtractionClassification::Browser {
            detected_language: detected.language,
        };
    }
    let content_kind = super::negotiate::classify_content_type(
        content_type,
        final_url,
        body.starts_with(b"%PDF-"),
    );
    #[cfg(feature = "documents")]
    let document_format = detect_document_format(content_type, final_url)
        .or_else(|| super::documents::detect_container_format(body));
    #[cfg(not(feature = "documents"))]
    let document_format: Option<DocumentFormat> = None;
    if let Some(format) = document_format {
        let tsv = format == DocumentFormat::Csv && csv_uses_tab_separator(content_type, final_url);
        return ExtractionClassification::Document { format, tsv };
    }
    if content_kind.is_pdf {
        return ExtractionClassification::Pdf;
    }
    if content_kind.is_html {
        let detected = classify(content_type, final_url, body);
        return ExtractionClassification::Html {
            detected_language: detected.language,
        };
    }
    if !content_kind.is_text {
        return ExtractionClassification::Unsupported;
    }
    let detected = classify(content_type, final_url, body);
    ExtractionClassification::Text {
        kind: detected.kind,
        language: detected.language,
        line_preserving: detected.line_preserving,
        representation: super::negotiate::representation_of(content_type, content_kind),
    }
}

fn csv_uses_tab_separator(content_type: Option<&str>, final_url: &str) -> bool {
    url::Url::parse(final_url)
        .ok()
        .is_some_and(|parsed| parsed.path().to_ascii_lowercase().ends_with(".tsv"))
        || content_type.is_some_and(|value| {
            let media_type = value.split(';').next().unwrap_or_default().trim();
            media_type.eq_ignore_ascii_case("text/tab-separated-values")
                || media_type.eq_ignore_ascii_case("application/tsv")
        })
}

pub(crate) fn token_header(
    headers: &std::collections::HashMap<String, String>,
    name: &str,
) -> Option<usize> {
    super::negotiate::parse_token_header(headers, name)
}

const MAX_CHARSET_NAME_LEN: usize = 64;

pub(crate) fn charset_from_content_type(content_type: Option<&str>) -> Option<String> {
    for parameter in content_type?.split(';').skip(1) {
        let Some((name, value)) = parameter.split_once('=') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("charset") {
            continue;
        }
        let mut value = value.trim();
        if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            value = &value[1..value.len() - 1];
        }
        let value = value.trim();
        if value.is_empty()
            || value.len() > MAX_CHARSET_NAME_LEN
            || !value.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'+' | b':')
            })
        {
            return None;
        }
        return Some(value.to_ascii_lowercase());
    }
    None
}

pub(crate) fn source_extension_from_url(final_url: &str) -> Option<String> {
    let parsed = url::Url::parse(final_url).ok()?;
    parsed
        .path()
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.').map(|(_, extension)| extension))
        .filter(|extension| !extension.is_empty() && extension.len() <= 10)
        .map(str::to_string)
}

pub(crate) fn document_source_extension_from_url(final_url: &str) -> Option<String> {
    let parsed = url::Url::parse(final_url).ok()?;
    parsed
        .path()
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.').map(|(_, extension)| extension))
        .filter(|extension| !extension.is_empty() && extension.len() <= 10)
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_json_content_type() {
        let det = classify(
            Some("application/json; charset=utf-8"),
            "https://example.com/data",
            b"{}",
        );
        assert_eq!(det.kind, DocumentKind::Json);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_markdown_content_type() {
        let det = classify(
            Some("text/markdown"),
            "https://example.com/readme",
            b"# Hello",
        );
        assert_eq!(det.kind, DocumentKind::Markdown);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_json_url_extension() {
        let det = classify(None, "https://example.com/config.json", b"{}");
        assert_eq!(det.kind, DocumentKind::Json);
    }

    #[test]
    fn classify_rust_url_extension() {
        let det = classify(None, "https://example.com/main.rs", b"fn main() {}");
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("rust".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_diff_content_type() {
        let det = classify(
            Some("text/x-diff"),
            "https://example.com/changes",
            b"--- a/foo\n+++ b/foo\n@@ -1 +1 @@\n-old\n+new",
        );
        assert_eq!(det.kind, DocumentKind::Diff);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_unknown_with_code_heuristics() {
        let code =
            b"use std::collections::HashMap;\n\nfn main() {\n    let map = HashMap::new();\n}\n";
        let det = classify(None, "https://example.com/script", code);
        assert_eq!(det.kind, DocumentKind::Code);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_plain_text_fallback() {
        let det = classify(
            None,
            "https://example.com/notes",
            b"Just some plain text notes here.",
        );
        assert_eq!(det.kind, DocumentKind::PlainText);
        assert!(!det.line_preserving);
    }

    #[test]
    fn application_tsv_is_recognized_as_tab_separated_csv() {
        assert_eq!(
            detect_document_format(
                Some("application/tsv; charset=utf-8"),
                "https://example.test/data"
            ),
            Some(DocumentFormat::Csv)
        );
        assert!(csv_uses_tab_separator(
            Some("application/tsv; charset=utf-8"),
            "https://example.test/data"
        ));
        assert!(!csv_uses_tab_separator(
            Some("text/csv"),
            "https://example.test/data"
        ));
    }

    #[test]
    fn detect_from_content_type_pdf_matches_fetch_gate() {
        assert_eq!(
            detect_from_content_type("application/pdf"),
            Some(DocumentKind::Pdf)
        );
        assert_eq!(
            detect_from_content_type("Application/PDF; charset=binary"),
            Some(DocumentKind::Pdf)
        );
        let det = classify(
            Some("application/pdf"),
            "https://example.com/download",
            b"%PDF-1.7",
        );
        assert_eq!(det.kind, DocumentKind::Pdf);
        assert!(!det.line_preserving);
    }

    #[test]
    fn detect_from_content_type_toml() {
        assert_eq!(
            detect_from_content_type("text/toml"),
            Some(DocumentKind::Toml)
        );
    }

    #[test]
    fn detect_from_content_type_yaml() {
        assert_eq!(
            detect_from_content_type("text/yaml"),
            Some(DocumentKind::Yaml)
        );
        assert_eq!(
            detect_from_content_type("application/x-yaml"),
            Some(DocumentKind::Yaml)
        );
    }

    #[test]
    fn detect_from_url_markdown() {
        assert_eq!(
            detect_from_url("https://example.com/README.md"),
            Some(DocumentKind::Markdown)
        );
    }

    #[test]
    fn detect_from_url_diff() {
        assert_eq!(
            detect_from_url("https://example.com/changes.diff"),
            Some(DocumentKind::Diff)
        );
    }

    #[test]
    fn language_from_url_rust() {
        assert_eq!(
            language_from_url("https://example.com/main.rs"),
            Some("rust".to_string())
        );
    }

    #[test]
    fn language_from_url_python() {
        assert_eq!(
            language_from_url("https://example.com/app.py"),
            Some("python".to_string())
        );
    }

    #[test]
    fn classify_application_javascript() {
        let det = classify(
            Some("application/javascript"),
            "https://example.com/script.js",
            b"function foo() { return 1; }",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("javascript".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_javascript_with_charset() {
        let det = classify(
            Some("application/javascript; charset=utf-8"),
            "https://example.com/script.js",
            b"const x = 1;",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("javascript".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_x_javascript() {
        let det = classify(
            Some("application/x-javascript"),
            "https://example.com/legacy.js",
            b"var x = 1;",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("javascript".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_typescript() {
        let det = classify(
            Some("application/typescript"),
            "https://example.com/app.ts",
            b"const x: number = 1;",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("typescript".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_x_sh() {
        let det = classify(
            Some("application/x-sh"),
            "https://example.com/run.sh",
            b"#!/bin/bash\necho hello",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("bash".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_json() {
        let det = classify(
            Some("application/json"),
            "https://example.com/data",
            b"{\"key\": \"value\"}",
        );
        assert_eq!(det.kind, DocumentKind::Json);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_ld_json() {
        let det = classify(
            Some("application/ld+json"),
            "https://example.com/schema",
            b"{\"@type\": \"Thing\"}",
        );
        assert_eq!(det.kind, DocumentKind::Json);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_wildcard_json() {
        let det = classify(
            Some("application/vnd.api+json"),
            "https://example.com/api",
            b"{\"data\": []}",
        );
        assert_eq!(det.kind, DocumentKind::Json);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_toml() {
        let det = classify(
            Some("application/toml"),
            "https://example.com/config.toml",
            b"[package]\nname = \"foo\"",
        );
        assert_eq!(det.kind, DocumentKind::Toml);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_yaml() {
        let det = classify(
            Some("application/yaml"),
            "https://example.com/config.yaml",
            b"name: foo",
        );
        assert_eq!(det.kind, DocumentKind::Yaml);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_application_x_yaml() {
        let det = classify(
            Some("application/x-yaml"),
            "https://example.com/config.yaml",
            b"name: foo",
        );
        assert_eq!(det.kind, DocumentKind::Yaml);
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_text_javascript() {
        let det = classify(
            Some("text/javascript"),
            "https://example.com/script.js",
            b"function foo() {}",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("javascript".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_text_x_typescript() {
        let det = classify(
            Some("text/x-typescript"),
            "https://example.com/app.ts",
            b"const x: number = 1;",
        );
        assert_eq!(det.kind, DocumentKind::Code);
        assert_eq!(det.language, Some("typescript".to_string()));
        assert!(det.line_preserving);
    }

    #[test]
    fn classify_unknown_text_type_falls_through() {
        let det = classify(
            Some("text/x-custom-thing"),
            "https://example.com/thing",
            b"just some text",
        );
        assert_eq!(det.kind, DocumentKind::PlainText);
        assert!(!det.line_preserving);
    }

    #[test]
    fn classify_text_plain_falls_through_to_heuristics() {
        let code = b"use std::collections::HashMap;\nfn main() { HashMap::new(); }\n";
        let det = classify(Some("text/plain"), "https://example.com/script", code);
        assert_eq!(det.kind, DocumentKind::Code);
        assert!(det.line_preserving);
    }

    #[test]
    fn extraction_classification_separates_text_extensions_for_identical_bytes() {
        let body = b"same plain bytes without code markers";
        let txt = extraction_classification(
            Some("text/plain"),
            "http://127.0.0.1:42010/notes.txt",
            body,
            false,
        );
        let md = extraction_classification(
            Some("text/plain"),
            "http://127.0.0.1:42010/notes.md",
            body,
            false,
        );
        match &txt {
            ExtractionClassification::Text {
                kind,
                language,
                line_preserving,
                representation,
            } => {
                assert_eq!(*kind, DocumentKind::PlainText);
                assert_eq!(language, &None);
                assert!(!*line_preserving);
                assert_eq!(representation, &None);
            }
            other => panic!("unexpected txt classification: {other:?}"),
        }
        match &md {
            ExtractionClassification::Text {
                kind,
                language,
                line_preserving,
                representation,
            } => {
                assert_eq!(*kind, DocumentKind::Markdown);
                assert_eq!(language.as_deref(), Some("markdown"));
                assert!(*line_preserving);
                assert_eq!(representation, &None);
            }
            other => panic!("unexpected md classification: {other:?}"),
        }
        assert_ne!(txt, md);
    }

    #[test]
    fn extraction_classification_distinguishes_csv_tab_separator_shapes() {
        let body = b"name,value\nalpha,1\n";
        let csv = extraction_classification(
            Some("text/csv"),
            "http://127.0.0.1:42010/data.csv",
            body,
            false,
        );
        let tsv = extraction_classification(
            Some("text/csv"),
            "http://127.0.0.1:42010/data.tsv",
            body,
            false,
        );
        let tsv_header = extraction_classification(
            Some("text/tab-separated-values"),
            "http://127.0.0.1:42010/data.csv",
            body,
            false,
        );
        assert_eq!(
            csv,
            ExtractionClassification::Document {
                format: DocumentFormat::Csv,
                tsv: false,
            }
        );
        assert_eq!(
            tsv,
            ExtractionClassification::Document {
                format: DocumentFormat::Csv,
                tsv: true,
            }
        );
        assert_eq!(tsv_header, tsv);
        assert_ne!(csv, tsv);
        let tsv_with_query = extraction_classification(
            Some("text/csv"),
            "http://127.0.0.1:42010/data.tsv?download=1#rows",
            body,
            false,
        );
        assert_eq!(tsv_with_query, tsv);
    }

    #[test]
    fn classify_shebang_identifies_node_and_shell_scripts() {
        let node = classify(
            None,
            "https://example.com/script",
            b"#!/usr/bin/env node\nconsole.log('x');\n",
        );
        assert_eq!(node.kind, DocumentKind::Code);
        assert_eq!(node.language.as_deref(), Some("javascript"));
        let bash = classify(
            None,
            "https://example.com/run",
            b"#!/usr/bin/env bash\necho hello\n",
        );
        assert_eq!(bash.kind, DocumentKind::Code);
        assert_eq!(bash.language.as_deref(), Some("bash"));
    }

    #[test]
    fn extraction_classification_tracks_browser_and_html_language_hints() {
        let body = b"<!doctype html><html><body>shared html body</body></html>";
        let html_rs = extraction_classification(
            Some("text/html"),
            "http://127.0.0.1:42010/page.rs",
            body,
            false,
        );
        let browser_rs = extraction_classification(
            Some("text/html"),
            "http://127.0.0.1:42010/page.rs",
            body,
            true,
        );
        match html_rs {
            ExtractionClassification::Html { detected_language } => {
                assert_eq!(detected_language.as_deref(), Some("rust"));
            }
            other => panic!("unexpected html classification: {other:?}"),
        }
        match browser_rs {
            ExtractionClassification::Browser { detected_language } => {
                assert_eq!(detected_language.as_deref(), Some("rust"));
            }
            other => panic!("unexpected browser classification: {other:?}"),
        }
        assert_ne!(
            extraction_classification(
                Some("text/html"),
                "http://127.0.0.1:42010/page.html",
                body,
                false,
            ),
            extraction_classification(
                Some("text/html"),
                "http://127.0.0.1:42010/page.rs",
                body,
                false,
            )
        );
    }

    #[test]
    fn source_extension_helpers_preserve_bounded_url_metadata() {
        assert_eq!(
            source_extension_from_url("http://127.0.0.1:42010/page.html").as_deref(),
            Some("html")
        );
        assert_eq!(
            document_source_extension_from_url("http://127.0.0.1:42010/data.tsv").as_deref(),
            Some("tsv")
        );
        assert_eq!(
            document_source_extension_from_url("http://127.0.0.1:42010/shared"),
            None
        );
        assert_eq!(
            source_extension_from_url("http://127.0.0.1:42010/readme"),
            None
        );
        assert_eq!(source_extension_from_url("http://127.0.0.1:42010/"), None);
        assert_eq!(
            source_extension_from_url("http://127.0.0.1:42010/page.html?raw=1#top").as_deref(),
            Some("html")
        );
        assert_eq!(
            source_extension_from_url("http://127.0.0.1:42010/readme?next=page.html"),
            None
        );
        assert_eq!(
            source_extension_from_url(&format!("http://127.0.0.1:42010/page.{}", "x".repeat(11))),
            None
        );
        assert_eq!(
            document_source_extension_from_url(&format!(
                "http://127.0.0.1:42010/page.{}",
                "x".repeat(11)
            )),
            None
        );
    }

    #[test]
    fn charset_parameter_parsing_is_case_insensitive_unquoted_and_bounded() {
        assert_eq!(
            charset_from_content_type(Some("text/html; CHARSET=UTF-8")).as_deref(),
            Some("utf-8")
        );
        assert_eq!(
            charset_from_content_type(Some("text/html; boundary=x; Charset=ISO-8859-1")).as_deref(),
            Some("iso-8859-1")
        );
        assert_eq!(
            charset_from_content_type(Some("text/html; charset = \"Shift_JIS\"")).as_deref(),
            Some("shift_jis")
        );
        assert_eq!(
            charset_from_content_type(Some("text/html; charset='Windows-1252'")).as_deref(),
            Some("windows-1252")
        );
        assert_eq!(charset_from_content_type(Some("text/html; charset=")), None);
        assert_eq!(
            charset_from_content_type(Some("text/html; charset=\"utf-8")),
            None
        );
        assert_eq!(
            charset_from_content_type(Some("text/html; charset=utf 8")),
            None
        );
        assert_eq!(
            charset_from_content_type(Some(&format!(
                "text/html; charset={}",
                "a".repeat(MAX_CHARSET_NAME_LEN + 1)
            ))),
            None
        );
        assert_eq!(
            charset_from_content_type(Some(&format!(
                "text/html; charset={}",
                "a".repeat(MAX_CHARSET_NAME_LEN)
            ))),
            Some("a".repeat(MAX_CHARSET_NAME_LEN))
        );
    }
}

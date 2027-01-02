//! HTML and Markdown content extraction.

use std::borrow::Cow;

use chrono::NaiveDate;
use scraper::{Html, Selector};

use crate::core::document::{
    DeclaredPublicationDate, DECLARED_DATE_FIELD_ARTICLE_PUBLISHED, DECLARED_DATE_FIELD_JSON_LD,
    DECLARED_DATE_FIELD_OG_ARTICLE_PUBLISHED,
};
use crate::core::fetch::{ExtractedLink, LinkKind};
use crate::core::knowledge_delta::DatePrecision;
use crate::core::sanitize::{bound_text, normalize_whitespace, SNIPPET_MAX_CHARS};

/// Per-page link cap, bounding response payloads for link-heavy pages.
pub const MAX_LINKS: usize = 100;

/// Warning for invalid UTF-8; extraction continues with lossy decoding.
pub const NON_UTF8_WARNING: &str = "body is not valid UTF-8; extraction may be incomplete";

/// Result of link extraction, including the links and metadata about
/// the extraction process.
#[derive(Clone, Debug)]
pub struct LinkExtractionResult {
    /// Extracted and classified links.
    pub links: Vec<ExtractedLink>,
    /// Total number of `<a href>` links encountered in the HTML.
    pub total_seen: usize,
    /// Whether the link list was truncated at `MAX_LINKS`.
    pub truncated: bool,
}

struct LinkCollector {
    base: Option<url::Url>,
    links: Vec<ExtractedLink>,
    total_seen: usize,
    truncated: bool,
}

impl LinkCollector {
    fn new(base_url: &str) -> Self {
        Self {
            base: url::Url::parse(base_url).ok(),
            links: Vec::new(),
            total_seen: 0,
            truncated: false,
        }
    }

    fn observe(&mut self, href: &str, text: &str, rel: Option<String>) {
        self.total_seen += 1;
        let Some(page_url) = self.base.as_ref() else {
            return;
        };
        let Ok(url) = page_url.join(href) else {
            return;
        };
        let url_string = url.to_string();
        if url_string.chars().count() > SNIPPET_MAX_CHARS {
            return;
        }
        if self.links.len() >= MAX_LINKS {
            self.truncated = true;
            return;
        }
        let (text, _) = bound_text(text.trim(), SNIPPET_MAX_CHARS);
        let same_domain = Some(page_url.host_str() == url.host_str());
        let link_kind = classify_link(page_url, &url);
        self.links.push(ExtractedLink {
            text,
            url: url_string,
            link_kind,
            rel,
            same_domain,
        });
    }

    fn finish(self) -> LinkExtractionResult {
        LinkExtractionResult {
            links: self.links,
            total_seen: self.total_seen,
            truncated: self.truncated,
        }
    }
}

fn classify_link(page_url: &url::Url, link_url: &url::Url) -> LinkKind {
    let page_host = page_url.host_str().unwrap_or("");
    let link_host = link_url.host_str().unwrap_or("");

    // Same-page anchor: same host + path + query, only fragment differs.
    if page_host == link_host
        && page_url.path() == link_url.path()
        && page_url.query() == link_url.query()
    {
        return LinkKind::SamePageAnchor;
    }

    let path = link_url.path().to_lowercase();

    if path.ends_with(".pdf") {
        return LinkKind::Pdf;
    }

    if path.ends_with(".png")
        || path.ends_with(".jpg")
        || path.ends_with(".jpeg")
        || path.ends_with(".gif")
        || path.ends_with(".svg")
        || path.ends_with(".webp")
        || path.ends_with(".ico")
    {
        return LinkKind::Image;
    }

    if path.ends_with(".rs")
        || path.ends_with(".py")
        || path.ends_with(".js")
        || path.ends_with(".ts")
        || path.ends_with(".jsx")
        || path.ends_with(".tsx")
        || path.ends_with(".go")
        || path.ends_with(".c")
        || path.ends_with(".cpp")
        || path.ends_with(".h")
        || path.ends_with(".java")
        || path.ends_with(".rb")
        || path.ends_with(".json")
        || path.ends_with(".toml")
        || path.ends_with(".yaml")
        || path.ends_with(".yml")
        || path.ends_with(".xml")
        || path.ends_with(".css")
        || path.ends_with(".scss")
        || path.ends_with(".sh")
        || path.ends_with(".bash")
    {
        return LinkKind::SourceCode;
    }

    if path.ends_with(".zip")
        || path.ends_with(".tar")
        || path.ends_with(".gz")
        || path.ends_with(".bz2")
        || path.ends_with(".xz")
        || path.ends_with(".7z")
        || path.ends_with(".rar")
        || path.ends_with(".exe")
        || path.ends_with(".dmg")
        || path.ends_with(".msi")
        || path.ends_with(".deb")
        || path.ends_with(".rpm")
        || path.ends_with(".apk")
        || path.ends_with(".war")
        || path.ends_with(".jar")
    {
        return LinkKind::Download;
    }

    if path.ends_with(".rss")
        || path.ends_with(".atom")
        || path.ends_with("/feed")
        || path.ends_with("/rss")
    {
        return LinkKind::Feed;
    }

    let is_gh_or_gl = is_github_or_gitlab(link_host);

    if is_gh_or_gl && path.contains("/issues/") {
        return LinkKind::Issue;
    }

    if is_gh_or_gl && (path.contains("/pull/") || path.contains("/merge_requests/")) {
        return LinkKind::PullRequest;
    }

    if is_gh_or_gl && (path.contains("/releases/") || path.contains("/tags/")) {
        return LinkKind::Release;
    }

    if path.contains("/advisories/") || path.contains("/security/") || path.contains("/ghsa/") {
        return LinkKind::SecurityAdvisory;
    }

    // Documentation / ApiReference (check hosts first)
    if is_docs_host(link_host) {
        if path.contains("/api/") || path.contains("/api-reference/") {
            return LinkKind::ApiReference;
        }
        return LinkKind::Documentation;
    }

    if is_docs_path(&path) {
        return LinkKind::Documentation;
    }

    if page_host == link_host {
        LinkKind::SameDomain
    } else {
        LinkKind::External
    }
}

fn is_github_or_gitlab(host: &str) -> bool {
    host == "github.com" || host == "gitlab.com"
}

fn is_docs_host(host: &str) -> bool {
    host == "readthedocs.io"
        || host.ends_with(".readthedocs.io")
        || host == "docs.rs"
        || host == "doc.rust-lang.org"
        || host == "docs.python.org"
        || host == "developer.mozilla.org"
        || host == "pkg.go.dev"
        || host == "docs.npmjs.com"
        || host == "docs.docker.com"
        || host == "docs.github.com"
}

fn is_docs_path(path: &str) -> bool {
    path.contains("/docs/")
        || path.contains("/documentation/")
        || path.contains("/guide/")
        || path.contains("/manual/")
        || path.contains("/reference/")
}

/// HTML content extractor.
pub struct HtmlExtractor<'a> {
    html: &'a [u8],
    base_url: &'a str,
}

impl<'a> HtmlExtractor<'a> {
    /// Create an HTML content extractor.
    pub fn new(html: &'a [u8], base_url: &'a str) -> Self {
        Self { html, base_url }
    }

    /// Extract title, description, body text, links, warnings, and truncation metadata.
    #[allow(clippy::type_complexity)]
    pub fn extract(
        &self,
        max_chars: usize,
        include_links: bool,
    ) -> (
        Option<String>,
        Option<String>,
        String,
        Vec<ExtractedLink>,
        Vec<String>,
        bool,
        usize,
        bool,
    ) {
        let (html_str, warnings) = match std::str::from_utf8(self.html) {
            Ok(s) => (Cow::Borrowed(s), Vec::new()),
            Err(_) => {
                tracing::warn!("web_fetch body is not valid UTF-8; falling back to lossy decode");
                (
                    Cow::Owned(String::from_utf8_lossy(self.html).into_owned()),
                    vec![NON_UTF8_WARNING.to_string()],
                )
            }
        };
        let document = Html::parse_document(html_str.as_ref());

        let title = Selector::parse("title")
            .ok()
            .and_then(|sel| document.select(&sel).next())
            .and_then(|el| el.text().next())
            .map(|s| bound_text(s.trim(), SNIPPET_MAX_CHARS).0);

        let description = Selector::parse(r#"meta[name="description"]"#)
            .ok()
            .and_then(|sel| document.select(&sel).next())
            .and_then(|el| el.value().attr("content"))
            .map(|s| bound_text(s.trim(), SNIPPET_MAX_CHARS).0);

        let body_text = Selector::parse("body")
            .ok()
            .and_then(|sel| document.select(&sel).next())
            .map(|body_el| {
                let mut text = String::new();
                extract_text_recursive(&body_el, &mut text, 0);
                text
            })
            .unwrap_or_else(|| document.root_element().text().collect::<String>());

        let normalized = normalize_html_whitespace(&body_text);
        let text_truncated = normalized.chars().count() > max_chars;
        let truncated_text: String = normalized.chars().take(max_chars).collect();

        let (links, links_seen, links_truncated) = if include_links {
            let result = extract_links(&document, self.base_url);
            (result.links, result.total_seen, result.truncated)
        } else {
            (Vec::new(), 0, false)
        };

        (
            title,
            description,
            truncated_text,
            links,
            warnings,
            text_truncated,
            links_seen,
            links_truncated,
        )
    }
}

const STRIP_TAGS: &[&str] = &[
    "script", "style", "noscript", "svg", "nav", "footer", "header", "form", "aside",
];

fn extract_text_recursive(element: &scraper::ElementRef, out: &mut String, depth: usize) {
    if depth >= super::MAX_TREE_WALK_DEPTH {
        return;
    }
    for child in element.children() {
        if let Some(text) = child.value().as_text() {
            let s = text.trim();
            if !s.is_empty() {
                out.push_str(s);
                out.push(' ');
            }
        } else if let Some(elem) = child.value().as_element() {
            let tag_name = elem.name();
            if STRIP_TAGS.contains(&tag_name) {
                continue;
            }
            if tag_name == "br" {
                out.push('\n');
                continue;
            }
            let is_block = matches!(
                tag_name,
                "p" | "div" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
            );
            if is_block {
                out.push(' ');
            }
            if let Some(child_elem) = scraper::ElementRef::wrap(child) {
                extract_text_recursive(&child_elem, out, depth + 1);
            }
            if is_block {
                out.push(' ');
            }
        }
    }
}

fn normalize_html_whitespace(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for line in s.split('\n') {
        let trimmed = normalize_whitespace(line);
        if !trimmed.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&trimmed);
        }
    }
    out
}

/// Extract links from a Markdown representation via `pulldown-cmark` link
/// events. Applies the same URL resolution, classification, bounding, and
/// `MAX_LINKS` cap as [`extract_links_from_html`], so a negotiated Markdown
/// body never reports an empty link list when it contains links.
pub fn extract_links_from_markdown(markdown: &str, base_url: &str) -> LinkExtractionResult {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};

    let mut collector = LinkCollector::new(base_url);
    let mut pending: Option<(String, String)> = None;

    for event in Parser::new(markdown) {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                pending = Some((dest_url.to_string(), String::new()));
            }
            Event::End(TagEnd::Link) => {
                let Some((href, text)) = pending.take() else {
                    continue;
                };
                collector.observe(&href, &text, None);
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, link_text)) = pending.as_mut() {
                    link_text.push_str(&text);
                }
            }
            _ => {}
        }
    }

    collector.finish()
}

fn extract_links(document: &scraper::Html, base_url: &str) -> LinkExtractionResult {
    let selector = Selector::parse("a[href]").ok();
    let mut collector = LinkCollector::new(base_url);

    if let Some(sel) = selector {
        for el in document.select(&sel) {
            let Some(href) = el.value().attr("href") else {
                continue;
            };
            let text = el.text().collect::<String>().trim().to_string();
            let rel = el
                .value()
                .attr("rel")
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            collector.observe(href, &text, rel);
        }
    }

    collector.finish()
}

/// Extract title, description, body text, links, warnings, and truncation metadata from HTML bytes.
#[allow(clippy::type_complexity)]
pub fn extract_content(
    html: &[u8],
    base_url: &str,
    max_chars: usize,
    include_links: bool,
) -> (
    Option<String>,
    Option<String>,
    String,
    Vec<ExtractedLink>,
    Vec<String>,
    bool,
    usize,
    bool,
) {
    let extractor = HtmlExtractor::new(html, base_url);
    extractor.extract(max_chars, include_links)
}

/// Extract links from HTML bytes, resolving relative URLs against `base_url`.
pub fn extract_links_from_html(html: &[u8], base_url: &str) -> LinkExtractionResult {
    let html_str = match std::str::from_utf8(html) {
        Ok(s) => Cow::Borrowed(s),
        Err(_) => Cow::Owned(String::from_utf8_lossy(html).into_owned()),
    };
    let document = Html::parse_document(html_str.as_ref());
    extract_links(&document, base_url)
}

/// Byte ceiling for the article-scoped declaration scan. The scan reads only
/// the page head it needs, never the whole body.
pub const MAX_DECLARED_DATE_SCAN_BYTES: usize = 64 * 1024;
/// Maximum number of JSON-LD blocks inspected in one page.
pub const MAX_DECLARED_DATE_BLOCKS: usize = 8;
/// Maximum number of declarations retained from one page.
pub const MAX_DECLARED_DATE_VALUES: usize = 8;
/// Byte ceiling for a single JSON-LD block.
const MAX_JSON_LD_BLOCK_BYTES: usize = 32 * 1024;
/// Maximum nesting depth walked inside one JSON-LD document.
const MAX_JSON_LD_DEPTH: usize = 32;

const ARTICLE_PUBLISHED_TIME: &str = "article:published_time";
const OG_ARTICLE_PUBLISHED_TIME: &str = "og:article:published_time";
const JSON_LD_DATE_PUBLISHED: &str = "datePublished";
const JSON_LD_MIME: &str = "application/ld+json";

/// Read article-scoped publication declarations from a page.
///
/// The scan is static and bounded: it reads at most
/// [`MAX_DECLARED_DATE_SCAN_BYTES`] from the front of the response body and at
/// most [`MAX_DECLARED_DATE_VALUES`] declarations. Accepted declarations are
/// JSON-LD `datePublished` and the `article:published_time` meta values, each
/// written as a strict ISO-8601 date or date-time. Prose dates, relative
/// strings, URL slugs, and `<time datetime>` without an article-scoped
/// selector are refused, and a malformed block yields nothing rather than an
/// error. The declaration is page-authored data; the caller owns its trust
/// label.
pub fn extract_declared_publication_dates(html: &[u8]) -> Vec<DeclaredPublicationDate> {
    let window = &html[..html.len().min(MAX_DECLARED_DATE_SCAN_BYTES)];
    let head = String::from_utf8_lossy(window);
    let document = Html::parse_document(head.as_ref());
    let mut declarations = Vec::new();
    if let Ok(selector) = Selector::parse("script") {
        let mut blocks = 0usize;
        for element in document.select(&selector) {
            let kind = element.value().attr("type").unwrap_or_default().trim();
            if !kind.eq_ignore_ascii_case(JSON_LD_MIME) {
                continue;
            }
            blocks += 1;
            if blocks > MAX_DECLARED_DATE_BLOCKS {
                break;
            }
            let raw = element.text().collect::<String>();
            if raw.len() > MAX_JSON_LD_BLOCK_BYTES {
                continue;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(raw.trim()) else {
                continue;
            };
            collect_json_ld_dates(&value, &mut declarations, 0);
            if declarations.len() >= MAX_DECLARED_DATE_VALUES {
                break;
            }
        }
    }
    if declarations.len() < MAX_DECLARED_DATE_VALUES {
        if let Ok(selector) = Selector::parse("meta") {
            for element in document.select(&selector) {
                let key = element
                    .value()
                    .attr("property")
                    .or_else(|| element.value().attr("name"))
                    .unwrap_or_default()
                    .trim();
                let field = if key.eq_ignore_ascii_case(ARTICLE_PUBLISHED_TIME) {
                    DECLARED_DATE_FIELD_ARTICLE_PUBLISHED
                } else if key.eq_ignore_ascii_case(OG_ARTICLE_PUBLISHED_TIME) {
                    DECLARED_DATE_FIELD_OG_ARTICLE_PUBLISHED
                } else {
                    continue;
                };
                if let Some(content) = element.value().attr("content") {
                    push_declaration(field, content, &mut declarations);
                }
                if declarations.len() >= MAX_DECLARED_DATE_VALUES {
                    break;
                }
            }
        }
    }
    declarations
}

fn collect_json_ld_dates(
    value: &serde_json::Value,
    declarations: &mut Vec<DeclaredPublicationDate>,
    depth: usize,
) {
    if depth > MAX_JSON_LD_DEPTH || declarations.len() >= MAX_DECLARED_DATE_VALUES {
        return;
    }
    match value {
        serde_json::Value::Object(map) => {
            if let Some(declared) = map.get(JSON_LD_DATE_PUBLISHED) {
                collect_declared_value(DECLARED_DATE_FIELD_JSON_LD, declared, declarations);
            }
            for (key, nested) in map {
                if key == JSON_LD_DATE_PUBLISHED {
                    continue;
                }
                collect_json_ld_dates(nested, declarations, depth + 1);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_json_ld_dates(item, declarations, depth + 1);
            }
        }
        _ => {}
    }
}

fn collect_declared_value(
    field: &str,
    value: &serde_json::Value,
    declarations: &mut Vec<DeclaredPublicationDate>,
) {
    match value {
        serde_json::Value::String(raw) => push_declaration(field, raw, declarations),
        serde_json::Value::Array(items) => {
            for item in items {
                if let serde_json::Value::String(raw) = item {
                    push_declaration(field, raw, declarations);
                }
            }
        }
        _ => {}
    }
}

fn push_declaration(field: &str, raw: &str, declarations: &mut Vec<DeclaredPublicationDate>) {
    if declarations.len() >= MAX_DECLARED_DATE_VALUES {
        return;
    }
    let Some((date, precision)) = normalize_declared_date(raw) else {
        return;
    };
    if declarations
        .iter()
        .any(|item| item.field == field && item.date == date)
    {
        return;
    }
    declarations.push(DeclaredPublicationDate {
        field: field.to_string(),
        date,
        precision,
    });
}

/// Normalize a declared value to ISO-8601 at the precision it was written at.
///
/// Accepted forms are `YYYY`, `YYYY-MM`, `YYYY-MM-DD`, and an ISO date-time
/// whose date part is one of those day forms. Everything else, including
/// prose, relative strings, and non-ISO layouts, is refused.
pub fn normalize_declared_date(raw: &str) -> Option<(String, DatePrecision)> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(date) = iso_date_time_prefix(raw) {
        let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
        return Some((parsed.format("%Y-%m-%d").to_string(), DatePrecision::Day));
    }
    match raw.len() {
        10 => {
            let parsed = NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()?;
            Some((parsed.format("%Y-%m-%d").to_string(), DatePrecision::Day))
        }
        7 => {
            if raw.as_bytes().get(4) != Some(&b'-') {
                return None;
            }
            NaiveDate::parse_from_str(&format!("{raw}-01"), "%Y-%m-%d").ok()?;
            Some((raw.to_string(), DatePrecision::Month))
        }
        4 => {
            let year: i32 = raw.parse().ok()?;
            if !(1..=9999).contains(&year) {
                return None;
            }
            Some((raw.to_string(), DatePrecision::Year))
        }
        _ => None,
    }
}

fn iso_date_time_prefix(raw: &str) -> Option<&str> {
    if raw.len() <= 10 || !raw.is_char_boundary(10) {
        return None;
    }
    let (date, remainder) = raw.split_at(10);
    if !(remainder.starts_with('T') || remainder.starts_with('t')) {
        return None;
    }
    if NaiveDate::parse_from_str(date, "%Y-%m-%d").is_err() {
        return None;
    }
    let parsed = chrono::DateTime::parse_from_rfc3339(raw).is_ok()
        || chrono::NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M").is_ok()
        || chrono::NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S%.f").is_ok();
    parsed.then_some(date)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_title_extraction() {
        let html =
            b"<!DOCTYPE html><html><head><title>Test Page</title></head><body></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (title, _, _, _, _, _, _, _) = extractor.extract(1000, false);
        assert_eq!(title, Some("Test Page".to_string()));
    }

    #[test]
    fn html_meta_description_extraction() {
        let html = b"<!DOCTYPE html><html><head><meta name=\"description\" content=\"Page description\"></head><body></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, desc, _, _, _, _, _, _) = extractor.extract(1000, false);
        assert_eq!(desc, Some("Page description".to_string()));
    }

    #[test]
    fn html_truncation() {
        let html = b"<!DOCTYPE html><html><body><p>a b c d e f g h i j k l m n o p q r s t u v w x y z</p></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, text, _, _, truncated, _, _) = extractor.extract(10, false);
        assert!(text.chars().count() <= 10);
        assert!(truncated);
    }

    #[test]
    fn html_no_truncation_when_within_limit() {
        let html = b"<!DOCTYPE html><html><body><p>short</p></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, text, _, _, truncated, _, _) = extractor.extract(1000, false);
        assert!(!truncated);
        assert!(text.contains("short"));
    }

    #[test]
    fn html_break_preserves_line_break() {
        let html = b"<!DOCTYPE html><html><body><p>before<br>after</p></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, text, _, _, _, _, _) = extractor.extract(1000, false);
        assert_eq!(text, "before\nafter");
    }

    #[test]
    fn html_relative_link_resolution() {
        let html = b"<!DOCTYPE html><html><body><a href=\"/path\">Link</a></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/base/");
        let (_, _, _, links, _, _, _, _) = extractor.extract(1000, true);
        assert!(!links.is_empty());
        assert_eq!(links[0].url, "https://example.com/path");
    }

    #[test]
    fn fetch_response_warning_present() {
        use crate::core::fetch::WebFetchResponse;
        let warning = WebFetchResponse::untrusted_warning();
        assert!(warning.contains("external_untrusted"));
        assert!(warning.contains("data"));
    }

    #[test]
    fn html_strips_script_and_style() {
        let html = b"<!DOCTYPE html><html><body>\
            <p>visible</p>\
            <script>alert('evil');</script>\
            <style>body{color:red}</style>\
            <p>after</p>\
        </body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, text, _, _, _, _, _) = extractor.extract(1000, false);
        assert!(text.contains("visible"), "got: {text:?}");
        assert!(text.contains("after"), "got: {text:?}");
        assert!(!text.contains("alert"), "script content leaked: {text:?}");
        assert!(
            !text.contains("color:red"),
            "style content leaked: {text:?}"
        );
        assert!(!text.contains("body{"), "css leaked: {text:?}");
    }

    #[test]
    fn html_strips_nav_footer_header_aside() {
        let html = b"<!DOCTYPE html><html><body>\
            <header>top chrome</header>\
            <nav>nav links</nav>\
            <main><p>main content</p></main>\
            <aside>sidebar</aside>\
            <footer>bottom chrome</footer>\
        </body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, text, _, _, _, _, _) = extractor.extract(1000, false);
        assert!(text.contains("main content"), "got: {text:?}");
        assert!(!text.contains("top chrome"), "header leaked: {text:?}");
        assert!(!text.contains("nav links"), "nav leaked: {text:?}");
        assert!(!text.contains("sidebar"), "aside leaked: {text:?}");
        assert!(!text.contains("bottom chrome"), "footer leaked: {text:?}");
    }

    #[test]
    fn html_strips_noscript_and_svg() {
        let html = b"<!DOCTYPE html><html><body>\
            <p>before</p>\
            <noscript>enable js</noscript>\
            <svg><text>x</text></svg>\
            <p>after</p>\
        </body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, text, _, _, _, _, _) = extractor.extract(1000, false);
        assert!(text.contains("before"), "got: {text:?}");
        assert!(text.contains("after"), "got: {text:?}");
        assert!(!text.contains("enable js"), "noscript leaked: {text:?}");
        assert!(!text.contains("svg"), "svg leaked: {text:?}");
    }

    #[test]
    fn non_utf8_body_emits_warning_and_decodes_lossy() {
        let html: &[u8] = b"<html><body><p>before</p>\xff\xfe<p>after</p></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (title, _, text, _, warnings, _, _, _) = extractor.extract(1000, false);
        assert!(
            warnings.iter().any(|w| w == NON_UTF8_WARNING),
            "expected non-UTF-8 warning, got: {warnings:?}"
        );
        assert!(text.contains("before"), "got: {text:?}");
        assert!(text.contains("after"), "got: {text:?}");
        assert!(title.is_none());
    }

    #[test]
    fn valid_utf8_body_has_no_warnings() {
        let html = b"<!DOCTYPE html><html><body><p>hello</p></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, _, _, warnings, _, _, _) = extractor.extract(1000, false);
        assert!(
            warnings.is_empty(),
            "expected no warnings, got: {warnings:?}"
        );
    }

    #[test]
    fn max_links_constant_is_reasonable() {
        const {
            assert!(MAX_LINKS >= 1);
            assert!(MAX_LINKS <= 1000);
        }
    }

    #[test]
    fn classify_same_page_anchor() {
        let page = url::Url::parse("https://example.com/page?q=1#section").unwrap();
        let link = url::Url::parse("https://example.com/page?q=1#other").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::SamePageAnchor);
    }

    #[test]
    fn classify_pdf_extension() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://example.com/doc.pdf").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::Pdf);
    }

    #[test]
    fn classify_image_extensions() {
        let page = url::Url::parse("https://example.com/").unwrap();
        for ext in &[".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".ico"] {
            let url = format!("https://example.com/photo{ext}");
            let link = url::Url::parse(&url).unwrap();
            assert_eq!(classify_link(&page, &link), LinkKind::Image);
        }
    }

    #[test]
    fn classify_source_code_extensions() {
        let page = url::Url::parse("https://example.com/").unwrap();
        for ext in &[
            ".rs", ".py", ".js", ".ts", ".go", ".c", ".json", ".toml", ".yaml",
        ] {
            let url = format!("https://example.com/file{ext}");
            let link = url::Url::parse(&url).unwrap();
            assert_eq!(classify_link(&page, &link), LinkKind::SourceCode);
        }
    }

    #[test]
    fn classify_download_extensions() {
        let page = url::Url::parse("https://example.com/").unwrap();
        for ext in &[".zip", ".tar", ".gz", ".exe", ".dmg", ".deb", ".rpm"] {
            let url = format!("https://example.com/archive{ext}");
            let link = url::Url::parse(&url).unwrap();
            assert_eq!(classify_link(&page, &link), LinkKind::Download);
        }
    }

    #[test]
    fn classify_feed_extensions() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let _rss = url::Url::parse("https://example.com/feed.xml").unwrap();
        let rss_ext = url::Url::parse("https://example.com/blog.rss").unwrap();
        let _atom_ext = url::Url::parse("https://example.com/atom.xml").unwrap();
        let feed_path = url::Url::parse("https://example.com/feed").unwrap();
        let rss_path = url::Url::parse("https://example.com/rss").unwrap();
        assert_eq!(classify_link(&page, &rss_ext), LinkKind::Feed);
        assert_eq!(classify_link(&page, &feed_path), LinkKind::Feed);
        assert_eq!(classify_link(&page, &rss_path), LinkKind::Feed);
    }

    #[test]
    fn classify_github_issue() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://github.com/rust-lang/rust/issues/12345").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::Issue);
    }

    #[test]
    fn classify_gitlab_merge_request() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://gitlab.com/group/project/merge_requests/42").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::PullRequest);
    }

    #[test]
    fn classify_github_pull_request() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://github.com/rust-lang/rust/pull/99999").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::PullRequest);
    }

    #[test]
    fn classify_github_release() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://github.com/rust-lang/rust/releases/tag/1.75").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::Release);
    }

    #[test]
    fn classify_security_advisory() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let ghsa = url::Url::parse("https://github.com/advisories/GHSA-xxxx").unwrap();
        let security = url::Url::parse("https://example.com/security/cve-2024-1234").unwrap();
        let advisories = url::Url::parse("https://example.com/advisories/123").unwrap();
        assert_eq!(classify_link(&page, &ghsa), LinkKind::SecurityAdvisory);
        assert_eq!(classify_link(&page, &security), LinkKind::SecurityAdvisory);
        assert_eq!(
            classify_link(&page, &advisories),
            LinkKind::SecurityAdvisory
        );
    }

    #[test]
    fn classify_documentation_by_host() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let rtd = url::Url::parse("https://myproject.readthedocs.io/en/latest/").unwrap();
        let docs_rs = url::Url::parse("https://docs.rs/serde/latest/serde/").unwrap();
        let mdn = url::Url::parse("https://developer.mozilla.org/en-US/docs/Web").unwrap();
        assert_eq!(classify_link(&page, &rtd), LinkKind::Documentation);
        assert_eq!(classify_link(&page, &docs_rs), LinkKind::Documentation);
        assert_eq!(classify_link(&page, &mdn), LinkKind::Documentation);
    }

    #[test]
    fn classify_api_reference_by_host() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link =
            url::Url::parse("https://docs.rs/serde/latest/serde/struct.Serializer.html").unwrap();
        // Without `/api/` in its path, docs.rs is classified as Documentation.
        assert_eq!(classify_link(&page, &link), LinkKind::Documentation);
        let api_link =
            url::Url::parse("https://docs.rs/crate/serde/latest/serde/api/struct.Foo.html")
                .unwrap();
        assert_eq!(classify_link(&page, &api_link), LinkKind::ApiReference);
    }

    #[test]
    fn classify_documentation_by_path() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://example.com/docs/getting-started").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::Documentation);
        let guide = url::Url::parse("https://example.com/guide/intro").unwrap();
        assert_eq!(classify_link(&page, &guide), LinkKind::Documentation);
    }

    #[test]
    fn classify_same_domain() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://example.com/about").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::SameDomain);
    }

    #[test]
    fn classify_external() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://other.com/page").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::External);
    }

    #[test]
    fn classify_link_populates_same_domain_field() {
        let html = b"<!DOCTYPE html><html><body>\
            <a href=\"/same\">same</a>\
            <a href=\"https://other.com/\">other</a>\
        </body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, _, links, _, _, _, _) = extractor.extract(1000, true);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].same_domain, Some(true));
        assert_eq!(links[0].link_kind, LinkKind::SameDomain);
        assert_eq!(links[1].same_domain, Some(false));
        assert_eq!(links[1].link_kind, LinkKind::External);
    }

    #[test]
    fn classify_link_populates_rel_field() {
        let html = b"<!DOCTYPE html><html><body>\
            <a href=\"/page\" rel=\"nofollow\">link</a>\
            <a href=\"/other\">plain</a>\
        </body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, _, links, _, _, _, _) = extractor.extract(1000, true);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].rel, Some("nofollow".to_string()));
        assert_eq!(links[1].rel, None);
    }

    #[test]
    fn extract_links_returns_total_seen_and_truncated() {
        let html = b"<!DOCTYPE html><html><body>\
            <a href=\"/a\">a</a>\
            <a href=\"/b\">b</a>\
            <a href=\"/c\">c</a>\
        </body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, _, _, _, _, links_seen, links_truncated) = extractor.extract(1000, true);
        assert_eq!(links_seen, 3);
        assert!(!links_truncated);
    }

    #[test]
    fn extracted_links_bound_text_and_reject_oversized_urls() {
        let long_text = "x".repeat(SNIPPET_MAX_CHARS + 1);
        let html = format!(
            "<html><body><a href=\"/ok\">{long_text}</a><a href=\"https://example.com/{}\">ok</a></body></html>",
            "x".repeat(SNIPPET_MAX_CHARS)
        );
        let result = extract_links_from_html(html.as_bytes(), "https://example.com/");

        assert_eq!(result.total_seen, 2);
        assert_eq!(result.links.len(), 1);
        assert_eq!(result.links[0].text.chars().count(), SNIPPET_MAX_CHARS);
        assert!(result.links[0].text.ends_with('…'));
        // The oversized URL was rejected before the cap, so truncation must remain false.
        assert!(
            !result.truncated,
            "rejected hrefs must not be reported as cap truncation"
        );
    }

    #[test]
    fn extract_links_truncated_only_when_the_cap_drops_a_link() {
        let mut html = String::from("<html><body>");
        for i in 0..(MAX_LINKS + 5) {
            html.push_str(&format!("<a href=\"/p{i}\">p{i}</a>"));
        }
        html.push_str("</body></html>");
        let result = extract_links_from_html(html.as_bytes(), "https://example.com/");

        assert_eq!(result.links.len(), MAX_LINKS);
        assert!(
            result.truncated,
            "dropping links at the cap must set the flag"
        );
    }

    #[test]
    fn rejected_after_cap_links_do_not_report_truncation() {
        let mut html = String::from("<html><body>");
        for i in 0..MAX_LINKS {
            html.push_str(&format!("<a href=\"/p{i}\">p{i}</a>"));
        }
        html.push_str("<a href=\"http://[broken\">bad</a></body></html>");
        let result = extract_links_from_html(html.as_bytes(), "https://example.com/");
        assert_eq!(result.links.len(), MAX_LINKS);
        assert_eq!(result.total_seen, MAX_LINKS + 1);
        assert!(
            !result.truncated,
            "invalid hrefs after the cap must not report truncation"
        );

        let mut html = String::from("<html><body>");
        for i in 0..MAX_LINKS {
            html.push_str(&format!("<a href=\"/p{i}\">p{i}</a>"));
        }
        html.push_str(&format!(
            "<a href=\"https://example.com/{}\">long</a></body></html>",
            "x".repeat(SNIPPET_MAX_CHARS)
        ));
        let result = extract_links_from_html(html.as_bytes(), "https://example.com/");
        assert_eq!(result.links.len(), MAX_LINKS);
        assert_eq!(result.total_seen, MAX_LINKS + 1);
        assert!(
            !result.truncated,
            "oversized URLs after the cap must not report truncation"
        );
    }

    #[test]
    fn admissible_after_cap_link_reports_truncation() {
        let mut html = String::from("<html><body>");
        for i in 0..=MAX_LINKS {
            html.push_str(&format!("<a href=\"/p{i}\">p{i}</a>"));
        }
        html.push_str("</body></html>");
        let result = extract_links_from_html(html.as_bytes(), "https://example.com/");
        assert_eq!(result.links.len(), MAX_LINKS);
        assert_eq!(result.total_seen, MAX_LINKS + 1);
        assert!(result.truncated);
    }

    #[test]
    fn title_and_description_are_bounded() {
        let long = "x".repeat(SNIPPET_MAX_CHARS + 500);
        let html = format!(
            "<html><head><title>{long}</title>\
             <meta name=\"description\" content=\"{long}\"></head><body>hi</body></html>"
        );
        let (title, description, ..) =
            extract_content(html.as_bytes(), "https://example.com/", 5000, true);

        assert_eq!(title.unwrap().chars().count(), SNIPPET_MAX_CHARS);
        assert_eq!(description.unwrap().chars().count(), SNIPPET_MAX_CHARS);
    }

    #[test]
    fn whitespace_only_description_is_allowed_and_empty() {
        let html =
            br#"<html><head><meta name="description" content="   "></head><body>hi</body></html>"#;
        let (_, description, ..) = extract_content(html, "https://example.com/", 5000, true);
        assert_eq!(description.as_deref(), Some(""));
    }

    #[test]
    fn classify_github_not_issues_is_same_domain() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link =
            url::Url::parse("https://github.com/rust-lang/rust/blob/main/src/main.rs").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::SourceCode);
    }

    #[test]
    fn classify_non_github_issues_is_not_issue_kind() {
        let page = url::Url::parse("https://example.com/").unwrap();
        let link = url::Url::parse("https://example.com/issues/123").unwrap();
        assert_eq!(classify_link(&page, &link), LinkKind::SameDomain);
    }

    #[test]
    fn markdown_links_inline_and_reference_resolve_against_page() {
        let markdown = "[inline](./docs) and [reference][r]\n\n[r]: https://example.com/ref";
        let result = extract_links_from_markdown(markdown, "https://example.com/base/page");
        assert_eq!(result.total_seen, 2);
        assert!(!result.truncated);
        let urls: Vec<&str> = result.links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(
            urls,
            vec!["https://example.com/base/docs", "https://example.com/ref"]
        );
        assert_eq!(result.links[0].text, "inline");
        assert_eq!(result.links[1].text, "reference");
    }

    #[test]
    fn markdown_links_respect_the_shared_cap() {
        let mut markdown = String::new();
        for index in 0..(MAX_LINKS + 3) {
            markdown.push_str(&format!("[link {index}](https://example.com/{index})\n\n"));
        }
        let result = extract_links_from_markdown(&markdown, "https://example.com/");
        assert_eq!(result.links.len(), MAX_LINKS);
        assert_eq!(result.total_seen, MAX_LINKS + 3);
        assert!(result.truncated);
    }

    #[test]
    fn markdown_without_links_is_empty_not_truncated() {
        let result = extract_links_from_markdown("# Title\n\nNo links here.", "https://x.com/");
        assert!(result.links.is_empty());
        assert_eq!(result.total_seen, 0);
        assert!(!result.truncated);
    }

    #[test]
    fn json_ld_date_published_is_read_with_its_field_and_precision() {
        let html = br#"<html><head><script type="application/ld+json">{"@type":"Article","datePublished":"2024-06-02T09:30:00Z"}</script></head><body>x</body></html>"#;
        let declared = extract_declared_publication_dates(html);
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].field, DECLARED_DATE_FIELD_JSON_LD);
        assert_eq!(declared[0].date, "2024-06-02");
        assert_eq!(declared[0].precision, DatePrecision::Day);
    }

    #[test]
    fn json_ld_graph_and_reduced_precision_are_read() {
        let html = br#"<html><head><script type="application/ld+json">{"@graph":[{"datePublished":"2024-06"}]}</script></head></html>"#;
        let declared = extract_declared_publication_dates(html);
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].date, "2024-06");
        assert_eq!(declared[0].precision, DatePrecision::Month);
    }

    #[test]
    fn article_published_time_meta_values_are_read() {
        let html = br#"<html><head><meta property="article:published_time" content="2024-06-02T00:00:00+00:00"><meta name="og:article:published_time" content="2024-06-03"></head></html>"#;
        let declared = extract_declared_publication_dates(html);
        assert_eq!(declared.len(), 2);
        assert_eq!(declared[0].field, DECLARED_DATE_FIELD_ARTICLE_PUBLISHED);
        assert_eq!(declared[0].date, "2024-06-02");
        assert_eq!(declared[1].field, DECLARED_DATE_FIELD_OG_ARTICLE_PUBLISHED);
        assert_eq!(declared[1].date, "2024-06-03");
    }

    #[test]
    fn a_page_without_a_declaration_yields_nothing() {
        let html =
            br#"<html><head><title>Notes</title></head><body><p>No date here.</p></body></html>"#;
        assert!(extract_declared_publication_dates(html).is_empty());
    }

    #[test]
    fn malformed_json_ld_yields_nothing_rather_than_an_error() {
        let html = br#"<html><head><script type="application/ld+json">{"datePublished":</script></head></html>"#;
        assert!(extract_declared_publication_dates(html).is_empty());
    }

    #[test]
    fn prose_relative_and_non_iso_values_are_refused() {
        for raw in [
            "March 3, 2024",
            "2 days ago",
            "yesterday",
            "2024/06/02",
            "02-06-2024",
            "2024-06-02 09:30",
            "",
        ] {
            assert!(normalize_declared_date(raw).is_none(), "{raw}");
        }
        assert_eq!(
            normalize_declared_date("2024-06-02"),
            Some(("2024-06-02".to_string(), DatePrecision::Day))
        );
        assert_eq!(
            normalize_declared_date("2024"),
            Some(("2024".to_string(), DatePrecision::Year))
        );
    }

    #[test]
    fn iso_date_time_prefix_handles_multibyte_at_the_boundary() {
        assert_eq!(iso_date_time_prefix("2024-01-0éT10:00:00Z"), None);
        assert_eq!(
            iso_date_time_prefix("2024-06-02T10:30:00Z"),
            Some("2024-06-02")
        );
    }

    #[test]
    fn time_elements_are_not_read_without_an_article_scoped_selector() {
        let html = br#"<html><body><time datetime="2024-06-02">June 2</time></body></html>"#;
        assert!(extract_declared_publication_dates(html).is_empty());
    }

    #[test]
    fn the_scan_stops_at_its_byte_ceiling() {
        let mut html = String::from("<html><head>");
        html.push_str(&" ".repeat(MAX_DECLARED_DATE_SCAN_BYTES));
        html.push_str("<script type=\"application/ld+json\">{\"datePublished\":\"2024-06-02\"}</script></head></html>");
        assert!(extract_declared_publication_dates(html.as_bytes()).is_empty());
    }

    #[test]
    fn the_declaration_count_is_bounded() {
        let mut html = String::from("<html><head>");
        for day in 1..=12 {
            html.push_str(&format!(
                "<meta property=\"article:published_time\" content=\"2024-06-{day:02}\">"
            ));
        }
        html.push_str("</head></html>");
        let declared = extract_declared_publication_dates(html.as_bytes());
        assert_eq!(declared.len(), MAX_DECLARED_DATE_VALUES);
    }

    #[test]
    fn repeated_identical_declarations_are_deduplicated() {
        let html = br#"<html><head><meta property="article:published_time" content="2024-06-02"><meta property="article:published_time" content="2024-06-02"></head></html>"#;
        assert_eq!(extract_declared_publication_dates(html).len(), 1);
    }

    #[test]
    fn link_resolution_and_classification_follow_the_page_base() {
        let html = b"<html><body>\
            <a href=\"/relative-target\">relative</a>\
            <a href=\"https://other.example/relative-target\">external</a>\
        </body></html>";
        let first = extract_links_from_html(html, "https://a.example/deep/page");
        let second = extract_links_from_html(html, "https://b.example/other/page");

        assert_eq!(first.links.len(), 2);
        assert_eq!(first.links[0].url, "https://a.example/relative-target");
        assert_eq!(first.links[0].same_domain, Some(true));
        assert_eq!(first.links[0].link_kind, LinkKind::SameDomain);
        assert_eq!(first.links[1].url, "https://other.example/relative-target");
        assert_eq!(first.links[1].same_domain, Some(false));
        assert_eq!(first.links[1].link_kind, LinkKind::External);

        assert_eq!(second.links[0].url, "https://b.example/relative-target");
        assert_ne!(first.links[0].url, second.links[0].url);
    }

    #[test]
    fn host_sensitive_link_kind_follows_the_page_host_for_identical_markup() {
        let issue_html = b"<html><body><a href=\"/org/repo/issues/7\">issue</a></body></html>";
        let github = extract_links_from_html(issue_html, "https://github.com/");
        let generic = extract_links_from_html(issue_html, "https://example.com/");
        assert_eq!(github.links[0].url, "https://github.com/org/repo/issues/7");
        assert_eq!(github.links[0].link_kind, LinkKind::Issue);
        assert_eq!(
            generic.links[0].url,
            "https://example.com/org/repo/issues/7"
        );
        assert_eq!(generic.links[0].link_kind, LinkKind::SameDomain);

        let anchor_html =
            b"<html><body><a href=\"https://a.example/plain/page#section\">anchor</a></body></html>";
        let same = extract_links_from_html(anchor_html, "https://a.example/plain/page");
        let other = extract_links_from_html(anchor_html, "https://b.example/plain/page");
        assert_eq!(same.links[0].link_kind, LinkKind::SamePageAnchor);
        assert_eq!(other.links[0].link_kind, LinkKind::External);
    }

    #[test]
    fn overlong_link_filtering_follows_the_resolved_hit_base() {
        let href = format!("/{}", "x".repeat(SNIPPET_MAX_CHARS - 40));
        let html = format!("<html><body><a href=\"{href}\">target</a></body></html>");
        let short_base = extract_links_from_html(html.as_bytes(), "https://e.co/");
        let long_base = extract_links_from_html(
            html.as_bytes(),
            &format!("https://{}.example/", "a".repeat(SNIPPET_MAX_CHARS)),
        );

        assert_eq!(short_base.total_seen, 1);
        assert_eq!(short_base.links.len(), 1);
        assert_eq!(short_base.links[0].url, format!("https://e.co{href}"));
        assert!(!short_base.truncated);
        assert_eq!(long_base.total_seen, 1);
        assert!(long_base.links.is_empty());
        assert!(!long_base.truncated);
    }

    #[test]
    fn include_links_false_returns_empty_link_state() {
        let html = b"<html><body><a href=\"/one\">one</a></body></html>";
        let extractor = HtmlExtractor::new(html, "https://example.com/");
        let (_, _, _, links, _, _, links_seen, links_truncated) = extractor.extract(1000, false);
        assert!(links.is_empty());
        assert_eq!(links_seen, 0);
        assert!(!links_truncated);
    }
}

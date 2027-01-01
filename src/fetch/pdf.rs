use super::pdf_quality::{classify_page_quality, count_cid_tokens, count_page_images};
use super::types::FetchError;
use crate::core::document::{
    BlockKind, DocumentChunk, DocumentKind, DocumentOutlineEntry, FetchDocument,
    FetchRenderMetadata, PdfDocumentMetadata, PdfPageMetadata, PdfPageQualityKind, RenderFormat,
    RenderedBlock,
};
use crate::core::fetch::RedactedString;
use crate::core::sanitize::{bound_text, strip_control_chars};
use crate::core::warning::{AgentWarning, WarningCode};

/// Code prefix the PDF path emits when the caller's page selection applied.
pub(crate) const PAGE_SELECTION_APPLIED: &str = "page selection applied";

const MAX_OUTLINE_ENTRIES: usize = 200;
const MAX_OUTLINE_DEPTH: usize = 6;
const MAX_OUTLINE_VISITED: usize = 1024;
const MAX_OUTLINE_TITLE_LEN: usize = 200;

/// Tolerated excess over the page count before untrusted `/St` labels fall back to decimal.
const MAX_PAGE_LABEL_SLACK: i64 = 1000;

/// Bounds on page-label generation so a catalog cannot expand a prefix across unbounded pages.
const MAX_PAGE_LABEL_PAGES: usize = 1024;
const MAX_PAGE_LABEL_PREFIX_CHARS: usize = 200;
const MAX_PAGE_LABEL_TOTAL_CHARS: usize = 100_000;

/// Hard cap on a single roman-numeral page label, independent of any caller.
const MAX_ROMAN_LABEL_CHARS: usize = 64;

fn bound_outline_title(title: &str) -> String {
    let (stripped, _) = strip_control_chars(title);
    let (bounded, _) = bound_text(&stripped, MAX_OUTLINE_TITLE_LEN);
    bounded
}

/// OCR policy for PDF extraction.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PdfOcrPolicy {
    /// Never attempt OCR (default).
    #[default]
    Never,
    /// Automatically decide when to OCR.
    Auto,
    /// Always attempt OCR.
    Always,
}

/// Options for PDF text extraction.
pub struct PdfExtractOptions {
    /// Specific pages to extract (1-indexed). If `None`, all pages
    /// up to `max_pages` are extracted.
    pub selected_pages: Option<Vec<u32>>,
    /// Accepted for wire compatibility, but encrypted PDFs are refused before extraction because ciphertext cannot be bounded after decompression.
    pub password: Option<RedactedString>,
    /// Whether to include media metadata.
    pub include_media: bool,
    /// OCR policy for this extraction.
    pub ocr_policy: PdfOcrPolicy,
}

/// Result of PDF text extraction.
#[derive(Debug)]
pub struct PdfExtractionResult {
    /// The structured document with page-indexed blocks and chunks.
    pub document: FetchDocument,
    /// Legacy text field with page markers.
    pub text: String,
    /// Title extracted from PDF metadata (if available).
    pub title: Option<String>,
    /// Warnings generated during extraction.
    pub warnings: Vec<String>,
    /// Structured warnings for agent consumption.
    pub structured_warnings: Vec<AgentWarning>,
    /// Whether the text was truncated at the character level.
    pub text_truncated: bool,
    /// Per-page extraction quality metadata.
    pub page_metadata: Vec<PdfPageMetadata>,
    /// Document-level PDF metadata from the Info dictionary.
    pub pdf_metadata: PdfDocumentMetadata,
    /// Whether the extracted content is usable.
    pub content_ok: bool,
    /// Document-level quality score in [0.0, 1.0].
    pub quality_score: f32,
}

/// Configuration for PDF extraction limits.
pub struct PdfLimits {
    /// Maximum number of pages to attempt extracting.
    pub max_pages: usize,
    /// Maximum characters to extract per page.
    pub max_chars_per_page: usize,
    /// Maximum total characters across all pages.
    pub max_total_chars: usize,
    /// Maximum stream-decompression size, enforced by a whole-document scan before parsing.
    pub max_decompressed_bytes: usize,
}

/// Parse a page selection specification into a sorted, deduplicated
/// list of 1-indexed page numbers.
pub fn parse_pdf_pages(
    spec: &str,
    total_pages: usize,
    max_pages: usize,
) -> Result<Vec<u32>, FetchError> {
    let pages = parse_pdf_page_spec(spec, max_pages)?;
    validate_pdf_page_range(&pages, total_pages)?;
    Ok(pages)
}

/// Validate parsed page numbers against an actual document page count.
fn validate_pdf_page_range(pages: &[u32], total_pages: usize) -> Result<(), FetchError> {
    let out_of_range: Vec<u32> = pages
        .iter()
        .copied()
        .filter(|&p| p as usize > total_pages)
        .collect();
    if !out_of_range.is_empty() {
        return Err(FetchError::PdfPageOutOfRange {
            requested: out_of_range,
            total_pages,
        });
    }
    Ok(())
}

/// Parse and bound a page selection without checking it against a document's page count; extraction validates the range.
pub fn parse_pdf_page_spec(spec: &str, max_pages: usize) -> Result<Vec<u32>, FetchError> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Err(FetchError::PdfPageSpecInvalid(
            "page specification must not be empty".into(),
        ));
    }

    // BTreeSet avoids quadratic duplicate checks on hostile specs and yields sorted pages.
    let mut selected: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(FetchError::PdfPageSpecInvalid(
                "empty segment in page specification".into(),
            ));
        }

        if let Some((start_str, end_str)) = part.split_once('-') {
            let start_str = start_str.trim();
            let end_str = end_str.trim();
            let start: u32 = start_str.parse().map_err(|_| {
                FetchError::PdfPageSpecInvalid(format!("invalid page number: '{start_str}'"))
            })?;
            let end: u32 = end_str.parse().map_err(|_| {
                FetchError::PdfPageSpecInvalid(format!("invalid page number: '{end_str}'"))
            })?;

            if start == 0 || end == 0 {
                return Err(FetchError::PdfPageSpecInvalid(
                    "page numbers are one-indexed; page 0 is not valid".into(),
                ));
            }

            let (start, end) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };

            let range_len = end.saturating_sub(start).saturating_add(1) as usize;
            if range_len > max_pages {
                return Err(FetchError::PdfPageSpecInvalid(format!(
                    "page range {start}-{end} ({range_len} pages) exceeds max_pages ({max_pages})"
                )));
            }

            for p in start..=end {
                selected.insert(p);
            }
        } else {
            let p: u32 = part.parse().map_err(|_| {
                FetchError::PdfPageSpecInvalid(format!("invalid page number: '{part}'"))
            })?;
            if p == 0 {
                return Err(FetchError::PdfPageSpecInvalid(
                    "page numbers are one-indexed; page 0 is not valid".into(),
                ));
            }
            selected.insert(p);
        }
    }

    let pages: Vec<u32> = selected.into_iter().collect();

    if pages.is_empty() {
        return Err(FetchError::PdfPageSpecInvalid(
            "page specification resolved to an empty selection".into(),
        ));
    }

    if pages.len() > max_pages {
        return Err(FetchError::PdfPageCapExceeded {
            selected: pages.len(),
            max_pages,
        });
    }

    Ok(pages)
}

fn decode_pdf_string(raw: &[u8]) -> String {
    if raw.len() >= 2 && raw[0] == 0xFE && raw[1] == 0xFF {
        let payload = &raw[2..];
        let payload = &payload[..payload.len() & !1];
        let (chunks, _) = payload.as_chunks::<2>();
        String::from_utf16_lossy(
            &chunks
                .iter()
                .map(|c| u16::from_be_bytes(*c))
                .collect::<Vec<_>>(),
        )
    } else if let Ok(s) = std::str::from_utf8(raw) {
        s.to_string()
    } else {
        // PDFDocEncoding defaults differ from Latin-1 only in a handful
        // of high-byte glyphs; Latin-1 is a close lossless approximation.
        raw.iter().map(|&b| b as char).collect()
    }
}

fn read_info_string(doc: &lopdf::Document, key: &[u8]) -> Option<String> {
    let info_ref = match doc.trailer.get(b"Info") {
        Ok(lopdf::Object::Reference(r)) => *r,
        _ => return None,
    };
    let info_obj = doc.get_object(info_ref).ok()?;
    let dict = info_obj.as_dict().ok()?;
    let obj = dict.get(key).ok()?;
    let raw = obj.as_str().ok()?;
    let s = decode_pdf_string(raw);
    let s = s.trim();
    if s.is_empty() {
        None
    } else {
        let (s, _) = strip_control_chars(s);
        let (s, _) = bound_text(&s, 500);
        Some(s)
    }
}

fn read_info_date(doc: &lopdf::Document, key: &[u8]) -> Option<String> {
    read_info_string(doc, key)
}

fn extract_pdf_metadata(doc: &lopdf::Document) -> PdfDocumentMetadata {
    PdfDocumentMetadata {
        title: read_info_string(doc, b"Title"),
        author: read_info_string(doc, b"Author"),
        subject: read_info_string(doc, b"Subject"),
        keywords: read_info_string(doc, b"Keywords"),
        creator: read_info_string(doc, b"Creator"),
        producer: read_info_string(doc, b"Producer"),
        creation_date: read_info_date(doc, b"CreationDate"),
        mod_date: read_info_date(doc, b"ModDate"),
        page_count: doc.get_pages().len(),
        page_labels: try_extract_page_labels(doc),
    }
}

fn try_extract_page_labels(doc: &lopdf::Document) -> Option<Vec<String>> {
    let catalog_ref = match doc.trailer.get(b"Root") {
        Ok(lopdf::Object::Reference(r)) => *r,
        _ => return None,
    };
    let catalog_obj = match doc.get_object(catalog_ref) {
        Ok(o) => o,
        _ => return None,
    };
    let catalog_dict = match catalog_obj.as_dict() {
        Ok(d) => d,
        _ => return None,
    };
    let labels_ref = match catalog_dict.get(b"PageLabels") {
        Ok(lopdf::Object::Reference(r)) => *r,
        _ => return None,
    };
    let labels_obj = match doc.get_object(labels_ref) {
        Ok(o) => o,
        _ => return None,
    };
    let labels_dict = match labels_obj.as_dict() {
        Ok(d) => d,
        _ => return None,
    };

    let nums_arr = match labels_dict.get(b"Nums") {
        Ok(lopdf::Object::Array(arr)) => arr,
        _ => return None,
    };

    let total_pages = doc.get_pages().len();
    let label_pages = total_pages.min(MAX_PAGE_LABEL_PAGES);
    let mut labels: Vec<Option<String>> = vec![None; label_pages];
    let mut total_label_chars = 0usize;

    let mut i = 0;
    while i < nums_arr.len() {
        let page_idx = match &nums_arr[i] {
            lopdf::Object::Integer(n) if *n >= 0 => *n as usize,
            lopdf::Object::Integer(_) => {
                i += 1;
                continue;
            }
            _ => {
                i += 1;
                continue;
            }
        };
        i += 1;
        if i >= nums_arr.len() {
            break;
        }
        let label_dict = match &nums_arr[i] {
            lopdf::Object::Reference(r) => match doc.get_object(*r) {
                Ok(lopdf::Object::Dictionary(d)) => d.clone(),
                _ => {
                    i += 1;
                    continue;
                }
            },
            lopdf::Object::Dictionary(d) => d.clone(),
            _ => {
                i += 1;
                continue;
            }
        };
        i += 1;

        let mut prefix = String::new();
        let mut style: Option<&str> = None;
        let mut start_number: i64 = 1;

        if let Ok(lopdf::Object::String(s, _)) = label_dict.get(b"P") {
            let decoded = decode_pdf_string(s);
            let (stripped, _) = strip_control_chars(&decoded);
            let (bounded, _) = bound_text(&stripped, MAX_PAGE_LABEL_PREFIX_CHARS);
            prefix = bounded;
        }
        if let Ok(lopdf::Object::Name(name)) = label_dict.get(b"S") {
            style = Some(match name.as_slice() {
                b"D" | b"decimaldigits" => "decimaldigits",
                b"R" | b"romanUppercase" => "romanUppercase",
                b"r" | b"romanLowercase" => "romanLowercase",
                b"A" | b"alphaUppercase" => "alphaUppercase",
                b"a" | b"alphaLowercase" => "alphaLowercase",
                _ => "decimaldigits",
            });
        }
        if let Ok(lopdf::Object::Integer(n)) = label_dict.get(b"St") {
            start_number = *n;
        }

        let start = start_number.max(1);
        let prefix_chars = prefix.chars().count();
        let max_label_number = (total_pages as i64).saturating_add(MAX_PAGE_LABEL_SLACK);
        for (p, label) in labels
            .iter_mut()
            .enumerate()
            .take(label_pages)
            .skip(page_idx)
        {
            let num = start.saturating_add((p - page_idx) as i64);
            let suffix = match style {
                None => String::new(),
                Some(style) => {
                    if num > max_label_number {
                        // Untrusted `/St` values can expand roman or alpha labels without bound, so fall back to decimal.
                        num.to_string()
                    } else {
                        let n = num as usize;
                        match style {
                            "romanLowercase" => to_roman_lower(n),
                            "romanUppercase" => to_roman_upper(n),
                            "alphaLowercase" => to_alpha_lower(n),
                            "alphaUppercase" => to_alpha_upper(n),
                            _ => n.to_string(),
                        }
                    }
                }
            };
            let label_chars = prefix_chars + suffix.chars().count();
            if total_label_chars.saturating_add(label_chars) > MAX_PAGE_LABEL_TOTAL_CHARS {
                break;
            }
            total_label_chars += label_chars;
            *label = Some(format!("{prefix}{suffix}"));
        }
    }

    if labels.iter().all(|l| l.is_none()) {
        None
    } else {
        Some(labels.into_iter().map(|l| l.unwrap_or_default()).collect())
    }
}

fn to_roman_upper(mut n: usize) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let vals = [1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
    let syms = [
        "M", "CM", "D", "CD", "C", "XC", "L", "XL", "X", "IX", "V", "IV", "I",
    ];
    let mut result = String::new();
    for (&v, s) in vals.iter().zip(syms.iter()) {
        while n >= v {
            // Cap output because callers may supply an unbounded page label.
            if result.chars().count() >= MAX_ROMAN_LABEL_CHARS {
                return result;
            }
            result.push_str(s);
            n -= v;
        }
    }
    result
}

fn to_roman_lower(n: usize) -> String {
    to_roman_upper(n).to_lowercase()
}

fn to_alpha_upper(mut n: usize) -> String {
    if n == 0 {
        return String::new();
    }
    n -= 1;
    let mut result = Vec::new();
    result.push((b'A' + (n % 26) as u8) as char);
    n /= 26;
    while n > 0 {
        n -= 1;
        result.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    result.into_iter().rev().collect()
}

fn to_alpha_lower(n: usize) -> String {
    to_alpha_upper(n).to_lowercase()
}

fn try_extract_outline(doc: &lopdf::Document) -> (Vec<DocumentOutlineEntry>, bool) {
    let catalog = match doc.trailer.get(b"Root") {
        Ok(lopdf::Object::Reference(catalog_ref)) => match doc.get_object(*catalog_ref) {
            Ok(obj) => obj,
            Err(_) => return (Vec::new(), false),
        },
        _ => return (Vec::new(), false),
    };

    let catalog_dict = match catalog.as_dict() {
        Ok(d) => d,
        Err(_) => return (Vec::new(), false),
    };

    let outlines_ref = match catalog_dict.get(b"Outlines") {
        Ok(lopdf::Object::Reference(r)) => *r,
        _ => return (Vec::new(), false),
    };

    let outlines_obj = match doc.get_object(outlines_ref) {
        Ok(o) => o,
        Err(_) => return (Vec::new(), false),
    };

    let outlines_dict = match outlines_obj.as_dict() {
        Ok(d) => d,
        Err(_) => return (Vec::new(), false),
    };

    let first_ref = match outlines_dict.get(b"First") {
        Ok(lopdf::Object::Reference(r)) => *r,
        _ => return (Vec::new(), false),
    };

    let mut entries = Vec::new();
    let mut visited = std::collections::HashSet::new();
    let mut visited_count = 0usize;
    let mut truncated = false;
    collect_outline_entries(
        doc,
        first_ref,
        0,
        &mut entries,
        &mut visited,
        &mut visited_count,
        &mut truncated,
    );
    (entries, truncated)
}

fn collect_outline_entries(
    doc: &lopdf::Document,
    obj_ref: lopdf::ObjectId,
    depth: usize,
    out: &mut Vec<DocumentOutlineEntry>,
    visited: &mut std::collections::HashSet<lopdf::ObjectId>,
    visited_count: &mut usize,
    truncated: &mut bool,
) {
    let mut current = Some(obj_ref);
    while let Some(obj_ref) = current.take() {
        if *visited_count >= MAX_OUTLINE_VISITED {
            *truncated = true;
            return;
        }
        if !visited.insert(obj_ref) {
            return;
        }
        *visited_count += 1;

        let obj = match doc.get_object(obj_ref) {
            Ok(o) => o,
            Err(_) => return,
        };

        let dict = match obj.as_dict() {
            Ok(d) => d,
            Err(_) => return,
        };

        let title = match dict.get(b"Title") {
            Ok(lopdf::Object::String(s, _)) => {
                let decoded = decode_pdf_string(s);
                bound_outline_title(decoded.trim())
            }
            _ => String::new(),
        };

        if depth >= MAX_OUTLINE_DEPTH || out.len() >= MAX_OUTLINE_ENTRIES {
            if !title.is_empty() || dict.get(b"First").is_ok() || dict.get(b"Next").is_ok() {
                *truncated = true;
            }
            return;
        }

        if !title.is_empty() {
            let page_num = resolve_outline_page(doc, dict);
            out.push(DocumentOutlineEntry {
                level: depth + 1,
                title,
                anchor: None,
                block_index: None,
                page: page_num.map(|p| p as usize),
            });
        }

        let child_ref = match dict.get(b"First") {
            Ok(lopdf::Object::Reference(r)) => Some(*r),
            _ => None,
        };
        let next_ref = match dict.get(b"Next") {
            Ok(lopdf::Object::Reference(r)) => Some(*r),
            _ => None,
        };

        if let Some(child_ref) = child_ref {
            collect_outline_entries(
                doc,
                child_ref,
                depth + 1,
                out,
                visited,
                visited_count,
                truncated,
            );
        }

        current = next_ref;
    }
}

fn resolve_outline_page(doc: &lopdf::Document, dict: &lopdf::Dictionary) -> Option<u32> {
    let dest = match dict.get(b"Dest") {
        Ok(d) => d.clone(),
        Err(_) => {
            if let Ok(lopdf::Object::Reference(action_ref)) = dict.get(b"A") {
                if let Ok(action_obj) = doc.get_object(*action_ref) {
                    if let Ok(action_dict) = action_obj.as_dict() {
                        if let Ok(d) = action_dict.get(b"D") {
                            d.clone()
                        } else {
                            return None;
                        }
                    } else {
                        return None;
                    }
                } else {
                    return None;
                }
            } else {
                return None;
            }
        }
    };

    match dest {
        lopdf::Object::Reference(page_ref) => {
            let page_ids = doc.get_pages();
            page_ids
                .iter()
                .find(|(_, &id)| id == page_ref)
                .map(|(&num, _)| num)
        }
        lopdf::Object::Array(ref arr) => {
            if let Some(lopdf::Object::Reference(page_ref)) = arr.first() {
                let page_ids = doc.get_pages();
                page_ids
                    .iter()
                    .find(|(_, &id)| id == *page_ref)
                    .map(|(&num, _)| num)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Extract text from a PDF byte slice with optional page selection
/// and quality metadata.
pub fn extract_pdf_text(
    bytes: &[u8],
    max_chars: usize,
    limits: &PdfLimits,
    options: Option<&PdfExtractOptions>,
) -> Result<PdfExtractionResult, FetchError> {
    super::pdf_stream::scan_stream_budget(bytes, limits.max_decompressed_bytes)?;

    let doc = lopdf::Document::load_mem(bytes).map_err(|e| {
        let msg = e.to_string();
        if msg.contains("encrypted") || msg.contains("password") || msg.contains("Encrypt") {
            FetchError::PdfEncrypted
        } else {
            FetchError::PdfParseError(msg)
        }
    })?;

    if doc.is_encrypted() {
        return Err(FetchError::PdfEncrypted);
    }

    let all_pages = doc.get_pages();
    let total_page_count = all_pages.len();

    if total_page_count == 0 {
        return Err(FetchError::PdfNoExtractableText);
    }

    if let Some(opts) = options {
        if let Some(ref selected) = opts.selected_pages {
            validate_pdf_page_range(selected, total_page_count)?;
        }
    }

    let pages_to_extract: Vec<u32> = if let Some(opts) = options {
        if let Some(ref selected) = opts.selected_pages {
            selected.clone()
        } else {
            let mut page_numbers: Vec<u32> = all_pages.keys().copied().collect();
            page_numbers.sort();
            page_numbers.into_iter().take(limits.max_pages).collect()
        }
    } else {
        let mut page_numbers: Vec<u32> = all_pages.keys().copied().collect();
        page_numbers.sort();
        page_numbers.into_iter().take(limits.max_pages).collect()
    };

    let has_page_selection = options.and_then(|o| o.selected_pages.as_ref()).is_some();

    let ocr_policy = options.map(|o| o.ocr_policy).unwrap_or_default();
    let include_media = options.map(|o| o.include_media).unwrap_or(false);
    if matches!(ocr_policy, PdfOcrPolicy::Always) {
        return Err(FetchError::PdfOcrUnavailable);
    }

    let mut blocks: Vec<RenderedBlock> = Vec::new();
    let mut outline: Vec<DocumentOutlineEntry> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut structured_warnings: Vec<AgentWarning> = Vec::new();
    let mut page_metadata_list: Vec<PdfPageMetadata> = Vec::new();
    let mut total_chars: usize = 0;
    let mut pages_with_text: usize = 0;
    let mut pages_blank: usize = 0;
    let mut text_truncated = false;

    let (extracted_outline, outline_truncated) = try_extract_outline(&doc);
    outline.extend(extracted_outline);

    for &page_num in &pages_to_extract {
        let image_count = count_page_images(&doc, page_num);
        let has_images = image_count > 0;
        let page_text_result = doc.extract_text(&[page_num]);
        let page_text = match page_text_result {
            Ok(t) => t.trim().to_string(),
            Err(_) => {
                page_metadata_list.push(PdfPageMetadata {
                    page: page_num as usize,
                    quality_kind: PdfPageQualityKind::ExtractionFailed,
                    quality_score: 0.0,
                    extracted_chars: 0,
                    cid_token_count: 0,
                    image_count: if include_media {
                        Some(image_count)
                    } else {
                        None
                    },
                    warnings: vec!["extraction failed for this page".to_string()],
                });
                warnings.push(format!("page {page_num}: extraction failed"));
                structured_warnings.push(AgentWarning::new(
                    WarningCode::FetchWarning,
                    format!("page {page_num}: text extraction failed"),
                ));
                continue;
            }
        };

        let (quality_kind, quality_score) = classify_page_quality(&page_text, has_images);

        let cid_count = count_cid_tokens(&page_text);

        let mut page_warnings: Vec<String> = Vec::new();

        match quality_kind {
            PdfPageQualityKind::Blank => {
                pages_blank += 1;
                page_metadata_list.push(PdfPageMetadata {
                    page: page_num as usize,
                    quality_kind,
                    quality_score,
                    extracted_chars: 0,
                    cid_token_count: 0,
                    image_count: if include_media {
                        Some(image_count)
                    } else {
                        None
                    },
                    warnings: Vec::new(),
                });
                continue;
            }
            PdfPageQualityKind::ExtractionFailed => {
                page_metadata_list.push(PdfPageMetadata {
                    page: page_num as usize,
                    quality_kind,
                    quality_score,
                    extracted_chars: 0,
                    cid_token_count: 0,
                    image_count: if include_media {
                        Some(image_count)
                    } else {
                        None
                    },
                    warnings: vec!["extraction failed for this page".to_string()],
                });
                continue;
            }
            PdfPageQualityKind::CidCorrupt => {
                page_warnings.push(format!(
                    "page {page_num} contains CID-encoded text that may be garbled"
                ));
                structured_warnings.push(AgentWarning::new(
                    WarningCode::PdfPageCidCorrupt,
                    format!("page {page_num} contains CID-encoded text that may be garbled"),
                ));
            }
            PdfPageQualityKind::ScannedOrImageOnly => {
                page_warnings.push(format!(
                    "page {page_num} appears to be scanned or image-only"
                ));
                structured_warnings.push(AgentWarning::new(
                    WarningCode::PdfPageLikelyScanned,
                    format!("page {page_num} appears to be scanned or image-only"),
                ));
                if matches!(ocr_policy, PdfOcrPolicy::Auto) {
                    structured_warnings.push(AgentWarning::new(
                        WarningCode::PdfOcrUnavailable,
                        format!(
                            "page {page_num}: OCR is unavailable in this build; no text was recovered for this page"
                        ),
                    ));
                }
            }
            PdfPageQualityKind::SparseText => {
                page_warnings.push(format!("page {page_num} has sparse or low-quality text"));
                structured_warnings.push(AgentWarning::new(
                    WarningCode::PdfPageSparseText,
                    format!("page {page_num} has sparse or low-quality text"),
                ));
            }
            PdfPageQualityKind::CleanText => {}
        }

        pages_with_text += 1;

        let (stripped, _) = strip_control_chars(&page_text);
        let (bounded_page_text, page_bound_truncated) =
            bound_text(&stripped, limits.max_chars_per_page);
        if page_bound_truncated {
            text_truncated = true;
        }
        let page_text_chars = bounded_page_text.chars().count();

        if total_chars + page_text_chars > limits.max_total_chars {
            let remaining = limits.max_total_chars.saturating_sub(total_chars);
            if remaining > 0 {
                let bounded = bounded_page_text
                    .chars()
                    .take(remaining)
                    .collect::<String>();
                let block_chars = bounded.chars().count();
                let page_index = usize::try_from(page_num).unwrap_or(usize::MAX);
                let block = RenderedBlock {
                    kind: BlockKind::Paragraph,
                    text: bounded,
                    level: None,
                    anchor: None,
                    language: None,
                    line_start: None,
                    line_end: None,
                    page: Some(page_index),
                };
                blocks.push(block);
                outline.push(DocumentOutlineEntry {
                    level: 1,
                    title: format!("Page {page_num}"),
                    anchor: None,
                    block_index: Some(blocks.len() - 1),
                    page: Some(page_index),
                });
                page_metadata_list.push(PdfPageMetadata {
                    page: page_index,
                    quality_kind,
                    quality_score,
                    extracted_chars: block_chars,
                    cid_token_count: cid_count,
                    image_count: if include_media {
                        Some(image_count)
                    } else {
                        None
                    },
                    warnings: page_warnings,
                });
                total_chars += block_chars;
            }
            text_truncated = true;
            warnings.push(format!(
                "PDF total character limit ({}) exceeded after page {} ({} characters kept)",
                limits.max_total_chars, page_num, total_chars
            ));
            break;
        }

        let block = RenderedBlock {
            kind: BlockKind::Paragraph,
            text: bounded_page_text,
            level: None,
            anchor: None,
            language: None,
            line_start: None,
            line_end: None,
            page: Some(page_num as usize),
        };
        blocks.push(block);

        outline.push(DocumentOutlineEntry {
            level: 1,
            title: format!("Page {page_num}"),
            anchor: None,
            block_index: Some(blocks.len() - 1),
            page: Some(page_num as usize),
        });

        page_metadata_list.push(PdfPageMetadata {
            page: page_num as usize,
            quality_kind,
            quality_score,
            extracted_chars: page_text_chars,
            cid_token_count: cid_count,
            image_count: if include_media {
                Some(image_count)
            } else {
                None
            },
            warnings: page_warnings,
        });

        total_chars += page_text_chars;
    }

    if pages_blank > 0 && pages_blank == pages_to_extract.len() {
        return Err(FetchError::PdfNoExtractableText);
    }

    if pages_with_text == 0 && pages_blank > 0 {
        return Err(FetchError::PdfNoExtractableText);
    }

    if pages_blank > 0 {
        warnings.push(format!(
            "{pages_blank} of {} pages had no extractable text",
            pages_to_extract.len()
        ));
    }

    let sparse_pages: Vec<usize> = page_metadata_list
        .iter()
        .filter(|m| {
            matches!(
                m.quality_kind,
                PdfPageQualityKind::SparseText
                    | PdfPageQualityKind::CidCorrupt
                    | PdfPageQualityKind::ScannedOrImageOnly
            )
        })
        .map(|m| m.page)
        .collect();

    if !sparse_pages.is_empty() {
        let page_list = format_page_list(&sparse_pages);
        let kinds: Vec<&str> = page_metadata_list
            .iter()
            .filter(|m| sparse_pages.contains(&m.page))
            .map(|m| match m.quality_kind {
                PdfPageQualityKind::SparseText => "sparse text",
                PdfPageQualityKind::CidCorrupt => "CID-corrupt",
                PdfPageQualityKind::ScannedOrImageOnly => "scanned/image-only",
                _ => "",
            })
            .filter(|s| !s.is_empty())
            .fold(Vec::<&str>::new(), |mut acc, kind| {
                if !acc.contains(&kind) {
                    acc.push(kind);
                }
                acc
            });
        let kind_str = kinds.join(", ");
        warnings.push(format!(
            "pages {page_list} appear {kind_str}; OCR is unavailable in this build"
        ));
    }

    if has_page_selection {
        let page_list = format_page_list(
            &pages_to_extract
                .iter()
                .map(|&p| p as usize)
                .collect::<Vec<_>>(),
        );
        warnings.push(format!("{PAGE_SELECTION_APPLIED}: {page_list}"));
        structured_warnings.push(AgentWarning::new(
            WarningCode::PdfPageSelectionApplied,
            format!("{PAGE_SELECTION_APPLIED}: {page_list}"),
        ));
    }

    if outline_truncated {
        warnings.push(format!(
            "PDF outline truncated at {MAX_OUTLINE_ENTRIES} entries"
        ));
        structured_warnings.push(AgentWarning::new(
            WarningCode::PdfOutlineTruncated,
            format!("PDF outline truncated at {MAX_OUTLINE_ENTRIES} entries"),
        ));
    }

    let mut legacy_text_parts: Vec<String> = Vec::new();
    let mut first_page = true;
    for block in &blocks {
        let page = block.page.unwrap_or(0);
        if !first_page {
            legacy_text_parts.push(format!("\n--- Page {page} ---\n"));
        } else {
            legacy_text_parts.push(format!("--- Page {page} ---\n"));
            first_page = false;
        }
        legacy_text_parts.push(block.text.clone());
    }
    let legacy_text = legacy_text_parts.join("");

    let (bounded_legacy, legacy_truncated) = bound_text(&legacy_text, max_chars);
    if legacy_truncated {
        text_truncated = true;
    }

    let first_page_num = pages_to_extract.first().copied().unwrap_or(1) as usize;
    let last_page_num = pages_to_extract.last().copied().unwrap_or(1) as usize;

    let chunks = if !blocks.is_empty() {
        let chunk_text = blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        vec![DocumentChunk {
            chunk_id: "chunk_0".to_string(),
            text: chunk_text,
            heading_path: Vec::new(),
            block_start: 0,
            block_end: blocks.len().saturating_sub(1),
            page_start: Some(first_page_num),
            page_end: Some(last_page_num),
        }]
    } else {
        Vec::new()
    };

    let pdf_meta = extract_pdf_metadata(&doc);
    let title = pdf_meta.title.clone();

    let doc_quality_score = if page_metadata_list.is_empty() {
        0.0
    } else {
        let total_weight: f32 = page_metadata_list.iter().map(|m| m.quality_score).sum();
        total_weight / page_metadata_list.len() as f32
    };

    let content_ok = pages_with_text > 0
        && !page_metadata_list.iter().all(|m| {
            matches!(
                m.quality_kind,
                PdfPageQualityKind::Blank
                    | PdfPageQualityKind::ExtractionFailed
                    | PdfPageQualityKind::ScannedOrImageOnly
            )
        });

    let text_chars_returned = bounded_legacy.chars().count();

    let document = FetchDocument {
        doc_id: String::new(),
        kind: DocumentKind::Pdf,
        format: None,
        parts: Vec::new(),
        parts_total: 0,
        render_format: RenderFormat::AgentBlocksV1,
        text_format: "plain".to_string(),
        text_chars_returned,
        text_truncated,
        block_truncated: false,
        document_truncated: text_truncated,
        link_truncated: false,
        metadata: Some(FetchRenderMetadata {
            bytes_read: Some(bytes.len()),
            content_length: None,
            charset: None,
            redirects_followed: 0,
            source_extension: Some("pdf".to_string()),
            detected_language: None,
            markdown_tokens: None,
            original_tokens: None,
        }),
        outline,
        blocks,
        chunks,
        declared_dates: Vec::new(),
    };

    Ok(PdfExtractionResult {
        document,
        text: bounded_legacy,
        title,
        warnings,
        structured_warnings,
        text_truncated,
        page_metadata: page_metadata_list,
        pdf_metadata: pdf_meta,
        content_ok,
        quality_score: doc_quality_score,
    })
}

fn format_page_list(pages: &[usize]) -> String {
    if pages.len() <= 3 {
        pages
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        let others = pages.len() - 2;
        let noun = if others == 1 { "other" } else { "others" };
        format!("{}, {}, and {others} {noun}", pages[0], pages[1])
    }
}

#[cfg(test)]
#[path = "pdf_tests.rs"]
mod tests;

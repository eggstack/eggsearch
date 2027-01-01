pub(crate) fn project_cached_response(
    response: &mut crate::core::fetch::WebFetchResponse,
    window_chars: usize,
    sanitize_output: bool,
    identity_title: Option<&str>,
    identity_kind: &str,
) {
    let final_url = response.final_url.clone();
    if let Some(neutral) = response.unframed_title.clone() {
        response.title = Some(crate::core::sanitize::frame_if_sanitized(
            &neutral,
            "title",
            &final_url,
            sanitize_output,
        ));
    }
    if let Some(neutral) = response.unframed_description.clone() {
        response.description = Some(crate::core::sanitize::frame_if_sanitized(
            &neutral,
            "description",
            &final_url,
            sanitize_output,
        ));
    }
    let mut text = response.unframed_text.clone().map(|neutral| {
        crate::core::sanitize::frame_if_sanitized(&neutral, "text", &final_url, sanitize_output)
    });
    if let Some(document) = response.document.as_mut() {
        if document.format.is_some() {
            for part in &mut document.parts {
                if let Some(part_title) = part.title.as_mut() {
                    *part_title = crate::core::sanitize::frame_if_sanitized(
                        part_title,
                        "document_part_title",
                        &final_url,
                        sanitize_output,
                    );
                }
                part.text = crate::core::sanitize::frame_if_sanitized(
                    &part.text,
                    "document_part",
                    &final_url,
                    sanitize_output,
                );
                part.chars = part.text.chars().count();
            }
            let joined = document
                .parts
                .iter()
                .map(|part| part.text.as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            let (bounded, _) = crate::core::sanitize::bound_text(&joined, window_chars);
            text = Some(crate::core::sanitize::frame_if_sanitized(
                &bounded,
                "text",
                &final_url,
                sanitize_output,
            ));
        } else if document.kind == crate::core::document::DocumentKind::Html
            && !document.blocks.is_empty()
        {
            let markdown = document.text_format == "markdown";
            let (projected, truncated) = crate::fetch::projection::project_document_text(
                &document.blocks,
                window_chars,
                markdown,
            );
            let chars = projected.chars().count();
            text = Some(crate::core::sanitize::frame_if_sanitized(
                &projected,
                "text",
                &final_url,
                sanitize_output,
            ));
            document.text_chars_returned = chars;
            document.text_truncated = truncated;
        }
        let kind = if identity_kind.is_empty() {
            crate::core::document::document_identity_kind(document)
        } else {
            identity_kind
        };
        crate::core::document::recompute_document_identity(
            document,
            &final_url,
            identity_title,
            kind,
        );
    }
    response.text = text;
}

pub(crate) fn cached_document_response(
    requested_url: &str,
    raw: &crate::fetch::cache::RawFetchCacheEntry,
    document: &crate::fetch::cache::CachedExtractedDocument,
    extraction_key: &crate::fetch::cache::ExtractionCacheKey,
    selector_scope: Option<&crate::fetch::scope::SelectorScope>,
    window_chars: usize,
    sanitize_output: bool,
) -> Option<crate::core::fetch::WebFetchResponse> {
    use crate::core::document::{DocumentKind, RenderFormat};
    use crate::core::fetch::{ExtractMode, FetchRepresentation};
    use crate::fetch::detect::{
        charset_from_content_type, document_source_extension_from_url, extraction_classification,
        source_extension_from_url, ExtractionClassification,
    };
    use crate::fetch::extract::{
        extract_links_from_html, extract_links_from_markdown, LinkExtractionResult,
    };

    let actual_classification = extraction_classification(
        raw.content_type.as_deref(),
        &raw.final_url,
        &raw.body,
        raw.representation == crate::fetch::cache::RawRepresentation::BrowserDom,
    );
    let classification = &extraction_key.classification;
    if !matches!(classification, ExtractionClassification::Unspecified)
        && *classification != actual_classification
    {
        return None;
    }

    let browser = matches!(classification, ExtractionClassification::Browser { .. })
        || raw.representation == crate::fetch::cache::RawRepresentation::BrowserDom;
    let mut stored = document.clone();
    let link_result = if extraction_key.include_links {
        match classification {
            ExtractionClassification::Browser { .. } | ExtractionClassification::Html { .. } => {
                extract_links_from_html(&raw.body, &raw.final_url)
            }
            ExtractionClassification::Text {
                representation: Some(FetchRepresentation::Markdown),
                ..
            } => extract_links_from_markdown(&String::from_utf8_lossy(&raw.body), &raw.final_url),
            ExtractionClassification::Unspecified
                if stored.representation == Some(FetchRepresentation::Markdown) =>
            {
                extract_links_from_markdown(&String::from_utf8_lossy(&raw.body), &raw.final_url)
            }
            ExtractionClassification::Unspecified
                if stored
                    .document
                    .as_ref()
                    .is_some_and(|structured| structured.kind == DocumentKind::Html) =>
            {
                extract_links_from_html(&raw.body, &raw.final_url)
            }
            _ => LinkExtractionResult {
                links: Vec::new(),
                total_seen: 0,
                truncated: false,
            },
        }
    } else {
        LinkExtractionResult {
            links: Vec::new(),
            total_seen: 0,
            truncated: false,
        }
    };
    stored.links = link_result.links;
    stored.links_seen = (link_result.total_seen > 0).then_some(link_result.total_seen);
    stored.links_truncated = link_result.truncated;
    stored.representation = match classification {
        ExtractionClassification::Browser { .. } | ExtractionClassification::Html { .. } => {
            Some(FetchRepresentation::Html)
        }
        ExtractionClassification::Document { .. } => Some(FetchRepresentation::Document),
        ExtractionClassification::Pdf => Some(FetchRepresentation::PdfText),
        ExtractionClassification::Text { representation, .. } => *representation,
        ExtractionClassification::Unsupported | ExtractionClassification::Unspecified => {
            stored.representation
        }
    };

    let unframed_document_parts = stored
        .document
        .as_ref()
        .map(|structured_document| structured_document.parts.clone());
    let html_title = stored.title.clone();
    let document_chars = extraction_key.budget.document_chars;
    let mut projected_html_text = None;
    if let Some(structured) = stored.document.as_mut() {
        structured.link_truncated = link_result.truncated;
        match classification {
            ExtractionClassification::Browser { .. } => {
                structured.kind = DocumentKind::Html;
                structured.format = None;
                structured.render_format = RenderFormat::AgentBlocksV1;
                structured.text_format = text_format_for(extraction_key.extract_mode).to_string();
            }
            ExtractionClassification::Html { .. } => {
                structured.kind = DocumentKind::Html;
                structured.format = None;
                structured.render_format = RenderFormat::AgentBlocksV1;
                structured.text_format = text_format_for(extraction_key.extract_mode).to_string();
            }
            ExtractionClassification::Pdf => {
                structured.kind = DocumentKind::Pdf;
                structured.format = None;
                structured.render_format = RenderFormat::AgentBlocksV1;
                structured.text_format = "plain".to_string();
            }
            ExtractionClassification::Document { format, .. } => {
                structured.kind = if *format == crate::core::document::DocumentFormat::Csv {
                    DocumentKind::Csv
                } else {
                    DocumentKind::PlainText
                };
                structured.format = Some(*format);
                structured.render_format = RenderFormat::LegacyText;
                structured.text_format = text_format_for(extraction_key.extract_mode).to_string();
            }
            ExtractionClassification::Text { kind, .. } => {
                structured.kind = *kind;
                structured.format = None;
                structured.render_format = RenderFormat::AgentBlocksV1;
                structured.text_format = text_format_for(extraction_key.extract_mode).to_string();
            }
            ExtractionClassification::Unsupported | ExtractionClassification::Unspecified => {}
        }
        if let Some(metadata) = structured.metadata.as_mut() {
            metadata.bytes_read = Some(raw.body.len());
            metadata.content_length = raw.content_length_header;
            metadata.redirects_followed = raw.redirect_count;
            let parse_tokens = |name: &str| crate::fetch::detect::token_header(&raw.headers, name);
            match classification {
                ExtractionClassification::Browser { detected_language } => {
                    metadata.charset = None;
                    metadata.source_extension = None;
                    metadata.detected_language = detected_language.clone();
                    metadata.markdown_tokens = None;
                    metadata.original_tokens = None;
                }
                ExtractionClassification::Html { detected_language } => {
                    metadata.charset = charset_from_content_type(raw.content_type.as_deref());
                    metadata.source_extension = source_extension_from_url(&raw.final_url);
                    metadata.detected_language = detected_language.clone();
                    metadata.markdown_tokens = parse_tokens("x-markdown-tokens");
                    metadata.original_tokens = parse_tokens("x-original-tokens");
                }
                ExtractionClassification::Document { .. } => {
                    metadata.charset = None;
                    metadata.source_extension = document_source_extension_from_url(&raw.final_url);
                    metadata.detected_language = None;
                    metadata.markdown_tokens = parse_tokens("x-markdown-tokens");
                    metadata.original_tokens = parse_tokens("x-original-tokens");
                }
                ExtractionClassification::Pdf => {
                    let metadata_only = extraction_key.extract_mode == ExtractMode::MetadataOnly;
                    metadata.charset = metadata_only
                        .then(|| charset_from_content_type(raw.content_type.as_deref()))
                        .flatten();
                    metadata.source_extension = if metadata_only {
                        source_extension_from_url(&raw.final_url)
                    } else {
                        Some("pdf".to_string())
                    };
                    metadata.detected_language = None;
                    metadata.markdown_tokens = None;
                    metadata.original_tokens = None;
                }
                ExtractionClassification::Text { language, .. } => {
                    metadata.charset = charset_from_content_type(raw.content_type.as_deref());
                    metadata.source_extension = source_extension_from_url(&raw.final_url);
                    metadata.detected_language = language.clone();
                    metadata.markdown_tokens = parse_tokens("x-markdown-tokens");
                    metadata.original_tokens = parse_tokens("x-original-tokens");
                }
                ExtractionClassification::Unsupported | ExtractionClassification::Unspecified => {}
            }
        }
        let rerender_html_markdown = matches!(
            classification,
            ExtractionClassification::Browser { .. } | ExtractionClassification::Html { .. }
        ) && structured.kind == DocumentKind::Html
            && structured.text_format == "markdown";
        if rerender_html_markdown {
            let rendered = if browser {
                crate::fetch::render::blocks::render_blocks(
                    &raw.body,
                    &raw.final_url,
                    document_chars,
                    true,
                )
                .2
            } else if let Some(scope) = selector_scope.filter(|scope| scope.has_selectors()) {
                crate::fetch::render::blocks::render_blocks_scoped(
                    &raw.body,
                    &raw.final_url,
                    document_chars,
                    true,
                    scope,
                )
                .2
            } else {
                crate::fetch::render::blocks::render_blocks(
                    &raw.body,
                    &raw.final_url,
                    document_chars,
                    true,
                )
                .2
            };
            let identity_kind =
                crate::core::document::document_identity_kind(structured).to_string();
            let document_id = crate::core::document::document_identity_id(
                &raw.final_url,
                html_title.as_deref(),
                &identity_kind,
            );
            let projected = crate::fetch::projection::project_html_document(
                rendered.blocks,
                rendered.outline,
                rendered.text_truncated,
                rendered.block_truncated,
                html_title.as_deref(),
                window_chars,
                true,
                &document_id,
                document_chars,
            );
            structured.blocks = projected.blocks;
            structured.outline = projected.outline;
            structured.chunks = projected.chunks;
            structured.text_chars_returned = projected.text_chars;
            structured.text_truncated = projected.text_truncated;
            structured.block_truncated = projected.block_truncated;
            structured.document_truncated = projected.document_truncated;
            projected_html_text = Some(projected.text);
        }
    }
    if let Some(projected) = projected_html_text {
        stored.unframed_text = Some(projected);
    }
    let mut response = crate::core::fetch::WebFetchResponse {
        url: requested_url.to_string(),
        final_url: raw.final_url.clone(),
        stable_id: Some(crate::core::identity::fetch_id(
            Some(requested_url),
            None,
            None,
            None,
            None,
        )),
        source_id: None,
        title: stored.title.clone(),
        description: stored.description.clone(),
        unframed_title: stored.title.clone(),
        unframed_description: stored.description.clone(),
        unframed_text: stored.unframed_text.clone(),
        unframed_document_parts,
        content_type: raw.content_type.clone(),
        representation: stored.representation,
        status: raw.status,
        fetched: true,
        truncated: stored.truncated,
        trust: crate::core::fetch::FetchTrust::ExternalUntrusted,
        text: stored.unframed_text.clone(),
        raw_text: stored.raw_text.clone(),
        raw_text_chars_returned: stored.raw_text.as_ref().map(|text| text.chars().count()),
        raw_text_truncated: stored.raw_text_truncated,
        raw_text_cap: stored.raw_text_cap,
        links: stored.links.clone(),
        links_seen: stored.links_seen,
        links_truncated: stored.links_truncated,
        attributes: stored.attributes.clone(),
        matched_roots: stored.matched_roots,
        warnings: if stored.warnings.is_empty() {
            vec![crate::core::fetch::WebFetchResponse::untrusted_warning()]
        } else {
            stored.warnings.clone()
        },
        trust_markers: stored.trust_markers.clone(),
        document: stored.document.clone(),
        fetch_transform: None,
        structured_warnings: stored.structured_warnings.clone(),
        pdf_page_metadata: stored.pdf_page_metadata.clone(),
        pdf_document_metadata: stored.pdf_document_metadata.clone(),
        pdf_quality_score: stored.pdf_quality_score,
        pdf_content_ok: stored.pdf_content_ok,
        cache_status: crate::fetch::cache::CacheStatus::Hit,
        cache_age_seconds: Some(
            std::time::SystemTime::now()
                .duration_since(raw.fetched_at)
                .unwrap_or_default()
                .as_secs(),
        ),
        stale: !raw.freshness.is_fresh_for_scope(&raw.scope),
        attempt_count: Some(1),
        retry_after_ms: None,
        origin_backoff_ms: None,
        response_headers: (!raw.headers.is_empty()).then(|| raw.headers.clone()),
        transport: stored.transport.clone(),
        browser_escalated: stored.browser_escalated,
        accept_policy: None,
        manual_interaction_required: stored.manual_interaction_required,
        focus: None,
        route: None,
        raw_body: None,
    };
    project_cached_response(
        &mut response,
        window_chars,
        sanitize_output,
        stored.identity_title.as_deref(),
        &stored.identity_kind,
    );
    Some(response)
}

fn text_format_for(extract_mode: crate::core::fetch::ExtractMode) -> &'static str {
    if extract_mode == crate::core::fetch::ExtractMode::Markdown {
        "markdown"
    } else {
        "plain"
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn derived_key_for_content(
    scope: &crate::fetch::cache::CacheScope,
    raw_hash: u64,
    content_type: Option<&str>,
    final_url: &str,
    body: &[u8],
    browser: bool,
    extract_mode: crate::core::fetch::ExtractMode,
    budgets: crate::fetch::budget::FetchBudgets,
    include_links: bool,
    pdf_pages: Option<&str>,
    pdf_ocr: Option<&str>,
    include_media: bool,
    sanitize_output: bool,
    selector_scope: &crate::fetch::scope::SelectorScope,
    route_fingerprint: Option<u64>,
) -> crate::fetch::cache::DerivedCacheKey {
    let classification =
        crate::fetch::detect::extraction_classification(content_type, final_url, body, browser);
    crate::fetch::cache::build_derived_key_scoped_with_route_and_classification(
        scope,
        raw_hash,
        extract_mode,
        crate::fetch::cache::ExtractionBudgetClass::for_fetch(
            content_type,
            budgets.document_chars(),
            budgets.window_chars(),
        ),
        include_links,
        pdf_pages,
        pdf_ocr,
        include_media,
        sanitize_output,
        selector_scope.fingerprint,
        route_fingerprint,
        classification,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn derive_from_raw_hit(
    client: &crate::fetch::FetchClient,
    cache: &crate::fetch::cache::FetchCache,
    trimmed_url: &str,
    raw_entry: &crate::fetch::cache::RawFetchCacheEntry,
    raw_hash: u64,
    derived_key: &crate::fetch::cache::DerivedCacheKey,
    budgets: crate::fetch::budget::FetchBudgets,
    extract_mode: crate::core::fetch::ExtractMode,
    include_links: bool,
    pdf: Option<&crate::core::fetch::PdfFetchOptions>,
    selector_scope: &crate::fetch::scope::SelectorScope,
    cache_derived: bool,
) -> Result<crate::core::fetch::WebFetchResponse, crate::fetch::FetchError> {
    let mut derived = client.derive_from_raw_scoped(
        trimmed_url,
        raw_entry.final_url.clone(),
        raw_entry.status,
        raw_entry.content_type.clone(),
        raw_entry.headers.clone(),
        raw_entry.content_length_header,
        raw_entry.redirect_count,
        raw_entry.body.to_vec(),
        raw_entry.truncated,
        budgets,
        extract_mode,
        include_links,
        pdf,
        None,
        Some(selector_scope),
        raw_entry.representation == crate::fetch::cache::RawRepresentation::BrowserDom,
    )?;
    derived.transport = Some(
        match raw_entry.representation {
            crate::fetch::cache::RawRepresentation::Http => "http",
            crate::fetch::cache::RawRepresentation::BrowserDom => "browser",
        }
        .to_string(),
    );
    derived.browser_escalated = raw_entry.browser_escalated;
    if cache_derived {
        cache
            .insert_derived(
                derived_key.clone(),
                derived_cache_entry(raw_hash, derived_key, &derived),
            )
            .await;
    }
    Ok(derived)
}

pub(crate) fn derived_cache_entry(
    raw_hash: u64,
    key: &crate::fetch::cache::DerivedCacheKey,
    response: &crate::core::fetch::WebFetchResponse,
) -> crate::fetch::cache::DerivedDocumentCacheEntry {
    let html_markdown = matches!(
        key.extraction_key.classification,
        crate::fetch::detect::ExtractionClassification::Html { .. }
            | crate::fetch::detect::ExtractionClassification::Browser { .. }
    ) && key.extraction_key.extract_mode
        == crate::core::fetch::ExtractMode::Markdown;
    let mut document = response.document.clone();
    if let (Some(structured), Some(parts)) =
        (document.as_mut(), response.unframed_document_parts.as_ref())
    {
        structured.parts = parts.clone();
    }
    if let Some(structured) = document.as_mut() {
        structured.doc_id.clear();
        structured.link_truncated = false;
        if structured.kind != crate::core::document::DocumentKind::Pdf {
            for chunk in &mut structured.chunks {
                chunk.chunk_id.clear();
            }
        }
        if let Some(metadata) = structured.metadata.as_mut() {
            metadata.bytes_read = None;
            metadata.content_length = None;
            metadata.redirects_followed = 0;
            metadata.charset = None;
            metadata.source_extension = None;
            metadata.detected_language = None;
            metadata.markdown_tokens = None;
            metadata.original_tokens = None;
        }
        if html_markdown {
            structured.blocks.clear();
            structured.chunks.clear();
            structured.text_chars_returned = 0;
            structured.text_truncated = false;
            structured.block_truncated = false;
            structured.document_truncated = false;
        }
    }
    let unframed_text = if html_markdown {
        None
    } else {
        response.unframed_text.clone()
    };
    let identity_title = response.unframed_title.clone();
    let identity_kind = response
        .document
        .as_ref()
        .map(crate::core::document::document_identity_kind)
        .unwrap_or_default()
        .to_string();
    crate::fetch::cache::DerivedDocumentCacheEntry {
        raw_content_hash: raw_hash,
        extraction_key: key.extraction_key.clone(),
        response: crate::fetch::cache::CachedExtractedDocument {
            title: response.unframed_title.clone(),
            description: response.unframed_description.clone(),
            unframed_text,
            raw_text: response.raw_text.clone(),
            raw_text_truncated: response.raw_text_truncated,
            raw_text_cap: response.raw_text_cap,
            links: Vec::new(),
            links_seen: None,
            links_truncated: false,
            attributes: response.attributes.clone(),
            matched_roots: response.matched_roots,
            truncated: response.truncated,
            document,
            identity_title,
            identity_kind,
            trust_markers: response.trust_markers.clone(),
            warnings: response.warnings.clone(),
            structured_warnings: response.structured_warnings.clone(),
            manual_interaction_required: response.manual_interaction_required,
            transport: response.transport.clone(),
            browser_escalated: response.browser_escalated,
            representation: response.representation,
            pdf_page_metadata: response.pdf_page_metadata.clone(),
            pdf_document_metadata: response.pdf_document_metadata.clone(),
            pdf_quality_score: response.pdf_quality_score,
            pdf_content_ok: response.pdf_content_ok,
        },
        created_at: std::time::SystemTime::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::fetch::{ExtractMode, WebFetchResponse};
    use crate::fetch::cache::{
        build_derived_key, build_derived_key_scoped_with_route_and_classification, CacheFreshness,
        CacheScope, CacheValidators, DerivedCacheKey, ExtractionBudgetClass, RawFetchCacheEntry,
        RawRepresentation,
    };
    use crate::fetch::detect::ExtractionClassification;

    fn cache_key() -> DerivedCacheKey {
        build_derived_key(
            &CacheScope::Anonymous,
            42,
            ExtractMode::Text,
            ExtractionBudgetClass::document_scoped(50_000),
            false,
            None,
            None,
            false,
            true,
        )
    }

    fn framed_response() -> WebFetchResponse {
        WebFetchResponse {
            final_url: "https://a.example/".into(),
            title: Some(
                "<<<EXTERNAL_UNTRUSTED field=title id=https://a.example/>>>\nNeutral title\n<<<END>>>"
                    .into(),
            ),
            description: Some(
                "<<<EXTERNAL_UNTRUSTED field=description id=https://a.example/>>>\nNeutral description\n<<<END>>>"
                    .into(),
            ),
            unframed_title: Some("Neutral title".into()),
            unframed_description: Some("Neutral description".into()),
            unframed_text: Some("Neutral body".into()),
            unframed_document_parts: None,
            text: Some("Neutral body".into()),
            ..Default::default()
        }
    }

    fn raw_entry(final_url: &str) -> RawFetchCacheEntry {
        RawFetchCacheEntry {
            final_url: final_url.into(),
            status: 200,
            headers: Default::default(),
            body: std::sync::Arc::from(&b"shared body"[..]),
            fetched_at: std::time::SystemTime::now(),
            freshness: CacheFreshness {
                max_age: Some(std::time::Duration::from_secs(60)),
                ..CacheFreshness::default()
            },
            validators: CacheValidators {
                etag: None,
                last_modified: None,
            },
            scope: CacheScope::Anonymous,
            content_type: Some("text/html".into()),
            content_length_header: Some(11),
            redirect_count: 0,
            representation: RawRepresentation::Http,
            truncated: false,
            browser_escalated: false,
        }
    }

    #[test]
    fn derived_cache_entry_stores_url_neutral_title_and_description() {
        let entry = derived_cache_entry(42, &cache_key(), &framed_response());
        assert_eq!(entry.response.title.as_deref(), Some("Neutral title"));
        assert_eq!(
            entry.response.description.as_deref(),
            Some("Neutral description")
        );
        assert_eq!(
            entry.response.unframed_text.as_deref(),
            Some("Neutral body")
        );
    }

    #[test]
    fn cached_document_response_reframes_stored_metadata_for_the_hit_url() {
        let entry = derived_cache_entry(42, &cache_key(), &framed_response());
        let raw = raw_entry("https://b.example/");
        let framed = cached_document_response(
            "https://b.example/",
            &raw,
            &entry.response,
            &entry.extraction_key,
            None,
            4_000,
            true,
        )
        .expect("classification matches");
        assert_eq!(
            framed.title.as_deref(),
            Some(
                "<<<EXTERNAL_UNTRUSTED field=title id=https://b.example/>>>\nNeutral title\n<<<END>>>"
            )
        );
        assert_eq!(
            framed.description.as_deref(),
            Some(
                "<<<EXTERNAL_UNTRUSTED field=description id=https://b.example/>>>\nNeutral description\n<<<END>>>"
            )
        );
        assert_eq!(
            framed.text.as_deref(),
            Some(
                "<<<EXTERNAL_UNTRUSTED field=text id=https://b.example/>>>\nNeutral body\n<<<END>>>"
            )
        );
        let plain = cached_document_response(
            "https://b.example/",
            &raw,
            &entry.response,
            &entry.extraction_key,
            None,
            4_000,
            false,
        )
        .expect("classification matches");
        assert_eq!(plain.title.as_deref(), Some("Neutral title"));
        assert_eq!(plain.description.as_deref(), Some("Neutral description"));
        assert_eq!(plain.text.as_deref(), Some("Neutral body"));
    }

    #[test]
    fn cached_document_response_restores_stored_warnings_and_manual_interaction() {
        let mut response = framed_response();
        response.warnings = vec![
            crate::core::fetch::WebFetchResponse::untrusted_warning(),
            "selector_no_blocks: selector_no_match".into(),
        ];
        response.structured_warnings = vec![crate::core::warning::AgentWarning::new(
            crate::core::warning::WarningCode::FetchInterstitialPage,
            "interstitial page detected",
        )];
        response.manual_interaction_required = true;
        let entry = derived_cache_entry(42, &cache_key(), &response);
        assert_eq!(entry.response.warnings, response.warnings);
        assert_eq!(
            entry.response.structured_warnings,
            response.structured_warnings
        );
        assert!(entry.response.manual_interaction_required);
        let raw = raw_entry("https://b.example/");
        let hit = cached_document_response(
            "https://b.example/",
            &raw,
            &entry.response,
            &entry.extraction_key,
            None,
            4_000,
            true,
        )
        .expect("classification matches");
        assert_eq!(hit.warnings, response.warnings);
        assert_eq!(hit.structured_warnings, response.structured_warnings);
        assert!(hit.manual_interaction_required);
    }

    const HTML_BODY: &[u8] = br#"<!DOCTYPE html><html><body><h1>Doc</h1><p>Body <a href="/relative-target">target</a></p></body></html>"#;

    fn html_cache_key(
        classification: ExtractionClassification,
        extract_mode: ExtractMode,
    ) -> DerivedCacheKey {
        build_derived_key_scoped_with_route_and_classification(
            &CacheScope::Anonymous,
            42,
            extract_mode,
            ExtractionBudgetClass::document_scoped(50_000),
            true,
            None,
            None,
            false,
            true,
            None,
            None,
            classification,
        )
    }

    fn html_raw_entry(
        final_url: &str,
        content_type: Option<&str>,
        tokens: (usize, usize),
        redirect_count: usize,
    ) -> RawFetchCacheEntry {
        let mut headers = std::collections::HashMap::new();
        headers.insert("x-markdown-tokens".to_string(), tokens.0.to_string());
        headers.insert("x-original-tokens".to_string(), tokens.1.to_string());
        RawFetchCacheEntry {
            final_url: final_url.into(),
            status: 200,
            headers,
            body: std::sync::Arc::from(HTML_BODY),
            fetched_at: std::time::SystemTime::now(),
            freshness: CacheFreshness {
                max_age: Some(std::time::Duration::from_secs(60)),
                ..CacheFreshness::default()
            },
            validators: CacheValidators {
                etag: None,
                last_modified: None,
            },
            scope: CacheScope::Anonymous,
            content_type: content_type.map(str::to_string),
            content_length_header: Some(HTML_BODY.len()),
            redirect_count,
            representation: RawRepresentation::Http,
            truncated: false,
            browser_escalated: false,
        }
    }

    fn stale_html_projection_response() -> WebFetchResponse {
        let mut response = framed_response();
        response.text = Some("Miss text".into());
        response.unframed_text = Some("Miss text".into());
        response.links = vec![crate::core::fetch::ExtractedLink {
            text: "target".into(),
            url: "https://miss.example/relative-target".into(),
            link_kind: crate::core::fetch::LinkKind::External,
            rel: None,
            same_domain: Some(false),
        }];
        response.links_seen = Some(9);
        response.links_truncated = true;
        response.representation = Some(crate::core::fetch::FetchRepresentation::Html);
        response.document = Some(crate::core::document::FetchDocument {
            doc_id: "stale".into(),
            kind: crate::core::document::DocumentKind::Html,
            format: None,
            parts: Vec::new(),
            parts_total: 0,
            render_format: crate::core::document::RenderFormat::AgentBlocksV1,
            text_format: "markdown".into(),
            text_chars_returned: 9,
            text_truncated: false,
            block_truncated: false,
            document_truncated: false,
            link_truncated: true,
            metadata: Some(crate::core::document::FetchRenderMetadata {
                bytes_read: Some(999),
                content_length: Some(999),
                charset: Some("latin-1".into()),
                redirects_followed: 4,
                source_extension: Some("rs".into()),
                detected_language: Some("rust".into()),
                markdown_tokens: Some(1),
                original_tokens: Some(2),
            }),
            outline: vec![crate::core::document::DocumentOutlineEntry {
                level: 1,
                title: "Doc".into(),
                anchor: None,
                block_index: Some(0),
                page: None,
            }],
            blocks: vec![crate::core::document::RenderedBlock {
                kind: crate::core::document::BlockKind::Paragraph,
                text: "Miss block".into(),
                level: None,
                anchor: None,
                language: None,
                line_start: None,
                line_end: None,
                page: None,
            }],
            chunks: vec![crate::core::document::DocumentChunk {
                chunk_id: "stale-chunk".into(),
                text: "Miss chunk".into(),
                heading_path: Vec::new(),
                block_start: 0,
                block_end: 0,
                page_start: None,
                page_end: None,
            }],
            declared_dates: Vec::new(),
        });
        response
    }

    #[test]
    fn derived_cache_entry_clears_miss_links_rendered_blocks_and_url_metadata() {
        let key = html_cache_key(
            ExtractionClassification::Html {
                detected_language: Some("html".into()),
            },
            ExtractMode::Markdown,
        );
        let entry = derived_cache_entry(42, &key, &stale_html_projection_response());

        assert!(entry.response.links.is_empty());
        assert_eq!(entry.response.links_seen, None);
        assert!(!entry.response.links_truncated);
        assert_eq!(entry.response.unframed_text, None);
        assert_eq!(entry.response.title.as_deref(), Some("Neutral title"));
        let document = entry.response.document.as_ref().expect("document stored");
        assert!(document.doc_id.is_empty());
        assert!(!document.link_truncated);
        assert!(document.blocks.is_empty());
        assert!(document.chunks.is_empty());
        assert_eq!(document.text_chars_returned, 0);
        let metadata = document.metadata.as_ref().expect("metadata stored");
        assert_eq!(metadata.bytes_read, None);
        assert_eq!(metadata.content_length, None);
        assert_eq!(metadata.redirects_followed, 0);
        assert_eq!(metadata.charset, None);
        assert_eq!(metadata.source_extension, None);
        assert_eq!(metadata.detected_language, None);
        assert_eq!(metadata.markdown_tokens, None);
        assert_eq!(metadata.original_tokens, None);
    }

    #[test]
    fn cached_document_response_rejects_a_classification_mismatch() {
        let key = html_cache_key(
            ExtractionClassification::Html {
                detected_language: Some("html".into()),
            },
            ExtractMode::Text,
        );
        let entry = derived_cache_entry(42, &key, &stale_html_projection_response());
        let raw = html_raw_entry(
            "https://hit.example/page.html",
            Some("text/html"),
            (1, 2),
            0,
        );
        let mut mismatched = key.extraction_key.clone();
        mismatched.classification = ExtractionClassification::Text {
            kind: crate::core::document::DocumentKind::PlainText,
            language: None,
            line_preserving: false,
            representation: Some(crate::core::fetch::FetchRepresentation::Markdown),
        };
        assert!(cached_document_response(
            "https://hit.example/page.html",
            &raw,
            &entry.response,
            &mismatched,
            None,
            4_000,
            false,
        )
        .is_none());
        assert!(cached_document_response(
            "https://hit.example/page.html",
            &raw,
            &entry.response,
            &entry.extraction_key,
            None,
            4_000,
            false,
        )
        .is_some());
    }

    #[test]
    fn cached_document_response_refreshes_links_markdown_and_metadata_for_the_hit_url() {
        let key = html_cache_key(
            ExtractionClassification::Html {
                detected_language: Some("html".into()),
            },
            ExtractMode::Markdown,
        );
        let stored = derived_cache_entry(42, &key, &stale_html_projection_response());

        let raw_a = html_raw_entry(
            "https://hit-a.example:42020/base/page.html",
            Some("text/html; charset=utf-8"),
            (77, 88),
            2,
        );
        let hit_a = cached_document_response(
            "https://hit-a.example:42020/base/page.html",
            &raw_a,
            &stored.response,
            &stored.extraction_key,
            None,
            4_000,
            false,
        )
        .expect("classification matches for hit a");
        assert_eq!(
            hit_a.final_url,
            "https://hit-a.example:42020/base/page.html"
        );
        assert_eq!(hit_a.links.len(), 1);
        assert_eq!(
            hit_a.links[0].url,
            "https://hit-a.example:42020/relative-target"
        );
        assert_eq!(hit_a.links[0].same_domain, Some(true));
        assert_eq!(
            hit_a.links[0].link_kind,
            crate::core::fetch::LinkKind::SameDomain
        );
        assert_eq!(hit_a.links_seen, Some(1));
        assert!(!hit_a.links_truncated);
        let text_a = hit_a.text.as_deref().unwrap_or_default();
        assert!(
            text_a.contains("https://hit-a.example:42020/relative-target"),
            "text was {text_a:?}"
        );
        assert!(!text_a.contains("hit-b.example"));
        assert!(!text_a.contains("miss.example"));
        let document_a = hit_a.document.as_ref().expect("document");
        assert_eq!(document_a.kind, crate::core::document::DocumentKind::Html);
        assert_eq!(document_a.text_format, "markdown");
        assert_eq!(
            document_a.render_format,
            crate::core::document::RenderFormat::AgentBlocksV1
        );
        assert!(!document_a.blocks.is_empty());
        assert!(!document_a.chunks.is_empty());
        assert!(!document_a.doc_id.is_empty());
        assert!(!document_a.link_truncated);
        assert!(document_a
            .blocks
            .iter()
            .all(|block| !block.text.contains("Miss block")));
        assert!(document_a
            .chunks
            .iter()
            .all(|chunk| !chunk.chunk_id.is_empty()));
        assert!(document_a.chunks.iter().any(|chunk| chunk
            .text
            .contains("https://hit-a.example:42020/relative-target")));
        let metadata_a = document_a.metadata.as_ref().expect("metadata");
        assert_eq!(metadata_a.bytes_read, Some(HTML_BODY.len()));
        assert_eq!(metadata_a.content_length, Some(HTML_BODY.len()));
        assert_eq!(metadata_a.redirects_followed, 2);
        assert_eq!(metadata_a.charset.as_deref(), Some("utf-8"));
        assert_eq!(metadata_a.source_extension.as_deref(), Some("html"));
        assert_eq!(metadata_a.detected_language.as_deref(), Some("html"));
        assert_eq!(metadata_a.markdown_tokens, Some(77));
        assert_eq!(metadata_a.original_tokens, Some(88));

        let raw_b = html_raw_entry(
            "https://hit-b.example:42021/other/page.html",
            Some("text/html; charset=latin-1"),
            (55, 66),
            1,
        );
        let hit_b = cached_document_response(
            "https://hit-b.example:42021/other/page.html",
            &raw_b,
            &stored.response,
            &stored.extraction_key,
            None,
            4_000,
            false,
        )
        .expect("classification matches for hit b");
        let text_b = hit_b.text.as_deref().unwrap_or_default();
        assert!(
            text_b.contains("https://hit-b.example:42021/relative-target"),
            "text was {text_b:?}"
        );
        assert!(!text_b.contains("hit-a.example"));
        assert!(!text_b.contains("miss.example"));
        assert_eq!(
            hit_b.links[0].url,
            "https://hit-b.example:42021/relative-target"
        );
        assert_eq!(hit_b.links_seen, Some(1));
        let document_b = hit_b.document.as_ref().expect("document");
        assert_ne!(document_a.doc_id, document_b.doc_id);
        let metadata_b = document_b.metadata.as_ref().expect("metadata");
        assert_eq!(metadata_b.charset.as_deref(), Some("latin-1"));
        assert_eq!(metadata_b.markdown_tokens, Some(55));
        assert_eq!(metadata_b.original_tokens, Some(66));
        assert_eq!(metadata_b.redirects_followed, 1);
        assert_eq!(metadata_b.source_extension.as_deref(), Some("html"));
    }
}

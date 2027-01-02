use super::tests::{make_derived_entry, make_derived_key, make_raw_entry};
use super::*;
use crate::core::fetch::ExtractMode;
use http::header::HeaderMap;

#[tokio::test]
async fn cache_insert_and_get_raw() {
    let cache = FetchCache::new(10, 10, 1024 * 1024, 1024 * 1024);
    let key = RawCacheKey {
        url: "https://x.com".into(),
        scope: CacheScope::Anonymous,
        accept_policy: crate::fetch::accept::AcceptPolicy::Markdown,
        route_fingerprint: None,
    };
    let entry = RawFetchCacheEntry {
        final_url: "https://x.com".into(),
        status: 200,
        headers: HashMap::new(),
        body: Arc::from(b"hello" as &[u8]),
        fetched_at: SystemTime::now(),
        freshness: CacheFreshness {
            max_age: Some(Duration::from_secs(300)),
            ..CacheFreshness::default()
        },
        validators: CacheValidators {
            etag: None,
            last_modified: None,
        },
        scope: CacheScope::Anonymous,
        content_type: Some("text/html".into()),
        content_length_header: Some(5),
        redirect_count: 0,
        representation: RawRepresentation::Http,
        truncated: false,
        browser_escalated: false,
    };

    assert!(cache.get_raw(&key).await.is_none());
    cache.insert_raw(key.clone(), entry).await;
    assert!(cache.get_raw(&key).await.is_some());
}

#[tokio::test]
async fn cache_evicts_oldest_on_byte_pressure() {
    let cache = FetchCache::new(10, 10, 20, 20);
    for i in 0..5 {
        let key = RawCacheKey {
            url: format!("https://x.com/{i}"),
            scope: CacheScope::Anonymous,
            accept_policy: crate::fetch::accept::AcceptPolicy::Markdown,
            route_fingerprint: None,
        };
        let entry = RawFetchCacheEntry {
            final_url: format!("https://x.com/{i}"),
            status: 200,
            headers: HashMap::new(),
            body: Arc::from(vec![0u8; 10]),
            fetched_at: SystemTime::now(),
            freshness: CacheFreshness {
                max_age: Some(Duration::from_secs(300)),
                ..CacheFreshness::default()
            },
            validators: CacheValidators {
                etag: None,
                last_modified: None,
            },
            scope: CacheScope::Anonymous,
            content_type: Some("text/html".into()),
            content_length_header: Some(10),
            redirect_count: 0,
            representation: RawRepresentation::Http,
            truncated: false,
            browser_escalated: false,
        };
        cache.insert_raw(key, entry).await;
    }
    let stats = cache.stats().await;
    assert!(stats.raw_bytes <= 20);
}

#[tokio::test]
async fn cache_raw_capacity_eviction_keeps_byte_accounting_exact() {
    let cache = FetchCache::new(2, 10, 10_000, 10_000);
    for i in 0..3 {
        cache
            .insert_raw(
                RawCacheKey {
                    url: format!("https://x.com/{i}"),
                    scope: CacheScope::Anonymous,
                    accept_policy: crate::fetch::accept::AcceptPolicy::Markdown,
                    route_fingerprint: None,
                },
                make_raw_entry(i, 10),
            )
            .await;
    }

    let stats = cache.stats().await;
    assert_eq!(stats.raw_entries, 2);
    assert_eq!(stats.raw_bytes, 20);
    assert!(cache
        .get_raw(&RawCacheKey {
            url: "https://x.com/0".into(),
            scope: CacheScope::Anonymous,
            accept_policy: crate::fetch::accept::AcceptPolicy::Markdown,
            route_fingerprint: None,
        })
        .await
        .is_none());
}

#[tokio::test]
async fn cache_derived_insert_and_get() {
    let cache = FetchCache::new(10, 10, 1024 * 1024, 1024 * 1024);
    let key = DerivedCacheKey {
        scope: CacheScope::Anonymous,
        raw_content_hash: 12345,
        extraction_key: ExtractionCacheKey {
            extract_mode: ExtractMode::Text,
            budget: ExtractionBudgetClass::document_scoped(50_000),
            include_links: false,
            pdf_pages: None,
            pdf_ocr: None,
            include_media: false,
            renderer_version: 4,
            sanitize_output: true,
            scoping_fingerprint: None,
            route_fingerprint: None,
            classification: ExtractionClassification::default(),
        },
    };
    let entry = DerivedDocumentCacheEntry {
        raw_content_hash: 12345,
        extraction_key: key.extraction_key.clone(),
        response: CachedExtractedDocument {
            title: Some("test".into()),
            description: None,
            unframed_text: Some("hello".into()),
            raw_text: Some("hello".into()),
            raw_text_truncated: false,
            raw_text_cap: None,
            links: Vec::new(),
            links_seen: None,
            links_truncated: false,
            attributes: Vec::new(),
            matched_roots: None,
            truncated: false,
            document: None,
            identity_title: Some("test".into()),
            identity_kind: String::new(),
            trust_markers: crate::core::sanitize::TrustMarkers::default(),
            warnings: Vec::new(),
            structured_warnings: Vec::new(),
            manual_interaction_required: false,
            transport: Some("http".into()),
            browser_escalated: false,
            representation: None,
            pdf_page_metadata: None,
            pdf_document_metadata: None,
            pdf_quality_score: None,
            pdf_content_ok: None,
        },
        created_at: SystemTime::now(),
    };

    assert!(cache.get_derived(&key).await.is_none());
    cache.insert_derived(key.clone(), entry).await;
    assert!(cache.get_derived(&key).await.is_some());
}

#[tokio::test]
async fn cache_derived_evicts_oldest_on_byte_pressure() {
    let cache = FetchCache::new(10, 10, 500, 800);
    for i in 0..5u64 {
        cache
            .insert_derived(make_derived_key(i), make_derived_entry(i, 100))
            .await;
    }

    let oldest = make_derived_key(0);
    let kept_old = make_derived_key(3);
    let newest = make_derived_key(4);
    assert!(
        cache.get_derived(&oldest).await.is_none(),
        "oldest derived entry should be evicted under byte pressure"
    );
    assert!(cache.get_derived(&kept_old).await.is_some());
    assert!(cache.get_derived(&newest).await.is_some());

    let stats = cache.stats().await;
    assert_eq!(stats.derived_entries, 2);
}

#[tokio::test]
async fn cache_derived_oversized_entry_not_stored() {
    let cache = FetchCache::new(10, 10, 64, 64);
    let key = make_derived_key(1);
    cache
        .insert_derived(key.clone(), make_derived_entry(1, 4096))
        .await;
    assert!(cache.get_derived(&key).await.is_none());
    let stats = cache.stats().await;
    assert_eq!(stats.derived_entries, 0);
}

#[tokio::test]
async fn cache_derived_budget_is_independent_of_raw_budget() {
    let cache = FetchCache::new(10, 10, 8, 4096);
    for i in 0..4u64 {
        cache
            .insert_derived(make_derived_key(i), make_derived_entry(i, 100))
            .await;
    }
    for i in 0..4u64 {
        assert!(
            cache.get_derived(&make_derived_key(i)).await.is_some(),
            "derived entry {i} should survive: derived budget is independent of raw budget"
        );
    }
    let stats = cache.stats().await;
    assert_eq!(stats.derived_entries, 4);
}

#[tokio::test]
async fn cache_raw_oversized_entry_not_stored_with_separate_derived_budget() {
    let cache = FetchCache::new(10, 10, 16, 4096);
    let key = RawCacheKey {
        url: "https://x.com".into(),
        scope: CacheScope::Anonymous,
        accept_policy: crate::fetch::accept::AcceptPolicy::Markdown,
        route_fingerprint: None,
    };
    let entry = RawFetchCacheEntry {
        final_url: "https://x.com".into(),
        status: 200,
        headers: HashMap::new(),
        body: Arc::from(vec![0u8; 128]),
        fetched_at: SystemTime::now(),
        freshness: CacheFreshness::default(),
        validators: CacheValidators {
            etag: None,
            last_modified: None,
        },
        scope: CacheScope::Anonymous,
        content_type: Some("text/html".into()),
        content_length_header: Some(128),
        redirect_count: 0,
        representation: RawRepresentation::Http,
        truncated: false,
        browser_escalated: false,
    };
    assert!(!cache.insert_raw(key.clone(), entry).await);
    assert!(cache.get_raw(&key).await.is_none());

    let dkey = make_derived_key(1);
    cache
        .insert_derived(dkey.clone(), make_derived_entry(1, 100))
        .await;
    assert!(cache.get_derived(&dkey).await.is_some());
}

#[test]
fn build_derived_key_distinguishes_modes() {
    let scope = CacheScope::Anonymous;
    let k1 = build_derived_key(
        &scope,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
    );
    let k2 = build_derived_key(
        &scope,
        100,
        ExtractMode::Markdown,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
    );
    assert_ne!(k1, k2);
}

#[test]
fn derived_key_scoping_fingerprint_isolates_scoped_extractions() {
    let unscoped = build_derived_key_scoped(
        &CacheScope::Anonymous,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
        None,
    );
    let scoped = build_derived_key_scoped(
        &CacheScope::Anonymous,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
        Some(42),
    );
    assert_ne!(unscoped, scoped);
}

#[tokio::test]
async fn cache_derived_does_not_serve_pre_encryption_refusal_entries() {
    let cache = FetchCache::new(10, 10, 1_000_000, 1_000_000);
    let mut legacy = make_derived_key(7);
    legacy.extraction_key.renderer_version = 3;
    let mut legacy_entry = make_derived_entry(7, 32);
    legacy_entry.extraction_key = legacy.extraction_key.clone();
    cache.insert_derived(legacy.clone(), legacy_entry).await;
    assert!(
        cache.get_derived(&legacy).await.is_some(),
        "the fixture entry must be retrievable under its own key"
    );

    let current = build_derived_key(
        &CacheScope::Anonymous,
        7,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
    );
    assert_eq!(current.extraction_key.renderer_version, 11);
    assert!(
        cache.get_derived(&current).await.is_none(),
        "a derived entry written before the encryption-refusal bump must not be served"
    );
}

#[tokio::test]
async fn cache_derived_does_not_serve_pre_container_fidelity_entries() {
    let cache = FetchCache::new(10, 10, 1_000_000, 1_000_000);
    let mut legacy = make_derived_key(7);
    legacy.extraction_key.renderer_version = 5;
    let mut legacy_entry = make_derived_entry(7, 32);
    legacy_entry.extraction_key = legacy.extraction_key.clone();
    cache.insert_derived(legacy.clone(), legacy_entry).await;
    assert!(
        cache.get_derived(&legacy).await.is_some(),
        "the fixture entry must be retrievable under its own key"
    );

    let current = build_derived_key(
        &CacheScope::Anonymous,
        7,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
    );
    assert_eq!(current.extraction_key.renderer_version, 11);
    assert!(
        cache.get_derived(&current).await.is_none(),
        "a derived entry written before the container-fidelity bump must not be served"
    );
}

#[test]
fn build_derived_key_distinguishes_pdf_pages() {
    let scope = CacheScope::Anonymous;
    let k1 = build_derived_key(
        &scope,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        Some("1-3"),
        None,
        false,
        true,
    );
    let k2 = build_derived_key(
        &scope,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        Some("1-5"),
        None,
        false,
        true,
    );
    assert_ne!(k1, k2);
}

#[test]
fn pdf_derived_keys_still_vary_by_caller_window() {
    let scope = CacheScope::Anonymous;
    let k1 = build_derived_key(
        &scope,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::caller_scoped(50_000, 8_000),
        false,
        None,
        None,
        false,
        true,
    );
    let k2 = build_derived_key(
        &scope,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::caller_scoped(50_000, 10_000),
        false,
        None,
        None,
        false,
        true,
    );
    assert_ne!(k1, k2);
}

#[test]
fn stale_entry_with_etag_gets_conditional_headers() {
    let validators = CacheValidators {
        etag: Some("\"abc123\"".into()),
        last_modified: None,
    };
    let headers = build_request_conditional_headers(&validators);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "If-None-Match");
    assert_eq!(headers[0].1, "\"abc123\"");
}

#[test]
fn stale_entry_with_last_modified_gets_conditional_headers() {
    let validators = CacheValidators {
        etag: None,
        last_modified: Some("Wed, 01 Jan 2025 00:00:00 GMT".into()),
    };
    let headers = build_request_conditional_headers(&validators);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "If-Modified-Since");
    assert_eq!(headers[0].1, "Wed, 01 Jan 2025 00:00:00 GMT");
}

#[test]
fn no_validators_means_no_conditional_headers() {
    let validators = CacheValidators {
        etag: None,
        last_modified: None,
    };
    let headers = build_request_conditional_headers(&validators);
    assert!(headers.is_empty());
}

#[tokio::test]
async fn invalidate_scope_evicts_raw_and_derived_entries() {
    let cache = FetchCache::new(10, 10, 1024 * 1024, 1024 * 1024);

    let raw_key = RawCacheKey {
        url: "https://x.com".into(),
        scope: CacheScope::Profile(ProfileId("prof_abc".into())),
        accept_policy: crate::fetch::accept::AcceptPolicy::Markdown,
        route_fingerprint: None,
    };
    let raw_entry = RawFetchCacheEntry {
        final_url: "https://x.com".into(),
        status: 200,
        headers: HashMap::new(),
        body: Arc::from(b"hello" as &[u8]),
        fetched_at: SystemTime::now(),
        freshness: CacheFreshness {
            max_age: Some(Duration::from_secs(300)),
            ..CacheFreshness::default()
        },
        validators: CacheValidators {
            etag: None,
            last_modified: None,
        },
        scope: CacheScope::Profile(ProfileId("prof_abc".into())),
        content_type: Some("text/html".into()),
        content_length_header: Some(5),
        redirect_count: 0,
        representation: RawRepresentation::Http,
        truncated: false,
        browser_escalated: false,
    };
    cache.insert_raw(raw_key.clone(), raw_entry).await;
    cache
        .insert_derived(make_derived_key(1), make_derived_entry(1, 100))
        .await;

    let before = cache.stats().await;
    assert_eq!(before.raw_entries, 1);
    assert_eq!(before.derived_entries, 1);

    cache
        .invalidate_scope(&CacheScope::Profile(ProfileId("prof_abc".into())))
        .await;

    let after = cache.stats().await;
    assert_eq!(after.raw_entries, 0);
    assert_eq!(after.raw_bytes, 0);
    // Derived entries use a different scope and must survive.
    assert_eq!(after.derived_entries, 1);
    assert!(
        cache.get_raw(&raw_key).await.is_none(),
        "scoped raw entries must be evicted"
    );
}

#[test]
fn stale_freshness_is_not_fresh() {
    let freshness = CacheFreshness {
        max_age: Some(std::time::Duration::from_secs(300)),
        fetched_at: Some(std::time::SystemTime::now() - std::time::Duration::from_secs(600)),
        ..CacheFreshness::default()
    };
    assert!(!freshness.is_fresh());
}

#[test]
fn fresh_freshness_is_fresh() {
    let freshness = CacheFreshness {
        max_age: Some(std::time::Duration::from_secs(300)),
        fetched_at: Some(std::time::SystemTime::now()),
        ..CacheFreshness::default()
    };
    assert!(freshness.is_fresh());
}

#[test]
fn no_store_never_fresh() {
    let freshness = CacheFreshness {
        no_store: true,
        max_age: Some(std::time::Duration::from_secs(3600)),
        fetched_at: Some(std::time::SystemTime::now()),
        ..CacheFreshness::default()
    };
    assert!(!freshness.is_fresh());
}

#[test]
fn derived_key_renderer_version_10_entries_are_not_reused() {
    let current = build_derived_key(
        &CacheScope::Anonymous,
        100,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
    );
    assert_eq!(current.extraction_key.renderer_version, 11);
    let mut legacy = current.clone();
    legacy.extraction_key.renderer_version = 10;
    assert_ne!(
        current, legacy,
        "an entry derived before URL-derived hit projection changed must not be reused"
    );
}

#[tokio::test]
async fn cache_derived_does_not_serve_version_10_url_derived_entries() {
    let cache = FetchCache::new(10, 10, 1_000_000, 1_000_000);
    let current = build_derived_key(
        &CacheScope::Anonymous,
        7,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
    );
    let mut legacy = current.clone();
    legacy.extraction_key.renderer_version = 10;
    let mut legacy_entry = make_derived_entry(7, 32);
    legacy_entry.extraction_key = legacy.extraction_key.clone();
    cache.insert_derived(legacy.clone(), legacy_entry).await;
    assert!(
        cache.get_derived(&legacy).await.is_some(),
        "the fixture entry must be retrievable under its own key"
    );
    assert!(
        cache.get_derived(&current).await.is_none(),
        "a version-10 derived entry with miss-baked links and metadata must not be served"
    );
}

#[test]
fn derived_key_distinguishes_url_derived_classification() {
    let build = |classification: ExtractionClassification| {
        build_derived_key_scoped_with_route_and_classification(
            &CacheScope::Anonymous,
            100,
            ExtractMode::Text,
            ExtractionBudgetClass::document_scoped(50_000),
            false,
            None,
            None,
            false,
            true,
            None,
            None,
            classification,
        )
    };
    let html = build(ExtractionClassification::Html {
        detected_language: Some("html".into()),
    });
    let html_again = build(ExtractionClassification::Html {
        detected_language: Some("html".into()),
    });
    let rust = build(ExtractionClassification::Html {
        detected_language: Some("rust".into()),
    });
    let markdown = build(ExtractionClassification::Text {
        kind: crate::core::document::DocumentKind::Markdown,
        language: Some("markdown".into()),
        line_preserving: true,
        representation: Some(crate::core::fetch::FetchRepresentation::Markdown),
    });
    assert_eq!(html, html_again);
    assert_ne!(html, rust);
    assert_ne!(html, markdown);
}

#[tokio::test]
async fn derived_entry_bytes_include_classification_language() {
    let cache = FetchCache::new(10, 10, 1_000_000, 1_000_000);
    let language = "r".repeat(300);
    let short_key = build_derived_key_scoped_with_route_and_classification(
        &CacheScope::Anonymous,
        11,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
        None,
        None,
        ExtractionClassification::Html {
            detected_language: None,
        },
    );
    let long_key = build_derived_key_scoped_with_route_and_classification(
        &CacheScope::Anonymous,
        12,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        true,
        None,
        None,
        ExtractionClassification::Html {
            detected_language: Some(language.clone()),
        },
    );
    let mut short = make_derived_entry(11, 100);
    short.extraction_key = short_key.extraction_key.clone();
    let mut long = make_derived_entry(12, 100);
    long.extraction_key = long_key.extraction_key.clone();
    assert_eq!(
        derived_entry_bytes(&long),
        derived_entry_bytes(&short) + language.len()
    );
    let expected = derived_entry_bytes(&short) + derived_entry_bytes(&long);
    cache.insert_derived(short_key, short).await;
    cache.insert_derived(long_key, long).await;
    let stats = cache.stats().await;
    assert_eq!(stats.derived_entries, 2);
    assert_eq!(stats.derived_bytes, expected);
}

#[test]
fn freshness_from_headers_joins_duplicate_cache_control_and_vary_lines() {
    let mut headers = HeaderMap::new();
    headers.append("cache-control", "max-age=300".parse().unwrap());
    headers.append("cache-control", "no-store".parse().unwrap());
    headers.append("vary", "Accept-Encoding".parse().unwrap());
    headers.append("vary", "Accept-Language".parse().unwrap());

    let (freshness, _) = CacheFreshness::from_headers(&headers);

    assert_eq!(freshness.max_age, Some(Duration::from_secs(300)));
    assert!(freshness.no_store);
    assert_eq!(
        freshness.vary.as_deref(),
        Some("Accept-Encoding, Accept-Language")
    );
    assert!(
        !should_cache_response(200, Some("text/html"), &freshness, &CacheScope::Anonymous),
        "vary with an unsupported field must remain uncacheable"
    );
}

#[tokio::test]
async fn redirected_raw_entry_is_returned_by_the_requested_key() {
    let cache = FetchCache::new(10, 10, 1_000_000, 1_000_000);
    let key = build_raw_cache_key(
        "https://example.com/start",
        &CacheScope::Anonymous,
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    let mut entry = make_raw_entry(0, 8);
    entry.final_url = "https://example.com/final".to_string();
    entry.redirect_count = 1;
    cache.insert_raw(key.clone(), entry).await;

    let stored = cache
        .get_raw(&key)
        .await
        .expect("raw entry is reachable via the requested URL key");
    assert_eq!(stored.final_url, "https://example.com/final");
    assert_eq!(stored.redirect_count, 1);
}

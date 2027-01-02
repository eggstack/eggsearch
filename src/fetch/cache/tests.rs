use super::*;
use crate::core::fetch::ExtractMode;
use http::header::HeaderMap;

#[test]
fn cache_scope_anonymous() {
    let scope = CacheScope::Anonymous;
    assert_ne!(scope, CacheScope::Profile(ProfileId("test".into())));
}

#[test]
fn cache_scope_profile_partitioning() {
    let s1 = CacheScope::Profile(ProfileId("alice".into()));
    let s2 = CacheScope::Profile(ProfileId("bob".into()));
    assert_ne!(s1, s2);
}

#[test]
fn raw_key_normalizes_url() {
    let k1 = build_raw_cache_key(
        "https://Example.com:443/path",
        &CacheScope::Anonymous,
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    let k2 = build_raw_cache_key(
        "https://example.com/path",
        &CacheScope::Anonymous,
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    assert_eq!(k1.url, k2.url);
    assert_eq!(k1, k2);
}

#[test]
fn raw_key_scope_partitioning() {
    let k1 = build_raw_cache_key(
        "https://x.com",
        &CacheScope::Anonymous,
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    let k2 = build_raw_cache_key(
        "https://x.com",
        &CacheScope::Profile(ProfileId("test".into())),
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    assert_ne!(k1, k2);
}

#[test]
fn raw_key_accept_policy_partitioning() {
    let markdown = build_raw_cache_key(
        "https://x.com/page",
        &CacheScope::Anonymous,
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    let html = build_raw_cache_key(
        "https://x.com/page",
        &CacheScope::Anonymous,
        crate::fetch::accept::AcceptPolicy::Html,
    );
    assert_eq!(markdown.url, html.url);
    assert_ne!(
        markdown, html,
        "a markdown body and an html body must never share a raw key"
    );
    assert_eq!(markdown.accept_policy.token(), "md1");
    assert_eq!(html.accept_policy.token(), "html1");
}

pub(super) fn make_raw_entry(index: usize, body_len: usize) -> RawFetchCacheEntry {
    RawFetchCacheEntry {
        final_url: format!("https://x.com/{index}"),
        status: 200,
        headers: HashMap::new(),
        body: Arc::from(vec![0u8; body_len]),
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
        content_length_header: Some(body_len),
        redirect_count: 0,
        representation: RawRepresentation::Http,
        truncated: false,
        browser_escalated: false,
    }
}

#[tokio::test]
async fn cache_raw_entries_never_cross_the_accept_policy_dimension() {
    let cache = FetchCache::new(10, 10, 1024 * 1024, 1024 * 1024);
    let scope = CacheScope::Anonymous;
    let markdown_key = build_raw_cache_key(
        "https://x.com/page",
        &scope,
        crate::fetch::accept::AcceptPolicy::Markdown,
    );
    let html_key = build_raw_cache_key(
        "https://x.com/page",
        &scope,
        crate::fetch::accept::AcceptPolicy::Html,
    );

    let mut markdown_entry = make_raw_entry(0, 4);
    markdown_entry.final_url = "https://x.com/page".to_string();
    markdown_entry.body = Arc::from(b"# md" as &[u8]);
    markdown_entry.content_type = Some("text/markdown".to_string());
    cache.insert_raw(markdown_key.clone(), markdown_entry).await;

    assert!(cache.get_raw(&html_key).await.is_none());
    assert_eq!(
        cache
            .get_raw(&markdown_key)
            .await
            .expect("markdown hit")
            .body
            .as_ref(),
        b"# md"
    );

    let mut html_entry = make_raw_entry(0, 6);
    html_entry.final_url = "https://x.com/page".to_string();
    html_entry.body = Arc::from(b"<p></p>" as &[u8]);
    html_entry.content_type = Some("text/html".to_string());
    cache.insert_raw(html_key.clone(), html_entry).await;

    assert_eq!(
        cache
            .get_raw(&markdown_key)
            .await
            .expect("markdown hit")
            .body
            .as_ref(),
        b"# md",
        "an html body must never be served for the markdown key"
    );
    assert_eq!(
        cache
            .get_raw(&html_key)
            .await
            .expect("html hit")
            .body
            .as_ref(),
        b"<p></p>",
        "a markdown body must never be served for the html key"
    );
}

#[test]
fn freshness_from_headers_max_age() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "max-age=300".parse().unwrap());
    let (freshness, _) = CacheFreshness::from_headers(&headers);
    assert_eq!(freshness.max_age, Some(Duration::from_secs(300)));
    assert!(!freshness.no_store);
}

#[test]
fn apply_304_headers_updates_supplied_fields() {
    let mut freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(3600)),
        ..Default::default()
    };
    let mut validators = CacheValidators {
        etag: Some("\"old\"".to_string()),
        last_modified: Some("Mon, 01 Jan 2024 00:00:00 GMT".to_string()),
    };
    let h304: HashMap<String, String> = [
        (
            "cache-control".to_string(),
            "max-age=0, no-cache".to_string(),
        ),
        ("etag".to_string(), "\"new\"".to_string()),
    ]
    .into_iter()
    .collect();

    apply_304_headers(&mut freshness, &mut validators, &h304);

    assert_eq!(freshness.max_age, Some(Duration::from_secs(0)));
    assert!(freshness.no_cache);
    assert!(!freshness.no_store);
    assert_eq!(validators.etag.as_deref(), Some("\"new\""));
    assert_eq!(
        validators.last_modified.as_deref(),
        Some("Mon, 01 Jan 2024 00:00:00 GMT")
    );
}

#[test]
fn apply_304_headers_keeps_absent_fields() {
    let mut freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(60)),
        expires: Some(SystemTime::now() + Duration::from_secs(120)),
        ..Default::default()
    };
    let mut validators = CacheValidators {
        etag: Some("\"keep\"".to_string()),
        last_modified: None,
    };

    apply_304_headers(&mut freshness, &mut validators, &HashMap::new());

    assert_eq!(freshness.max_age, Some(Duration::from_secs(60)));
    assert!(freshness.expires.is_some());
    assert_eq!(validators.etag.as_deref(), Some("\"keep\""));
}

#[test]
fn apply_304_headers_only_expires_preserves_max_age() {
    let stored_max_age = Duration::from_secs(60);
    let mut freshness = CacheFreshness {
        max_age: Some(stored_max_age),
        ..Default::default()
    };
    let mut validators = CacheValidators {
        etag: Some("\"keep\"".to_string()),
        last_modified: None,
    };
    let headers: HashMap<String, String> = [(
        "expires".to_string(),
        "Wed, 01 Jan 2025 00:00:00 GMT".to_string(),
    )]
    .into_iter()
    .collect();

    apply_304_headers(&mut freshness, &mut validators, &headers);

    assert_eq!(freshness.max_age, Some(stored_max_age));
    assert!(freshness.expires.is_some());
}

#[test]
fn apply_304_headers_updates_vary_and_expires() {
    let mut freshness = CacheFreshness {
        vary: Some("Accept-Encoding".to_string()),
        ..Default::default()
    };
    let mut validators = CacheValidators {
        etag: None,
        last_modified: None,
    };
    let h304: HashMap<String, String> = [
        ("vary".to_string(), "User-Agent".to_string()),
        (
            "expires".to_string(),
            "Wed, 21 Oct 2099 07:28:00 GMT".to_string(),
        ),
    ]
    .into_iter()
    .collect();

    apply_304_headers(&mut freshness, &mut validators, &h304);

    assert_eq!(freshness.vary.as_deref(), Some("User-Agent"));
    assert!(freshness.expires.is_some());
}

#[test]
fn freshness_from_headers_matches_cache_control_tokens() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "cache-control",
        "no-cacheable, custom-no-store-extension, not-private"
            .parse()
            .unwrap(),
    );
    let (freshness, _) = CacheFreshness::from_headers(&headers);
    assert!(!freshness.no_store);
    assert!(!freshness.no_cache);
    assert!(!freshness.private);
}

#[test]
fn freshness_from_headers_prefers_s_maxage_for_shared_scope() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "max-age=300, s-maxage=60".parse().unwrap());
    let (freshness, _) = CacheFreshness::from_headers(&headers);
    assert_eq!(freshness.max_age, Some(Duration::from_secs(300)));
    assert_eq!(freshness.s_maxage, Some(Duration::from_secs(60)));
    assert_eq!(
        freshness.effective_max_age(&CacheScope::Anonymous),
        Some(Duration::from_secs(60))
    );
    assert_eq!(
        freshness.effective_max_age(&CacheScope::Profile(ProfileId("p".into()))),
        Some(Duration::from_secs(300))
    );
}

#[test]
fn s_maxage_does_not_apply_to_private_profile_scope() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "max-age=3600, s-maxage=0".parse().unwrap());
    let (mut freshness, _) = CacheFreshness::from_headers(&headers);
    freshness.fetched_at = Some(SystemTime::now());

    assert!(!freshness.is_fresh_for_scope(&CacheScope::Anonymous));
    assert!(freshness.is_fresh_for_scope(&CacheScope::Profile(ProfileId("p".into()))));
}

#[test]
fn private_s_maxage_only_can_use_expires_for_profile_scope() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "private, s-maxage=3600".parse().unwrap());
    headers.insert("expires", "Wed, 21 Oct 2099 07:28:00 GMT".parse().unwrap());
    let (mut freshness, _) = CacheFreshness::from_headers(&headers);
    freshness.fetched_at = Some(SystemTime::now());

    assert!(freshness.expires.is_some());
    let profile = CacheScope::Profile(ProfileId("p".into()));
    assert!(freshness.effective_max_age(&profile).is_none());
    assert!(freshness.is_fresh_for_scope(&profile));
    assert!(freshness.is_fresh_for_scope(&CacheScope::Anonymous));
}

#[test]
fn age_header_reduces_remaining_freshness() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "max-age=60".parse().unwrap());
    headers.insert("age", "55".parse().unwrap());
    let (mut freshness, _) = CacheFreshness::from_headers(&headers);
    assert_eq!(freshness.initial_age, Some(Duration::from_secs(55)));
    freshness.fetched_at = Some(SystemTime::now());
    assert!(freshness.is_fresh_for_scope(&CacheScope::Anonymous));

    freshness.fetched_at = Some(SystemTime::now() - Duration::from_secs(10));
    assert!(
        !freshness.is_fresh_for_scope(&CacheScope::Anonymous),
        "55s initial age plus 10s resident exceeds max-age=60"
    );
}

#[test]
fn age_header_at_or_past_max_age_is_stale_immediately() {
    for age in ["60", "120"] {
        let mut headers = HeaderMap::new();
        headers.insert("cache-control", "max-age=60".parse().unwrap());
        headers.insert("age", age.parse().unwrap());
        let (mut freshness, _) = CacheFreshness::from_headers(&headers);
        freshness.fetched_at = Some(SystemTime::now());
        assert!(
            !freshness.is_fresh_for_scope(&CacheScope::Anonymous),
            "age {age} must be stale for max-age=60"
        );
    }
}

#[test]
fn date_header_apparent_age_reduces_freshness() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "max-age=60".parse().unwrap());
    headers.insert("date", "Wed, 01 Jan 2020 00:00:00 GMT".parse().unwrap());
    let (mut freshness, _) = CacheFreshness::from_headers(&headers);
    freshness.fetched_at = Some(SystemTime::now());
    assert!(!freshness.is_fresh_for_scope(&CacheScope::Anonymous));

    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "max-age=60".parse().unwrap());
    headers.insert("date", "Wed, 21 Oct 2099 07:28:00 GMT".parse().unwrap());
    let (mut freshness, _) = CacheFreshness::from_headers(&headers);
    freshness.fetched_at = Some(SystemTime::now());
    assert!(freshness.is_fresh_for_scope(&CacheScope::Anonymous));
}

#[test]
fn apply_304_headers_refreshes_age_and_s_maxage() {
    let mut freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        fetched_at: Some(SystemTime::now() - Duration::from_secs(100)),
        ..Default::default()
    };
    let mut validators = CacheValidators {
        etag: None,
        last_modified: None,
    };
    let h304: HashMap<String, String> = [
        (
            "cache-control".to_string(),
            "max-age=30, s-maxage=10".to_string(),
        ),
        ("age".to_string(), "5".to_string()),
        (
            "date".to_string(),
            "Wed, 21 Oct 2099 07:28:00 GMT".to_string(),
        ),
    ]
    .into_iter()
    .collect();

    apply_304_headers(&mut freshness, &mut validators, &h304);

    assert_eq!(freshness.max_age, Some(Duration::from_secs(30)));
    assert_eq!(freshness.s_maxage, Some(Duration::from_secs(10)));
    assert_eq!(freshness.initial_age, Some(Duration::from_secs(5)));
    assert!(freshness.date.is_some());

    freshness.fetched_at = Some(SystemTime::now());
    assert!(freshness.is_fresh_for_scope(&CacheScope::Anonymous));
    assert!(freshness.is_fresh_for_scope(&CacheScope::Profile(ProfileId("p".into()))));

    freshness.fetched_at = Some(SystemTime::now() - Duration::from_secs(6));
    assert!(!freshness.is_fresh_for_scope(&CacheScope::Anonymous));
    assert!(freshness.is_fresh_for_scope(&CacheScope::Profile(ProfileId("p".into()))));
}

#[test]
fn freshness_from_headers_no_store() {
    let mut headers = HeaderMap::new();
    headers.insert("cache-control", "no-store".parse().unwrap());
    let (freshness, _) = CacheFreshness::from_headers(&headers);
    assert!(freshness.no_store);
}

#[test]
fn freshness_from_headers_etag() {
    let mut headers = HeaderMap::new();
    headers.insert("etag", "\"abc123\"".parse().unwrap());
    let (_, validators) = CacheFreshness::from_headers(&headers);
    assert_eq!(validators.etag.as_deref(), Some("\"abc123\""));
}

#[test]
fn freshness_from_headers_last_modified() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "last-modified",
        "Wed, 01 Jan 2025 00:00:00 GMT".parse().unwrap(),
    );
    let (_, validators) = CacheFreshness::from_headers(&headers);
    assert!(validators.last_modified.is_some());
}

#[test]
fn freshness_from_headers_expires() {
    let mut headers = HeaderMap::new();
    headers.insert("expires", "Wed, 01 Jan 2025 00:00:00 GMT".parse().unwrap());
    let (freshness, _) = CacheFreshness::from_headers(&headers);
    assert!(freshness.expires.is_some());
}

#[test]
fn freshness_from_headers_parses_legacy_http_date_zones() {
    for zone in ["UT", "Z", "PST"] {
        let mut headers = HeaderMap::new();
        headers.insert(
            "expires",
            format!("Wed, 01 Jan 2025 00:00:00 {zone}").parse().unwrap(),
        );
        let (freshness, _) = CacheFreshness::from_headers(&headers);
        assert!(freshness.expires.is_some(), "failed to parse {zone}");
    }
}

#[test]
fn freshness_no_cache_not_fresh() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(3600)),
        no_cache: true,
        ..CacheFreshness::default()
    };
    assert!(!freshness.is_fresh());
}

#[test]
fn should_cache_rejects_no_store() {
    let freshness = CacheFreshness {
        no_store: true,
        ..CacheFreshness::default()
    };
    assert!(!should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_rejects_error_status() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        ..CacheFreshness::default()
    };
    assert!(!should_cache_response(
        404,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
    assert!(!should_cache_response(
        500,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_rejects_images() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        ..CacheFreshness::default()
    };
    assert!(!should_cache_response(
        200,
        Some("image/png"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_allows_text_html() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        ..CacheFreshness::default()
    };
    assert!(should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_rejects_private_in_anonymous_scope() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        private: true,
        ..CacheFreshness::default()
    };
    assert!(!should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_allows_private_in_profile_scope() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        private: true,
        ..CacheFreshness::default()
    };
    assert!(should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Profile(ProfileId("alice".into()))
    ));
}

#[test]
fn should_cache_rejects_unsupported_vary() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        vary: Some("Authorization".into()),
        ..CacheFreshness::default()
    };
    assert!(!should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_allows_vary_accept_encoding_only() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        vary: Some("Accept-Encoding".into()),
        ..CacheFreshness::default()
    };
    assert!(should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn should_cache_allows_vary_accept() {
    for vary in [
        "Accept",
        "accept",
        "Accept, Accept-Encoding",
        "Accept-Encoding, Accept",
    ] {
        let freshness = CacheFreshness {
            max_age: Some(Duration::from_secs(300)),
            vary: Some(vary.into()),
            ..CacheFreshness::default()
        };
        assert!(
            should_cache_response(
                200,
                Some("text/markdown"),
                &freshness,
                &CacheScope::Anonymous
            ),
            "Vary: {vary:?} is fixed server policy and must stay cacheable"
        );
    }
}

#[test]
fn should_cache_rejects_vary_accept_mixed_with_unsupported() {
    for vary in [
        "Accept, Authorization",
        "Accept, Cookie",
        "Accept, User-Agent",
    ] {
        let freshness = CacheFreshness {
            max_age: Some(Duration::from_secs(300)),
            vary: Some(vary.into()),
            ..CacheFreshness::default()
        };
        assert!(
            !should_cache_response(200, Some("text/html"), &freshness, &CacheScope::Anonymous),
            "Vary: {vary:?} carries caller input and must stay rejected"
        );
    }
}

#[test]
fn should_cache_rejects_mixed_vary_with_unsupported() {
    let freshness = CacheFreshness {
        max_age: Some(Duration::from_secs(300)),
        vary: Some("Accept-Encoding, Cookie".into()),
        ..CacheFreshness::default()
    };
    assert!(!should_cache_response(
        200,
        Some("text/html"),
        &freshness,
        &CacheScope::Anonymous
    ));
}

#[test]
fn vary_semantics_survive_304_refresh() {
    let empty_validators = CacheValidators {
        etag: None,
        last_modified: None,
    };
    let vary_values = [
        "Accept-Encoding",
        "accept-encoding",
        "ACCEPT-ENCODING",
        "Accept-Encoding, Accept-Encoding",
        "Accept",
        "Accept, Accept-Encoding",
    ];
    for v in vary_values {
        let mut freshness = CacheFreshness::default();
        let mut validators = empty_validators.clone();
        let mut map = HashMap::new();
        map.insert("vary".to_string(), v.to_string());
        map.insert("cache-control".to_string(), "max-age=300".to_string());
        apply_304_headers(&mut freshness, &mut validators, &map);
        assert!(
            should_cache_response(200, Some("text/html"), &freshness, &CacheScope::Anonymous),
            "expected cacheable after 304 refresh for Vary: {v:?}, got vary={:?}",
            freshness.vary
        );
    }

    let reject_values = [
        "Authorization",
        "User-Agent",
        "Accept-Encoding, User-Agent",
        "Cookie",
        "Accept, Cookie",
    ];
    for v in reject_values {
        let mut freshness = CacheFreshness::default();
        let mut validators = empty_validators.clone();
        let mut map = HashMap::new();
        map.insert("vary".to_string(), v.to_string());
        map.insert("cache-control".to_string(), "max-age=300".to_string());
        apply_304_headers(&mut freshness, &mut validators, &map);
        assert!(
            !should_cache_response(200, Some("text/html"), &freshness, &CacheScope::Anonymous),
            "expected rejected after 304 refresh for Vary: {v:?}, got vary={:?}",
            freshness.vary
        );
    }
}

#[test]
fn build_conditional_headers_with_etag() {
    let validators = CacheValidators {
        etag: Some("\"abc\"".into()),
        last_modified: None,
    };
    let headers = build_request_conditional_headers(&validators);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "If-None-Match");
    assert_eq!(headers[0].1, "\"abc\"");
}

#[test]
fn build_conditional_headers_with_last_modified() {
    let validators = CacheValidators {
        etag: None,
        last_modified: Some("Wed, 01 Jan 2025 00:00:00 GMT".into()),
    };
    let headers = build_request_conditional_headers(&validators);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "If-Modified-Since");
}

#[test]
fn build_conditional_headers_etag_takes_precedence() {
    let validators = CacheValidators {
        etag: Some("\"abc\"".into()),
        last_modified: Some("Wed, 01 Jan 2025 00:00:00 GMT".into()),
    };
    let headers = build_request_conditional_headers(&validators);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "If-None-Match");
}

#[test]
fn html_derived_keys_share_one_entry_across_caller_windows() {
    let low = build_derived_key(
        &CacheScope::Anonymous,
        1,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        false,
    );
    let high = build_derived_key(
        &CacheScope::Anonymous,
        1,
        ExtractMode::Text,
        ExtractionBudgetClass::document_scoped(50_000),
        false,
        None,
        None,
        false,
        false,
    );
    assert_eq!(low, high);
}

#[test]
fn non_html_derived_keys_still_vary_by_caller_window() {
    let low = build_derived_key(
        &CacheScope::Anonymous,
        1,
        ExtractMode::Text,
        ExtractionBudgetClass::caller_scoped(50_000, 2_000),
        false,
        None,
        None,
        false,
        false,
    );
    let high = build_derived_key(
        &CacheScope::Anonymous,
        1,
        ExtractMode::Text,
        ExtractionBudgetClass::caller_scoped(50_000, 12_000),
        false,
        None,
        None,
        false,
        false,
    );
    assert_ne!(low, high);
}

pub(super) fn make_derived_entry(
    raw_content_hash: u64,
    text_len: usize,
) -> DerivedDocumentCacheEntry {
    DerivedDocumentCacheEntry {
        raw_content_hash,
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
        response: CachedExtractedDocument {
            title: None,
            description: None,
            unframed_text: Some("x".repeat(text_len)),
            raw_text: Some("y".repeat(text_len)),
            raw_text_truncated: false,
            raw_text_cap: None,
            links: Vec::new(),
            links_seen: None,
            links_truncated: false,
            attributes: Vec::new(),
            matched_roots: None,
            truncated: false,
            document: None,
            identity_title: None,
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
    }
}

pub(super) fn make_derived_key(raw_content_hash: u64) -> DerivedCacheKey {
    DerivedCacheKey {
        scope: CacheScope::Anonymous,
        raw_content_hash,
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
    }
}

#[tokio::test]
async fn cache_derived_capacity_eviction_keeps_byte_accounting_exact() {
    let cache = FetchCache::new(10, 2, 10_000, 10_000);
    let entry_len = derived_entry_bytes(&make_derived_entry(0, 100));
    for i in 0..3u64 {
        cache
            .insert_derived(make_derived_key(i), make_derived_entry(i, 100))
            .await;
    }

    let stats = cache.stats().await;
    assert_eq!(stats.derived_entries, 2);
    assert_eq!(stats.derived_bytes, entry_len * 2);
    assert!(cache.get_derived(&make_derived_key(0)).await.is_none());
}

#[test]
fn derived_key_renderer_version_isolates_pre_encryption_refusal_entries() {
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
    legacy.extraction_key.renderer_version = 3;
    assert_ne!(
        current, legacy,
        "an entry derived before the encryption refusal changed must not be reused"
    );
}

#[tokio::test]
async fn cache_derived_does_not_serve_version_8_url_framed_metadata_entries() {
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
    assert_eq!(current.extraction_key.renderer_version, 11);
    let mut legacy = current.clone();
    legacy.extraction_key.renderer_version = 8;
    let mut legacy_entry = make_derived_entry(7, 32);
    legacy_entry.extraction_key = legacy.extraction_key.clone();
    cache.insert_derived(legacy.clone(), legacy_entry).await;
    assert!(
        cache.get_derived(&legacy).await.is_some(),
        "the fixture entry must be retrievable under its own key"
    );
    assert!(
        cache.get_derived(&current).await.is_none(),
        "a version-8 derived entry with URL-baked metadata must not be served"
    );
}

#[tokio::test]
async fn cache_derived_does_not_serve_version_9_url_baked_content_entries() {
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
    assert_eq!(current.extraction_key.renderer_version, 11);
    let mut legacy = current.clone();
    legacy.extraction_key.renderer_version = 9;
    let mut legacy_entry = make_derived_entry(7, 32);
    legacy_entry.extraction_key = legacy.extraction_key.clone();
    cache.insert_derived(legacy.clone(), legacy_entry).await;
    assert!(
        cache.get_derived(&legacy).await.is_some(),
        "the fixture entry must be retrievable under its own key"
    );
    assert!(
        cache.get_derived(&current).await.is_none(),
        "a version-9 derived entry with URL-baked text, parts, or identity must not be served"
    );
}

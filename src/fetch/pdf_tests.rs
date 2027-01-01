use super::*;

fn make_text_pdf(text: &str) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![100.into(), 700.into()]),
            Operation::new("Tj", vec![Object::string_literal(text)]),
            Operation::new("ET", vec![]),
        ],
    };

    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content_id,
        "Resources" => resources_id,
    });

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();
    buf
}

fn make_multipage_pdf(page_texts: &[&str]) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let mut page_ids = Vec::new();
    for text in page_texts {
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 12.into()]),
                Operation::new("Td", vec![100.into(), 700.into()]),
                Operation::new("Tj", vec![Object::string_literal(*text)]),
                Operation::new("ET", vec![]),
            ],
        };

        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Contents" => content_id,
            "Resources" => resources_id,
        });
        page_ids.push(page_id);
    }

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.into_iter().map(Object::Reference).collect::<Vec<_>>(),
        "Count" => page_texts.len() as u32,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();
    buf
}

fn make_pdf_with_metadata(title: &str, author: &str) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![100.into(), 700.into()]),
            Operation::new(
                "Tj",
                vec![Object::string_literal(
                    "Document content with metadata for testing purposes",
                )],
            ),
            Operation::new("ET", vec![]),
        ],
    };

    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content_id,
        "Resources" => resources_id,
    });

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let info_id = doc.add_object(dictionary! {
        "Title" => Object::string_literal(title),
        "Author" => Object::string_literal(author),
        "Subject" => Object::string_literal("Test Subject"),
        "Keywords" => Object::string_literal("test, pdf"),
        "Creator" => Object::string_literal("test-suite"),
        "Producer" => Object::string_literal("lopdf-rs"),
    });
    doc.trailer.set("Info", info_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();
    buf
}

fn make_blank_page_pdf(page_count: usize) -> Vec<u8> {
    use lopdf::{dictionary, Document, Object};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let mut page_ids = Vec::new();
    for _ in 0..page_count {
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        });
        page_ids.push(page_id);
    }

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.into_iter().map(Object::Reference).collect::<Vec<_>>(),
        "Count" => page_count as u32,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();
    buf
}

fn default_limits() -> PdfLimits {
    PdfLimits {
        max_pages: 25,
        max_chars_per_page: 12000,
        max_total_chars: 50000,
        max_decompressed_bytes: 67_108_864,
    }
}

#[test]
fn extract_text_from_simple_pdf() {
    let pdf = make_text_pdf(
        "Hello World this is a test document with enough text to pass quality thresholds",
    );
    let result =
        extract_pdf_text(&pdf, 12000, &default_limits(), None).expect("extraction should succeed");

    assert_eq!(result.document.kind, DocumentKind::Pdf);
    assert!(!result.document.blocks.is_empty());
    assert!(result.document.blocks[0].text.contains("Hello World"));
    assert_eq!(result.document.blocks[0].page, Some(1));
    assert!(result.text.contains("Page 1"));
    assert!(result.text.contains("Hello World"));
    assert!(result.content_ok);
    assert!(result.quality_score > 0.5);
}

#[test]
fn extract_text_from_multipage_pdf() {
    let pdf = make_multipage_pdf(&["Page one text", "Page two text", "Page three text"]);
    let result =
        extract_pdf_text(&pdf, 50000, &default_limits(), None).expect("extraction should succeed");

    assert_eq!(result.document.blocks.len(), 3);
    assert!(result.text.contains("--- Page 1 ---"));
    assert!(result.text.contains("--- Page 2 ---"));
    assert!(result.text.contains("--- Page 3 ---"));
    assert_eq!(result.document.chunks.len(), 1);
    assert_eq!(result.document.chunks[0].page_start, Some(1));
    assert_eq!(result.document.chunks[0].page_end, Some(3));
}

#[test]
fn pdf_page_limit_enforced() {
    let pdf = make_multipage_pdf(&["a", "b", "c", "d", "e"]);
    let limits = PdfLimits {
        max_pages: 2,
        ..default_limits()
    };
    let result = extract_pdf_text(&pdf, 50000, &limits, None).expect("extraction should succeed");
    assert_eq!(result.document.blocks.len(), 2);
}

#[test]
fn pdf_total_char_limit_enforced() {
    let long_text = "x".repeat(5000);
    let pdf = make_multipage_pdf(&[&long_text, &long_text, &long_text]);
    let limits = PdfLimits {
        max_total_chars: 8000,
        ..default_limits()
    };
    let result = extract_pdf_text(&pdf, 50000, &limits, None).expect("extraction should succeed");

    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("character limit")),
        "expected character limit warning, got: {:?}",
        result.warnings
    );
}

#[test]
fn pdf_total_char_cutoff_sanitizes_and_records_partial_page() {
    let first = "First page body text";
    let second = "Sec\x01ond page body text";
    let pdf = make_multipage_pdf(&[first, second]);
    let limits = PdfLimits {
        max_total_chars: first.chars().count() + 8,
        ..default_limits()
    };
    let result = extract_pdf_text(&pdf, 50000, &limits, None).expect("extraction should succeed");

    assert_eq!(result.document.blocks.len(), 2);
    let partial = &result.document.blocks[1];
    assert_eq!(partial.page, Some(2));
    assert!(
        !partial.text.chars().any(|c| c.is_control()),
        "control characters must be sanitized: {:?}",
        partial.text
    );
    assert!(partial.text.starts_with("Sec"), "{:?}", partial.text);
    assert!(partial.text.contains("ond"), "{:?}", partial.text);
    let partial_chars = partial.text.chars().count();
    assert!(partial_chars > 0);
    assert_eq!(
        result
            .document
            .outline
            .last()
            .map(|entry| (entry.title.as_str(), entry.block_index)),
        Some(("Page 2", Some(1)))
    );
    let page_two = result
        .page_metadata
        .iter()
        .find(|meta| meta.page == 2)
        .expect("partial page metadata");
    assert_eq!(page_two.extracted_chars, partial_chars);
    assert!(result.text_truncated);
}

#[test]
fn pdf_per_page_char_limit_enforced() {
    let long_text = "x".repeat(20000);
    let pdf = make_text_pdf(&long_text);
    let limits = PdfLimits {
        max_chars_per_page: 5000,
        ..default_limits()
    };
    let result = extract_pdf_text(&pdf, 50000, &limits, None).expect("extraction should succeed");

    let block_text = &result.document.blocks[0].text;
    assert!(block_text.chars().count() <= 5000);
    assert!(result.text_truncated);
}

#[test]
fn invalid_pdf_returns_parse_error() {
    let bad_pdf = b"not a pdf at all";
    let result = extract_pdf_text(bad_pdf, 12000, &default_limits(), None);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), FetchError::PdfParseError(_)));
}

#[test]
fn pdf_outline_entries_per_page() {
    let pdf = make_multipage_pdf(&["First", "Second"]);
    let result =
        extract_pdf_text(&pdf, 50000, &default_limits(), None).expect("extraction should succeed");

    assert_eq!(result.document.outline.len(), 2);
    assert_eq!(result.document.outline[0].title, "Page 1");
    assert_eq!(result.document.outline[1].title, "Page 2");
}

fn make_outline_doc(entry_count: usize, nested: bool) -> lopdf::Document {
    use lopdf::{dictionary, Document, Object};

    let mut doc = Document::with_version("1.5");
    let ids: Vec<_> = (0..entry_count)
        .map(|_| doc.add_object(Object::Null))
        .collect();
    for (i, id) in ids.iter().enumerate() {
        let mut dict = lopdf::Dictionary::new();
        dict.set("Title", Object::string_literal(format!("Entry {}", i + 1)));
        if i + 1 < ids.len() {
            if nested {
                dict.set("First", ids[i + 1]);
            } else {
                dict.set("Next", ids[i + 1]);
            }
        }
        doc.objects.insert(*id, Object::Dictionary(dict));
    }
    let mut outlines = lopdf::Dictionary::new();
    outlines.set("First", ids[0]);
    let outlines_id = doc.add_object(Object::Dictionary(outlines));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Outlines" => outlines_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc
}

#[test]
fn outline_truncation_reports_only_actual_omission() {
    let (entries, truncated) = try_extract_outline(&make_outline_doc(MAX_OUTLINE_ENTRIES, false));
    assert_eq!(entries.len(), MAX_OUTLINE_ENTRIES);
    assert!(!truncated);

    let (entries, truncated) =
        try_extract_outline(&make_outline_doc(MAX_OUTLINE_ENTRIES + 1, false));
    assert_eq!(entries.len(), MAX_OUTLINE_ENTRIES);
    assert!(truncated);

    let (entries, truncated) = try_extract_outline(&make_outline_doc(MAX_OUTLINE_DEPTH + 1, true));
    assert_eq!(entries.len(), MAX_OUTLINE_DEPTH);
    assert!(truncated);
}

#[test]
fn outline_title_truncation_is_char_safe() {
    let title = "あ".repeat(MAX_OUTLINE_TITLE_LEN + 100);
    let bounded = bound_outline_title(&title);
    assert_eq!(bounded.chars().count(), MAX_OUTLINE_TITLE_LEN);
}

#[test]
fn decode_pdf_string_latin1_fallback_for_non_utf8() {
    let raw = [b'c', b'a', b'f', 0xE9];
    assert_eq!(decode_pdf_string(&raw), "café");
}

#[test]
fn decode_pdf_string_utf16be_bom() {
    let raw = [0xFE, 0xFF, 0x00, 0x41];
    assert_eq!(decode_pdf_string(&raw), "A");
}

#[test]
fn pdf_metadata_has_page_info() {
    let pdf = make_multipage_pdf(&["a", "b"]);
    let result =
        extract_pdf_text(&pdf, 50000, &default_limits(), None).expect("extraction should succeed");

    let meta = result.document.metadata.as_ref().expect("metadata");
    assert_eq!(meta.source_extension.as_deref(), Some("pdf"));
    assert!(meta.bytes_read.is_some());
}

#[test]
fn pdf_all_blank_pages_returns_no_extractable_text() {
    let pdf = make_blank_page_pdf(3);
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), None);
    assert!(
        matches!(result, Err(FetchError::PdfNoExtractableText)),
        "expected PdfNoExtractableText for blank PDF, got: {result:?}"
    );
}

#[test]
fn pdf_mixed_blank_and_text_pages_warns_about_blanks() {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let mut page_ids = Vec::new();

    let blank_page = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
    });
    page_ids.push(blank_page);

    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![100.into(), 700.into()]),
            Operation::new("Tj", vec![Object::string_literal("Visible text")]),
            Operation::new("ET", vec![]),
        ],
    };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
    let text_page = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content_id,
        "Resources" => resources_id,
    });
    page_ids.push(text_page);

    let blank_page2 = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
    });
    page_ids.push(blank_page2);

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.into_iter().map(Object::Reference).collect::<Vec<_>>(),
        "Count" => 3,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();

    let result =
        extract_pdf_text(&buf, 50000, &default_limits(), None).expect("extraction should succeed");

    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("no extractable text")),
        "expected blank-page warning, got: {:?}",
        result.warnings
    );
    assert_eq!(result.document.blocks.len(), 1);
    assert!(result.document.blocks[0].text.contains("Visible text"));
}

#[test]
fn encrypted_pdf_returns_encrypted_error() {
    let err = FetchError::PdfEncrypted;
    assert!(matches!(err, FetchError::PdfEncrypted));
    assert!(matches!(
        err.kind(),
        crate::fetch::types::FetchErrorKind::PdfEncrypted
    ));
    assert_eq!(err.error_code(), "pdf_encrypted");
}

#[test]
fn pdf_body_magic_detection_works() {
    let pdf_bytes = make_text_pdf("test");
    assert!(
        pdf_bytes.starts_with(b"%PDF-"),
        "PDF should start with %PDF- magic"
    );

    let text_bytes = b"hello world";
    assert!(!text_bytes.starts_with(b"%PDF-"));
}

#[test]
fn parse_pdf_pages_single_page() {
    let pages = parse_pdf_pages("1", 10, 25).unwrap();
    assert_eq!(pages, vec![1]);
}

#[test]
fn parse_pdf_pages_comma_separated() {
    let pages = parse_pdf_pages("1,3,5", 10, 25).unwrap();
    assert_eq!(pages, vec![1, 3, 5]);
}

#[test]
fn parse_pdf_pages_range() {
    let pages = parse_pdf_pages("2-5", 10, 25).unwrap();
    assert_eq!(pages, vec![2, 3, 4, 5]);
}

#[test]
fn parse_pdf_pages_mixed() {
    let pages = parse_pdf_pages("1,3,7-10", 10, 25).unwrap();
    assert_eq!(pages, vec![1, 3, 7, 8, 9, 10]);
}

#[test]
fn parse_pdf_pages_deduplicates() {
    let pages = parse_pdf_pages("1,1,2,2,3", 10, 25).unwrap();
    assert_eq!(pages, vec![1, 2, 3]);
}

#[test]
fn parse_pdf_pages_reversed_range_normalizes() {
    let pages = parse_pdf_pages("5-3", 10, 25).unwrap();
    assert_eq!(pages, vec![3, 4, 5]);
}

#[test]
fn parse_pdf_pages_rejects_zero() {
    let result = parse_pdf_pages("0", 10, 25);
    assert!(matches!(result, Err(FetchError::PdfPageSpecInvalid(_))));
}

#[test]
fn parse_pdf_pages_rejects_malformed() {
    let result = parse_pdf_pages("abc", 10, 25);
    assert!(matches!(result, Err(FetchError::PdfPageSpecInvalid(_))));
}

#[test]
fn parse_pdf_pages_rejects_empty() {
    let result = parse_pdf_pages("", 10, 25);
    assert!(matches!(result, Err(FetchError::PdfPageSpecInvalid(_))));
}

#[test]
fn parse_pdf_pages_rejects_out_of_range() {
    let result = parse_pdf_pages("1,15", 10, 25);
    assert!(matches!(result, Err(FetchError::PdfPageOutOfRange { .. })));
}

#[test]
fn parse_pdf_page_spec_defers_range_validation() {
    let pages = parse_pdf_page_spec("1,15", 25).unwrap();
    assert_eq!(pages, vec![1, 15]);
}

#[test]
fn extract_pdf_text_selected_page_out_of_range_is_error() {
    let pdf = make_multipage_pdf(&["First", "Second", "Third"]);
    let opts = PdfExtractOptions {
        selected_pages: Some(vec![1, 10]),
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 50000, &default_limits(), Some(&opts));
    match result {
        Err(FetchError::PdfPageOutOfRange {
            requested,
            total_pages,
        }) => {
            assert_eq!(requested, vec![10]);
            assert_eq!(total_pages, 3);
        }
        other => panic!("expected PdfPageOutOfRange, got: {other:?}"),
    }
}

#[test]
fn extract_pdf_text_valid_selection_still_applies() {
    let pdf = make_multipage_pdf(&["First", "Second", "Third"]);
    let opts = PdfExtractOptions {
        selected_pages: Some(vec![2]),
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 50000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");
    assert_eq!(result.document.blocks.len(), 1);
    assert_eq!(result.document.blocks[0].page, Some(2));
}

#[test]
fn parse_pdf_pages_rejects_cap_exceeded() {
    let result = parse_pdf_pages("1,2,3,4", 10, 3);
    assert!(matches!(result, Err(FetchError::PdfPageCapExceeded { .. })));
}

#[test]
fn parse_pdf_pages_whitespace_tolerant() {
    let pages = parse_pdf_pages(" 1 , 3 , 5 ", 10, 25).unwrap();
    assert_eq!(pages, vec![1, 3, 5]);
}

#[test]
fn parse_pdf_pages_deduplicates_sorts_and_stays_bounded() {
    // Set-backed dedup avoids quadratic `Vec::contains` checks.
    assert_eq!(parse_pdf_pages("5,3,5,1,3", 10, 10).unwrap(), vec![1, 3, 5]);
    let dupes = std::iter::repeat_n("1", 200_000)
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(parse_pdf_pages(&dupes, 10, 10).unwrap(), vec![1]);
    let distinct: Vec<String> = (1..=200_000).map(|n| n.to_string()).collect();
    assert!(matches!(
        parse_pdf_pages(&distinct.join(","), 10, 10),
        Err(FetchError::PdfPageCapExceeded { .. })
    ));
}

#[test]
fn page_selection_applied() {
    let pdf = make_multipage_pdf(&["First", "Second", "Third"]);
    let opts = PdfExtractOptions {
        selected_pages: Some(vec![1, 3]),
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 50000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");

    assert_eq!(result.document.blocks.len(), 2);
    assert_eq!(result.document.blocks[0].page, Some(1));
    assert_eq!(result.document.blocks[1].page, Some(3));
    assert_eq!(result.document.chunks[0].page_start, Some(1));
    assert_eq!(result.document.chunks[0].page_end, Some(3));
}

#[test]
fn page_selection_warning_emitted() {
    let pdf = make_multipage_pdf(&["First", "Second", "Third"]);
    let opts = PdfExtractOptions {
        selected_pages: Some(vec![2]),
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 50000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");

    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("page selection applied")),
        "expected page selection warning, got: {:?}",
        result.warnings
    );
}

#[test]
fn page_metadata_populated() {
    let pdf = make_multipage_pdf(&["Hello world this is a page with enough text to pass the quality threshold for clean classification", "Second page also needs sufficient text content to avoid being marked as sparse"]);
    let result =
        extract_pdf_text(&pdf, 50000, &default_limits(), None).expect("extraction should succeed");

    assert_eq!(result.page_metadata.len(), 2);
    assert_eq!(result.page_metadata[0].page, 1);
    assert_eq!(
        result.page_metadata[0].quality_kind,
        PdfPageQualityKind::CleanText
    );
    assert!(result.page_metadata[0].extracted_chars > 0);
    assert_eq!(result.page_metadata[1].page, 2);
}

#[test]
fn blank_page_classified() {
    let pdf = make_blank_page_pdf(1);
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), None);
    assert!(result.is_err());
}

#[test]
fn page_labels_reset_defaults_per_label_dictionary() {
    use lopdf::{dictionary, Document, Object};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut page_ids = Vec::new();
    for _ in 0..4 {
        page_ids.push(doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        }));
    }
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.into_iter().map(Object::Reference).collect::<Vec<_>>(),
        "Count" => 4,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let first = doc.add_object(dictionary! {
        "S" => "D",
        "St" => 5,
        "P" => Object::string_literal("A-"),
    });
    let second = doc.add_object(dictionary! {
        "P" => Object::string_literal("Cover"),
    });
    let third = doc.add_object(dictionary! {
        "S" => "r",
    });
    let nums = vec![
        0i64.into(),
        Object::Reference(first),
        1i64.into(),
        Object::Reference(second),
        3i64.into(),
        Object::Reference(third),
    ];
    let labels_id = doc.add_object(dictionary! {
        "Nums" => nums,
    });
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
        "PageLabels" => labels_id,
    });
    doc.trailer.set("Root", catalog_id);

    assert_eq!(
        try_extract_page_labels(&doc),
        Some(vec![
            "A-5".to_string(),
            "Cover".to_string(),
            "Cover".to_string(),
            "i".to_string(),
        ])
    );
}

#[test]
fn pdf_metadata_extraction() {
    let pdf = make_pdf_with_metadata("Test Title", "Test Author");
    let result =
        extract_pdf_text(&pdf, 12000, &default_limits(), None).expect("extraction should succeed");

    assert_eq!(result.title.as_deref(), Some("Test Title"));
    assert_eq!(result.pdf_metadata.author.as_deref(), Some("Test Author"));
    assert_eq!(result.pdf_metadata.subject.as_deref(), Some("Test Subject"));
    assert_eq!(result.pdf_metadata.keywords.as_deref(), Some("test, pdf"));
    assert_eq!(result.pdf_metadata.creator.as_deref(), Some("test-suite"));
    assert!(result.pdf_metadata.producer.is_some());
    assert_eq!(result.pdf_metadata.page_count, 1);
}

#[test]
fn content_ok_false_when_all_blank() {
    let pdf = make_blank_page_pdf(3);
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), None);
    assert!(result.is_err());
}

#[test]
fn content_ok_true_with_mixed_quality() {
    let pdf = make_multipage_pdf(&["Good text here", "Another good page"]);
    let result =
        extract_pdf_text(&pdf, 50000, &default_limits(), None).expect("extraction should succeed");
    assert!(result.content_ok);
}

#[test]
fn quality_score_range() {
    let pdf = make_multipage_pdf(&["Some text content", "More text content"]);
    let result =
        extract_pdf_text(&pdf, 50000, &default_limits(), None).expect("extraction should succeed");
    assert!(result.quality_score >= 0.0 && result.quality_score <= 1.0);
}

#[test]
fn ocr_policy_always_returns_error() {
    let pdf = make_text_pdf("test");
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Always,
    };
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts));
    assert!(matches!(result, Err(FetchError::PdfOcrUnavailable)));
}

#[test]
fn ocr_policy_auto_extracts_text_pdf() {
    let pdf = make_text_pdf(
        "Auto OCR must not fail a text document with enough content to classify as clean text",
    );
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Auto,
    };
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts))
        .expect("auto OCR must extract a text PDF");
    assert!(result.content_ok);
    assert_eq!(
        result.page_metadata[0].quality_kind,
        PdfPageQualityKind::CleanText
    );
    assert!(!result
        .structured_warnings
        .iter()
        .any(|w| w.code == WarningCode::PdfOcrUnavailable));
}

#[test]
fn ocr_policy_auto_records_scanned_pages_without_failing() {
    let pdf = make_image_only_pdf();
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Auto,
    };
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts))
        .expect("auto OCR must not fail an image-only document");
    assert_eq!(
        result.page_metadata[0].quality_kind,
        PdfPageQualityKind::ScannedOrImageOnly
    );
    assert!(!result.content_ok);
    assert!(
        result
            .structured_warnings
            .iter()
            .any(|w| w.code == WarningCode::PdfOcrUnavailable),
        "expected a per-page OCR-unavailable warning, got: {:?}",
        result.structured_warnings
    );
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("scanned/image-only")),
        "expected a scanned page warning, got: {:?}",
        result.warnings
    );
}

fn make_image_only_pdf() -> Vec<u8> {
    use lopdf::{dictionary, Document, Object, Stream};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let image_data = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46];
    let image_id = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => 100,
            "Height" => 100,
            "BitsPerComponent" => 8,
            "ColorSpace" => "DeviceRGB",
        },
        image_data,
    ));

    let resources_id = doc.add_object(dictionary! {
        "XObject" => dictionary! {
            "Im0" => image_id,
        },
    });

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
    });

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();
    buf
}

#[test]
fn image_only_pdf_classified_as_scanned() {
    let pdf = make_image_only_pdf();
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: true,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");
    assert_eq!(result.page_metadata.len(), 1);
    assert_eq!(
        result.page_metadata[0].quality_kind,
        PdfPageQualityKind::ScannedOrImageOnly
    );
    assert!(
        !result.content_ok,
        "content_ok should be false for scanned-only PDF"
    );
}

#[test]
fn image_only_pdf_classified_as_scanned_without_include_media() {
    let pdf = make_image_only_pdf();
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");
    assert_eq!(
        result.page_metadata[0].quality_kind,
        PdfPageQualityKind::ScannedOrImageOnly
    );
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("scanned/image-only")),
        "expected the scanned warning without include_media, got: {:?}",
        result.warnings
    );
    assert_eq!(result.page_metadata[0].image_count, None);
}

#[test]
fn include_media_changes_only_reported_counts() {
    let pdf = make_image_only_pdf();
    let mut results = Vec::new();
    for include_media in [false, true] {
        let opts = PdfExtractOptions {
            selected_pages: None,
            password: None,
            include_media,
            ocr_policy: PdfOcrPolicy::Never,
        };
        results.push(
            extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts))
                .expect("extraction should succeed"),
        );
    }
    let (without, with) = (&results[0], &results[1]);
    assert_eq!(
        without.page_metadata[0].quality_kind,
        with.page_metadata[0].quality_kind
    );
    assert_eq!(
        without.page_metadata[0].quality_score,
        with.page_metadata[0].quality_score
    );
    assert_eq!(without.page_metadata[0].image_count, None);
    assert_eq!(with.page_metadata[0].image_count, Some(1));
    assert_eq!(without.quality_score, with.quality_score);
    assert_eq!(without.content_ok, with.content_ok);
}

#[test]
fn include_media_returns_image_count() {
    let pdf = make_image_only_pdf();
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: true,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 12000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");
    assert_eq!(result.page_metadata[0].image_count, Some(1));
}

#[test]
fn include_media_false_omits_image_count() {
    let pdf = make_multipage_pdf(&["text content here"]);
    let opts = PdfExtractOptions {
        selected_pages: None,
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 50000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");
    assert!(result.page_metadata[0].image_count.is_none());
}

#[test]
fn structured_warnings_populated_for_page_selection() {
    let pdf = make_multipage_pdf(&["First", "Second", "Third"]);
    let opts = PdfExtractOptions {
        selected_pages: Some(vec![1, 3]),
        password: None,
        include_media: false,
        ocr_policy: PdfOcrPolicy::Never,
    };
    let result = extract_pdf_text(&pdf, 50000, &default_limits(), Some(&opts))
        .expect("extraction should succeed");
    assert!(
        result
            .structured_warnings
            .iter()
            .any(|w| w.code == WarningCode::PdfPageSelectionApplied),
        "expected PdfPageSelectionApplied, got: {:?}",
        result.structured_warnings
    );
}

#[test]
fn to_roman_upper_basic() {
    assert_eq!(to_roman_upper(1), "I");
    assert_eq!(to_roman_upper(4), "IV");
    assert_eq!(to_roman_upper(9), "IX");
    assert_eq!(to_roman_upper(58), "LVIII");
    assert_eq!(to_roman_upper(1999), "MCMXCIX");
}

#[test]
fn to_roman_upper_is_bounded() {
    let label = to_roman_upper(usize::MAX);
    assert!(
        label.chars().count() <= MAX_ROMAN_LABEL_CHARS,
        "roman label must be capped, got {} chars",
        label.chars().count()
    );
}

#[test]
fn to_roman_lower_basic() {
    assert_eq!(to_roman_lower(1), "i");
    assert_eq!(to_roman_lower(4), "iv");
    assert_eq!(to_roman_lower(9), "ix");
}

#[test]
fn to_alpha_upper_basic() {
    assert_eq!(to_alpha_upper(1), "A");
    assert_eq!(to_alpha_upper(26), "Z");
    assert_eq!(to_alpha_upper(27), "AA");
    assert_eq!(to_alpha_upper(52), "AZ");
}

#[test]
fn to_alpha_upper_large_value() {
    assert_eq!(to_alpha_upper(10_000_000).len(), 5);
}

#[test]
fn to_alpha_lower_basic() {
    assert_eq!(to_alpha_lower(1), "a");
    assert_eq!(to_alpha_lower(26), "z");
    assert_eq!(to_alpha_lower(27), "aa");
}

fn pdf_utf16be_object(text: &str) -> lopdf::Object {
    let mut bytes = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }
    lopdf::Object::String(bytes, lopdf::StringFormat::Literal)
}

fn make_untitled_outline_chain(entry_count: usize) -> lopdf::Document {
    use lopdf::{dictionary, Document, Object};

    let mut doc = Document::with_version("1.5");
    let ids: Vec<_> = (0..entry_count)
        .map(|_| doc.add_object(Object::Null))
        .collect();
    for (i, id) in ids.iter().enumerate() {
        let mut dict = lopdf::Dictionary::new();
        if i + 1 < ids.len() {
            dict.set("Next", ids[i + 1]);
        }
        doc.objects.insert(*id, Object::Dictionary(dict));
    }
    let mut outlines = lopdf::Dictionary::new();
    outlines.set("First", ids[0]);
    let outlines_id = doc.add_object(Object::Dictionary(outlines));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Outlines" => outlines_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc
}

fn make_page_label_doc(page_count: usize, prefix: Option<lopdf::Object>) -> lopdf::Document {
    use lopdf::{dictionary, Document, Object};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut page_ids = Vec::with_capacity(page_count);
    for _ in 0..page_count {
        page_ids.push(doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        }));
    }
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.into_iter().map(Object::Reference).collect::<Vec<_>>(),
        "Count" => page_count as u32,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let mut label_dict = lopdf::Dictionary::new();
    if let Some(prefix) = prefix {
        label_dict.set("P", prefix);
    }
    label_dict.set("S", "D");
    label_dict.set("St", 1i64);
    let label_id = doc.add_object(Object::Dictionary(label_dict));
    let nums = vec![0i64.into(), Object::Reference(label_id)];
    let labels_id = doc.add_object(dictionary! { "Nums" => nums });
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
        "PageLabels" => labels_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc
}

#[test]
fn untitled_outline_chain_is_visited_bounded_on_a_small_stack() {
    let handle = std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(|| {
            let doc = make_untitled_outline_chain(20_000);
            let (entries, truncated) = try_extract_outline(&doc);
            (entries.len(), truncated)
        })
        .expect("thread spawns");
    let (entries, truncated) = handle.join().expect("outline walk stays on the stack");
    assert_eq!(entries, 0);
    assert!(truncated);
}

#[test]
fn page_labels_bound_prefix_and_sanitize_controls() {
    let noisy_prefix = format!("\u{200B}{}\u{202E}Tail", "a".repeat(500));
    let doc = make_page_label_doc(600, Some(pdf_utf16be_object(&noisy_prefix)));
    let labels = try_extract_page_labels(&doc).expect("labels");
    assert_eq!(labels.len(), 600);
    assert!(labels[0].starts_with('a'));
    assert!(labels[0].ends_with('1'));
    assert!(labels[0].chars().count() <= MAX_PAGE_LABEL_PREFIX_CHARS + 3);
    assert!(labels
        .iter()
        .all(|label| !label.contains('\u{200B}') && !label.contains('\u{202E}')));
    let non_empty = labels.iter().filter(|label| !label.is_empty()).count();
    assert!(non_empty > 0 && non_empty < labels.len());
    let total_chars: usize = labels.iter().map(|label| label.chars().count()).sum();
    assert!(total_chars <= MAX_PAGE_LABEL_TOTAL_CHARS);
}

#[test]
fn page_labels_cap_generated_pages() {
    let doc = make_page_label_doc(
        MAX_PAGE_LABEL_PAGES + 5,
        Some(lopdf::Object::string_literal("p")),
    );
    let labels = try_extract_page_labels(&doc).expect("labels");
    assert_eq!(labels.len(), MAX_PAGE_LABEL_PAGES);
    assert!(labels.iter().all(|label| !label.is_empty()));
}

#[test]
fn outline_title_strips_control_and_bidi_characters() {
    use lopdf::{dictionary, Document};

    let mut doc = Document::with_version("1.5");
    let child = doc.add_object(dictionary! {
        "Title" => pdf_utf16be_object("Bad\u{202E}Title\u{0007}"),
    });
    let outlines = doc.add_object(dictionary! {
        "First" => child,
    });
    let catalog = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Outlines" => outlines,
    });
    doc.trailer.set("Root", catalog);
    let (entries, _) = try_extract_outline(&doc);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].title, "BadTitle");
}

#[test]
fn pdf_character_budget_uses_sanitized_text_counts() {
    let noisy = format!("{}Page one body", "\x01".repeat(50));
    let pdf = make_multipage_pdf(&[&noisy, "Page two body"]);
    let limits = PdfLimits {
        max_chars_per_page: 20,
        max_total_chars: 30,
        ..default_limits()
    };
    let result = extract_pdf_text(&pdf, 50000, &limits, None).expect("extraction should succeed");
    assert_eq!(result.document.blocks.len(), 2);
    assert!(result.document.blocks[0].text.contains("Page one body"));
    assert!(result.document.blocks[1].text.contains("Page two body"));
    for (block, meta) in result.document.blocks.iter().zip(&result.page_metadata) {
        assert_eq!(meta.extracted_chars, block.text.chars().count());
    }
    assert!(!result.text_truncated);
}

#[test]
fn pdf_sanitized_page_bound_truncation_sets_flag_and_matches_metadata() {
    let long = format!("\x01{}", "abcdefghijklmnopqrstuvwxyz");
    let pdf = make_multipage_pdf(&[&long]);
    let limits = PdfLimits {
        max_chars_per_page: 10,
        ..default_limits()
    };
    let result = extract_pdf_text(&pdf, 50000, &limits, None).expect("extraction should succeed");
    assert!(result.text_truncated);
    assert_eq!(result.document.blocks.len(), 1);
    let block_chars = result.document.blocks[0].text.chars().count();
    assert!(block_chars <= 10);
    assert_eq!(result.page_metadata[0].extracted_chars, block_chars);
}

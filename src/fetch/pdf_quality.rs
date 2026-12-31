//! PDF page-quality classification treats image-only pages as scanned even when media metadata is omitted.

use crate::core::document::PdfPageQualityKind;

const CID_TOKEN_THRESHOLD: f32 = 0.05;
const SPARSE_TEXT_THRESHOLD: usize = 50;

const QUALITY_CLEAN: f32 = 1.0;
const QUALITY_SPARSE: f32 = 0.5;
const QUALITY_CID: f32 = 0.25;
const QUALITY_SCANNED: f32 = 0.1;
const QUALITY_BLANK: f32 = 0.0;

pub(crate) fn classify_page_quality(text: &str, has_images: bool) -> (PdfPageQualityKind, f32) {
    let trimmed = text.trim();

    if trimmed.is_empty() {
        if has_images {
            return (PdfPageQualityKind::ScannedOrImageOnly, QUALITY_SCANNED);
        }
        return (PdfPageQualityKind::Blank, QUALITY_BLANK);
    }

    let char_count = trimmed.chars().count();
    let cid_count = count_cid_tokens(trimmed);
    let cid_ratio = if char_count > 0 {
        cid_count as f32 / char_count as f32
    } else {
        0.0
    };

    if cid_ratio > CID_TOKEN_THRESHOLD {
        return (PdfPageQualityKind::CidCorrupt, QUALITY_CID);
    }

    let printable_count = trimmed
        .chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .count();
    let printable_ratio = if char_count > 0 {
        printable_count as f32 / char_count as f32
    } else {
        0.0
    };

    if char_count < SPARSE_TEXT_THRESHOLD && has_images {
        return (PdfPageQualityKind::ScannedOrImageOnly, QUALITY_SCANNED);
    }

    if char_count < SPARSE_TEXT_THRESHOLD {
        return (PdfPageQualityKind::SparseText, QUALITY_SPARSE);
    }

    if printable_ratio < 0.7 {
        return (PdfPageQualityKind::SparseText, QUALITY_SPARSE);
    }

    (PdfPageQualityKind::CleanText, QUALITY_CLEAN)
}

pub(crate) fn count_cid_tokens(text: &str) -> usize {
    let mut count = 0;
    for part in text.split("(cid:") {
        if part.starts_with(|c: char| c.is_ascii_digit()) {
            if let Some(end) = part.find(')') {
                let digits = &part[..end];
                if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn object_dictionary<'a>(
    doc: &'a lopdf::Document,
    object: &'a lopdf::Object,
) -> Option<&'a lopdf::Dictionary> {
    match object {
        lopdf::Object::Dictionary(dict) => Some(dict),
        lopdf::Object::Stream(stream) => Some(&stream.dict),
        lopdf::Object::Reference(id) => match doc.get_object(*id).ok()? {
            lopdf::Object::Dictionary(dict) => Some(dict),
            lopdf::Object::Stream(stream) => Some(&stream.dict),
            _ => None,
        },
        _ => None,
    }
}

fn page_resources<'a>(
    doc: &'a lopdf::Document,
    page_id: lopdf::ObjectId,
) -> Option<&'a lopdf::Dictionary> {
    let mut current = Some(page_id);
    let mut visited: Vec<lopdf::ObjectId> = Vec::new();
    while let Some(id) = current {
        if visited.contains(&id) {
            return None;
        }
        visited.push(id);
        let dict = object_dictionary(doc, doc.get_object(id).ok()?)?;
        if let Ok(resources) = dict.get(b"Resources") {
            return object_dictionary(doc, resources);
        }
        current = match dict.get(b"Parent") {
            Ok(lopdf::Object::Reference(parent)) => Some(*parent),
            _ => None,
        };
    }
    None
}

pub(crate) fn count_page_images(doc: &lopdf::Document, page_num: u32) -> usize {
    let page_ids = doc.get_pages();
    let page_id = match page_ids.get(&page_num) {
        Some(&id) => id,
        None => return 0,
    };
    let resources = match page_resources(doc, page_id) {
        Some(dict) => dict,
        None => return 0,
    };
    let xobject_obj = match resources.get(b"XObject") {
        Ok(object) => object,
        Err(_) => return 0,
    };
    let xobjects = match object_dictionary(doc, xobject_obj) {
        Some(dict) => dict,
        None => return 0,
    };
    xobjects
        .iter()
        .filter(|(_, object)| {
            object_dictionary(doc, object)
                .and_then(|dict| dict.get(b"Subtype").ok())
                .is_some_and(
                    |subtype| matches!(subtype, lopdf::Object::Name(name) if name == b"Image"),
                )
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cid_token_counting() {
        assert_eq!(count_cid_tokens("hello world"), 0);
        assert_eq!(count_cid_tokens("(cid:123) text"), 1);
        assert_eq!(count_cid_tokens("(cid:1)(cid:2)(cid:3)"), 3);
        assert_eq!(count_cid_tokens("no cid tokens here"), 0);
    }

    #[test]
    fn classify_clean_text() {
        let text = "word ".repeat(20);
        let (kind, score) = classify_page_quality(&text, false);
        assert_eq!(kind, PdfPageQualityKind::CleanText);
        assert_eq!(score, QUALITY_CLEAN);
    }

    #[test]
    fn classify_blank_page() {
        let (kind, score) = classify_page_quality("", false);
        assert_eq!(kind, PdfPageQualityKind::Blank);
        assert_eq!(score, QUALITY_BLANK);
    }

    #[test]
    fn classify_scanned_page() {
        let (kind, score) = classify_page_quality("", true);
        assert_eq!(kind, PdfPageQualityKind::ScannedOrImageOnly);
        assert_eq!(score, QUALITY_SCANNED);
    }

    #[test]
    fn classify_sparse_text() {
        let (kind, _) = classify_page_quality("ab", false);
        assert_eq!(kind, PdfPageQualityKind::SparseText);
    }

    #[test]
    fn classify_cid_corrupt() {
        let text = "(cid:123)(cid:456)(cid:789)(cid:1)(cid:2)(cid:3)(cid:4)(cid:5)(cid:6)(cid:7) more text here for padding and length";
        let (kind, score) = classify_page_quality(text, false);
        assert_eq!(kind, PdfPageQualityKind::CidCorrupt);
        assert_eq!(score, QUALITY_CID);
    }

    fn document_with_xobjects(inherited: bool, include_form: bool) -> lopdf::Document {
        use lopdf::{Dictionary, Document, Object, Stream};

        let mut doc = Document::with_version("1.5");
        let mut image_dict = Dictionary::new();
        image_dict.set("Type", Object::Name(b"XObject".to_vec()));
        image_dict.set("Subtype", Object::Name(b"Image".to_vec()));
        image_dict.set("Width", Object::Integer(1));
        image_dict.set("Height", Object::Integer(1));
        let image_id = doc.add_object(Object::Stream(Stream::new(image_dict, vec![0])));

        let mut xobjects = Dictionary::new();
        xobjects.set("Im1", Object::Reference(image_id));
        if include_form {
            let mut form_dict = Dictionary::new();
            form_dict.set("Type", Object::Name(b"XObject".to_vec()));
            form_dict.set("Subtype", Object::Name(b"Form".to_vec()));
            let form_id = doc.add_object(Object::Stream(Stream::new(form_dict, Vec::new())));
            xobjects.set("Fm1", Object::Reference(form_id));
        }
        let mut resources = Dictionary::new();
        resources.set("XObject", Object::Dictionary(xobjects));
        let resources_id = doc.add_object(resources);

        let pages_id = doc.new_object_id();
        let mut page = Dictionary::new();
        page.set("Type", Object::Name(b"Page".to_vec()));
        page.set("Parent", Object::Reference(pages_id));
        if !inherited {
            page.set("Resources", Object::Reference(resources_id));
        }
        let page_id = doc.add_object(Object::Dictionary(page));

        let mut pages = Dictionary::new();
        pages.set("Type", Object::Name(b"Pages".to_vec()));
        pages.set("Kids", Object::Array(vec![Object::Reference(page_id)]));
        pages.set("Count", Object::Integer(1));
        if inherited {
            pages.set("Resources", Object::Reference(resources_id));
        }
        doc.set_object(pages_id, pages);

        let mut catalog = Dictionary::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Reference(pages_id));
        let catalog_id = doc.add_object(Object::Dictionary(catalog));
        doc.trailer.set("Root", Object::Reference(catalog_id));
        doc
    }

    #[test]
    fn page_images_use_inherited_resources_and_skip_non_image_xobjects() {
        let direct = document_with_xobjects(false, true);
        assert_eq!(count_page_images(&direct, 1), 1);
        let inherited = document_with_xobjects(true, true);
        assert_eq!(count_page_images(&inherited, 1), 1);
    }
}

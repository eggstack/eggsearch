use crate::core::document::{
    build_document_chunks, DocumentChunk, DocumentOutlineEntry, DocumentPart, RenderedBlock,
};
use crate::core::sanitize::{bound_text, strip_control_chars};
use crate::fetch::render;

pub(crate) fn project_document_text(
    blocks: &[RenderedBlock],
    window_chars: usize,
    markdown: bool,
) -> (String, bool) {
    if blocks.is_empty() {
        return (String::new(), false);
    }
    let mut windowed = blocks.to_vec();
    let block_cut = render::blocks::truncate_blocks_at_budget(&mut windowed, window_chars);
    let rendered = if markdown {
        render::markdown::render_blocks_markdown(&windowed)
    } else {
        render::text::render_blocks_text(&windowed)
    };
    let (bounded, text_cut) = bound_text(&rendered, window_chars);
    (bounded, block_cut || text_cut)
}

pub(crate) struct ProjectedHtmlDocument {
    pub blocks: Vec<RenderedBlock>,
    pub outline: Vec<DocumentOutlineEntry>,
    pub chunks: Vec<DocumentChunk>,
    pub text: String,
    pub text_chars: usize,
    pub text_truncated: bool,
    pub block_truncated: bool,
    pub document_truncated: bool,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn project_html_document(
    blocks: Vec<RenderedBlock>,
    outline: Vec<DocumentOutlineEntry>,
    rendered_text_truncated: bool,
    rendered_block_truncated: bool,
    title_for_outline: Option<&str>,
    window_chars: usize,
    markdown: bool,
    doc_id: &str,
    document_chars: usize,
) -> ProjectedHtmlDocument {
    let mut blocks = blocks;
    for block in &mut blocks {
        let (stripped, _) = strip_control_chars(&block.text);
        let (bounded, _) = bound_text(&stripped, document_chars);
        block.text = bounded;
    }
    let mut outline = outline;
    for entry in &mut outline {
        let (stripped, _) = strip_control_chars(&entry.title);
        let (bounded, _) = bound_text(&stripped, 500);
        entry.title = bounded;
    }
    if outline.is_empty() {
        if let Some(title_text) = title_for_outline {
            let (stripped_title, _) = strip_control_chars(title_text);
            let (bounded_title, _) = bound_text(&stripped_title, 200);
            if !bounded_title.is_empty() {
                outline.push(DocumentOutlineEntry {
                    level: 1,
                    title: bounded_title,
                    anchor: None,
                    block_index: if blocks.is_empty() { None } else { Some(0) },
                    page: None,
                });
            }
        }
    }
    let chunks = build_document_chunks(doc_id, &outline, &blocks, document_chars);
    let (projected, projected_truncated) = project_document_text(&blocks, window_chars, markdown);
    let text_chars = projected.chars().count();
    ProjectedHtmlDocument {
        blocks,
        outline,
        chunks,
        text: projected,
        text_chars,
        text_truncated: projected_truncated,
        block_truncated: rendered_block_truncated,
        document_truncated: rendered_text_truncated,
    }
}

pub(crate) fn project_parts_text(parts: &[DocumentPart], window_chars: usize) -> (String, bool) {
    if parts.is_empty() {
        return (String::new(), false);
    }
    let joined = parts
        .iter()
        .map(|part| part.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    bound_text(&joined, window_chars)
}

#[cfg(test)]
mod tests {
    use super::{project_document_text, project_parts_text};
    use crate::core::document::{BlockKind, DocumentPart, DocumentPartKind, RenderedBlock};

    fn part(text: &str) -> DocumentPart {
        DocumentPart {
            index: 1,
            kind: DocumentPartKind::Section,
            title: None,
            text: text.to_string(),
            chars: text.chars().count(),
            truncated: false,
        }
    }

    fn block(text: &str, kind: BlockKind) -> RenderedBlock {
        RenderedBlock {
            kind,
            text: text.to_string(),
            level: None,
            anchor: None,
            language: None,
            line_start: None,
            line_end: None,
            page: None,
        }
    }

    #[test]
    fn a_fitting_document_is_returned_whole() {
        let blocks = vec![
            block("alpha", BlockKind::Paragraph),
            block("beta", BlockKind::Paragraph),
        ];
        let (text, cut) = project_document_text(&blocks, 100, false);
        assert_eq!(text, "alpha\n\nbeta");
        assert!(!cut);
    }

    #[test]
    fn a_window_that_cuts_a_block_truncates_at_the_block_boundary() {
        let blocks = vec![
            block(&"a".repeat(60), BlockKind::Paragraph),
            block(&"b".repeat(60), BlockKind::Paragraph),
        ];
        let (text, cut) = project_document_text(&blocks, 80, false);
        assert_eq!(text, "a".repeat(60));
        assert!(cut);
    }

    #[test]
    fn an_empty_block_list_projects_to_empty_text() {
        let (text, cut) = project_document_text(&[], 10, false);
        assert!(text.is_empty());
        assert!(!cut);
    }

    #[test]
    fn container_parts_project_with_a_blank_line_between_parts() {
        let parts = vec![part("name,qty\nwidget,2"), part("gadget,5")];
        let (text, cut) = project_parts_text(&parts, 200);
        assert_eq!(text, "name,qty\nwidget,2\n\ngadget,5");
        assert!(!cut);
    }

    #[test]
    fn a_window_that_cuts_a_container_document_reports_truncation() {
        let parts = vec![part(&"a".repeat(60)), part(&"b".repeat(60))];
        let (text, cut) = project_parts_text(&parts, 80);
        assert_eq!(text, format!("{}\n\n{}…", "a".repeat(60), "b".repeat(17)));
        assert!(cut);
    }

    #[test]
    fn an_empty_part_list_projects_to_empty_text() {
        let (text, cut) = project_parts_text(&[], 10);
        assert!(text.is_empty());
        assert!(!cut);
    }

    #[test]
    fn the_projection_does_not_mutate_its_input() {
        let blocks = vec![
            block(&"a".repeat(60), BlockKind::Paragraph),
            block(&"b".repeat(60), BlockKind::Paragraph),
        ];
        let before = blocks.len();
        let _ = project_document_text(&blocks, 10, false);
        assert_eq!(blocks.len(), before);
        assert_eq!(blocks[1].text, "b".repeat(60));
    }
}

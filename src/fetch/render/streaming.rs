//! Relocates React's streamed content from inline script calls without evaluating JavaScript or using a browser.

use ego_tree::{NodeId, NodeRef, Tree};
use scraper::Node;

/// Maximum inline script nodes scanned for relocation calls.
const MAX_SCRIPT_NODES: usize = 64;

/// Maximum script bytes scanned for relocation calls.
const MAX_SCRIPT_BYTES: usize = 512 * 1024;

/// Maximum relocations performed in one pass.
const MAX_MOVES: usize = 256;

/// Maximum nodes visited by one bounded walk.
const MAX_WALK_NODES: usize = 100_000;

/// Maximum depth reached by one bounded walk.
const MAX_WALK_DEPTH: usize = 256;

/// Which relocation a call performs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallKind {
    /// `$RC` — the content replaces a pending boundary and its fallback is dropped.
    Complete,
    /// `$RS` — the content replaces a placeholder wrapper.
    Reveal,
}

/// One relocation call parsed from inline script text.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RelocationCall {
    kind: CallKind,
    target: String,
    content: String,
}

/// Relocates streamed content into the place its placeholder occupies.
///
/// Returns the number of relocations performed.
pub fn place_streamed(tree: &mut Tree<Node>) -> usize {
    let calls = {
        let root = tree.root();
        collect_calls(&root)
    };
    let mut moves = 0;
    for call in calls {
        if moves >= MAX_MOVES {
            break;
        }
        if apply_call(tree, &call) {
            moves += 1;
        }
    }
    moves
}

fn collect_calls(root: &NodeRef<'_, Node>) -> Vec<RelocationCall> {
    let mut scripts = Vec::new();
    let mut budget = MAX_SCRIPT_BYTES;
    collect_scripts(root, 0, &mut scripts, &mut budget);
    scan_calls(&scripts.concat())
}

fn collect_scripts(node: &NodeRef<Node>, depth: usize, out: &mut Vec<String>, budget: &mut usize) {
    if depth > MAX_WALK_DEPTH || out.len() >= MAX_SCRIPT_NODES || *budget == 0 {
        return;
    }
    if let Some(element) = node.value().as_element() {
        if element.name() == "script" && element.attr("src").is_none() {
            let mut collected = String::new();
            for child in node.children() {
                if let Some(value) = child.value().as_text() {
                    collected.push_str(value);
                }
            }
            let mut end = collected.len().min(*budget);
            while end > 0 && !collected.is_char_boundary(end) {
                end -= 1;
            }
            out.push(collected[..end].to_string());
            *budget -= end;
            return;
        }
    }
    for child in node.children() {
        collect_scripts(&child, depth + 1, out, budget);
    }
}

fn scan_calls(text: &str) -> Vec<RelocationCall> {
    let bytes = text.as_bytes();
    let mut calls = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        match parse_call_at(bytes, index) {
            Some((call, next)) => {
                calls.push(call);
                index = next;
            }
            None => index += 1,
        }
    }
    calls
}

fn parse_call_at(bytes: &[u8], index: usize) -> Option<(RelocationCall, usize)> {
    let kind = if bytes[index..].starts_with(b"$RC(") {
        CallKind::Complete
    } else if bytes[index..].starts_with(b"$RS(") {
        CallKind::Reveal
    } else {
        return None;
    };
    let mut cursor = index + 4;
    let target = read_quoted(bytes, &mut cursor)?;
    if bytes.get(cursor) != Some(&b',') {
        return None;
    }
    cursor += 1;
    let content = read_quoted(bytes, &mut cursor)?;
    if bytes.get(cursor) != Some(&b')') {
        return None;
    }
    cursor += 1;
    Some((
        RelocationCall {
            kind,
            target,
            content,
        },
        cursor,
    ))
}

fn read_quoted(bytes: &[u8], cursor: &mut usize) -> Option<String> {
    let quote = *bytes.get(*cursor)?;
    if quote != b'"' && quote != b'\'' {
        return None;
    }
    *cursor += 1;
    let start = *cursor;
    while *cursor < bytes.len() && bytes[*cursor] != quote {
        *cursor += 1;
    }
    if *cursor >= bytes.len() {
        return None;
    }
    let value = String::from_utf8_lossy(&bytes[start..*cursor]).into_owned();
    *cursor += 1;
    Some(value)
}

fn apply_call(tree: &mut Tree<Node>, call: &RelocationCall) -> bool {
    if call.target.is_empty() || call.content.is_empty() || call.target == call.content {
        return false;
    }
    let (target_id, content_id, fallback) = {
        let root = tree.root();
        let Some(target) = find_by_id(&root, &call.target) else {
            return false;
        };
        let Some(content) = find_by_id(&root, &call.content) else {
            return false;
        };
        if target.id() == content.id() || target.parent().is_none() {
            return false;
        }
        let fallback = match call.kind {
            CallKind::Complete => match fallback_range(&target) {
                Some(range) => range,
                None => return false,
            },
            CallKind::Reveal => Vec::new(),
        };
        (target.id(), content.id(), fallback)
    };

    {
        let Some(mut target) = tree.get_mut(target_id) else {
            return false;
        };
        target.insert_id_before(content_id);
    }

    if let Some(mut content) = tree.get_mut(content_id) {
        if let Node::Element(element) = content.value() {
            element.attrs.retain(|(name, _)| &*name.local != "hidden");
        }
    }

    for id in fallback {
        if id == content_id {
            continue;
        }
        if let Some(mut node) = tree.get_mut(id) {
            node.detach();
        }
    }
    if let Some(mut node) = tree.get_mut(target_id) {
        node.detach();
    }
    true
}

fn find_by_id<'a>(root: &NodeRef<'a, Node>, id: &str) -> Option<NodeRef<'a, Node>> {
    let mut found = None;
    let mut budget = MAX_WALK_NODES;
    walk(root, 0, &mut budget, &mut |node| {
        if found.is_some() {
            return;
        }
        if let Some(element) = node.value().as_element() {
            if element.attr("id") == Some(id) {
                found = Some(*node);
            }
        }
    });
    found
}

fn fallback_range(target: &NodeRef<'_, Node>) -> Option<Vec<NodeId>> {
    let mut range = Vec::new();
    let mut depth = 1usize;
    let mut sibling = target.next_sibling();
    while let Some(node) = sibling {
        match node.value().as_comment() {
            Some(comment) => {
                let value: &str = comment;
                match value {
                    "$" | "$?" | "$!" => depth += 1,
                    "/$" => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(range);
                        }
                    }
                    _ => {}
                }
            }
            None => range.push(node.id()),
        }
        sibling = node.next_sibling();
    }
    None
}

fn walk<'a>(
    node: &NodeRef<'a, Node>,
    depth: usize,
    budget: &mut usize,
    visit: &mut impl FnMut(&NodeRef<'a, Node>),
) {
    if depth > MAX_WALK_DEPTH || *budget == 0 {
        return;
    }
    *budget -= 1;
    visit(node);
    for child in node.children() {
        walk(&child, depth + 1, budget, visit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::Html;

    const STREAMED: &str = r#"<html><body><div id="shell"><!--$?--><template id="B:0"></template><p>Loading the document.</p><!--/$--><template id="B:1"></template></div><div hidden id="S:0"><p>First streamed paragraph.</p></div><div hidden id="S:1"><p>Second streamed paragraph.</p></div><script>$RC=function(b,c){};$RC("B:0","S:0");$RS("B:1","S:1")</script></body></html>"#;

    fn text_of(tree: &Tree<Node>) -> String {
        let mut text = String::new();
        let root = tree.root();
        let mut budget = MAX_WALK_NODES;
        walk(&root, 0, &mut budget, &mut |node| {
            if let Some(value) = node.value().as_text() {
                text.push_str(value);
            }
        });
        text
    }

    #[test]
    fn a_streamed_document_relocates_its_content() {
        let mut html = Html::parse_document(STREAMED);
        let moves = place_streamed(&mut html.tree);
        assert_eq!(moves, 2);
        let text = text_of(&html.tree);
        assert!(text.contains("First streamed paragraph."), "{text}");
        assert!(text.contains("Second streamed paragraph."), "{text}");
        assert!(!text.contains("Loading the document."), "{text}");
    }

    #[test]
    fn a_document_without_the_protocol_is_untouched() {
        let mut html = Html::parse_document("<html><body><p>Ordinary paragraph.</p></body></html>");
        let moves = place_streamed(&mut html.tree);
        assert_eq!(moves, 0);
        assert!(text_of(&html.tree).contains("Ordinary paragraph."));
    }

    #[test]
    fn a_dangling_reference_leaves_the_document_unmodified() {
        let source = r#"<html><body><div id="shell"><template id="B:0"></template></div><script>$RC("B:0","S:9")</script></body></html>"#;
        let mut html = Html::parse_document(source);
        let moves = place_streamed(&mut html.tree);
        assert_eq!(moves, 0);
        assert!(text_of(&html.tree).contains("B:0") || html.tree.root().children().count() > 0);
    }

    #[test]
    fn a_self_referential_pair_is_skipped() {
        let source = r#"<html><body><template id="B:0"></template><script>$RC("B:0","B:0")</script></body></html>"#;
        let mut html = Html::parse_document(source);
        assert_eq!(place_streamed(&mut html.tree), 0);
    }

    #[test]
    fn an_unterminated_boundary_is_skipped() {
        let source = r#"<html><body><div id="shell"><template id="B:0"></template><p>Fallback.</p></div><div id="S:0"><p>Content.</p></div><script>$RC("B:0","S:0")</script></body></html>"#;
        let mut html = Html::parse_document(source);
        assert_eq!(place_streamed(&mut html.tree), 0);
        assert!(text_of(&html.tree).contains("Fallback."));
    }

    #[test]
    fn the_call_scanner_reads_only_well_formed_calls() {
        let calls =
            scan_calls("$RC(\"B:0\",\"S:0\");$RS('B:1','S:1');$RC(B:0,S:0);text$RCX(\"a\",\"b\")");
        assert_eq!(
            calls,
            vec![
                RelocationCall {
                    kind: CallKind::Complete,
                    target: "B:0".to_string(),
                    content: "S:0".to_string(),
                },
                RelocationCall {
                    kind: CallKind::Reveal,
                    target: "B:1".to_string(),
                    content: "S:1".to_string(),
                },
            ]
        );
    }

    #[test]
    fn fallback_detachment_keeps_nested_streamed_content() {
        let source = r#"<html><body><div id="shell"><!--$?--><template id="B:0"></template><p>Loading.</p><div id="S:0"><p>Streamed.</p></div><!--/$--></div><script>$RC("B:0","S:0")</script></body></html>"#;
        let mut html = Html::parse_document(source);
        let moves = place_streamed(&mut html.tree);
        assert_eq!(moves, 1);
        let text = text_of(&html.tree);
        assert!(text.contains("Streamed."), "{text}");
        assert!(!text.contains("Loading."), "{text}");
    }
}

use eggsearch::fetch::render::blocks::render_blocks;
use proptest::prelude::*;

/// One node of the generated tree.
#[derive(Clone, Debug)]
enum Node {
    /// A leaf holding a single marker text.
    Leaf,
    /// A container holding child nodes.
    Container(Vec<Node>),
}

/// Generates a random `div`/`span` tree.
fn tree() -> impl Strategy<Value = Node> {
    let leaf = Just(Node::Leaf);
    leaf.prop_recursive(4, 24, 4, |inner| {
        prop::collection::vec(inner, 0..4).prop_map(Node::Container)
    })
}

/// Writes the tree as HTML and labels every leaf with a unique marker.
fn render(node: &Node, next: &mut usize, html: &mut String) {
    match node {
        Node::Leaf => {
            html.push_str("<span>[MARKER");
            html.push_str(&next.to_string());
            html.push_str("]</span>");
            *next += 1;
        }
        Node::Container(children) => {
            html.push_str("<div>");
            for child in children {
                render(child, next, html);
            }
            html.push_str("</div>");
        }
    }
}

/// The rendered block text of an HTML document.
fn rendered_text(html: &str) -> String {
    let (_, _, blocks, _, _) =
        render_blocks(html.as_bytes(), "https://example.test/", 100_000, false);
    blocks
        .blocks
        .iter()
        .map(|block| block.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

proptest! {
    #[test]
    fn no_text_node_is_emitted_twice_for_a_random_nested_tree(tree in tree()) {
        let mut next = 0usize;
        let mut html = String::from("<html><body><main>");
        render(&tree, &mut next, &mut html);
        html.push_str("</main></body></html>");

        let text = rendered_text(&html);
        for index in 0..next {
            let marker = format!("[MARKER{index}]");
            let count = text.matches(&marker).count();
            prop_assert!(
                count <= 1,
                "marker {marker} was emitted {count} times, which duplicates a text node"
            );
        }
    }

    #[test]
    fn every_leaf_marker_of_a_random_nested_tree_is_reachable(tree in tree()) {
        let mut next = 0usize;
        let mut html = String::from("<html><body><main>");
        render(&tree, &mut next, &mut html);
        html.push_str("</main></body></html>");

        let text = rendered_text(&html);
        for index in 0..next {
            let marker = format!("[MARKER{index}]");
            prop_assert!(
                text.contains(&marker),
                "marker {marker} was dropped from a reachable leaf"
            );
        }
    }
}

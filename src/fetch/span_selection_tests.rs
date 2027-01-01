use super::*;

fn lines(s: &str) -> Vec<String> {
    s.lines().map(String::from).collect()
}

#[test]
fn markdown_heading_section() {
    let input = lines(
        "# Title\n\
             Some intro.\n\
             \n\
             ## Section A\n\
             Content A.\n\
             More content.\n\
             \n\
             ## Section B\n\
             Content B.",
    );
    let span = select_span(
        &input,
        Some("markdown"),
        None,
        None,
        None,
        Some(4), // "## Section A"
        Some(4),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 4);
    assert_eq!(span.line_end, 7); // before "## Section B"
    assert_eq!(
        span.selection_kind,
        SpanSelectionKind::ExpandedExplicitRange
    );
}

#[test]
fn markdown_heading_to_eof() {
    let input = lines(
        "# Title\n\
             \n\
             ## Last Section\n\
             Content here.\n\
             More content.",
    );
    let span = select_span(
        &input,
        Some("markdown"),
        None,
        None,
        None,
        Some(3),
        Some(3),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 3);
    assert_eq!(span.line_end, 5);
}

#[test]
fn markdown_nested_heading_level() {
    let input = lines(
        "# Top\n\
             content\n\
             ## Sub A\n\
             sub content\n\
             ## Sub B\n\
             more content\n\
             # Top Two\n\
             other",
    );
    let span = select_span(
        &input,
        Some("markdown"),
        None,
        None,
        None,
        Some(3),
        Some(3),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 3);
    assert_eq!(span.line_end, 4);
}

#[test]
fn markdown_body_line_expands_to_enclosing_heading() {
    let input = lines(
            "# Title\nSome intro.\n\n## Section A\nContent A.\nMore content.\n\n## Section B\nContent B.",
        );
    let span = select_span(
        &input,
        Some("markdown"),
        None,
        None,
        None,
        Some(5),
        Some(5),
        true,
        None,
    );
    assert_eq!(
        span.map(|span| (span.line_start, span.line_end)),
        Some((4, 7))
    );
}

#[test]
fn markdown_heading_inside_fence_is_ignored() {
    let input = lines("# Title\n```\n# Not a heading\n```\nBody text.");
    let heading_span = select_span(
        &input,
        Some("markdown"),
        None,
        None,
        None,
        Some(1),
        Some(1),
        true,
        None,
    );
    assert_eq!(
        heading_span.map(|span| (span.line_start, span.line_end)),
        Some((1, 5))
    );

    let body_span = select_span(
        &input,
        Some("markdown"),
        None,
        None,
        None,
        Some(5),
        Some(5),
        true,
        None,
    );
    assert_eq!(
        body_span.map(|span| (span.line_start, span.line_end)),
        Some((1, 5))
    );
}

#[test]
fn match_text_fallback() {
    let input = lines(
        "line one\n\
             line two\n\
             the answer is 42 here\n\
             line four",
    );
    let span = select_span(
        &input,
        Some("rust"),
        None,
        None,
        Some("answer is 42"),
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 4);
    assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
    assert_eq!(span.confidence, SpanConfidence::Strong);
    assert!(span.expanded);
}

#[test]
fn match_text_case_insensitive() {
    let input = lines("Hello World\nfoo bar");
    let span = select_span(
        &input,
        None,
        None,
        None,
        Some("hello world"),
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 2);
    assert!(span.expanded);
}

#[test]
fn max_block_lines_truncation() {
    let input = lines(
        "fn big() {\n\
             \x20   let a = 1;\n\
             \x20   let b = 2;\n\
             \x20   let c = 3;\n\
             \x20   let d = 4;\n\
             \x20   let e = 5;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("big"),
        None,
        None,
        None,
        None,
        true,
        Some(3),
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3); // 1 + 3 - 1 = 3
    assert!(span.truncated_by_max_block_lines);
    assert!(span.reasons.iter().any(|r| r.contains("truncated")));
}

#[test]
fn max_block_lines_no_truncation_when_within_limit() {
    let input = lines(
        "fn small() {\n\
             \x20   let x = 1;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("small"),
        None,
        None,
        None,
        None,
        true,
        Some(10),
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
    assert!(!span.truncated_by_max_block_lines);
}

#[test]
fn whole_file_respects_max_block_lines() {
    let input = lines("a\nb\nc\nd\ne");
    let span = select_span(&input, None, None, None, None, None, None, true, Some(3)).unwrap();
    assert_eq!(span.selection_kind, SpanSelectionKind::WholeFileBounded);
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
    assert!(span.truncated_by_max_block_lines);
}

#[test]
fn explicit_range_no_expansion() {
    let input = lines(
        "fn foo() {\n\
             \x20   let a = 1;\n\
             \x20   let b = 2;\n\
             \x20   let c = 3;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        None,
        None,
        None,
        Some(2),
        Some(3),
        false,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 2);
    assert_eq!(span.line_end, 3);
    assert_eq!(span.selection_kind, SpanSelectionKind::ExplicitRange);
    assert!(!span.expanded);
    assert_eq!(span.confidence, SpanConfidence::Exact);
}

#[test]
fn explicit_range_with_expansion() {
    let input = lines(
        "fn foo() {\n\
             \x20   let a = 1;\n\
             \x20   let b = 2;\n\
             \x20   let c = 3;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        None,
        None,
        None,
        Some(2),
        Some(3),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 5);
    assert_eq!(
        span.selection_kind,
        SpanSelectionKind::ExpandedExplicitRange
    );
    assert!(span.expanded);
}

#[test]
fn explicit_python_range_expands_to_enclosing_block() {
    let input = lines(
        "class Outer:\n\
             \x20   def method(self):\n\
             \x20       if True:\n\
             \x20           x = 1\n\
             \x20           y = 2\n\
             \x20   def other(self):\n\
             \x20       pass",
    );
    let span = select_span(
        &input,
        Some("python"),
        None,
        None,
        None,
        Some(4),
        Some(5),
        true,
        None,
    )
    .unwrap();
    assert_eq!(
        span.selection_kind,
        SpanSelectionKind::ExpandedExplicitRange
    );
    assert_eq!(span.line_start, 2);
    assert_eq!(span.line_end, 5);

    let preserved = select_span(
        &input,
        Some("python"),
        None,
        None,
        None,
        Some(1),
        Some(4),
        true,
        None,
    )
    .unwrap();
    assert!(preserved.line_start <= 1);
    assert_eq!(preserved.line_start, 1);
    assert_eq!(preserved.line_end, 5);
}

#[test]
fn explicit_range_clamped_to_file_bounds() {
    let input = lines("a\nb\nc");
    let span = select_span(
        &input,
        None,
        None,
        None,
        None,
        Some(0),
        Some(99),
        false,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn missing_symbol_returns_whole_file() {
    let input = lines(
        "fn foo() {\n\
             \x20   let x = 1;\n\
             }",
    );
    let result = select_span(
        &input,
        Some("rust"),
        Some("nonexistent"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(result.is_none());
}

#[test]
fn missing_match_text_returns_whole_file() {
    let input = lines("hello\nworld");
    let result = select_span(
        &input,
        None,
        None,
        None,
        Some("zzz not found"),
        None,
        None,
        true,
        None,
    );
    assert!(result.is_none());
}

#[test]
fn no_inputs_returns_whole_file() {
    let input = lines("line 1\nline 2\nline 3");
    let span = select_span(&input, None, None, None, None, None, None, true, None).unwrap();
    assert_eq!(span.selection_kind, SpanSelectionKind::WholeFileBounded);
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn symbol_not_found_falls_through_to_match_text() {
    let input = lines(
        "fn foo() {\n\
             \x20   let x = 42;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("nonexistent"),
        None,
        Some("let x = 42"),
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn empty_file_returns_none() {
    let input: Vec<String> = vec![];
    let result = select_span(
        &input,
        Some("rust"),
        Some("foo"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(result.is_none());
}

#[test]
fn toml_table_expansion() {
    let input = lines(
        "[package]\n\
             name = \"foo\"\n\
             version = \"1.0\"\n\
             \n\
             [dependencies]\n\
             serde = \"1\"",
    );
    let span = select_span(
        &input,
        Some("toml"),
        None,
        None,
        None,
        Some(1),
        Some(1),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn toml_nested_table() {
    let input = lines(
        "[package]\n\
             name = \"foo\"\n\
             \n\
             [dependencies]\n\
             serde = \"1\"",
    );
    let span = select_span(
        &input,
        Some("toml"),
        None,
        None,
        None,
        Some(2),
        Some(2),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 2);
}

#[test]
fn yaml_key_expansion() {
    let input = lines(
        "server:\n\
             \x20  host: localhost\n\
             \x20  port: 8080\n\
             \n\
             logging:\n\
             \x20  level: info",
    );
    let span = select_span(
        &input,
        Some("yaml"),
        None,
        None,
        None,
        Some(1),
        Some(1),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn yaml_nested_key() {
    let input = lines(
        "server:\n\
             \x20  host: localhost\n\
             \x20  port: 8080\n\
             logging:\n\
             \x20  level: info",
    );
    let span = select_span(
        &input,
        Some("yaml"),
        None,
        None,
        None,
        Some(2),
        Some(2),
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn yaml_top_level_key_after_nested_sibling_starts_at_itself() {
    let input = lines("server:\n  host: localhost\n  port: 8080\nlogging:\n  level: info");
    let span = select_span(
        &input,
        Some("yaml"),
        None,
        None,
        None,
        Some(4),
        Some(4),
        true,
        None,
    );
    assert_eq!(
        span.map(|span| (span.line_start, span.line_end)),
        Some((4, 5))
    );
}

#[test]
fn java_class_expansion() {
    let input = lines(
        "public class Server {\n\
             \x20   private int port;\n\
             \n\
             \x20   public void start() {\n\
             \x20       // ...\n\
             \x20   }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("java"),
        Some("Server"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 7);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Class));
    assert_eq!(span.confidence, SpanConfidence::Strong);
}

#[test]
fn unknown_language_returns_none_for_symbol() {
    let input = lines(
        "fn foo() {\n\
             \x20   let x = 1;\n\
             }",
    );
    let result = select_span(
        &input,
        Some("unknown_lang"),
        Some("foo"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(result.is_none());
}

#[test]
fn rust_nested_braces() {
    let input = lines(
        "fn outer() {\n\
             \x20   if true {\n\
             \x20       fn inner() {\n\
             \x20           let x = 1;\n\
             \x20       }\n\
             \x20   }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("inner"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 3);
    assert_eq!(span.line_end, 5);
}

#[test]
fn rust_enum_expansion() {
    let input = lines(
        "#[derive(Clone)]\n\
             enum Color {\n\
             \x20   Red,\n\
             \x20   Green,\n\
             \x20   Blue,\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("Color"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 6);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Enum));
}

#[test]
fn selected_span_serializes_snake_case() {
    let span = SelectedSpan {
        line_start: 1,
        line_end: 10,
        selection_kind: SpanSelectionKind::SymbolDefinition,
        symbol: Some("foo".to_string()),
        symbol_kind: Some(SymbolKind::Function),
        confidence: SpanConfidence::Exact,
        reasons: vec!["test".to_string()],
        expanded: true,
        truncated_by_max_block_lines: false,
    };
    let json = serde_json::to_value(&span).unwrap();
    assert_eq!(json["selection_kind"], "symbol_definition");
    assert_eq!(json["confidence"], "exact");
    assert_eq!(json["symbol"], "foo");
    assert_eq!(json["symbol_kind"], "function");
    assert_eq!(json["expanded"], true);
    assert_eq!(json["truncated_by_max_block_lines"], false);
}

#[test]
fn selected_span_default_unknown() {
    let span = SelectedSpan {
        line_start: 1,
        line_end: 1,
        selection_kind: SpanSelectionKind::default(),
        symbol: None,
        symbol_kind: None,
        confidence: SpanConfidence::default(),
        reasons: vec![],
        expanded: false,
        truncated_by_max_block_lines: false,
    };
    assert_eq!(span.selection_kind, SpanSelectionKind::WholeFileBounded);
    assert_eq!(span.confidence, SpanConfidence::Unknown);
}

#[test]
fn scala_class_expansion() {
    let input = lines(
        "class Foo {\n\
             \x20 def bar(): Unit = {\n\
             \x20   println(\"hello\")\n\
             \x20 }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("scala"),
        Some("Foo"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 5);
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
}

#[test]
fn scala_class_with_methods() {
    let input = lines(
        "class Server {\n\
             \x20 def start(): Unit = {\n\
             \x20   println(\"hello\")\n\
             \x20 }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("scala"),
        Some("Server"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
}

#[test]
fn python_comment_above_def() {
    let input = lines(
        "# This function computes the answer\n\
             # It is very important\n\
             def compute():\n\
             \x20 return 42",
    );
    let span = select_span(
        &input,
        Some("python"),
        Some("compute"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 4);
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
}

#[test]
fn python_decorator_and_comment_above_def() {
    let input = lines(
        "# Module-level helper\n\
             @staticmethod\n\
             # A decorated function\n\
             def helper():\n\
             \x20 pass",
    );
    let span = select_span(
        &input,
        Some("python"),
        Some("helper"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 5);
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
}

#[test]
fn match_text_respects_max_block_lines() {
    let input = lines(
        "line 1\n\
             line 2\n\
             line 3\n\
             line 4\n\
             the needle is here\n\
             line 6\n\
             line 7\n\
             line 8\n\
             line 9\n\
             line 10",
    );
    let span = select_span(
        &input,
        None,
        None,
        None,
        Some("needle is here"),
        None,
        None,
        true,
        Some(4),
    )
    .unwrap();
    assert_eq!(span.line_start, 3);
    assert_eq!(span.line_end, 6);
    assert!(span.truncated_by_max_block_lines);
}

#[test]
fn malformed_unbalanced_braces_do_not_panic() {
    let input = lines(
        "fn foo() {\n\
             \x20\x20let x = 1;\n\
             \x20\x20let y = 2;\n\
             \x20\x20// missing closing brace\n\
             \x20\x20let z = 3;",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("foo"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(span.is_some(), "unbalanced braces should not return None");
    let span = span.unwrap();
    assert!(
        span.line_start >= 1,
        "line_start should be >= 1, got {}",
        span.line_start
    );
    assert!(
        span.line_end <= input.len() as u32,
        "line_end should be <= total lines, got {}",
        span.line_end
    );
}

#[test]
fn malformed_only_closing_braces() {
    let input = lines(
        "fn foo() {\n\
             \x20\x20let x = 1;\n\
             }\n\
             }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("foo"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(
        span.is_some(),
        "extra closing braces should not return None"
    );
    let span = span.unwrap();
    assert!(span.line_start >= 1);
    assert!(span.line_end <= input.len() as u32);
}

#[test]
fn malformed_empty_file_returns_none() {
    let input: Vec<String> = vec![];
    let span = select_span(&input, None, None, None, None, None, None, false, None);
    assert!(span.is_none(), "empty file should return None");
}

#[test]
fn utf8_multibyte_preserves_line_boundaries() {
    let input = lines(
        "fn hello() {\n\
             \x20\x20println!(\"\u{1f600}\");\n\
             \x20\x20let \u{00e9} = 42;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("hello"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 4);
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
}

#[test]
fn utf8_cjk_characters_in_match_text() {
    let input = lines(
        "// \u{4f60}\u{597d}\u{4e16}\u{754c}\n\
             fn greet() {\n\
             \x20\x20println!(\"hello\");\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        None,
        None,
        Some("\u{4f60}\u{597d}"),
        None,
        None,
        true,
        None,
    );
    assert!(span.is_some(), "UTF-8 match text should be found");
    let span = span.unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
}

#[test]
fn missing_symbol_returns_none() {
    let input = lines(
        "fn foo() {\n\
             \x20\x20let x = 1;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("nonexistent_function"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(
        span.is_none(),
        "missing symbol should return None, not a span"
    );
}

#[test]
fn missing_symbol_with_match_text_fallback() {
    let input = lines(
        "fn foo() {\n\
             \x20\x20let x = 1;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("nonexistent"),
        None,
        Some("let x"),
        None,
        None,
        true,
        None,
    );
    assert!(
        span.is_some(),
        "missing symbol with match_text fallback should return a span"
    );
    let span = span.unwrap();
    assert_eq!(span.selection_kind, SpanSelectionKind::MatchText);
}

#[test]
fn max_block_lines_truncates_large_block() {
    let input = lines(
        "fn big() {\n\
             \x20\x20let a = 1;\n\
             \x20\x20let b = 2;\n\
             \x20\x20let c = 3;\n\
             \x20\x20let d = 4;\n\
             \x20\x20let e = 5;\n\
             \x20\x20let f = 6;\n\
             \x20\x20let g = 7;\n\
             \x20\x20let h = 8;\n\
             \x20\x20let i = 9;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("big"),
        None,
        None,
        None,
        None,
        true,
        Some(3), // max 3 lines
    )
    .unwrap();
    let line_count = span.line_end - span.line_start + 1;
    assert!(
        line_count <= 3,
        "should truncate to max_block_lines=3, got {line_count} lines"
    );
    assert!(span.truncated_by_max_block_lines);
}

#[test]
fn symbol_in_comment_not_matched_as_definition() {
    let input = lines(
        "// fn helper() {}\n\
             fn actual() {\n\
             \x20\x20let x = 1;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("helper"),
        None,
        None,
        None,
        None,
        true,
        None,
    );
    assert!(
        span.is_none(),
        "symbol in comment should not match as definition"
    );
}

#[test]
fn doc_comment_above_fn_is_included_in_expansion() {
    let input = lines(
        "/// This is a doc comment.\n\
             /// It describes the function.\n\
             fn documented() {\n\
             \x20\x20let x = 1;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("documented"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1, "doc comments should be included");
    assert_eq!(span.line_end, 5);
}

use super::*;

fn lines(s: &str) -> Vec<String> {
    s.lines().map(String::from).collect()
}

#[test]
fn clamp_and_truncate_saturates_line_numbers_and_ranges() {
    let mut reasons = Vec::new();
    assert_eq!(
        clamp_and_truncate(usize::MAX, usize::MAX, None, &mut reasons),
        (u32::MAX, u32::MAX, false)
    );

    let mut reasons = Vec::new();
    assert_eq!(
        clamp_and_truncate(10, 5, Some(3), &mut reasons),
        (6, 8, true)
    );
}

#[test]
fn explicit_range_expansion_handles_extreme_line_numbers() {
    let input: Vec<String> = (1..=50).map(|i| format!("line {i}")).collect();
    let span = select_span(
        &input,
        None,
        None,
        None,
        None,
        Some(u32::MAX),
        Some(u32::MAX),
        true,
        None,
    )
    .expect("span should be selected without overflow");
    assert_eq!(
        span.selection_kind,
        SpanSelectionKind::ExpandedExplicitRange
    );
    assert!(span.line_start >= 1);
    assert!(span.line_end <= 50);
}

#[test]
fn single_bound_explicit_ranges_select_to_file_end_and_from_file_start() {
    let input: Vec<String> = (1..=10).map(|i| format!("line {i}")).collect();
    let tail = select_span(&input, None, None, None, None, Some(4), None, false, None)
        .expect("start-only range");
    assert_eq!(tail.selection_kind, SpanSelectionKind::ExplicitRange);
    assert_eq!((tail.line_start, tail.line_end), (4, 10));
    let head = select_span(&input, None, None, None, None, None, Some(3), false, None)
        .expect("end-only range");
    assert_eq!(head.selection_kind, SpanSelectionKind::ExplicitRange);
    assert_eq!((head.line_start, head.line_end), (1, 3));
}

#[test]
fn rust_fn_with_attrs_and_docs() {
    let input = lines(
        "#[cfg(test)]\n\
             /// A test helper.\n\
             /// Does important things.\n\
             fn helper() {\n\
             \x20   let x = 1;\n\
             \x20   let y = 2;\n\
             }\n\
             \n\
             fn other() {}",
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
    )
    .unwrap();
    assert_eq!(span.line_start, 1); // #[cfg(test)]
    assert_eq!(span.line_end, 7); // }
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    assert_eq!(span.symbol.as_deref(), Some("helper"));
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
    assert_eq!(span.confidence, SpanConfidence::Exact);
    assert!(span.expanded);
}

#[test]
fn rust_struct_expansion() {
    let input = lines(
        "/// My struct.\n\
             #[derive(Debug)]\n\
             struct Foo {\n\
             \x20   field: i32,\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("Foo"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1); // doc comment
    assert_eq!(span.line_end, 5); // }
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Struct));
}

#[test]
fn rust_impl_method() {
    let input = lines(
        "impl MyStruct {\n\
             \x20   fn method(&self) {\n\
             \x20       let x = 1;\n\
             \x20   }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("method"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 2); // fn method
    assert_eq!(span.line_end, 4); // }
    assert_eq!(span.symbol.as_deref(), Some("method"));
}

#[test]
fn rust_trait_expansion() {
    let input = lines(
        "/// Trait docs.\n\
             trait Foo {\n\
             \x20   fn bar(&self);\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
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
    assert_eq!(span.line_end, 4);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Trait));
}

#[test]
fn rust_macro_rules() {
    let input = lines(
        "macro_rules! my_macro {\n\
             \x20   ($($t:tt)*) => {\n\
             \x20       // ...\n\
             \x20   };\n\
             }",
    );
    let span = select_span(
        &input,
        Some("rust"),
        Some("my_macro"),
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
    assert_eq!(span.symbol_kind, Some(SymbolKind::Macro));
}

#[test]
fn rust_const_expansion() {
    let input = lines("const MAX_SIZE: usize = 1024;");
    let span = select_span(
        &input,
        Some("rust"),
        Some("MAX_SIZE"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 1);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Constant));
}

#[test]
fn symbol_matching_is_case_sensitive() {
    assert!(try_match_rust("fn Foo() {}", "foo").is_none());
    assert!(try_match_python("def Foo():", "foo").is_none());
    assert!(try_match_javascript("function Foo() {}", "foo").is_none());
    assert!(try_match_generic_brace("class Foo {}", "foo").is_none());
}

#[test]
fn python_class_expansion() {
    let input = lines(
        "@dataclass\n\
             class User:\n\
             \x20   name: str\n\
             \x20   age: int\n\
             \n\
             \x20   def greet(self) -> str:\n\
             \x20       return f\"Hello, {self.name}\"",
    );
    let span = select_span(
        &input,
        Some("python"),
        Some("User"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1); // @dataclass
    assert_eq!(span.line_end, 7); // return ...
    assert_eq!(span.selection_kind, SpanSelectionKind::SymbolDefinition);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Class));
}

#[test]
fn python_def_expansion() {
    let input = lines(
        "def hello():\n\
             \x20   print('hi')\n\
             \x20   return True\n\
             \n\
             def world():\n\
             \x20   print('world')",
    );
    let span = select_span(
        &input,
        Some("python"),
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
    assert_eq!(span.line_end, 3);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn python_async_def() {
    let input = lines(
        "async def fetch_data():\n\
             \x20   async with aiohttp.get(url) as resp:\n\
             \x20       return await resp.json()",
    );
    let span = select_span(
        &input,
        Some("python"),
        Some("fetch_data"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 3);
}

#[test]
fn python_multi_decorator() {
    let input = lines(
        "@staticmethod\n\
             @retry(max_attempts=3)\n\
             def fetchData():\n\
             \x20   return requests.get(url)",
    );
    let span = select_span(
        &input,
        Some("python"),
        Some("fetchData"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1); // @staticmethod
    assert_eq!(span.line_end, 4); // return ...
}

#[test]
fn python_nested_indentation() {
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
        Some("method"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 2);
    assert_eq!(span.line_end, 5);
}

#[test]
fn js_function_expansion() {
    let input = lines(
        "export function handler(req, res) {\n\
             \x20   const data = req.body;\n\
             \x20   res.send(data);\n\
             }",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("handler"),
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
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn js_arrow_function_const() {
    let input = lines(
        "const handleClick = (event) => {\n\
             \x20   event.preventDefault();\n\
             \x20   console.log('clicked');\n\
             };",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("handleClick"),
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
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn ts_interface_expansion() {
    let input = lines(
        "export interface Config {\n\
             \x20   host: string;\n\
             \x20   port: number;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("typescript"),
        Some("Config"),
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
    assert_eq!(span.symbol_kind, Some(SymbolKind::Interface));
}

#[test]
fn js_class_expansion() {
    let input = lines(
        "class EventEmitter {\n\
             \x20   constructor() {\n\
             \x20       this.listeners = [];\n\
             \x20   }\n\
             \n\
             \x20   on(event, fn) {\n\
             \x20       this.listeners.push(fn);\n\
             \x20   }\n\
             }",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("EventEmitter"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 9);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Class));
}

#[test]
fn js_arrow_function_no_braces() {
    let input = lines(
        "const add = (a, b) => a + b;\n\
             \n\
             const result = add(1, 2);",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("add"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 1);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn js_arrow_function_no_braces_among_statements() {
    let input = lines(
        "const x = 1;\n\
             const add = (a, b) => a + b;\n\
             const y = 2;",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("add"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 2);
    assert_eq!(span.line_end, 2);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn js_arrow_function_no_braces_multiline() {
    let input = lines(
        "const pipe = (f, g) =>\n\
             \x20 (x) => g(f(x));\n\
             \n\
             export default pipe;",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("pipe"),
        None,
        None,
        None,
        None,
        true,
        None,
    )
    .unwrap();
    assert_eq!(span.line_start, 1);
    assert_eq!(span.line_end, 2);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn js_const_var_in_block() {
    let input = lines(
        "function setup() {\n\
             \x20   const handler = (e) => e.target.value;\n\
             \x20   return handler;\n\
             }",
    );
    let span = select_span(
        &input,
        Some("javascript"),
        Some("handler"),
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
}

#[test]
fn go_func_expansion() {
    let input = lines(
        "func serve(addr string) error {\n\
             \x20   ln, err := net.Listen(\"tcp\", addr)\n\
             \x20   if err != nil {\n\
             \x20       return err\n\
             \x20   }\n\
             \x20   return http.Serve(ln, nil)\n\
             }",
    );
    let span = select_span(
        &input,
        Some("go"),
        Some("serve"),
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
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

#[test]
fn go_type_struct_expansion() {
    let input = lines(
        "type Server struct {\n\
             \x20   addr string\n\
             \x20   port int\n\
             }",
    );
    let span = select_span(
        &input,
        Some("go"),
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
    assert_eq!(span.line_end, 4);
    assert_eq!(span.symbol_kind, Some(SymbolKind::Struct));
}

#[test]
fn go_method_expansion() {
    let input = lines(
        "func (s *Server) Listen() error {\n\
             \x20   ln, err := net.Listen(\"tcp\", s.addr)\n\
             \x20   return err\n\
             }",
    );
    let span = select_span(
        &input,
        Some("go"),
        Some("Listen"),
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
    assert_eq!(span.symbol_kind, Some(SymbolKind::Function));
}

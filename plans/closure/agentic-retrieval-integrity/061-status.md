# M061 Closure — React Streamed Placeholder Extraction

Status: closed
Date: 2026-12-01
Candidate: commit `0d995c8` (based on `9ebf3d2`) on `release/v0.4.5` — the M061 working tree (one new module, one render-pass hook, one cache-key bump, fixtures, documentation), landed as one closure commit
Plan: `plans/implementation/agentic-retrieval-integrity/061-react-streamed-placeholder-extraction.md` (now `closed`; this record closes it)
Baseline: commit `b61fe92` (`origin/main`, released as 0.4.5)
Corrects: none closed. Extends extraction fidelity without changing M055's contract or any closed milestone's contract.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | A pure pass that locates placeholder nodes, parses the two relocation calls from bounded inline-script text with a literal scanner, relocates content, and reports the move count — with no JavaScript evaluation and every scan and move bounded | `src/fetch/render/streaming.rs` adds `pub fn place_streamed(tree: &mut Tree<Node>) -> usize`. The bounds are `MAX_SCRIPT_NODES = 64`, `MAX_SCRIPT_BYTES = 512 * 1024`, `MAX_MOVES = 256`, `MAX_WALK_NODES = 100_000`, and `MAX_WALK_DEPTH = 256`. `collect_scripts` walks inline script text within the node and byte ceilings; `scan_calls` and `parse_call_at` read only literal `$RC(a,b)` and `$RS(a,b)` call pairs and return `None` for anything else; `apply_call` performs the relocation, and `fallback_range` removes the loading fallback up to the matching `<!--/$-->` comment with `$`, `$?`, `$!`, and `/$` boundaries counted for depth. A missing id, a self-referential pair, or an unterminated boundary skips that pair and continues. Six unit tests in the module: `a_streamed_document_relocates_its_content`, `a_document_without_the_protocol_is_untouched`, `a_dangling_reference_leaves_the_document_unmodified`, `a_self_referential_pair_is_skipped`, `an_unterminated_boundary_is_skipped`, and `the_call_scanner_reads_only_well_formed_calls`. | Pass |
| WP2 | The pass runs once on the parsed document before the content-root selection, and the move count is available to the caller | `src/fetch/render/blocks.rs` parses with `let mut document = Html::parse_document(&html_str);` and immediately calls `super::streaming::place_streamed(&mut document.tree)`, before `extract_title`, `extract_description`, and `select_content_root`. `RenderedBlocks` gains `pub streamed_moves: usize`, which the constructor populates. | Pass |
| WP3 | A synthetic fixture with recorded provenance, integration coverage of the streamed, control, and dangling-reference cases, and `renderer_version` bumped to 7 with a test that pins it | `tests/fixtures/fetch/nextjs-streamed.html` is a synthetic reconstruction carrying a `<template id="B:0">` skeleton, two boundary comments, and inline `$RC`/`$RS` calls; `tests/fixtures/fetch/README.md` records it as synthetic and never as a live capture. `tests/web_fetch_integration.rs` adds `web_fetch_extracts_streamed_placeholder_content`, which asserts the streamed page yields the same paragraphs as its unstreamed control, and `web_fetch_keeps_a_dangling_streamed_reference_unmodified`, which asserts a dangling id leaves the document unmodified rather than dropping content. `renderer_version` is 7 at `src/fetch/cache.rs:721`, pinned at three sites in `src/fetch/cache/tests.rs`, and documented at `architecture/fetch.md:240`. | Pass |

## Deviations

- **The pass takes `&mut Tree<Node>`, not `&NodeRef`.** ego-tree 0.11 removed the mutating methods from `NodeRef`; mutation is available through `NodeMut` only. `scraper::Html.tree` is a public `Tree<Node>` field, so the pass owns the tree and the caller hands it over. The plan's signature is therefore `place_streamed(tree: &mut Tree<Node>) -> usize`.
- **A relocated node's `hidden` attribute is removed.** The block walk skips `hidden` subtrees, so relocated content would have been relocated and then dropped. The pass clears the attribute on the relocated node, which mirrors the React runtime, where the placeholder is shown and the relocated content is not marked hidden.
- **`renderer_version` moved 6 → 7.** This is the plan's own compatibility statement, recorded in `CHANGELOG.md` as a one-time invalidation of derived cache entries: a previously cached streamed page is re-extracted on the next fetch, and an unchanged page re-derives to identical text. No snapshot key changes and no stored row is rewritten.
- **The render subsystem's heading carries its file count**, so adding a module changed its anchor. `architecture/overview.md` linked to `fetch.md#6-render-subsystem-render-8-files`; the anchor is now `#6-render-subsystem-render-9-files` and the link was updated in the same change. `tests/docs_links.rs` caught the stale link and passes 7/7.

## Verification run

- `cargo test --locked --all-features --lib 'fetch::'`: 803 passed.
- `cargo test --locked --features mock --test web_fetch_integration`: 141 passed, 1 ignored.
- Focused suites: `fetch::render` 76/76 (including the six new streaming unit tests); `fetch::cache` 59/59.
- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. 103 test-binary results reported `ok`, 0 failed.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- No live probe was needed: the milestone is deterministic and offline by construction, and no network evidence is cited.

## Invariants held

- No JavaScript is executed and no browser is required. The pass matches script text and relocates nodes; it never evaluates it.
- A page with no placeholder protocol is byte-identical to today's output, pinned by `a_document_without_the_protocol_is_untouched` and by the integration control page.
- Every scan and every move is bounded, and a page that exceeds a bound keeps its current output rather than producing a partial remap.
- Extracted text remains untrusted and is sanitized by the existing tiers; the pass runs before extraction, not after it.
- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, arguments, providers, default sets, error codes, and trust framing are untouched, and no new `FetchErrorKind` exists.
- `__next_f` flight payloads are not parsed. The plan forbids it and nothing in the implementation reads them.

## Known limitations

- The relocation protocol is implemented for the two calls React emits directly (`$RC`, `$RS`). A framework that streams through a different mechanism is not covered.
- The boundary-comment depth counting covers the `$`, `$?`, `$!`, and `/$` forms. A page using a different boundary spelling leaves the fallback in place rather than corrupting the document.
- The pass relocates a node into the position of the placeholder; it does not reorder content that React would place by a more complex rule.
- The fixture is a synthetic reconstruction, not a captured page, so it proves the protocol handling rather than a real origin's markup.

## Recommendation

Closed. M061 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record.

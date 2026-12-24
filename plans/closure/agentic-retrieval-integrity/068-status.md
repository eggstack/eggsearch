# M068 Fetch Warning Typed-Code Conformance — Closure Evidence

Status: closed

Source plan: `plans/implementation/agentic-retrieval-integrity/068-fetch-warning-typed-code-conformance.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M068

Registered by: `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md` revision 8.

Decision authority: M068's own constraint set. No new `WarningCode` variant, no tool, argument,
preset, provider, or default change, and no advertised-schema change.

## Scope

The fetch warning pipeline published two kinds of fact as one untyped string. This milestone
makes every reachable fetch warning name its own fact:

1. `src/core/fetch.rs` gains `UNTRUSTED_CONTENT_WARNING`, the one string the trust advisory is
   built from, and `WebFetchResponse::untrusted_warning()` returns it, so the producer and the
   table cannot drift apart.
2. `src/core/warning/prefixes.rs` replaces `FETCH_WARNING_PREFIXES` with twelve entries keyed off
   the producer constants. The trust advisory maps to `untrusted_external_content`; block-boundary
   truncation, the three `batch_fetch` budget facts, and workspace truncation map to
   `fetch_content_truncated`; the selector facts map to `selector_no_blocks`; page selection maps
   to `pdf_page_selection_applied`; the sparse, render, and prompt-marker facts keep their codes.
3. Two entries that could never match are retired: `fetch_content_truncated` and
   `fetch_links_truncated` were matched as table keys, but no producer emits either as a leading
   fact, so they were unreachable by construction.
4. `src/core/warning.rs` gains `fetch_warning_match()` and `typed_fetch_warning()`, and
   `convert_fetch_warnings` is rewired to them. A message that carries a `": "` separator matches
   on the text before its first separator; a message without one matches on the whole string. That
   is the defect the audit found: several producers emit no separator, so a separator-only matcher
   could never type them.
5. Four producer constants were added where the string was previously built inline —
   `render/blocks.rs`, `repo_fetch.rs`, `batch_fetch.rs`, `pdf.rs`, and the M069 signal in
   `classify.rs` — and re-exported from `src/mcp/tools/mod.rs` so the table can key off them.

## Exact code candidate

Commit `a7cc189dcdb6198e82560cbb82186b58cce4bdfc` on `release/v0.4.5` — 42 files changed,
17,092 insertions, 539 deletions — carries M068, M069, M008, and M009 in one change set, because the
four milestones share one gated candidate. This record and the registry, roadmap, and audit entries
that name it land after that commit and change no code.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Decide the trust advisory's code and keep its severity | Option A: `untrusted_external_content` at `severity: warning`. `typed_fetch_warning` sets the severity explicitly instead of inheriting an error default, so the advisory stays advisory. Test `prefixes::tests::the_trust_advisory_is_typed_and_keeps_its_warning_severity`. Retained probe `~/eggsearch-evidence/2026-12-01/m068/p1-trust-advisory.json` reports `codes: ["untrusted_external_content"]` and `severities: ["warning"]` over a live 200 response. |
| 2 | Make the matcher match what producers actually emit | `fetch_warning_match()` tries the separator form, then the whole string. Test `every_producer_warning_maps_to_its_intended_code` drives one real message per producer through `convert_fetch_warnings` and asserts the code. |
| 3 | Every table entry is reachable | Test `every_fetch_warning_table_entry_is_reachable` fails if a key has no producer. The retired pair is gone, so the table is twelve entries and every one is produced. |
| 4 | A producer-to-table conformance guard, not a message-shape guard | The two tests above run over producer-owned constants, so adding a warning without a code fails the suite. `tests/evidence_contract.rs::fetch_warnings_publish_a_code_that_names_their_fact` asserts the published pair, and `tests/web_fetch_integration.rs` pins the selector outcome. |
| 5 | Document the codes with a retained demonstration | `architecture/mcp.md` lists the fetch warning codes and the separator rule; `docs/tool-matrix.md` names the published codes on the `fetch` row. Retained evidence: `~/eggsearch-evidence/2026-12-01/m068/p2-block-truncation.json` shows one response carrying `fetch_content_truncated`, `untrusted_external_content`, and one still-untyped `fetch_warning`, with `summary.json` recording the codes and severities per probe. |
| 6 | No new `WarningCode` variant, no surface change | `WarningCode` is unchanged. `selector_no_match` maps onto the existing `SelectorNoBlocks`, which is what the constraint forces; the message distinguishes the two outcomes. No tool, argument, preset, provider, default, or advertised-schema change. |

## Verification

Using pinned Rust 1.89 on the candidate above:

- `make check`: exit 0 — 6,808 passed, 0 failed, 32 ignored on `--all-features`.
- `tests/evidence_contract.rs`: 14 passed.
- `tests/web_fetch_integration.rs`: 149 passed, 1 ignored.
- `tests/static_guards.rs`: 69 passed.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt --check` and `git diff --check`: clean.

The demonstration is a real MCP `tools/call` over `mcp stdio`, not `eggsearch fetch -j`: the CLI
path bypasses `assemble_fetch_warnings`, so a CLI probe would not exercise this code at all.

## Deviations

1. `selector_no_match` has no code of its own. M068 forbids a new `WarningCode` variant, and the
   existing `SelectorNoBlocks` is the only code that names the same fact class, so both outcomes
   publish it and the message text carries the distinction. Recorded rather than silently
   widening the enum.
2. The trust advisory keeps `severity: warning` even though it is a trust statement rather than a
   degradation. That is Option A, chosen because promoting it to `error` would change what a
   caller sees for every successful fetch, which no fetch warning has ever done.

## Known limitations

1. Four producer facts still publish as generic `fetch_warning` because no existing code names
   them and M068 forbids adding one: `table has irregular row lengths; rendering may be incomplete`
   (`src/fetch/render/blocks.rs:597`); `selectors_ignored_in_metadata_only`
   (`src/fetch/client.rs:1768`); the aggregate PDF OCR warning, `pages {page_list} appear
   {kind_str}; OCR is unavailable in this build` (`src/fetch/pdf.rs:884-886`); and `screenshot not
   produced: target resolved to a PDF document` (`src/fetch/browser/navigate.rs:506`). The per-page
   `PdfOcrUnavailable` warning does not name the aggregate document fact. The irregular-row warning's
   sibling in the same response, block-boundary truncation, is typed. Retained probe
   `p2-block-truncation.json` shows both side by side. M071 adds a four-fact producer allowlist with
   each missing code recorded.
2. The warning table is keyed on message prefixes. A future producer that emits free-form prose
   starting with a known key would be typed by that key; the conformance tests constrain the
   producers, not the space of messages.

## Compatibility and migration

M068 did not change `structured_warnings[].message`; only the code attached to a fact changed. The
short `warnings` list did change: it now prefixes `code: ` for each fact M068 typed, including the
trust advisory (`untrusted_external_content`), block-boundary, batch-budget, and workspace
truncation (`fetch_content_truncated`), selector outcomes (`selector_no_blocks`), sparse extraction
(`extraction_sparse`), render retry (`render_suspected`), PDF page selection
(`pdf_page_selection_applied`), and the repository workspace marker fact
(`prompt_injection_marker_detected`). Facts that stayed generic retained their message-only short
form. M071 additionally changes the HTTP and browser per-hit marker string shapes: HTTP changes
from `possible prompt injection marker detected in {field}: {pattern}` to
`possible prompt injection marker detected: {field}={pattern}`, and browser changes from
`possible prompt injection marker detected in browser body: {pattern}` to
`possible prompt injection marker detected: browser body={pattern}`. Both are caller-visible changes.
Both paths now publish one `prompt_injection_marker_detected` structured warning with the same
hit-count message; the browser message is byte-identical to its prior structured message. Because
the converted per-hit warnings are dropped as twins, per-hit pattern detail is no longer present in
either public `warnings` nor `structured_warnings`; the hit-count message survives. No tool,
argument, schema, configuration, or storage change.

## Recommendation

Accept M068. Every reachable fetch warning now names its own fact, the table cannot contain an
entry no producer emits, and the one fact that still has no code is named here rather than
implied.

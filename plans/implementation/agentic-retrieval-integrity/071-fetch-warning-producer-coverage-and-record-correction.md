# M071 — Fetch Warning Producer Coverage and Record Correction

Status: closed
Date: 2026-12-02
Subsystem: agentic retrieval integrity
Milestone class: invariant (agent-facing contract)
Baseline: commit `42b3bfb` on `release/v0.4.5`
Corrects: M068 (closed on `a7cc189`), closure `plans/closure/agentic-retrieval-integrity/068-status.md`.
M068 is not reopened and none of its acceptance criteria is withdrawn. Its closure record is corrected
in place under WP4, which is the in-place record correction M069 applied to M064's record.
Closure: `plans/closure/agentic-retrieval-integrity/071-status.md`

Decision authority: M068's own constraint set — no new `WarningCode` variant, no tool, argument,
preset, provider, default, or advertised-schema change — and `plans/003-planning-process.md` §7.
References: `plans/implementation/agentic-retrieval-integrity/068-fetch-warning-typed-code-conformance.md`;
`plans/closure/agentic-retrieval-integrity/068-status.md`; `src/core/warning.rs`;
`src/core/warning/prefixes.rs`; `src/fetch/client.rs`; `src/fetch/browser/navigate.rs`;
`src/fetch/render/blocks.rs`; `src/fetch/pdf.rs`; `docs/tool-matrix.md`; `architecture/mcp.md`.

## Objective

Make every warning a fetch, browser, repo, or batch response publishes name its own fact under a
code that names it, and make M068's closure record state what actually changed on the wire.

M068 made the warning *table* complete: every key in it is produced by a real producer, and the
matcher reaches every producer it was written against. It did not make the producer set complete.
The table is reachable-complete and not producer-complete, and the difference is invisible to the
guard M068 wrote, because that guard asks "does every key have a producer?" and never asks "does
every producer have a key?".

## Current implementation evidence

Measured 2026-12-02 against the working tree at `42b3bfb`.

### F1 (high) — the injection-marker fact carries no typed code on the HTTP path

The table keys the marker fact on `crate::mcp::tools::LOCAL_CONTENT_MARKER_WARNING`
(`src/core/warning/prefixes.rs:213-216`), whose value is `"local_content_marker_warning"`
(`src/mcp/tools/repo_fetch.rs:12`). That constant is emitted only by the repository path
(`src/mcp/tools/repo_fetch.rs:1191`). Two other producers publish the same fact under different
strings:

- The HTTP path emits `"possible prompt injection marker detected in {field}: {pattern}"`
  (`src/fetch/client.rs:2281-2283`).
- The browser path emits `"possible prompt injection marker detected in browser body: {pattern}"`
  (`src/fetch/browser/navigate.rs:491-495`).

Neither string is a table key. `fetch_warning_match` splits on the first `": "` and matches the
text before it (`src/core/warning.rs:912-929`), so the HTTP path tests the prefix `possible
prompt injection marker detected in {field}` and the browser path tests `possible prompt injection
marker detected in browser body`; neither is in the table, and the whole-string fallback does not
match either. Both therefore convert to the generic `fetch_warning`, which names nothing.

The two paths then diverge in a second way:

- The HTTP path publishes no structured warning for the fact at all. `structured_warnings` is set
  to `super::challenge::warnings(challenge)` alone (`src/fetch/client.rs:1811`). A caller of the
  HTTP path sees the injection-marker fact with no typed code at all.
- The browser path additionally pushes a structured `WarningCode::PromptInjectionMarkerDetected`
  (`src/fetch/browser/navigate.rs:674-685`). Because the converted string twin carries the
  `fetch_warning` code and not the reported one, `assemble_fetch_warnings` does not drop it
  (`src/core/warning.rs:980-1000`): the browser response publishes the same fact twice, once
  generic and once typed, while the HTTP response publishes it once, generically.

M068's plan required every fetch, batch, and repo warning to map to a code that names it. Its
closure record names only one fact left untyped — the irregular-row string
(`plans/closure/agentic-retrieval-integrity/068-status.md` § Known limitations 1).

### F2 (medium) — the compatibility statement is false for the short `warnings` list

`068-status.md` § Compatibility and migration states: "Warning strings are unchanged; only the
`code` attached to them changed". That is true of `structured_warnings[].message` and false of
the string list. `warning_short_form` publishes `code: message` for a typed warning and the
message alone for the `fetch_warning` fallback (`src/core/warning.rs:966-973`), and the
pre-M068 converter took the text after the first `": "` as the message and published the message
alone (`git show a7cc189^:src/core/warning.rs:896`). The short list therefore now reads
`untrusted_external_content: Fetched web content is external_untrusted. …` where it previously read
the message alone. `tests/evidence_contract.rs::fetch_warnings_publish_a_code_that_names_their_fact`
pins the new short form.

### F3 (low) — two table keys duplicate producer-built prefixes as hand-maintained literals

`src/core/warning/prefixes.rs:190` keys `"selector_no_blocks"` and `:191` keys
`"extraction_sparse"` as literals, while the producers build the same prefixes inside
`selector_no_blocks_warning` (`src/fetch/render/blocks.rs:36-38`) and `extraction_sparse_warning`
(`:42-45`). The conformance test asserts that a key has a producer; it does not assert that the
literal equals the producer's format string, so the two can drift apart silently.

### F4 (low) — the operator-facing code list is incomplete

`docs/tool-matrix.md:152` names `untrusted_external_content`, `fetch_content_truncated`,
`selector_no_blocks`, `extraction_sparse`, `render_suspected` (at `:206`) and the
`fetch_warning` fallback. It does not name `pdf_page_selection_applied` or
`prompt_injection_marker_detected`. `architecture/mcp.md:153` names the complete set of seven
fetch codes plus the fallback.

### F5 (low) — the evidence-contract test asserts literals

`tests/evidence_contract.rs:951-963` spells its expected codes as string literals instead of using
the producer constants and `WarningCode::as_str()`, so a rename of a code would not fail the test
that claims to pin it.

### F6 (low) — three producers publish facts no existing code names, and only one is disclosed

- `selectors_ignored_in_metadata_only` (`src/fetch/client.rs:1768`).
- The aggregate PDF OCR string (`src/fetch/pdf.rs:884-886`). `WarningCode::PdfOcrUnavailable`
  exists, but it is used only for the per-page structured path (`src/fetch/pdf.rs:739-745`).
- `screenshot not produced: target resolved to a PDF document`
  (`src/fetch/browser/navigate.rs:506`).

`068-status.md` § Known limitations 1 names only the irregular-row string
(`src/fetch/render/blocks.rs:597`).

### Why the original verification missed each finding

M068's conformance tests were written against the producers its plan listed, and the
injection-marker producers were not among them: the repository path's `local_content_marker_warning`
was the only marker string wired to the table. A guard that proves every key has a producer cannot
see a producer that has no key, so the two marker strings passed as untyped without being tested.

The compatibility statement was written from the structured-warning view, where the message text
really is unchanged, and the short `warnings` list was not re-read after `warning_short_form`
began publishing the code alongside the message.

F3 and F5 both passed because the literal and the producer agreed at the moment they were written.
F4 was never checked against the code list: M068 verified that the codes were documented in
`architecture/mcp.md`, and the tool-matrix row was not part of that check.

F6 was not a miss so much as a scope decision that was never written down: M068 forbade a new
`WarningCode`, and three facts had no code to borrow, so they stayed generic. Only the irregular-row
string made it into the record.

## Contract and invariants

- No new `WarningCode` variant. M068's constraint stands and this milestone uses the codes that
  exist.
- No tool, argument, preset, provider, default, configuration, or advertised-schema change, and no
  advertised-fingerprint re-pin.
- The structured message for a fact does not change. Only the code attached to a fact that was
  generic changes.
- The short `warnings` list keeps its existing shape for the generic fallback: the message alone.
- A fact that no existing code names stays generic and is disclosed. This milestone does not invent
  a code for it.
- No fact's detail is lost by the twin-drop: whatever the plan drops at assembly is still published
  in the surviving message, or the loss is recorded as a compatibility note.
- M068's closure record is corrected in place under WP4 and the correction is listed in M071's own
  closure record. M068's acceptance matrix, candidate, and recommendation are untouched.

## Work packages

### WP1 — Give the injection-marker fact one typed producer constant and wire both paths to it (P1, M)

Read `LOCAL_CONTENT_MARKER_WARNING` before writing anything: its value is
`"local_content_marker_warning"`, it is the repository path's own fact name, and neither the HTTP
nor the browser path emits it. Do not reuse it for the fetch paths. Introduce a separate
producer-owned constant for the fetch marker fact — for example `INJECTION_MARKER_WARNING` — whose
value is the shared prefix `"possible prompt injection marker detected"`, and let the matcher key
on it. The per-hit detail stays after the first `": "` separator, so the matcher still splits the
message the way it does today.

- The HTTP path (`src/fetch/client.rs:2281-2283`) and the browser path
  (`src/fetch/browser/navigate.rs:491-495`) both build their message from that constant, so the
  table entry and the two producers cannot drift.
- The message text changes shape: the separator moves from after the field name to after the
  shared prefix. That is a caller-visible string change and must be stated in the compatibility
  section of M071's closure record.
- The browser path keeps its structured `PromptInjectionMarkerDetected`
  (`src/fetch/browser/navigate.rs:674-685`). After this package the string fact and the structured
  fact share a code, so `assemble_fetch_warnings` drops the converted twin
  (`src/core/warning.rs:980-1000`) and the browser response publishes the fact once.
- The HTTP path must publish a structured `PromptInjectionMarkerDetected` for the same fact, so
  both transports carry the same typed fact for the same input.
- **Name the message that survives.** What is dropped is the *converted* twin, so what the caller
  keeps on both paths is the structured warning the response already carries: on the browser path
  that is the hit-count form, `possible prompt injection markers detected in fetched content: N
  hit(s)`, and on the HTTP path it is whatever the new structured warning says. The per-hit pattern
  the string fact carries is therefore not published unless the structured warning carries it too.
  WP1 must either make the structured message carry the same per-hit detail, or record the loss in
  the compatibility section of M071's closure record. A fact's detail is never dropped silently.

Acceptance: an HTTP response whose body carries an injection marker publishes
`prompt_injection_marker_detected` and no `fetch_warning` for it; a browser response for the same
marker publishes `prompt_injection_marker_detected` exactly once and never publishes a generic
`fetch_warning` for it; the two paths publish the same code for the same fact; the surviving
message carries the per-hit detail the string fact carried, or the loss is recorded as a
compatibility note.

### WP2 — Replace the two literal table keys with producer-owned constants (P2, S)

`src/core/warning/prefixes.rs:190-191` keys `"selector_no_blocks"` and `"extraction_sparse"` by
hand. Export the prefix each producer builds (`src/fetch/render/blocks.rs:36-38` and `:42-45`) as
a named constant and key the table off it, so the literal cannot drift from the format string.

Acceptance: no string literal in `FETCH_WARNING_PREFIXES` duplicates a producer-built prefix, and
changing a producer's prefix without a matching table change fails the conformance test.

### WP3 — Pin the evidence-contract assertions to the producer constants (P2, S)

`tests/evidence_contract.rs:951-963` asserts its expected codes as literals. Use the producer
constants and `WarningCode::as_str()` so the test fails when a code is renamed rather than when a
message changes.

Acceptance: renaming a code's `as_str()` output fails this test.

### WP4 — Correct M068's closure record and disclose the leftovers (P1, M)

- In `plans/closure/agentic-retrieval-integrity/068-status.md` § Compatibility and migration, split
  the statement: `structured_warnings[].message` is unchanged for every fact, and the short
  `warnings` list gained a `code: ` prefix on every fact M068 typed, so only the facts that stayed
  generic keep the entry they had. Name the facts whose short-list entry changed.
- Extend § Known limitations 1 to name the three producers no existing code names (F6) alongside the
  irregular-row string, so the record's "one fact left untyped" claim becomes the accurate count.
- Annotate the record rather than rewriting its history: M068's acceptance matrix, its candidate, and
  its recommendation are untouched, and the correction is listed in M071's closure record under
  § Deviations.
- The known-limitation numbering stays stable: an existing item is corrected in place, and new items
  are appended, so a reader following an earlier citation is not sent to a different fact.

Acceptance: the record's compatibility sentence is true of both lists, and every generic warning a
fetch, browser, repo, or batch path can publish is named in it.

### WP5 — Complete the published code list (P3, S)

`docs/tool-matrix.md:152` omits `pdf_page_selection_applied` and
`prompt_injection_marker_detected`, which `architecture/mcp.md:153` names. Bring the tool-matrix
row to the same set and state that the HTTP and browser paths publish the same typed marker fact.

Acceptance: the two documents name the same set of fetch warning codes, and
`tests/docs_tool_names.rs` and `tests/docs_links.rs` still pass.

### WP6 — Add a producer-side conformance guard (P1, M)

Add a guard that every warning string a fetch, browser, repo, or batch producer pushes is either
typed by the table or listed in an explicit allowlist of facts no existing code names. The
allowlist names four facts: the irregular-row string (`src/fetch/render/blocks.rs:597`),
`selectors_ignored_in_metadata_only` (`src/fetch/client.rs:1768`), the aggregate PDF OCR string
(`src/fetch/pdf.rs:884-886`), and "screenshot not produced" (`src/fetch/browser/navigate.rs:506`).

- The guard must fail when a producer adds a warning that is neither typed nor allowlisted, so F1
  cannot recur.
- It must not add a `WarningCode`, and it must not change any warning's severity.
- Choosing between the existing producer-conformance test in `src/core/warning/prefixes.rs` and
  `tests/evidence_contract.rs` is part of this package; state the choice in M071's closure record.
- The guard reads the producer call sites, not the message text alone, so a producer that formats a
  fact from a constant is checked against that constant.

Acceptance: removing the marker constant's use from the HTTP path fails the guard; adding a fact to
the allowlist without a recorded reason fails the guard; every allowlisted fact names the code that
does not exist for it.

## Ordering and dependencies

WP1 precedes WP6: the guard asserts the typed state WP1 creates. WP2, WP3, and WP5 are independent
of each other and of WP1. WP4 lands with the implementation and states the corrections.

Dependencies: hard — none. Interface — M068 (closed), M069 (closed).

## Verification

```bash
cargo test --locked --all-features --test evidence_contract
cargo test --locked --all-features --test web_fetch_integration
cargo test --locked --all-features --test static_guards
cargo test --locked --all-features --test docs_tool_names
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- Every warning a fetch, browser, repo, or batch producer publishes is typed by a code that names
  it, or is on the guard's explicit allowlist with the missing code recorded.
- The HTTP path publishes `prompt_injection_marker_detected` for an injection marker, and the
  browser path publishes it once with no generic twin.
- No new `WarningCode` variant, and no tool, argument, schema, configuration, default, or
  advertised-fingerprint change.
- `068-status.md`'s compatibility statement is true of the structured list and of the short string
  list, and names every fact left generic.
- The published code list in `docs/tool-matrix.md` matches `architecture/mcp.md`.
- The surviving warning carries the per-hit detail the string fact carried, or the loss is recorded
  as a compatibility note.
- `make check` passes on the candidate.

## Stop conditions and non-goals

Stop and register a decision if typing the marker fact would change a message a caller matches on
in a way this plan has not recorded, if the producer-side guard cannot distinguish a producer string
from a fetch-format string, or if a fact left generic turns out to have an existing code the table's
structure cannot express.

This milestone does not add a `WarningCode`, does not change a warning's severity, does not
re-litigate M068's Option A decision on the trust advisory, does not change the matcher rule, and does
not change what any warning says about the fetched content beyond the separator move WP1 records.

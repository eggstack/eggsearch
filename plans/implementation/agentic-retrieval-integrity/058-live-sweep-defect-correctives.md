# M058 — Live Sweep Defect Correctives

Status: closed
Date: 2026-11-30
Subsystem: agentic retrieval integrity
Milestone class: invariant (corrective program)
Baseline: commit `9061bf8e4d04953d940fe13082c3f8587d548d6b` with the two documentation corrections from the 2026-11-30 live sweep applied
Corrects: M003 (snapshot comparison), M009 (deferred task surface), M049 (non-success block classification)
Decision authority: user approval of the 2026-11-30 live sweep report ("go ahead and patch the 3 defects found"); `plans/003-planning-process.md` §7 (corrective work is a new plan).
Closure: `plans/closure/agentic-retrieval-integrity/058-status.md`

## Objective

Close the three defects that a live end-to-end sweep of all twelve callable MCP names
found on the shipped `v0.4.5` surface. Each defect is a silent wrong answer rather than a
crash: a container-document snapshot comparison reports `same` for content that changed,
a Startpage block page is reported as a parser defect, and a completed deferred task keeps
advertising `statusMessage: "working"`. Each fix is bounded to one seam and is backed by a
regression test that fails on the baseline.

## Evidence and corrective rationale

| Finding | Baseline evidence | Why the existing coverage missed it |
|---|---|---|
| F1 (P1) Snapshot comparison reports `same` for every container document. Container documents populate `parts` and leave `blocks` empty, so the projection hashes the empty string. Live probe: fetch a CSV with `snapshot.compare: "line"` → `new`; append a row; refetch with `cache_policy: "bypass"` → `same`, `chars_added: 0`, `hunks: []`, while `text` demonstrably contains the new row. The store rows held `text = ''` and `content_sha256 = e3b0c442…` (SHA-256 of the empty string), while the HTML and PDF rows stored real text. | `src/fetch/snapshot/mod.rs:52` projects `document.blocks` only; `src/fetch/projection.rs:10` returns `("", false)` for an empty block list; `src/fetch/client.rs:901` joins `part.text` with `\n\n` and constructs the document with `blocks: Vec::new()`. | `tests/snapshot_change.rs` serves HTML only, and the projection unit tests assert that an empty block list projects to empty text, which is true but is the defect path. No test drives a container document through `compare_response`. |
| F2 (P2) A Startpage block page is classified as a structural parse failure. Live probe: `provider_status` with `probe: true` reported `engine 'startpage' parse failed: result container 'div.result' missing [title=Startpage Blocked digest=a04b95062ac56f00]`. | `SHAPE.blocked_markers` in `src/meta/engines/startpage.rs:27` lists `Access Denied - Startpage` and the two Anubis selectors, so the observed page matched no marker and fell through to `finalize_scrape`'s structural branch. | The captured fixture carries the `Access Denied - Startpage` title, which is the CDN error page, not the page this egress receives; the sweep observed a different block page. |
| F3 (P3) A completed deferred task keeps `statusMessage: "working"`. Live probe with `[mcp.tasks] enabled = true`: poll `tasks/get` until terminal → `status: "completed"` with `statusMessage: "working"`. | `src/mcp/tasks.rs:66-69` seeds the message once at spawn through `TaskOptions::with_status_message`; rmcp assigns `status_message` only at spawn (`task_manager.rs:324`) and in `TaskContext::set_status_message` (`:100`), never on a terminal transition. | No test reads `status_message`; the tasks tests assert terminal status only. |

## Contract and invariants

- Keep the nine advertised tools, twelve callable names, aliases, accepted argument sets,
  error codes, providers, default sets, response fields, and trust framing unchanged.
- No advertised schema or description change, so no fingerprint re-pin is expected.
- Keep `snapshot_content_limit_exceeded` for a truncated document and
  `snapshot_content_unavailable` when there is no comparable text; do not invent a new
  warning code.
- Keep the four scraper outcomes distinct. A block page stays `EngineError::Blocked`; a
  drifted result container stays `EngineError::ParseFailed` with the same bounded
  fingerprint; an empty state stays an empty result list.
- Keep every Anubis solve path reachable: only the declared challenge markers may start a
  solve, so a generic block page must not enter the solver.
- Do not migrate or rewrite existing snapshot rows. A stored empty baseline stays until the
  next comparison overwrites it for that key.
- Tests stay keyless and network-independent.

## Expected production changes

| File | Change |
|---|---|
| `src/fetch/projection.rs` | Add `project_parts_text`: join part texts with a blank line, then bound the joined text with the existing window. |
| `src/fetch/snapshot/mod.rs` | Project `document.blocks` when present, else `document.parts` when present, else fall back to `response.text`; return `snapshot_content_unavailable` when none carries text. |
| `src/meta/engines/startpage.rs` | Declare the Anubis selectors as `CHALLENGE_MARKERS` and use only those in `is_challenge_page`; add `Startpage Blocked` to the classified block markers. |
| `tests/fixtures/engines/startpage/blocked-search.html` | New synthetic fixture carrying the observed `Startpage Blocked` title; `blocked.html` is retained unchanged. |
| `src/mcp/tasks.rs` | Stop seeding a status message; a task reports the message an operation publishes, and nothing otherwise. |
| `src/mcp/server.rs` | Spawn call sites drop the seeded message. |

No CLI, configuration, packaging, provider, or dependency change is expected.

## Work packages

### WP1 — Container-document snapshot comparison (M)

Add `project_parts_text(parts, window_chars)` to `src/fetch/projection.rs`: return
`("", false)` for no parts, otherwise join `part.text` with `"\n\n"` — the same join
`client.rs` uses for the legacy `text` field — and bound the result with `bound_text`.

In `compare_response`, keep the truncation guard, then select the projection source in
order: non-empty `blocks` → `project_document_text`; non-empty `parts` →
`project_parts_text`; otherwise `response.text`. Return
`snapshot_content_limit_exceeded` when the chosen projection reports a cut, and
`snapshot_content_unavailable` when there is no text at all.

Tests:

- `projection` unit tests: parts join with a blank line, a window cut reports
  `truncated`, and an empty part list projects to empty text with no cut.
- `tests/snapshot_change.rs`, `#[cfg(feature = "documents")]`: an httpmock server serving
  `text/csv` returns `new`, the unchanged body returns `same`, and an appended row
  returns `changed` with `chars_added > 0` and one hunk; the stored row must not be empty.

Acceptance: a container-document change is never reported as `same`; HTML, PDF, and
markdown snapshots keep their current classification; a metadata-only fetch reports
`snapshot_content_unavailable` instead of storing an empty baseline.

### WP2 — Startpage block classification (S)

Add `PageMarker::Text("Startpage Blocked")` to `SHAPE.blocked_markers` and keep the
existing three markers. Declare
`const CHALLENGE_MARKERS: &[PageMarker] = &[PageMarker::Selector("#anubis_challenge"), PageMarker::Selector("#anubis_version")]` and
make `is_challenge_page` consult only those, so a generic block page is classified by
`parse` → `finalize_scrape` instead of entering the solver.

Tests:

- `tests/engine_parse_conformance.rs`: a second Startpage block fixture
  (`blocked-search.html`) must yield `EngineError::Blocked` with the `startpage` id.
- `startpage_tests.rs`: the block page is not a challenge page, while the existing Anubis
  fixture still is.
- `tests/fixtures/engines/README.md`: record the fixture as a synthetic reconstruction —
  the title was observed live, the body was not captured — and add the marker to the
  marker table.

Acceptance: the observed block page reports `blocked` with or without challenge solving
enabled; every Anubis solve path and its fixtures behave as before; the seeded-drift
control still yields `parse_error`.

### WP3 — Terminal task status message (S)

Remove the seeded `status_message` from `TaskRuntime::options` and `spawn`; the two
`server.rs` call sites and the task tests stop passing `"working"`. A task now reports no
status message unless an operation publishes one through
`TaskContext::set_status_message`, so a terminal task never advertises a working state.

Tests, in `src/mcp/tasks.rs`:

- A task that completes reports `Completed` and no status message.
- A cancelled task reports `Cancelled` and no status message.
- A task that publishes a phase message keeps that message while working.

Acceptance: no terminal task reports `"working"`; task creation, polling, cancellation,
capacity, and eligibility behavior are unchanged.

## Ordering and dependencies

1. WP1 — projection helper, then the selector, then the regression test.
2. WP2 — challenge-marker split first, then the block marker and fixture.
3. WP3 — signature change and call sites together, then the assertions.

Dependencies: hard — none. Interface — M003's closed snapshot contract, M049's closed
block-classification contract, and M009's task surface. M007/M008 closure records are not
amended.

## Verification

Focused, on the candidate:

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test snapshot_change
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test engine_parse_conformance
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'meta::engines::startpage'
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'mcp::tasks'
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::projection'
```

Canonical gates:

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
git diff --check
```

Supplemental only: a live re-probe of the three seams after the gate. Do not make network
access a CI requirement; if a probe cannot reproduce its shape, record it as unverified.

## Compatibility and migration

- A stored empty snapshot row is not rewritten. The next fetch of that URL stores real text
  and reports `changed` once, because the previous baseline was empty.
- A Startpage block page reports `blocked` instead of `upstream_failed`; no caller-visible
  error code changes beyond that correction.
- `tasks/get` no longer returns `statusMessage: "working"` for a task the server did not
  message. Hosts that read the field must treat it as optional, which the schema already
  declares.

## Acceptance criteria

- A container-document change is reported as `new` → `same` → `changed` with non-zero
  character counts and a hunk, and the store row holds the document text.
- `project_document_text` remains the blocks path; PDFs and HTML keep their classification.
- The observed Startpage block page yields `EngineError::Blocked` with challenge solving
  enabled and disabled, and `is_challenge_page` stays true only for Anubis pages.
- A completed and a cancelled task each report no `"working"` status message.
- `make check` and planning consistency pass on the candidate.
- A closure record at
  `plans/closure/agentic-retrieval-integrity/058-status.md` records the candidate SHA,
  requirement-to-evidence mapping, tests and gates, deviations, and residual risks.

## Stop conditions and non-goals

Stop and register a separate decision if a repair requires a new warning code, error kind,
tool, alias, argument, response field, provider, or default-set change, or a schema
description change that re-pins the advertised fingerprint.

Do not reopen M003, M009, or M049; do not re-capture the whole engine fixture set; do not
redesign the snapshot key, the diff algorithm, or the task manager; do not add a progress
reporting system for deferred tasks; and do not treat the empty-baseline rows already in an
operator's store as data to migrate.

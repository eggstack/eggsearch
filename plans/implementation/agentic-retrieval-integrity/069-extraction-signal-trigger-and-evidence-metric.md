# M069 — Extraction-Signal Trigger and the M064 Evidence Metric

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: invariant (agent-facing signal)
Baseline: commit `aef3e19` on `release/v0.4.5`
Corrects: M064 WP2 (`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md`)
and its closure record (`plans/closure/agentic-retrieval-integrity/064-status.md`). The `render_suspected`
trigger does not fire on the page family that motivated it, and the record's live counts measure the
trust-framed payload rather than the extracted text.
Closure: `plans/closure/agentic-retrieval-integrity/069-status.md`

Decision authority: accepted ADR-0006 (keyless HTML retrieval is first-class); accepted ADR-0022
(agent-facing contract); `AGENTS.md` § Scraper Fidelity; `plans/003-planning-process.md` §7; the workstream
audit of 2026-12-01 revision 8.
References: `src/fetch/classify.rs`; `src/fetch/render/blocks.rs`; `src/mcp/tools/web_fetch.rs`;
`tests/web_fetch_integration.rs`; `architecture/fetch.md`; retained evidence
`~/eggsearch-evidence/2026-12-01/m064/`.

## Objective

Make the thin-page signal reach the pages it exists for, and make the extraction record measure the quantity
it names.

## Current implementation evidence

Read from the retained probes and raw bodies on 2026-12-01. `p2-quotes-js` is a script-mounted page: its
quotes exist only after scripting runs.

| Quantity | Value | Source |
|---|---|---|
| Extracted text | 23 characters (`Quotes to Scrape`, `Login`) | `p2-quotes-js-default.json` `document.text_chars_returned` |
| Payload `text` length | 104 characters, of which 81 are trust-framing markers | the same probe, `text` |
| Raw body | 5,808 bytes, 2 `<script` of 68 `<` tags | `raw-bodies.json` |
| Warnings | the trust advisory only | `structured_warnings` |
| `render_suspected` | absent | the same probe |
| `extraction_sparse` | absent; the DOM text is as thin as the extraction, so the ratio is near 1 | the same probe |

The trigger `carries_script_markers` (`src/fetch/classify.rs:92`) requires at least two `<script` tags **and**
a script share above a tenth of all `<` tags. This page is 2/68 = 0.029, so it stays silent. The second
detector on the path, `is_javascript_shell` (`classify.rs:105`), fires only on an explicit
`enable javascript`-class instruction, which a mounted page does not carry; so the page neither escalates nor
warns. M064's closure record names this as a known limitation and states that "the page that motivated the
signal still does not trigger it".

The same record reports six "extracted character counts": 1,782 / 104 / 8,355 / 4,034 / 11,914 / 3,767. The
probes' `document.text_chars_returned` values are 1,704 / 23 / 8,276 / 4,034 / 11,830 / 3,684. The differences
are the trust-framing markers (78 to 84 characters), so the recorded counts and the extracted-to-raw-body
ratios computed from them describe the framed payload, not the extracted text. On the thin page the
difference is a factor of 4.5.

## Contract and invariants

- The signal never escalates on the caller's behalf. `render_suspected` names `render: "browser"` and stops
  there; escalating would change cost without the caller asking.
- No second parse and no unbounded scan: the trigger reads inputs the extraction path already computed.
- No page-specific exception list and no domain rule. A trigger that names an origin is not accepted.
- Keep the nine advertised tools, twelve callable names, aliases, arguments, providers, default sets, error
  codes, and trust framing unchanged.
- A sparse extraction stays a warning, never an error, and the four scraper outcomes stay distinct.
- Tests stay keyless and network-independent; the live record is supplemental, never a gate.

## Work packages

### WP1 — Re-derive the trigger from inputs already on the path (P1, M)

Choose a test that separates "the page's content arrives after scripting" from "the page is complete", using
values the extraction path already has: extracted text length, the raw body's length, the script count, and
the DOM text length the extractor already measures for the sparse signal. State the rule and its floor in
`architecture/fetch.md`. Acceptance: the retained `p2` shape (23 characters from a 5,808-byte body carrying
two script tags, no gate instruction) emits `render_suspected: retry with render: "browser"`, and a complete
page of comparable size does not; measured on an in-repository fixture, not on the network.

### WP2 — Fixtures and behavioural tests (P1, S)

Add an in-repository fixture that reproduces the retained shape and a control page, and pin: the mounted page
warns, the complete page does not, the control stays byte-identical, and the warning payload stays under 300
characters. Extend `tests/web_fetch_integration.rs` and the unit tests beside the trigger; do not add a
suite. Acceptance: removing the new condition fails the mounted-page case with the missing warning named.

### WP3 — Correct the measured quantity (P2, S)

Record both quantities in every probe: `document.text_chars_returned` and the payload `text` length. Correct
M064's live-record table and its ratios to the extracted value, keeping the framed value beside it and stating
which is which; do not rewrite the record's history or delete its earlier numbers. Acceptance: every count in
the corrected table equals a field in a retained probe, and every ratio is recomputed from the extracted value
with its denominator named.

### WP4 — Re-take the six-page record (P2, S)

Re-take the six named pages under both render policies after WP1 lands, retain them under
`~/eggsearch-evidence/<date>/m069/` with probe identifier, date, version, and egress class, and record whether
the thin page now warns. A number that moves is reported as moved. Acceptance: the retained artifact shows
the mounted page's warning, and any page that still stays silent is recorded with its reason.

### WP5 — Documentation and closure (P3, S)

Update `architecture/fetch.md` (the trigger's rule and floor), `docs/tool-matrix.md` if it names fetch
warnings, and write `plans/closure/agentic-retrieval-integrity/069-status.md` with the requirement-to-evidence
matrix, the retained paths, and the gate. Update `plans/registry.md` and the roadmap in the same commit.

## Ordering and dependencies

WP1 first. WP2 follows so the fixture pins the delivered rule. WP3 is independent and may run first. WP4
depends on WP1 and WP2. WP5 last. Dependencies: hard — none. Interface — M055 (closed), M064 (closed), M059
(closed), ADR-0006 (accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::'
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
python3 packaging/check-planning-consistency.py
git diff --check
```

## Acceptance criteria

- A script-mounted page with the retained `p2` shape emits `render_suspected` naming `render: "browser"`,
  and a complete page does not.
- The trigger adds no parse, no scan beyond an existing bound, no dependency, and no domain rule.
- The live record reports extracted characters and framed payload length as separate quantities, and its
  ratios are recomputed from the extracted value.
- The re-take is retained outside the repository and is named by path in the closure record.
- `make check` and the planning consistency check pass on the candidate.

## Stop conditions and non-goals

Stop and register a decision if the trigger needs a per-page exception, a new dependency, a second parse, an
advertised argument, or a change to cost behaviour; if it cannot be made to fire on the retained shape without
firing on every page; or if a representation cannot carry the warning without ceasing to be that
representation.

This plan does not reopen M064's delivered packages, does not change the block walk's output shape or the
content-root selection, and does not change budgets or the nine tools.

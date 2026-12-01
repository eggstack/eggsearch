# M067 — Caller Character Budget Enforcement

Status: ready
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: invariant (corrective program; remainder of M065's WP8 tail)
Baseline: to be named at execution, on `release/v0.4.5`
Corrects: M065, `plans/implementation/agentic-retrieval-integrity/065-agent-facing-payload-economy-remainder-second-pass.md`, whose
WP8 tail — "caller character budgets on the container path" — could not be delivered because the
measurement showed the budget does not bind returned readable text for HTML either. M065's closure
record states the reproduction and hands the decision here.
Closure: `plans/closure/agentic-retrieval-integrity/067-status.md`

Decision authority: accepted ADR-0022 (agent-facing contract); `plans/003-planning-process.md` §7
(corrective work is a new plan, never an amendment to a closed milestone); M065's recorded stop
condition.
References: `plans/closure/agentic-retrieval-integrity/065-status.md`;
`plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md`;
`src/fetch/budget.rs`; `src/mcp/tools/web_fetch.rs`; `src/mcp/tools/batch_fetch_item.rs`;
`src/fetch/projection.rs`; `architecture/mcp.md`; `docs/tool-matrix.md`.

## Objective

Make the character budget a caller sets actually bound the readable text the caller receives, on
every representation and at every detail level, without breaking the pagination window the same
caller uses to address a long document.

## Current implementation evidence

Measured on 2026-12-01 against a network-free fixture of fourteen paragraphs carrying 1,234
characters of visible text:

| Call | Returned readable text |
|---|---|
| `web_fetch` `max_chars: 50` | 695 |
| `web_fetch` `max_chars: 100` | 695 |
| `web_fetch` `max_chars: 183` | 695 |
| `web_fetch` `max_chars: 500` | 695 |
| `web_fetch` `max_chars: 1000` | 695 |
| `web_fetch` `max_chars: 2000` | 1234 |
| `web_fetch` `limit: 183` | 183 |
| `web_fetch` `max_chars: 183, limit: 183` | 183 |
| `batch_fetch` `max_chars_per_item: 183` (brief, compact, standard, diagnostic) | 695 at every level, `truncated: false` |

`FetchBudgets::resolve` puts the requested value in `window_chars`, and
`project_document_text` bounds the rendered text with `window_chars`. The observed numbers say the
window reaching the projection is not the caller's value, while `limit` does reach it. Extraction
reports `document.text_truncated: true` in the same responses that return 695 characters, so the
caller is told a bound was applied while receiving text that exceeds the budget it set.

## Contract and invariants

- Keep the nine advertised tools, twelve callable names, aliases, accepted argument sets, error
  codes, providers, default sets, response fields, and trust framing unchanged unless a decision in
  WP1 says otherwise; a change to either of those needs its own stop condition to be lifted.
- Do not lower a default budget. M039's emitted-payload accounting stays fixed; this plan makes a
  caller's explicit request bind, it does not shrink what a caller who asks for nothing receives.
- Keep `offset`/`limit` document pagination working for `web_fetch` and for `batch_fetch`'s
  `ItemDocumentWindow`. A text bound that silently disables paging is not an improvement.
- Keep the truncation signal honest: a response that returns less than the document must say so, and
  a response that returns everything must not claim a cut.
- Tests stay keyless and network-independent, using in-repository fixtures and local mock servers.

## Work packages

### WP1 — Decide which argument is the caller's text bound (P1, S)

State, in `architecture/mcp.md` and `docs/tool-matrix.md`, what `max_chars` means, what `limit`
means, and which one promises that returned readable text stays inside a caller request. If the
answer is "`max_chars` bounds the render and `limit` only pages within it", record that as the
contract. If the answer is "only `limit` bounds the render", then `max_chars` must stop advertising
a text bound and `batch_fetch`'s `max_chars_per_item` must be renamed in the documentation rather
than silently re-pointed. Acceptance: one named owner argument, one sentence a caller can act on,
and the choice recorded with the measurement above as its basis.

### WP2 — Make the chosen bound bind (P1, M)

Thread the chosen value into the projection so `project_document_text` and `project_parts_text`
receive the caller's window rather than a broader one, for text, HTML, PDF, and container
documents. Acceptance: with the fixture above, a 183-character request returns at most 183 characters
of readable text for each representation and each of the four detail levels, and the truncation flag
is set exactly when something was dropped.

### WP3 — Keep pagination coherent (P2, S)

`web_fetch`'s `offset`/`limit` and `batch_fetch`'s `ItemDocumentWindow` must keep addressing the
document after WP2, and a windowed request must report its window. Acceptance: a paged sequence
returns contiguous, non-overlapping text, the sum of pages does not exceed the document, and a page
never exceeds the bound WP1 named.

### WP4 — Tests and the honest truncation signal (P2, S)

Extend the behavioral suites rather than adding a new one: the bound matrix belongs with
`batch_fetch_retrieval` and `web_fetch_integration`, the pagination coherence with the same, and
pure window arithmetic with `proptest` if a helper carries it. Acceptance: the matrix in WP2 is
pinned for HTML, PDF, and a container document; a document shorter than the bound is returned whole
with no truncation flag; a document longer than the bound reports the cut.

### WP5 — Documentation and the tool matrix (P3, S)

Update `docs/tool-matrix.md`, `architecture/mcp.md`, `docs/config.md` where the budget defaults are
described, and the `max_chars` and `max_chars_per_item` descriptions in the advertised schema if WP1
changes what they promise. Keep the advertised fingerprint stable unless WP1 requires a change, in
which case the re-pin is recorded with both values.

## Ordering and dependencies

WP1 first, because WP2 cannot choose a target without it. WP3 follows WP2 because pagination has to
be re-proved against the new bound. WP4 and WP5 last. Dependencies: hard — none. Interface — M039
(closed), M042 (closed), M063 (conditionally closed), M065 (conditionally closed), ADR-0022
(accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

- The argument that bounds returned readable text is named once and behaves the same for text, HTML,
  PDF, and container documents at brief, compact, standard, and diagnostic detail.
- The measurement table above is reproduced as a test for every representation, not only for HTML.
- Pagination stays coherent and a windowed response reports its window.
- No default budget is lowered and M039's accounting is unchanged.
- `make check` and the planning consistency check pass on the candidate.
- A closure record at `plans/closure/agentic-retrieval-integrity/067-status.md` records the
  candidate, the requirement-to-evidence mapping, the gates, deviations, and residual risk.

## Stop conditions and non-goals

Stop and register a decision if the bound cannot be made to bind without changing an accepted
argument's meaning for existing callers, or if making it bind requires lowering a default. Stop if a
representation cannot honour a bound without ceasing to be that representation.

This plan does not reopen M065's delivered packages, does not change retrieval behaviour, does not
touch extraction fidelity, and does not add an inference path.

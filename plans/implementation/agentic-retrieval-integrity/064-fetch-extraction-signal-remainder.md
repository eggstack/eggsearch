# M064 — Fetch Extraction Signal Remainder

Status: closed
Date: 2026-12-01
Outstanding condition (discharged 2026-12-01): the six-page live record was written to a temporary path
that does not retain it; M066 re-took and durably retained it at `~/eggsearch-evidence/2026-12-01/m064/`.
Subsystem: agentic retrieval integrity
Milestone class: invariant (corrective program; remainder of M055)
Baseline: commit `9e369b5` on `release/v0.4.5`
Corrects: M055, `plans/implementation/agentic-retrieval-integrity/055-fetch-extraction-completeness-correctives.md`, whose packages
WP0, WP2, and WP3 were delivered in part and whose closure evidence was never completed. M055's own
status table names each of them.
Closure: `plans/closure/agentic-retrieval-integrity/064-status.md`

Decision authority: accepted ADR-0006 (keyless HTML retrieval is first-class); ADR-0022 (agent-facing
contract); `AGENTS.md` § Scraper Fidelity; `plans/003-planning-process.md` §7; user approval of the
2026-12-01 scope decision to close the outstanding milestone scope.

References: `plans/implementation/agentic-retrieval-integrity/055-fetch-extraction-completeness-correctives.md`;
`plans/closure/agentic-retrieval-integrity/055-status.md`; `architecture/engines.md` § Scraper Fidelity;
`src/fetch/render/blocks.rs`; `src/core/warning.rs`; `tests/web_fetch_integration.rs`.

## Objective

Deliver the extraction-signal packages M055 did not. M055 made a container or inline body text
visible and made a selector root produce blocks; it did not finish the signal that tells a caller
the content is missing, and it did not complete its own closure evidence.

## Contract and invariants

- Keep the nine advertised tools, twelve callable names, aliases, accepted arguments, error codes,
  providers, default sets, and trust framing unchanged.
- Keep the four scraper outcomes distinct and keep the three fetch outcomes distinct. A sparse
  extraction is a warning, not an error.
- A warning names what the caller can do. `render_suspected` names `render: "browser"` as the
  retry and never escalates on its own, because escalating would change cost without the caller
  asking.
- No second parse of the document and no unbounded scan. Every estimate stays inside the existing
  bounds.
- Tests stay keyless and network-independent; the live record is supplemental.

## Work packages

### WP0 remainder — Duplicate-emission property (P1, S)

Add the property test M055 recorded as outstanding: over a randomly nested `div`/`span` tree, no
text node is emitted twice. The walk already skips a nested selector root; this package pins the
property that no other path duplicates a text run.

### WP2 remainder — `render_suspected` for the auto policy (P1, S)

`WarningCode::RenderSuspected` exists and is mapped, but nothing emits it. When the resolved
render policy is `auto`, the HTTP text is below the floor, and the document carries script
markers, emit `render_suspected` naming `render: "browser"` as the retry. The signal is
deliberately not an escalation. The floor is chosen from the control pages and recorded in the
closure, not from the failing page. Acceptance: a script-dependent page under `auto` emits
`render_suspected` while the static page does not; the complete pages in the HTML corpus do not;
the warning payload stays under 300 characters.

### WP3 remainder — Browser status parity test (P2, S)

The browser transport now classifies a non-success status before extraction, but the parity test
against the HTTP transport was not written. Add the fixture case: a `404` under `render:
"browser"` is `ok: false` with the same status and the same error text as the HTTP transport,
a `200` page is unchanged, and a `404` with `continue_on_error: false` still fails the call.

### WP4 remainder — Closure evidence (S)

Complete the live record M055 required and did not produce: the five named pages — the quote
scrape fixture, Hacker News, `lobste.rs`, the Wikipedia HTTP page, and a GitHub repository — with
the extracted character count, the marker counts, whether `extraction_sparse` fired, and the
control-page ratios that justify the chosen threshold. The record is retained under a named path
outside the repository with its probe identifiers enumerated, per `plans/003-planning-process.md`
§2.5. A page that cannot be reached is written as unverified, never cited as evidence.

## Ordering and dependencies

WP0, WP2, and WP3 are independent of each other; WP4 depends on WP2, because the control-page
ratios justify the floor the signal uses. Dependencies: hard — none. Interface — M055
(conditionally closed), M059 (closed), ADR-0006 (accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::render'
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

- No text node is emitted twice over a randomly nested `div`/`span` tree.
- A script-dependent page under `auto` emits `render_suspected` naming `render: "browser"`, and
  no complete page does.
- The browser and HTTP transports classify the same `404` identically.
- The chosen `extraction_sparse` threshold is recorded with the control-page ratios that justify
  it, and the five-page live record is retained outside the repository with its identifiers
  enumerated, or written as unverified with the reason.
- `make check` and the planning consistency check pass on the candidate.
- A closure record at `plans/closure/agentic-retrieval-integrity/064-status.md` records the
  candidate SHA, the requirement-to-evidence mapping, the gates, deviations, and residual risk.

## Stop conditions and non-goals

Stop and register a separate decision if a package requires a new tool, alias, accepted argument,
provider, default set, error code, or trust-framing change. Stop if the signal needs a page-specific
exception list, and reconsider the signal instead of special-casing domains.

This plan does not reopen M055's delivered packages, does not change the block walk's output
shape, and does not change the content-root selection.

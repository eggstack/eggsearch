# M055 Closure — Fetch Extraction Completeness and Render-Path Status Correctives

Status: conditionally closed
Date: 2026-12-01
Candidate: commit `c86d3a69f9553ba8c852a77223100e739963a5bb` ("fix: complete M054 and M055 retrieval integrity corrections"), on `release/v0.4.5`
Plan: `plans/implementation/agentic-retrieval-integrity/055-fetch-extraction-completeness-correctives.md` (now `conditionally closed`; this record closes the delivered scope)
Baseline: commit `32621b7`
Corrects: nothing closed. A corrective program against the 2026-11-26 live trial.
Outstanding condition: the packages this plan did not deliver are delivered by the registered follow-up plan
`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md` (M064, `ready`
when this record was written; `closed` since 2026-12-01).

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP0 | The default walk emits body text that is not inside a recognised block tag, exactly once | `src/fetch/render/blocks.rs` emits text runs that are direct children of an unrecognised container, interleaved with recursion into element children, so a `div class="card"` holding `span`s produces paragraphs. A committed fixture asserts every marker exactly once, the `aside` excluded, and no `extraction_sparse` on a complete page. A nested selector root is walked once. | Pass |
| WP1 | An include selector matching an inline or container element produces text; a matched-but-empty selector is reported | Include-selector roots of any element type produce text through the same walk; a matched-but-empty selector emits `selector_no_blocks`; the tests cover `.card-title`, `.card`, `li`, `p`, and an empty element. | Pass |
| WP2 | One typed warning reports a disproportionate extraction, measured against the same content root | `extraction_sparse` and `selector_no_blocks` are typed codes. The bounded DOM-text estimate (100k character ceiling) is measured against the same content root the walk uses and only for unscoped extraction, with a 5% threshold and the negative case asserted on a complete page; a matched-but-empty selector emits `selector_no_blocks` alone. The review correction is applied: the denominator comes from `select_content_root`, and the ratio is evaluated only when no include selector scoped the extraction. | Pass, recorded deviation |
| WP3 | The browser transport classifies a non-success status before extraction | `BrowserFetchError::HttpStatus` plus a gate after challenge resolution and before DOM extraction, mapped to the HTTP transport's exact shape (`upstream_failed: http_status: HTTP error: 404`). Challenge and script-wall pages keep precedence, and a unit test pins the mapping. | Pass |
| WP4 | `representation` names the content class | `representation` publishes `pdf_text` for PDF text and `document` for container documents including CSV, `html` is documented as including the browser-rendered DOM, the field doc states the mapping, and `docs/tool-matrix.md` documents it. | Pass |
| WP0 remainder | A property test proving no text node is emitted twice over a randomly nested `div`/`span` tree | Not delivered. | Outstanding, M064 |
| WP2 remainder | `render_suspected` for the `auto` policy, naming `render: "browser"` as the retry without escalating | Not delivered. `WarningCode::RenderSuspected` exists and is mapped in `src/core/warning.rs`, but nothing emits it: a script-dependent page under `auto` still returns its shell without a signal. | Outstanding, M064 |
| WP3 remainder | The browser-fixture `404` parity test through the injected-browser harness | Not delivered. | Outstanding, M064 |
| WP4 remainder | The five-page live re-trial and the control-page ratio table that justify the `extraction_sparse` threshold | Not delivered. | Outstanding, M064 |

## Recorded deviations

- **The `extraction_sparse` denominator was corrected during review.** `bounded_dom_text_chars` started at `<body>` while the extraction walked the selected content root, so `div`-based chrome outside `<main>` inflated the denominator and any selector-scoped extraction could be reported as a structural break. The denominator now comes from `select_content_root`, and the ratio is evaluated only when no include selector scoped the extraction.
- **The threshold was not chosen from the failing page.** The 5% threshold and the 100k character estimate ceiling are asserted on the complete page as a negative case, and the control-page ratios are the evidence M064 must record.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. 103 test-binary results reported `ok`, 0 failed.
- Focused suites: `web_fetch_integration` and the `fetch::render` module tests pass, including the fixture marker-count assertions and the `selector_no_blocks` case.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the 2026-11-26 live trial measured the extraction defects this plan corrects, including `quotes.toscrape.com` returning 115 characters for a page with ten quote blocks. That trial's transcript was not retained under a named path outside the repository, so under `plans/003-planning-process.md` §2.5 it is written as unverified and is not cited as evidence here. The five-page re-trial this plan requires was never produced, which is recorded as an outstanding package rather than as a met criterion.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched, and no fingerprint re-pin was needed.
- The block walk's output shape and the content-root selection are unchanged, and no dependency was added.
- The extraction outcomes stay distinct: a sparse extraction is a warning, not an error, and a failed extraction still fails.
- `render_suspected` is not an escalation. Nothing escalates to the browser on the caller's behalf without the caller asking, because that would change cost silently.
- The `extraction_sparse` signal has no page-specific exception list.

## Known limitations

- A script-dependent page under `render: "auto"` still returns its shell with no signal that the content is missing. That is the gap M064 owns, and it is a P1 the caller can still detect only by noticing the empty payload.
- The `extraction_sparse` threshold is asserted but not yet justified by a recorded control-page ratio table.
- The duplicate-emission property is covered by fixtures but not by a property test over random nesting.

## Recommendation

Conditionally closed. The delivered scope is closed with the evidence above. The outstanding condition is
named: the packages recorded as outstanding above are delivered by
`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md` (M064).
M064 was `ready` when this record was written and was promoted to `closed` on 2026-12-01, so
`plans/registry.md` and the roadmap register it that way now. The label on this record is a registry
status decision and was not taken here.

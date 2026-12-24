# M055 Closure — Fetch Extraction Completeness and Render-Path Status Correctives

Status: closed
Date: 2026-12-01
Candidate: commit `966a3bd` on `release/v0.4.5` — the last commit that changes code, at which the canonical
gate is green, and where the packages M064 carried are accepted; the scope this record's own plan
delivered landed at `c86d3a69f9553ba8c852a77223100e739963a5bb` ("fix: complete M054 and M055 retrieval
integrity corrections"), where the gate was green with 103 test-binary results
Plan: `plans/implementation/agentic-retrieval-integrity/055-fetch-extraction-completeness-correctives.md` (now `closed`; this record closes it)
Baseline: commit `32621b7`
Corrects: nothing closed. A corrective program against the 2026-11-26 live trial.
Outstanding condition (discharged 2026-12-01): the packages this plan did not deliver were delivered by
`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md` (M064, `closed`),
and the live record is retained at `~/eggsearch-evidence/2026-12-01/m064/`. The label was lifted from
`conditionally closed` to `closed` by the registry owner on 2026-12-01; the promotion changes no code.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP0 | The default walk emits body text that is not inside a recognised block tag, exactly once | `src/fetch/render/blocks.rs` emits text runs that are direct children of an unrecognised container, interleaved with recursion into element children, so a `div class="card"` holding `span`s produces paragraphs. A committed fixture asserts every marker exactly once, the `aside` excluded, and no `extraction_sparse` on a complete page. A nested selector root is walked once. | Pass |
| WP1 | An include selector matching an inline or container element produces text; a matched-but-empty selector is reported | Include-selector roots of any element type produce text through the same walk; a matched-but-empty selector emits `selector_no_blocks`; the tests cover `.card-title`, `.card`, `li`, `p`, and an empty element. | Pass |
| WP2 | One typed warning reports a disproportionate extraction, measured against the same content root | `extraction_sparse` and `selector_no_blocks` are typed codes. The bounded DOM-text estimate (100k character ceiling) is measured against the same content root the walk uses and only for unscoped extraction, with a 5% threshold and the negative case asserted on a complete page; a matched-but-empty selector emits `selector_no_blocks` alone. The review correction is applied: the denominator comes from `select_content_root`, and the ratio is evaluated only when no include selector scoped the extraction. | Pass, recorded deviation |
| WP3 | The browser transport classifies a non-success status before extraction | `BrowserFetchError::HttpStatus` plus a gate after challenge resolution and before DOM extraction, mapped to the HTTP transport's exact shape (`upstream_failed: http_status: HTTP error: 404`). Challenge and script-wall pages keep precedence, and a unit test pins the mapping. | Pass |
| WP4 | `representation` names the content class | `representation` publishes `pdf_text` for PDF text and `document` for container documents including CSV, `html` is documented as including the browser-rendered DOM, the field doc states the mapping, and `docs/tool-matrix.md` documents it. | Pass |
| WP0 remainder | A property test proving no text node is emitted twice over a randomly nested `div`/`span` tree | Delivered by M064: a proptest over a randomly nested `div`/`span` tree asserts each text node exactly once. | Pass, delivered by M064 |
| WP2 remainder | `render_suspected` for the `auto` policy, naming `render: "browser"` as the retry without escalating | Delivered by M064: the signal is emitted under `auto` when the HTTP text is below the floor and the DOM carries script markers, and it names `render: "browser"` as the retry without escalating. | Pass, delivered by M064 |
| WP3 remainder | The browser-fixture `404` parity test through the injected-browser harness | Delivered by M064: the injected-browser fixture asserts that a `404` under `render: "browser"` reports `ok: false` with the same status and error text as the HTTP transport. | Pass, delivered by M064 |
| WP4 remainder | The five-page live re-trial and the control-page ratio table that justify the `extraction_sparse` threshold | Delivered by M064 and retained at `~/eggsearch-evidence/2026-12-01/m064/`: six named URLs under both render policies, with extracted characters, raw-body tag counts, and `extraction_sparse` and `render_suspected` per probe. The warning payload carries `text_chars`, `dom_text_chars`, and `ratio` (`src/fetch/render/blocks.rs:173`), but the signal did not fire on any control page, so no payload ratio was captured; the record's ratio column is `extracted_to_raw_ratio`, which uses the raw body as its denominator. On that measure three of the six pages sit below the 5% floor (0.0118, 0.0179, 0.0195) while `extraction_sparse` is false on every one. | Pass, recorded deviation |

## Recorded deviations

- **The `extraction_sparse` denominator was corrected during review.** `bounded_dom_text_chars` started at `<body>` while the extraction walked the selected content root, so `div`-based chrome outside `<main>` inflated the denominator and any selector-scoped extraction could be reported as a structural break. The denominator now comes from `select_content_root`, and the ratio is evaluated only when no include selector scoped the extraction.
- **The threshold was not chosen from the failing page.** The 5% threshold and the 100k character estimate ceiling are asserted on the complete page as a negative case. The control evidence M064 retained is the classifier's own verdict — `extraction_sparse` false on six live pages — rather than a recorded calibration: the payload ratio is published only when the signal fires, and the record's `extracted_to_raw_ratio` column uses the raw body as its denominator, so no recorded number calibrates the floor directly.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on `c86d3a6` for the scope this plan delivered. 103 test-binary results reported `ok`, 0 failed. The remainder was accepted on `966a3bd` through M064's gate run (105 `test result: ok`, 0 failed).
- Focused suites: `web_fetch_integration` and the `fetch::render` module tests pass, including the fixture marker-count assertions and the `selector_no_blocks` case.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the 2026-11-26 live trial measured the extraction defects this plan corrects, including `quotes.toscrape.com` returning 115 characters for a page with ten quote blocks. That trial's transcript was not retained under a named path outside the repository, so under `plans/003-planning-process.md` §2.5 it is written as unverified and is not cited as evidence here. The five-page re-trial this plan requires was not produced here; M066 WP3 produced and retained a six-page re-trial at `~/eggsearch-evidence/2026-12-01/m064/`, with the ratio caveat recorded under WP4.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched, and no fingerprint re-pin was needed.
- The block walk's output shape and the content-root selection are unchanged, and no dependency was added.
- The extraction outcomes stay distinct: a sparse extraction is a warning, not an error, and a failed extraction still fails.
- `render_suspected` is not an escalation. Nothing escalates to the browser on the caller's behalf without the caller asking, because that would change cost silently.
- The `extraction_sparse` signal has no page-specific exception list.

## Known limitations

- A script-dependent page under `render: "auto"` can still return its shell with no signal: `render_suspected` fires on a script share above one tenth, and the thin script-rendered page in the retained record carries two script tags out of 68, so it produced neither `render_suspected` nor `extraction_sparse` on either policy run. M064's record carries the same limitation.
- The `extraction_sparse` threshold is exercised on six live control pages, but no recorded number calibrates it: the payload ratio is published only when the signal fires, and the retained ratio column is extracted-to-raw rather than extracted-to-bounded-DOM-text.
- The duplicate-emission property is covered by fixtures and, since M064, by a proptest over random nesting.

## Recommendation

Closed. The delivered scope is closed with the evidence above, and the packages recorded as outstanding
were delivered by `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md`
(M064), which is `closed` too. The live record is retained at `~/eggsearch-evidence/2026-12-01/m064/` over
six named URLs and both render policies, so the condition the label named is met, and the registry owner
lifted the label from `conditionally closed` to `closed` on 2026-12-01. One deviation is recorded rather
than smoothed over: the retained ratio column is extracted-to-raw, so the control evidence for the 5%
floor is the classifier's non-sparse verdict on six real pages rather than a recorded calibration.

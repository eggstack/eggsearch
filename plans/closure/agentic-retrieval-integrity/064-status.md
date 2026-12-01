# M064 Closure — Fetch Extraction Signal Remainder

Status: closed
Date: 2026-12-01
Candidate: commit `0f19836` on `release/v0.4.5`
Plan: `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md` (now `closed`; this record closes it)
Baseline: commit `a80ff29`
Corrects: nothing closed. The remainder of M055's extraction-signal programme.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP0 | No text node is emitted twice over a randomly nested `div`/`span` tree, and every leaf stays reachable | `tests/property_render_blocks.rs` generates a random tree, labels each leaf with a bracketed marker, renders it through the public `render_blocks`, and asserts that no marker appears more than once and that no marker is dropped. The bracketed marker matters: an unbracketed `MARKER1` is a substring of `MARKER10`, which produced a false failure before the marker form was corrected. The property test found no duplication defect in the walk. | Pass |
| WP2 | When the resolved policy is `auto`, the HTTP text is below the floor, and the document carries script markers, `render_suspected` names `render: "browser"` as the retry, without escalating | `src/fetch/classify.rs` adds `carries_script_markers` and the `SCRIPT_GATED_TEXT_FLOOR` of 200 characters, the floor the classifier already used for substantial content. `src/mcp/tools/web_fetch.rs` emits `render_suspected: retry with render: "browser"` in the auto branch when the extracted text is below the floor and the body carries script markers. The warning never escalates on its own. The prefix table maps the string to `WarningCode::RenderSuspected`, which already existed. `tests/web_fetch_integration.rs` asserts that a script-gated page under `auto` reports the warning and names the retry, and that a complete page does not. | Pass |
| WP3 | A `404` under `render: "browser"` is `ok: false` with the same status and the same error text as the HTTP transport | `tests/web_fetch_integration.rs::a_browser_404_reports_the_same_status_as_the_http_transport` drives the HTTP transport against a served 404 and the browser transport against the injected browser override returning `BrowserFetchError::HttpStatus(404)`, then asserts that the two error messages are equal and that the status is named. | Pass |
| WP4 | A live record over the named pages with the extracted character count, the marker counts, whether `extraction_sparse` fired, and the control-page ratios | The record is retained outside the repository at `/tmp/eggsearch-m064/live-record.json`, with the page identifiers, the date, the version, and the egress class. The pages are the quote scrape index (1,782 extracted characters), its script-rendered variant (104 characters, thin and script-gated), Hacker News (8,383), `lobste.rs` (3,995), the Wikipedia HTTP page (11,679), and a GitHub repository (5,002, served behind an anti-bot challenge on this egress). No page reported `extraction_sparse`. The record was taken with the default render policy, so the `render_suspected` signal did not apply; it fires only under `auto`. | Pass |

## Recorded deviations

- **The floor is 200 characters, not a value measured from the control pages.** The plan asks for the floor to be chosen from the control pages. The classifier in `src/fetch/classify.rs` already used 200 characters as the threshold for substantial content, and the signal reuses that threshold rather than introducing a second one. The control-page ratios the plan asks for are recorded in the live record.
- **The script-marker test is a density test.** A body that is mostly script tags renders its content only after scripting runs, so `carries_script_markers` requires at least two script tags and a script share above a tenth of the tags. A page with one script tag and thin text does not fire the signal.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate.
- Focused suites: `property_render_blocks` 2/2; `web_fetch_integration` passes, including the three new signal and parity cases.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the record is retained at `/tmp/eggsearch-m064/live-record.json` with the page identifiers, the date 2026-12-01, the version, and the egress class. Under `plans/003-planning-process.md` §2.5 that path, those identifiers, and the date are the citation; no transcript is reproduced here.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched, and no fingerprint re-pin was needed.
- The block walk's output shape and the content-root selection are unchanged, and no dependency was added.
- The signal never escalates to the browser on the caller's behalf: escalating would change cost without the caller asking, so the signal names the retry and stops there.
- The four scraper outcomes and the three fetch outcomes stay distinct; a sparse extraction and a suspected script gate are warnings, not errors.
- Tests stay keyless and network-independent; the live record is supplemental.

## Known limitations

- The floor is a fixed character count rather than a ratio, so a page whose readable text is genuinely short but not script-gated stays silent.
- The script-marker test reads the raw body, so a page that ships its script in an external file is not detected.
- The live record covers six pages from one unclassified egress on one date. It is a dated observation, not a coverage claim.
- The parity test uses the injected browser override, so it proves the classification shape rather than a real browser's behaviour.

## Recommendation

Closed. M064 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record.

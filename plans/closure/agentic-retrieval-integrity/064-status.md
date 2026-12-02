# M064 Closure — Fetch Extraction Signal Remainder

Status: closed
Date: 2026-12-01
Candidate: commit `966a3bd` on `release/v0.4.5` — the last commit that changes code, at which
the canonical gate is green; M064's code landed in `0f19836`, and the commits between are test pins
and records
Plan: `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md` (now `closed`; this record closes it)
Baseline: commit `a80ff29`
Corrects: nothing closed. The remainder of M055's extraction-signal programme.
Outstanding condition (discharged, and the label lifted): WP4's live record was to be re-taken and
durably retained by `plans/implementation/agentic-retrieval-integrity/066-durable-live-evidence-retake-and-retention.md`
(M066, now `closed`). M066 WP3 re-took and retained the record at `~/eggsearch-evidence/2026-12-01/m064/`,
so the condition the label named is met. The milestone is `closed` from 2026-12-01 by the registry
owner's decision; the promotion is a status transition recorded in `plans/registry.md`, the roadmap, and
the workstream audit, and it changes no code and no evidence.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP0 | No text node is emitted twice over a randomly nested `div`/`span` tree, and every leaf stays reachable | `tests/property_render_blocks.rs` generates a random tree, labels each leaf with a bracketed marker, renders it through the public `render_blocks`, and asserts that no marker appears more than once and that no marker is dropped. The bracketed marker matters: an unbracketed `MARKER1` is a substring of `MARKER10`, which produced a false failure before the marker form was corrected. The property test found no duplication defect in the walk. | Pass |
| WP2 | When the resolved policy is `auto`, the HTTP text is below the floor, and the document carries script markers, `render_suspected` names `render: "browser"` as the retry, without escalating | `src/fetch/classify.rs` adds `carries_script_markers` and the `SCRIPT_GATED_TEXT_FLOOR` of 200 characters, the floor the classifier already used for substantial content. `src/mcp/tools/web_fetch.rs` emits `render_suspected: retry with render: "browser"` in the auto branch when the extracted text is below the floor and the body carries script markers. The warning never escalates on its own. The prefix table maps the string to `WarningCode::RenderSuspected`, which already existed. `tests/web_fetch_integration.rs` asserts that a script-gated page under `auto` reports the warning and names the retry, and that a complete page does not. | Pass |
| WP3 | A `404` under `render: "browser"` is `ok: false` with the same status and the same error text as the HTTP transport | `tests/web_fetch_integration.rs::a_browser_404_reports_the_same_status_as_the_http_transport` drives the HTTP transport against a served 404 and the browser transport against the injected browser override returning `BrowserFetchError::HttpStatus(404)`, then asserts that the two error messages are equal and that the status is named. | Pass |
| WP4 | A live record over the named pages with the extracted character count, the marker counts, whether `extraction_sparse` fired, and the control-page ratios | The observation was taken on 2026-12-01 with the default render policy over six pages: the quote scrape index (1,782 extracted characters), its script-rendered variant (104 characters, thin and script-gated), Hacker News (8,383), `lobste.rs` (3,995), the Wikipedia HTTP page (11,679), and a GitHub repository (5,002, served behind an anti-bot challenge on this egress); no page reported `extraction_sparse`. The record was written to `/tmp/eggsearch-m064/live-record.json`, a temporary directory, and **that path no longer holds the artifact**, so under `plans/003-planning-process.md` §2.5 those original numbers are the record's statement and not a verifiable citation. M066 WP3 re-took the extraction on 2026-12-01 through the MCP `web_fetch` tool and retained twelve probe files plus a consolidated record at `~/eggsearch-evidence/2026-12-01/m064/`. The re-take used these six page identifiers, which are the URLs this record can now be opened against: `https://quotes.toscrape.com/`, `https://quotes.toscrape.com/js/`, `https://news.ycombinator.com/`, `https://lobste.rs/`, `https://en.wikipedia.org/wiki/HTTP`, and `https://github.com/rust-lang/rust`. **The original six URLs were never recorded**, so the re-take is a fresh dated observation over the same six page families, not a replay of an identified set. Under the default render policy the re-take measured 1,782 characters for the quote-scrape index, 104 for its script-rendered variant, 8,355 for Hacker News, 4,034 for `lobste.rs`, 11,914 for the Wikipedia HTTP page, and 3,767 for the GitHub repository; the `render: "auto"` run measured the same six counts. Extracted-to-raw-body ratios were 0.1617, 0.0179, 0.2547, 0.0737, 0.0195, and 0.0118. No page reported `extraction_sparse` and no page reported `render_suspected`, so the thin script-rendered page did not clear the script-density floor. **Corrected by M069 WP3 on 2026-12-01:** the six counts stated above, and the ratios computed from them, are the framed payload's `text` length rather than the extracted text, and the ratio denominator is the decoded body length (`raw_chars`); the extracted values and the recomputed ratios are in § Record corrections below, which keeps the framed value beside the extracted one. | Pass (re-take retained; original record unverified) |

## Record corrections

M069 WP3 corrected this record's live-record metric on 2026-12-01 without rewriting its history: the
counts stated in WP4 are the framed payload length, and the extraction fact they were read as is
`document.text_chars_returned`. Both quantities are published beside each other here, and every ratio is
recomputed from the extracted value against the decoded body length (`raw_chars`), which is the
denominator the original ratios also used. Each figure equals a field in the retained probe named in
the row, and the raw-body fields come from `~/eggsearch-evidence/2026-12-01/m064/raw-bodies.json`.

| Probe | Extracted (`document.text_chars_returned`) | Framed payload (`text` length) | `raw_chars` | Extracted ÷ `raw_chars` | Framed ÷ `raw_chars` |
|---|---|---|---|---|---|
| `p1-quotes-index-default` | 1,704 | 1,782 | 11,021 | 0.1546 | 0.1617 |
| `p2-quotes-js-default` | 23 | 104 | 5,806 | 0.0040 | 0.0179 |
| `p3-hacker-news-default` | 8,276 | 8,355 | 32,805 | 0.2523 | 0.2547 |
| `p4-lobsters-default` | 3,966 | 4,034 | 54,727 | 0.0725 | 0.0737 |
| `p5-wikipedia-http-default` | 11,830 | 11,914 | 609,694 | 0.0194 | 0.0195 |
| `p6-github-repo-default` | 3,684 | 3,767 | 320,458 | 0.0115 | 0.0118 |

Two further corrections follow from the table. The thin page's framed payload is 4.5 times its
extracted text (104 against 23), so a ratio taken from the framed value overstates its extraction by
that factor. And `p4-lobsters` was stated as 4,034 extracted characters in the M069 audit that
requested this correction; the retained probe's extracted field is 3,966 and 4,034 is its framed
payload length, so the correction table is the authority and the audit's figure is corrected here.

## Recorded deviations

- **The floor is 200 characters, not a value measured from the control pages.** The plan asks for the floor to be chosen from the control pages. The classifier in `src/fetch/classify.rs` already used 200 characters as the threshold for substantial content, and the signal reuses that threshold rather than introducing a second one. The control-page ratios the plan asks for are recorded in the live record.
- **The script-marker test is a density test.** A body that is mostly script tags renders its content only after scripting runs, so `carries_script_markers` requires at least two script tags and a script share above a tenth of the tags. A page with one script tag and thin text does not fire the signal.
- **The original live record is unverified, and that is a retention defect rather than a measurement dispute.** The record was taken and written on 2026-12-01, but it was written to `/tmp`, which is outside the repository yet temporary. The path is empty on audit, which is why the milestone was `conditionally closed` rather than `closed` when this record was first written, and why the re-take was carried by M066 rather than performed here. M066 WP3 has since re-taken and retained the record (`~/eggsearch-evidence/2026-12-01/m064/`), which discharges that condition, and the label was lifted on 2026-12-01.
- **The re-take did not replay the original page set, because the original page set was never recorded.** The original record named six page families and their character counts but no URLs. The re-take fixes six concrete URLs and states them in the WP4 row, so the record is now openable. Four counts moved and are recorded as moved, with the original numbers left in place; the quote-scrape index and its script-rendered variant reproduced exactly at 1,782 and 104 characters.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate.
- Focused suites: `property_render_blocks` 2/2; `web_fetch_integration` passes, including the three new signal and parity cases.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence: the original record was written to `/tmp/eggsearch-m064/live-record.json`, which no longer holds it, so those numbers stay unverified above. No transcript is reproduced here.
- Live-trial evidence re-take, retained (M066 WP3): twelve `web_fetch` responses under `~/eggsearch-evidence/2026-12-01/m064/`, one JSON per probe named `<page>-<policy>.json`, each carrying `probe_id`, `date_utc` 2026-12-01, `server_version` `0.4.5`, `egress_class` `unclassified`, and the full MCP response; `six-page-record.json` consolidates the extracted character counts, the warning codes, the transport, the response detail, the cache status, and the raw-body marker counts that `raw-bodies.json` holds. Every probe used the MCP `web_fetch` tool over a client-owned `mcp stdio` server (`protocolVersion` 2025-06-18) and returned HTTP 200 with `transport: http` and `response_detail: compact`. The `auto` runs of the first four pages were served from the raw fetch cache (`cache_status: hit`), so they exercised the classifier on the same body rather than a second network fetch; the last two pages are `not_cacheable` and were fetched on both runs.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched, and no fingerprint re-pin was needed.
- The block walk's output shape and the content-root selection are unchanged, and no dependency was added.
- The signal never escalates to the browser on the caller's behalf: escalating would change cost without the caller asking, so the signal names the retry and stops there.
- The four scraper outcomes and the three fetch outcomes stay distinct; a sparse extraction and a suspected script gate are warnings, not errors.
- Tests stay keyless and network-independent; the live record is supplemental and never a gate.

## Known limitations

- The floor is a fixed character count rather than a ratio, so a page whose readable text is genuinely short but not script-gated stays silent.
- The script-marker test reads the raw body, so a page that ships its script in an external file is not detected.
- The live record covers six pages from one unclassified egress on one date. It is a dated observation, not a coverage claim. The retained artifact is M066's re-take; the earlier artifact was not retained, so only the re-take's numbers are verifiable. The milestone is `closed` on the re-take, not on the original record.
- The re-take's `auto` runs for the first four pages reused the raw body the default run fetched, so they exercise the classifier rather than a second network fetch. The two `not_cacheable` pages were fetched on both runs.
- The script-marker floor is a density test, so the thin script-rendered page produced neither `extraction_sparse` nor `render_suspected` on either policy run. The page that motivated the signal still does not trigger it.
- The parity test uses the injected browser override, so it proves the classification shape rather than a real browser's behaviour.

## Recommendation

Closed. The delivered scope is closed with the evidence above: the duplicate-emission property, the
`render_suspected` signal for the `auto` policy, and the browser-versus-HTTP `404` parity test all land on
the candidate. WP4's live record was written to a temporary path that no longer held it, so it was
recorded as unverified, and M066 — registered in `plans/registry.md` and the roadmap — re-took and
durably retained it on 2026-12-01 at `~/eggsearch-evidence/2026-12-01/m064/`. The condition the label
named is met by that retained artifact, and the promotion from `conditionally closed` to `closed` was
taken by the registry owner on 2026-12-01 as a status decision, recorded in `plans/registry.md`, the
roadmap, and the workstream audit. M064 is `closed` with one honest caveat it shares with every dated
observation in this workstream: the original artifact is gone, and the evidence is the re-take.

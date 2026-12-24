# M058 Closure — Live Sweep Defect Correctives

Status: closed
Date: 2026-12-01
Candidate: commit `fda6e62e2957e42bf3c7a60d39fec4a57385e7fe` on `release/v0.4.5`, merged as `4c95607`
Plan: `plans/implementation/agentic-retrieval-integrity/058-live-sweep-defect-correctives.md` (now `closed`; this record closes it)
Baseline: commit `9061bf8e4d04953d940fe13082c3f8587d548d6b`
Corrects: M003 (snapshot comparison), M009 (deferred task surface), M049 (non-success block classification). Those milestones remain closed with their own records.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | A container document's snapshot comparison is never reported as `same`; the projection prefers blocks, then parts, then the response text; an unavailable projection reports `snapshot_content_unavailable` | `src/fetch/projection.rs` adds `project_parts_text(parts, window_chars)`, which returns no text for no parts and otherwise joins the part texts with a blank line and bounds the result with the existing window. `src/fetch/snapshot/mod.rs` selects the projection in order: non-empty blocks, then non-empty parts, then `response.text`, and returns `snapshot_content_limit_exceeded` on a cut and `snapshot_content_unavailable` when no source carries text. The projection unit tests assert the blank-line join, the window cut, and the empty part list. `tests/snapshot_change.rs` covers the container document end to end. | Pass |
| WP2 | The observed Startpage block page reports `blocked`, and only the declared challenge markers may start a solve | `src/meta/engines/startpage.rs` adds `PageMarker::Text("Startpage Blocked")` to the block markers and declares `CHALLENGE_MARKERS` holding only the two Anubis selectors, which `is_challenge_page` consults. The new synthetic fixture `tests/fixtures/engines/startpage/blocked-search.html` carries the observed title; `tests/engine_parse_conformance.rs` asserts the `startpage` block fixture yields `EngineError::Blocked`, and `src/meta/engines/startpage_tests.rs` asserts the block page is not a challenge page while the existing Anubis fixture still is. `tests/fixtures/engines/README.md` records the fixture as a synthetic reconstruction whose title was observed live and whose body was not captured. | Pass |
| WP3 | No terminal task reports `"working"`; a task reports the message an operation publishes and nothing otherwise | `src/mcp/tasks.rs` no longer seeds a status message at spawn, and `src/mcp/server.rs` dropped the seeded message at its call sites. The task tests assert that a completed task reports `Completed` and no status message, that a cancelled task reports `Cancelled` and no status message, and that a task which publishes a phase message keeps that message while working. | Pass |
| Contract | Keep the nine advertised tools, twelve callable names, aliases, accepted argument sets, error codes, providers, default sets, response fields, and trust framing unchanged; no fingerprint re-pin | No tool, alias, argument, provider, default set, or advertised schema changed. `tests/mcp_tool_contract.rs` passes without a re-pin. | Pass |
| Contract | Keep the four scraper outcomes distinct; keep `snapshot_content_limit_exceeded` and `snapshot_content_unavailable`; do not migrate stored snapshot rows | The block page stays `EngineError::Blocked`, a drifted container stays `ParseFailed` with its bounded fingerprint, an empty state stays an empty list, and the two snapshot warning codes are the ones the plan names. No stored row was rewritten. | Pass |

## Deviations

- **None recorded.** Each package landed as the plan described it, and the fixture provenance is recorded in the fixture README rather than claimed as a capture.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. 103 test-binary results reported `ok`, 0 failed.
- Focused suites: `snapshot_change`, `engine_parse_conformance`, the startpage engine module, and the MCP task tests pass.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the 2026-11-30 live sweep of all twelve callable names produced the three findings this plan corrects. The findings are recorded in the plan's evidence table with the source locations they came from; the sweep transcript itself was not retained under a named path outside the repository, so under `plans/003-planning-process.md` §2.5 it is written as unverified and is not cited as evidence here. The deterministic regression tests are the gate for all three defects, and each fails on the baseline.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, arguments, error codes, providers, default sets, and trust framing are untouched, and the schema fingerprint is not re-pinned.
- Every Anubis solve path stays reachable, because only the declared challenge markers may start a solve.
- The four scraper outcomes and the three fetch outcomes stay distinct.
- A stored empty baseline is left until the next comparison overwrites it for that key; no row was migrated.
- Tests stay keyless and network-independent.

## Known limitations

- The Startpage block fixture is a synthetic reconstruction. The observed page's title was recorded live; its body was not captured, so the fixture reproduces the title and the structure, not the original bytes.
- The container-document snapshot fix projects the part texts, which is the same content the document carries. A document whose parts are empty and whose text is empty still reports `snapshot_content_unavailable`, which is the honest answer rather than a stored empty baseline.
- A terminal task now carries no status message at all unless an operation published one, so a caller that read `statusMessage` to learn the last phase sees nothing rather than a stale phase.

## Recommendation

Closed. M058 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record.

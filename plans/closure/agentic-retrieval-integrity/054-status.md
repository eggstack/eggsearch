# M054 Closure — Agent-Facing Payload Economy and Brief-Projection Correctives

Status: closed
Date: 2026-12-01
Candidate: commit `3f6b29f` on `release/v0.4.5` — the last commit that changes code or tests, at which the canonical gate is green end to end with 105 test-binary results reporting `ok` and none failing, and where the packages M063, M065, and M067 carried are accepted; the scope this record's own plan delivered landed at `c86d3a69f9553ba8c852a77223100e739963a5bb` ("fix: complete M054 and M055 retrieval integrity corrections"), where the gate was green with 103 test-binary results
Plan: `plans/implementation/agentic-retrieval-integrity/054-agent-facing-payload-economy-correctives.md` (now `closed`; this record closes it)
Baseline: commit `32621b7`
Corrects: nothing closed. A corrective program against the 2026-11-26 live trial.
Outstanding condition (discharged 2026-12-01): the packages this plan did not deliver were delivered by the
registered follow-up plan `plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md`
(M063, `closed`), by M065 for the packages M063 did not deliver, and by M067 for the caller character budget.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP0 | `brief` is a lossy view of a successful response, never a filter that removes the only evidence | `src/mcp/projection.rs` clips text to a 512-character floor and keeps the record; a record is removed only after clipping is exhausted, the removal is counted and named in `warnings` and in a typed `fetch_content_truncated` entry inside a reserved notice budget, inherited `omitted_count`/`output_truncated` survive re-projection, and `chars_returned`/`total_chars_returned` are recomputed from the emitted text. The review correction is applied: the omission notice also emits a typed `fetch_content_truncated` entry in `structured_warnings`, and 512 characters are reserved for the notice before the first record is removed. `tests/mcp_projection.rs` asserts it. | Pass |
| WP2 | The `provider_status` report is opt-in and bounded | `provider_status` gained `response_detail`; its `brief`/`compact` view is asserted under 6,000 characters, and `recipe_detail` advertises the `summary` default. The default payload is unchanged, because slimming the default broke 27 contract tests in `tests/provider_routing.rs` that encode the full diagnostic report. | Pass, recorded deviation |
| WP3 | The advertised schema describes `fetch.items` and agrees with the response | `output_schema` was rewritten against the keys the tools really return, `fetch.items` carries a description, the three selector-honest tool descriptions state their accepted forms, and the advertised surface was re-pinned to `d7968115e378f708` / 34,226 bytes (from `678e2a042ab5b39b` / 33,983). `tests/mcp_2026_protocol.rs` and `tests/mcp_tool_contract.rs` keep the `outputSchema` contract, restored after the reverted schema removal. | Pass, recorded deviation |
| WP4 | Failures are classified by cause, and hints are executable | `fetch_tool_error` classifies by cause — capability, caller, policy, interaction, upstream — the duplicated `HTTP error: 404 HTTP 404` text was collapsed, the `documents` rebuild hint was added, the browser-profile hint keys were corrected, and an unknown profile names `eggsearch browser-login <origin> --profile <name>`. | Pass, recorded deviation |
| WP5 | `recipe_detail`'s advertised default matches its behaviour, and the rejection names the accepted forms | `recipe_detail`'s default is aligned, `repo_search` names the accepted forms in its rejection and description, and `brief` is documented in `docs/tool-matrix.md`. | Pass, recorded deviation |
| WP6 | Scores, confidences, and timestamps are published in a stable form | `score` is published to four decimals, `completion_confidence` as its exact `f32` (rounding broke `core::workflow_coverage::tests::serialization_roundtrip`), timestamps keep source precision, and the sentinel-frame body is trimmed. | Pass, recorded deviation |
| WP7 | One browser render emits fewer than 20 stderr lines and under 4 KiB | `src/main.rs` adds a default filter directive targeting `chromiumoxide::handler`, composed with `RUST_LOG`. The directive was corrected to the module that actually emits the warning, and it is appended to `RUST_LOG` rather than replacing it. On macOS Chrome 157 one render measured 8 stderr lines / 1,415 bytes. `tests/browser_transport.rs::stdio_browser_render_stderr_is_bounded_by_default` launches the real MCP stdio binary and asserts the limits; it skips only when Chrome or Chromium is unavailable. | Pass |
| WP1 | One canonical representation per fetch item, with payload-ratio ceilings | Not delivered. | Outstanding, M063 |
| WP2 remainder | Default detail from `diagnostic` to `compact`, `retrieval_summary.dimensions` collapse, `suggested_fetches`/`next_actions` caps, `repo_map` default entries | Not delivered. | Outstanding, M063 |
| WP3 remainder | A `fetch` input schema at or under 6,000 characters, a full `tools/list` at or under 26,000 characters, and the build-variant assertion | Not delivered, and the plan's own record states why: the advertised surface is 34,226 bytes, a 243-byte increase rather than a reduction. Dropping `outputSchema` would have reached 30,229 bytes but deletes a contract enforced by `tests/mcp_2026_protocol.rs` and `tests/mcp_tool_contract.rs`, so it was reverted. The guards were raised to the new measured sizes, which is a ratchet increase, not a reduction. | Outstanding, M063 |
| WP4 remainder | The uniform rmcp deserialization envelope and its nine-tool test | Not delivered. | Outstanding, M063 |
| WP5 remainder | A local selector for `repo_map` | Not delivered. | Outstanding, M063 |
| WP6 remainder | One identifier per card, and warning deduplication, collapse, and severity | Not delivered. | Outstanding, M063 |
| WP8 | `max_chars_per_item` bounds PDF and container documents at every detail level, and successful PDF responses carry `total_pages` and `pages_returned` | Not delivered. | Outstanding, M063 |

## Recorded deviations

- **WP2's `provider_status` slimming is opt-in, not the default.** Slimming the default broke 27 contract tests in `tests/provider_routing.rs` that encode the full diagnostic report (`enabled`, `configured`, `health`, `workflow_recipes`, parse shape). The default payload is unchanged and the 6,000-character ceiling is asserted on `response_detail: "brief"`.
- **WP3 landed the fidelity half and not the size half.** The 26,000-character target is unmet, and the reason is recorded rather than the target quietly adopted.
- **WP6 publishes `completion_confidence` as its exact `f32`** instead of rounding to three decimals, because rounding broke `core::workflow_coverage::tests::serialization_roundtrip`. The exact `f32` is shorter than the widened `f64` and lossless.
- **`repo_map`'s default entry budget was lowered to 20 and then reverted.** The reduction dropped the README suggestion that `corpus_repo_map_returns_structure` asserts, and a map that stops suggesting the README is worse than the payload it saves.
- **`repo_search`'s rejection for a `symbol`-only request now names the accepted forms** while keeping the `invalid query:` prefix the corpus contract asserts, and the decision is made from the request shape rather than by substring-matching the validator's prose.
- **The WP7 filter directive was corrected twice** during review: it targeted `chromiumoxide::handler::websocket`, which is not a module in chromiumoxide 0.9.1, and `EnvFilter::try_from_default_env` discarded the directive whenever `RUST_LOG` was set. It now targets `chromiumoxide::handler` and is appended to `RUST_LOG`.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 at the scope this record's own plan delivered (`c86d3a6`). 103 test-binary results reported `ok`, 0 failed. The whole scope, M063's, M065's, and M067's packages included, is accepted at `3f6b29f`, where the gate reports 105 test-binary results `ok` and none failed.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the 2026-11-26 live trial that motivated this plan measured per-tool payload characters on the release binary with keyless defaults. That trial's transcript was not retained under a named path outside the repository, so under `plans/003-planning-process.md` §2.5 it is written as unverified and is not cited as evidence here. The plan's own status table carries the measured findings as its implementation record.

## Invariants held

- The advertised surface is unchanged apart from the one authorised re-pin to `d7968115e378f708`: nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched.
- No retrieval behaviour changed: the providers queried, the ranking, and the RRF fusion are untouched.
- M039's emitted-payload invariant did not move.
- The `documents` rebuild hint no longer lists `text/csv`, because CSV extraction works without the feature.
- `response_detail: "compact"` is labelled `compact`, not `brief`.
- Tests stay keyless and network-independent.

## Known limitations

- Six of the nine packages were only partly delivered here, and one acceptance target — the advertised schema size — is definitively unmet even after M065's compaction. M063 and M065 carried the remainder and M067 delivered the caller character budget, so the registry owner lifted this record's label from `conditionally closed` to `closed` on 2026-12-01; the unmet schema target stays recorded as a limitation rather than as an open condition.
- The `tools/list` size guard was raised rather than lowered, so the advertised surface is now larger than before this plan.
- `provider_status` still returns the full diagnostic report unless the caller opts into `response_detail`.
- The browser stderr bound depends on the page and the session, not only on the filter directive; the measured 8-line render is one page on one host.

## Recommendation

Closed. The delivered scope is closed with the evidence above, and the packages recorded as outstanding
were delivered by
`plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md` (M063),
by `plans/implementation/agentic-retrieval-integrity/065-agent-facing-payload-economy-remainder-second-pass.md`
(M065) for the packages M063 did not deliver, and by
`plans/implementation/agentic-retrieval-integrity/067-caller-character-budget-enforcement.md` (M067) for
the caller character budget. All three are `closed`, and the registry owner lifted this record's label
from `conditionally closed` to `closed` on 2026-12-01. The whole scope is accepted on `3f6b29f`, where
the canonical gate is green end to end, and the one unmet acceptance target — the advertised schema
size — is recorded as a limitation rather than hidden.

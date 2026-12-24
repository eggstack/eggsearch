# M063 Closure — Agent-Facing Payload Economy Remainder

Status: closed
Date: 2026-12-01
Candidate: commit `3f6b29f` on `release/v0.4.5` — the last commit that changes code or tests, at
which the canonical gate is green end to end with 105 test-binary results reporting `ok` and none
failing, and where the packages M065 and M067 carried are accepted; the scope this record's own plan
delivered landed in `0f19836`, with `966a3bd` the last commit that changes code for it
Plan: `plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md` (now `closed`; this record closes it)
Baseline: commit `a80ff29`
Corrects: nothing closed. The remainder of M054's payload-economy programme.
Outstanding condition (discharged 2026-12-01): the packages this plan did not deliver were delivered by the registered follow-up plan `plans/implementation/agentic-retrieval-integrity/065-agent-facing-payload-economy-remainder-second-pass.md` (M065, `closed`), and the caller character budget M065 left outstanding was delivered by `plans/implementation/agentic-retrieval-integrity/067-caller-character-budget-enforcement.md` (M067, `closed` on `3f6b29f`).

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | One canonical representation per fetch item; a web item's payload stays at or under 1.5x `chars_returned`; a repo item's at or under 1.6x; no duplicate body under the default detail | `src/mcp/projection.rs` keeps the document's structure — the kind, the outline, the metadata, the addressable parts — and drops the blocks and chunks that restate the item's text (`strip_duplicated_body`). A repo item no longer carries the full `lines` array. An addressed read, a focused read, and a repository span keep the structure they asked for (`item_asks_for_structure`). A container document keeps its parts, because its text does not carry them (`document_carries_own_content`). The representation survives the budget: `payload_chars` counts the projected response, and every emitted representation counts toward it. `tests/batch_fetch_retrieval.rs::a_web_item_payload_stays_within_the_canonical_representation_ratio` asserts the web item's payload stays at or under 1.5x its returned text and that the document carries no second copy of the body. | Pass |
| WP2 | The full-profile default moves from `diagnostic` to `compact`; `diagnostic` is the only detail carrying per-dimension telemetry | `ResponseDetail::from_opt_for_profile` maps the full profile to `Compact`. `collapse_retrieval_dimensions` reduces each dimension to its coarse state and adds `dimension_count` under the standard detail, so the per-dimension tables remain diagnostic-only. The default is documented in `docs/tool-matrix.md`, `docs/agent-workflows.md`, `docs/codegg-integration.md`, `docs/retrieval-quality-codegg-handoff.md`, and `architecture/mcp.md`. | Pass |
| WP2 remainder | `suggested_fetches` and `next_actions` are capped at their highest-priority entries with an explicit omitted count; `repo_map`'s default entry budget is lowered | Not delivered. | Outstanding, M065 |
| WP3 | The advertised schema shrinks toward 6,000 characters for `fetch` and 26,000 characters for `tools/list`, with the build-variant assertion and the advertised-versus-emitted key test | Not delivered. | Outstanding, M065 |
| WP4 | Every rejected call returns `{code, message, field, accepted, repair}`; the rmcp deserialization failure is routed through the `ToolError` seam | Not delivered. | Outstanding, M065 |
| WP5 | `repo_map` gains a local selector, or the forge-identity requirement is stated in the advertised description and in `docs/tool-matrix.md` | Not delivered. | Outstanding, M065 |
| WP6 | One identifier per card; one warning per fact; a typed code replaces its generic twin; a routine acknowledgement is informational; repeated identical warnings collapse with a count; the string list is the short form of the structured list | The warning half is delivered: `convert_fetch_warnings` maps the recognised prefixes to typed codes, `collapse_warnings` merges identical warnings into one entry with a `count`, and `warning_short_form` publishes the short string form. The fetch seam skips a converted warning whose typed code the response already reports, so the typed code replaces its twin, and `WarningCode::PdfPageSelectionApplied` is a `Notice` rather than a warning. `WarningCode::FetchWarning` no longer carries the boilerplate recommended action. The identifier half is not delivered: see the deviation. | Partly, M065 |
| WP8 | A successful PDF response carries `total_pages` and `pages_returned` | `src/mcp/tools/web_fetch.rs` publishes `total_pages` from the document's page count and `pages_returned` from the selected page metadata, both only when the response is a PDF. | Pass |
| WP8 remainder | `max_chars_per_item` bounds the readable text for PDF and container documents at every detail level, and the effective budget is recorded | Not delivered. | Outstanding, M065 |

## Recorded deviations

- **The plan says the standard detail omits `document` and `lines`; the implementation keeps the document and drops only the duplicated body.** Removing the whole document discarded the outline, the document kind, the metadata, and the addressable parts, none of which the item's text carries, and it removed the structure the budget's "degrade structure before text" rule degrades. The implementation instead publishes the body exactly once, in `text`, and keeps the document's structure. The plan's acceptance criteria — the payload ratios, the absence of a duplicate body, and loss-free `compact` and `brief` — are met under this rule, and the `document` survives for the callers that use it.
- **A container document keeps its document rather than losing it to the duplicate-body rule.** Its `text` is empty and its `parts` are the content, so the rule that drops a restated body would have dropped the answer. The rule is stated on the document's parts rather than on the response's representation, so it does not depend on which field names the representation.
- **The default-detail change moved five documentation statements, not one.** `docs/tool-matrix.md`, `docs/agent-workflows.md`, `docs/codegg-integration.md`, `docs/retrieval-quality-codegg-handoff.md`, and `architecture/mcp.md` each stated that an omitted detail is `diagnostic`. All five now state `compact`, and `diagnostic` is described as opt-in.
- **The identifier half of WP6 is not delivered.** The implementation removed a card's `stable_id` when it equalled the card's `id`, but `tests/extract_fetch_contract.rs` reads the card's stable identifier, and the stable identifier is the documented one. The change was reverted rather than the contract bent: a card still publishes both identifiers, and the package is carried by M065.
- **The budget-degradation test moved to the diagnostic detail.** The degradation rule drops the document's structure, and under the new default a fetch item no longer carries a duplicated body to degrade. The degradation path is therefore exercised where the structure exists, and the standard detail asserts that the body is published once.
- **The default-detail move required sixty-six test assertions to ask for the diagnostic detail.** The shipped default no longer carries `telemetry`, `error_context`, `routing_decision`, `workflow_coverage`, `document.blocks`, `document.chunks`, `lines`, or `code_context`, so every assertion that reads one of them now sets `response_detail: "diagnostic"` explicitly: seventeen in `tests/repo_workflow.rs`, twelve in `tests/research_workflow.rs`, two in `tests/security_workflow.rs`, twenty-seven in `tests/web_fetch_integration.rs`, six in `tests/web_search_integration.rs`, and two more in `tests/provider_request_contract.rs` and `tests/local_workspace_integration.rs`. The pins are pins, not workarounds: no production behaviour was bent to keep a test green, and the one case where a test and the surface disagreed — a card's stable identifier — was resolved by reverting the production change and moving the package to M065. The default representation is covered by `tests/batch_fetch_retrieval.rs::a_web_item_payload_stays_within_the_canonical_representation_ratio` and the projection fixtures.
- **The module ceiling forced the warning assembly out of `web_fetch.rs`.** The additions took `src/mcp/tools/web_fetch.rs` to 1,619 lines, past the 1,600-line ordinary ceiling enforced by `tests/static_guards.rs`. The warning assembly and the PDF pagination publication moved into `src/core/warning.rs` as public helpers, which restores the file under the ceiling without a ratchet entry and without a behavioural change.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 at the scope this record's own plan delivered (`966a3bd`), after the two assertion repairs this record lists in its deviations. The whole scope, M065's and M067's packages included, is accepted at `3f6b29f`, where the gate reports 105 test-binary results `ok` and none failed. All 105 test binaries reported `ok` and none reported a failure; the count is the number of `test result: ok` lines the gate prints, which is what makes this record's figure checkable, and the opt-in tests carrying `#[ignore]` stayed ignored by design.
- Focused suites: `batch_fetch_retrieval`, `mcp_projection`, `web_fetch_integration`, `property_render_blocks`, `repo_workflow`, `research_workflow`, `security_workflow`, `web_search_integration`, and `provider_request_contract` pass.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- No live probe: the delivered packages are deterministic and offline by construction.

## Invariants held

- The advertised surface is unchanged apart from the one fingerprint re-pin M054 already authorised: nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched.
- No retrieval behaviour changed: the providers queried, the ranking, and the RRF fusion are untouched.
- M039's emitted-payload invariant did not move. Every emitted representation still counts toward `payload_chars` and the per-item budget.
- An explicit `response_detail` always wins over the default.
- The diagnostic detail still carries the full per-dimension tables, and it is the only detail that does.
- Tests stay keyless and network-independent.

## Known limitations

- Four of the plan's packages were not delivered here: the advertised schema cost, the uniform argument-error envelope, the `repo_map` local selector, and the two recorded tails. M065 carried them — WP3's compaction, WP4's envelope, WP5 by documentation and rejection, WP6's tail, and WP2's tail landed, with WP3's literal size targets and WP5's advertised-description half recorded as deviations in that record — and M067 delivered the caller character budget, so the registry owner lifted this record's label from `conditionally closed` to `closed` on 2026-12-01.
- The default response no longer carries the per-dimension retrieval tables, `telemetry`, `error_context`, `routing_decision`, `workflow_coverage`, or a fetch document's blocks and chunks, so a caller that needs any of them must ask for `diagnostic`; the fetch body is still published, once, in `text`.
- A default fetch response no longer carries a second copy of the body, so a caller that read the body from `document.blocks` must read it from `text` or ask for `diagnostic`.
- The `render_suspected` signal, the PDF pagination fields, and the canonical representation all landed under the same closure commit as M063's partial delivery, so they are evidenced together rather than separately.

## Recommendation

Closed. The delivered scope is closed with the evidence above, and the packages recorded as outstanding
were delivered by
`plans/implementation/agentic-retrieval-integrity/065-agent-facing-payload-economy-remainder-second-pass.md`
(M065), which is `closed`, and by
`plans/implementation/agentic-retrieval-integrity/067-caller-character-budget-enforcement.md` (M067)
for the caller character budget, which M065 registered rather than forced. The registry owner lifted the
label from `conditionally closed` to `closed` on 2026-12-01, and the whole scope is accepted on
`3f6b29f`, where the canonical gate is green end to end. Two deviations are carried forward from M065
rather than smoothed over: WP3's literal schema-size targets were not reached, and WP5's
advertised-description half was declined as a second surface change.

# M036 — Advertised-Property Coverage for Every Tool and a Self-Extending Cutoff-Basis Guard: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `2633354f580f2f0fad7f149d123afe48501a7db7` on `release/v0.4.5` (`eggsearch 0.4.5`).
Plan: plans/implementation/mcp-tool-surface/036-advertised-property-coverage-and-self-extending-vocabulary-guards.md
Implementation: `bf704d4` (M036, with M035).
Evidence: gate log at ~/eggsearch-evidence/2026-12-09/m036/gate.log; measured surface, gate decomposition, inventory, and mutation checks at ~/eggsearch-evidence/2026-12-09/m036/surface-and-gate.json.

The M036 implementation closes the two coverage residuals the 2026-12-09 audit of the M035 tree found. The advertised-property contract test now iterates the nine canonical advertised tools instead of its own fixture map, so a canonical tool without a fixture fails the test, and the fourteen `fetch` properties and seven `web_search` properties are compared with the handler output instead of staying uncovered. The cutoff-basis guard derives its value set from the `CutoffBasis::as_str` arms in the source and pins the variant count, so a fourth variant fails it without a manual edit. The two 404 routes pin the same complete shared sentence from the upstream-status prefix through the discovery step, and the alias route pins the canonical host rendering of a caller alias spelling. The M035 criterion-3 sentence now states the seven-tool scope it enforced at closure and cites this milestone for the extension. No tool, alias, argument, schema, provider, warning code, or error message changes, and the advertised surface does not move.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Advertised-property coverage | The contract test iterates the canonical tool list, asserts that exactly nine canonical tools are advertised, fails when a canonical tool has no fixture, and fails when a fixture names a tool that is not advertised. A hermetic `fetch` fixture drives the canonical tool through the public SDK facade against two local HTTP documents, and a hermetic `web_search` fixture runs the mock engine. The `fetch` fixture emits all fourteen advertised properties and the `web_search` fixture all seven, so neither tool needs a conditional entry. | tests/mcp_tool_contract.rs; src/sdk.rs |
| WP2 — Self-extending cutoff-basis guard | The guard parses the `CutoffBasis` implementation in the source, collects the `as_str` arms, asserts that three values were derived and that they are unique, and requires every derived value inside the matrix sentence. The serialized spelling is no longer the source of the value set. | tests/static_guards.rs; src/core/knowledge_delta.rs |
| WP3 — Shared sentence pin | Both 404 routes assert the identical complete sentence for the same missing locator, beginning at the `http_status: HTTP error: 404; ` prefix and ending at the discovery step, and each asserts the prefix and a single locator occurrence. A second test pins the canonical host rendering of a caller alias spelling on the alias route. | tests/repo_workflow.rs; src/mcp/tools/common.rs |
| WP4 — Record correction and verification | The M035 criterion-3 row states the seven tools the contract test covered at closure and cites this milestone for the extension; the M035 record keeps its status and its gate result. The test inventory describes the new guards and fixtures, and its counts table was re-measured. The plan, registry, addendum, and this record read `closed`. | plans/closure/mcp-tool-surface/035-status.md; docs/test-inventory.md; plans/registry.md; plans/subsystems/mcp-tool-surface-corrective-addendum.md |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | The contract test iterates every canonical tool, fails when a tool has no fixture, and every advertised property of `fetch` and `web_search` is emitted by a fixture or carries an entry naming its emitting condition. | Met by `advertised_properties_are_emitted_or_explicitly_conditional` in tests/mcp_tool_contract.rs: the test walks the canonical tool list, panics for a canonical tool with no fixture, and the two new fixtures cover every advertised property of their tool, so neither needs a conditional entry. |
| 2 | No allow-list entry names a non-advertised property or one a fixture already emits. | Met by `advertised_properties_are_emitted_or_explicitly_conditional` in tests/mcp_tool_contract.rs: the same test rejects an entry that names a property the tool does not advertise and an entry that a fixture already emits. |
| 3 | The cutoff-basis guard derives its value set from the source implementation, asserts the variant count, and fails when a variant is added without a matrix update. | Met by `tool_matrix_names_every_cutoff_basis_value` in tests/static_guards.rs: the guard derives the values from the source arms, asserts the count, and requires each derived value in the matrix sentence. |
| 4 | Both 404 routes pin the same complete shared sentence, from the upstream-status prefix through the discovery step, and the alias route pins the canonical host rendering of a caller alias spelling. The plan worded that rendering for both routes; the delivered scope for the rendering is the alias route, for the hermeticity reason recorded under Deviations. | Met by `repo_fetch_alias_and_fetch_repo_item_share_one_missing_locator_sentence` in tests/repo_workflow.rs: both routes assert the identical complete sentence, the prefix, and a single locator occurrence. Met by `repo_fetch_alias_renders_a_gh_host_spelling_as_canonical_github` in tests/repo_workflow.rs: the alias renders the canonical host for a caller alias spelling, and the caller spelling never reaches the locator. |
| 5 | The M035 criterion-3 sentence states the seven-tool scope it enforced at closure and cites this milestone for the extension, while the M035 record keeps `Status: closed` and `GATE_EXIT: 0`. | Met by the corrected criterion-3 row in `plans/closure/mcp-tool-surface/035-status.md`: the criterion names the seven tools the test covered at closure, the evidence cell names them, and the sentence records that this milestone adds the two remaining tools. The M035 record keeps its status and its gate result. |
| 6 | The canonical gate exits 0, the advertised surface does not move, and the closure record, registry row, and addendum row read `closed`. | Met by the gate log at ~/eggsearch-evidence/2026-12-09/m036/gate.log with `GATE_EXIT: 0` and the measured surface in ~/eggsearch-evidence/2026-12-09/m036/surface-and-gate.json: the full advertisement is 36,299 bytes with the unchanged digest and fingerprint. |

## Deviations from the plan wording

Two things are recorded rather than silently absorbed.

1. **The canonical host rendering is pinned on the alias route, not on both routes.** The plan's criterion 4 asked for the canonical host rendering of a caller alias spelling on the alias route and on the batch route. The delivered scope is the complete shared sentence on both routes, including the upstream-status prefix, and the canonical rendering on the alias route. The batch route cannot be pinned hermetically for that rendering. `BatchFetchItem::Repo` in `src/core/batch_fetch.rs` carries no local-URL field, `src/mcp/tools/batch_fetch_item.rs` hardcodes the local-URL override to none, and `src/mcp/tools/fetch.rs` drops the `fetch` tool's own local-URL override when it converts a `fetch` item into a batch part. The only 404 the batch route can reach without network is the `gitea` provider, whose base URL is configurable, and `CodeHost::parse_alias` in `src/core/code_metadata.rs` gives that host no alias spelling, so its canonical form is already the spelling the test uses and the test cannot observe a canonicalization difference there. Both routes build the locator with the same helper in `src/mcp/tools/common.rs`, which canonicalizes the host before it formats the sentence, so the two routes render one host identically in production. Pinning that rendering on the batch route needs a production seam that this milestone's non-goals exclude, so the limit is recorded here.
2. **The `fetch` fixture is driven through the public SDK facade.** The plan's expected production changes named a `run_fetch` import. The `fetch` handler is crate-private, so the integration test cannot call it directly; the fixture uses the public facade in `src/sdk.rs`, which dispatches the same handler.

## Measured surface

M036 changed no advertised property name, description, or schema, so the surface is the one the M033 and M034 records measured and M035 re-measured: full tools/list 36,299 bytes, SHA-256 a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892, fingerprint b6efee129a80ac32; compact tools/list 21,734 bytes, fingerprint f32e9623e23dd93d. The slimming suite passed unchanged, and the ratchets stay at full bytes 36,311, total 36,301, and search total 14,380, with the compact ceiling at 22,114.

## Test inventory

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| mcp_tool_contract | 31 passed | 31 passed | 0 |
| repo_workflow | 115 passed | 116 passed | +1 canonical host rendering regression |
| static_guards | 75 passed | 75 passed | 0 |
| mcp_schema_slimming | 33 passed | 33 passed | 0 |

The repository-wide counts move with that one addition: `--all-features` 7,063 to 7,064 listed tests with 32 ignored, and `--features mock` 7,009 to 7,010 listed tests with 6 ignored, both re-measured on this tree.

## Gate result

`GATE_EXIT: 0` — the canonical `make check` passed on the tree that carries this change: 105 test-result lines, of which the first two are the 4 feature-off parity tests and the remaining 103 are the all-features runs with 7,033 passed, 0 failed, and 32 ignored; `planning-consistency: ok`; `repo-hygiene: ok`; `dependency-policy-check: ok`; `catalog-verify` current. Log: `~/eggsearch-evidence/2026-12-09/m036/gate.log`.

## Residuals

- The corrective change set is commit `bf704d4` on base `2633354`, which carries M035 and M036 together. The plan's re-anchor instruction resolves to that one commit, the audited tree is the one this record names, and the evidence files and the gate log name the base so the verified tree is identifiable.
- The canonical host rendering is pinned on the alias route only. The batch route renders the same sentence from the same helper and canonicalizes the same way, but no hermetic test observes that on the batch route; the reason is under Deviations.
- The contract test still carries a hand-written allow-list for properties no minimal fixture produces. Each entry names its emitting condition, and the assertions reject an entry that names a property the tool does not advertise or one a fixture already emits, so the list cannot drift back into covering what the fixtures prove. The two newly covered tools needed no entry.
- The cutoff-basis guard derives the value set from the source arms the product emits. The serialized spelling stays covered by the crate unit test in `src/core/knowledge_delta.rs`.
- M032, M033, M034, M035, and M078 keep their closure verdicts. This milestone corrects one statement in the M035 record and does not reopen it.

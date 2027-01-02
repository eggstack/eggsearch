# M005 Progressive Discovery and Next-Actions Contract Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/005-progressive-discovery-and-next-actions-correctives.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M005

Implementation: `93e8715` on `release/v0.4.5` (parent `3cfce5d`; the commit also carries M062-M075). Closure verification: the closure tree above `9bf1f27` carrying this record.

Decision authority: ADR-0006 (deterministic identity and ordering), ADR-0016 (unified fetch and alias compatibility), and ADR-0022 (nine-tool surface) are untouched. M005 adds no tool, alias, argument (advertised or hidden), preset, provider, default, configuration key, or `WarningCode`; it preserves sanitization, FNV-1a stable IDs, bounded I/O, the adapter-only dependency flow, and the keyless offline test contract.

## Defect

The plan registered six defects in the delivered progressive-discovery and next-actions contract:

- F1: `sanitize_next_actions` truncated in insertion order, so the coverage builder's priority-2 provider retry could be dropped after five priority-1/priority-3 role actions.
- F2: `next_actions_omitted` conflated next actions, steps, fallbacks, and step tools, and `filter_payload` replaced a projection count instead of accumulating it; `provider_status` reported recipe pointers as dropped next actions.
- F3: `research_search`, `security_search`, and `web_search` repeated `fetch` edges in `related_tools` and `next_tools`, inflating `discovery_text()` and risking duplicate violation reports.
- F4: `architecture/codegg-contract.md` still claimed ten tools in seven places and `skills/eggsearch-architecture/SKILL.md` claimed ten tool definitions while the registry has nine.
- F5: the pointer filter was key-name based, so `evidence_gaps[].recommended_actions` escaped preset filtering and tool-less entries survived; `discovery_text()` was preset-independent without documenting the host hydration rule.
- F6: `architecture/mcp.md` described executable-template omission as a central guarantee even though `sanitize_next_actions` and `bind_next_actions` do not enforce it.

## Change

1. `src/core/workflow.rs`: `sanitize_next_actions` now stable-sorts by ascending priority before truncating to `MAX_NEXT_ACTIONS`; its doc comment states the ordering and tie rule. `next_action_priority_clamped` and `next_action_cap_keeps_higher_priorities_and_orders_by_priority` pin the clamp and capped priority order.
2. `src/core/workflow_coverage.rs`: `compute_coverage_keeps_retry_over_lowest_priority_recommendations` pins the concrete security-review case with two priority-1, one priority-2 retry, and two priority-3 actions.
3. `src/mcp/advertisement.rs`: `PointerOmissions` records `next_actions`, `steps`, `fallbacks`, and `step_tools`; `filter_payload` adds preset drops to an existing projection `next_actions_omitted` and writes the additive `tool_pointers_omitted` object whenever any pointer drops. `filter_value` covers `next_actions` and `recommended_actions`; `retain_tool_entries` and `retain_tool_names` drop tool-less and non-string entries and count them. `full` remains a strict no-op.
4. `src/mcp/tool_contract.rs`: the duplicate `fetch` entries are removed from `research_search`, `security_search`, and `web_search` in `related_tools` and `next_tools`. `related_and_next_graphs_are_unique_and_canonical` enforces canonical names and uniqueness; `web_search_discovery_graph_keeps_one_fetch_edge_per_list` pins the web-search graph.
5. `tests/mcp_http.rs`: `minimal_preset_advertises_three_tools_and_still_executes_hidden_tools` now asserts that `tool_pointers_omitted` sums to `next_actions_omitted` and that `provider_status` reports `next_actions: 0`.
6. Documentation: `architecture/mcp.md:257` states the preset-independent `discovery_text()` scope and host hydration rule; `:281-289` states the accumulated total, breakdown, tool-less drop rule, and `provider_status` zero next-action count; `:538-545` states the executable-template rule as producer discipline enforced by tests over the built-in runtime builders; `:552-554` states the ascending priority sort and cap. `docs/tool-matrix.md:127-135` and `:144-149` state pointer coverage, the additive breakdown, preset-independent discovery text, and priority-sorted hints. `docs/config.md:61-67` states `recommended_actions` coverage and the additive count/breakdown rule. `architecture/codegg-contract.md:4-7` names exactly nine canonical tools plus three callable aliases. `skills/eggsearch-architecture/SKILL.md:26` names nine tool definitions.
7. Guards and builders: `tests/docs_tool_names.rs:121` fails closed on stale count phrases in the scanned contract documents and architecture skill. `tests/recipes_next_actions.rs:540` covers the runtime builders, including `security_search_next_actions` at `src/meta/recipe_catalog.rs:235`, and `src/meta/knowledge_delta/execute/next_action_tests.rs:51` covers `knowledge_brief`'s builder in `src/meta/knowledge_delta/execute.rs:1440`.

## Requirement-to-evidence matrix (F1–F6)

| # | Acceptance criterion | Evidence |
|---|---|---|
| F1 | A capped `next_actions` list keeps the highest-priority entries and is non-decreasing by priority; clamp and cap tests stay green; the old insertion-order cut fails naming the dropped priority | `src/core/workflow.rs` `sanitize_next_actions` stable-sorts by priority then truncates; `next_action_cap_keeps_higher_priorities_and_orders_by_priority` (`src/core/workflow.rs:441`) expects priorities `[1, 1, 2, 3, 3]` and reasons containing `retry_provider` but not `recommended_c`; `next_action_priority_clamped` (`:431`) stays green; `compute_coverage_keeps_retry_over_lowest_priority_recommendations` (`src/core/workflow_coverage.rs:957`) pins the security-review case; negative control `m005/wp1-insertion-order-mutation.log` exits 101 with left `[1, 1, 3, 3, 3]` against right `[1, 1, 2, 3, 3]`. |
| F2 | `next_actions_omitted` is the total of projection and preset drops; `tool_pointers_omitted` sums to it; `provider_status` reports recipe pointers without claiming dropped next actions; nothing is written when nothing drops | `src/mcp/advertisement.rs` `PointerOmissions` and `filter_payload` accumulate projection plus preset drops; `filter_payload_drops_and_counts_every_pointer_shape` (`:535`), `filter_payload_accumulates_projection_and_preset_drops` (`:622`), and `filter_payload_counts_provider_status_recipe_pointers` (`:653`) pin the totals and breakdown; `filter_payload_is_a_noop_when_every_pointer_is_visible` and `filter_payload_is_a_strict_noop_under_full` pin the no-drop cases; `minimal_preset_advertises_three_tools_and_still_executes_hidden_tools` (`tests/mcp_http.rs:780`) pins the HTTP breakdown sum and `provider_status` `next_actions: 0`; negative control `m005/wp2-overwrite-omitted-mutation.log` exits 101 with left `Number(1)` against right `Number(3)`. |
| F3 | No duplicate edge exists in any `related_tools` or `next_tools` array; `web_search` advertises one `fetch` edge per list and discovery text keeps the remaining graph; no unrelated discovery text changes | `src/mcp/tool_contract.rs` arrays carry unique entries; `related_and_next_graphs_are_unique_and_canonical` (`:396`) checks every array and names the contract and entry on failure; `web_search_discovery_graph_keeps_one_fetch_edge_per_list` (`:420`) pins the related set, `next_tools: ["fetch"]`, and discovery-text retention; negative control `m005/wp3-duplicate-fetch-edge-mutation.log` exits 101 with `web_search related_tools repeats entry fetch`. |
| F4 | No `ten stable tools`, `ten MCP tools`, or `10 tool definitions` claim remains in the named contract documents and architecture skill; a guard prevents recurrence; §1 and the registry derive nine tools | `architecture/codegg-contract.md:4-7` states nine stable tools plus three callable aliases; `skills/eggsearch-architecture/SKILL.md:26` states nine tool definitions; `stale_tool_count_phrases_are_absent_from_contract_docs_and_architecture_skill` (`tests/docs_tool_names.rs:121`) scans all named files and fails closed with file and line; `tool_names_in_docs` and `the_crate_inventory_names_the_canonical_tools_and_the_aliases` pin the nine-tool registry and docs inventory; negative control `m005/wp4-stale-ten-tools-phrase-mutation.log` exits 101 naming `architecture/codegg-contract.md:3: stale tool-count phrase ten stable tools`. |
| F5 | `recommended_actions` and tool-less entries are filtered and counted under every non-`full` preset; the four existing pointer shapes keep their behavior; discovery text is documented as preset-independent; any compatibility effect is named | `src/mcp/advertisement.rs` handles `recommended_actions` with `next_actions` and drops tool-less and non-string entries in both retainers; `filter_payload_drops_recommended_actions_and_malformed_entries` (`:679`), `filter_payload_drops_and_counts_every_pointer_shape`, and `contract_next_tools_never_survive_as_hidden_pointers` (`:725`) pin the behavior; `architecture/mcp.md:257` records the preset-independent scope and host hydration rule; `docs/tool-matrix.md:127-135` and `docs/config.md:61-67` state the fields and drop rules; negative controls `m005/wp5-recommended-actions-key-mutation.log` (left `["web_search", "security_search"]` against right `["web_search"]`) and `m005/wp5-keep-tool-less-entry-mutation.log` (left `Number(4)` against right `Number(8)`) both exit 101. Compatibility: all current producers named only `web_search`, which every preset advertises, and tool-less entries are malformed pointers; no documented workflow relied on them. |
| F6 | The architecture sentence matches the enforcement; the extended test covers runtime builders; `fetch` losing `items` or a `security_search` applicability action losing `package` fails; no runtime validator or dependency is added | `architecture/mcp.md:538-545` states that omission is producer discipline enforced by tests over the built-in runtime builders, not by `sanitize_next_actions` or `bind_next_actions`; `next_action_template_keys_are_valid_for_target_tool` (`tests/recipes_next_actions.rs:540`) covers the runtime builders including `security_search_next_actions`; `knowledge_brief_templates_carry_required_keys` (`src/meta/knowledge_delta/execute/next_action_tests.rs:51`) pins `items`; negative controls `m005/wp6-knowledge-brief-missing-items-mutation.log` (exit 101, `fetch template must carry items: {}`) and `m005/wp6-security-applicability-missing-package-mutation.log` (exit 101, missing required key `package`) prove the failures. |

## Negative controls

Eight single-purpose mutations were applied, tested, and reverted. Every focused test failed with exit 101 for the reason named in the plan; each mutated file was restored byte-identically before the next mutation and the worktree was clean afterward.

| WP | Mutation | Focused test and observed failure | Log |
|---|---|---|---|
| WP1 | Removed the priority sort from `sanitize_next_actions` | `next_action_cap_keeps_higher_priorities_and_orders_by_priority`: priorities `[1, 1, 3, 3, 3]` instead of `[1, 1, 2, 3, 3]` | `m005/wp1-insertion-order-mutation.log` |
| WP2 | Replaced projection-plus-preset accumulation with overwrite semantics | `filter_payload_accumulates_projection_and_preset_drops`: `Number(1)` instead of `Number(3)` | `m005/wp2-overwrite-omitted-mutation.log` |
| WP3 | Reinserted a duplicate `fetch` edge in `web_search.related_tools` | `related_and_next_graphs_are_unique_and_canonical`: `web_search related_tools repeats entry fetch` | `m005/wp3-duplicate-fetch-edge-mutation.log` |
| WP4 | Seeded `ten stable tools` into `architecture/codegg-contract.md` | `stale_tool_count_phrases_are_absent_from_contract_docs_and_architecture_skill`: named `architecture/codegg-contract.md:3` and the phrase | `m005/wp4-stale-ten-tools-phrase-mutation.log` |
| WP5 | Removed `recommended_actions` from the pointer-filter match arm | `filter_payload_drops_recommended_actions_and_malformed_entries`: hidden `security_search` survived (`["web_search", "security_search"]`) | `m005/wp5-recommended-actions-key-mutation.log` |
| WP5 | Retained tool-less and malformed entries | `filter_payload_drops_recommended_actions_and_malformed_entries`: omitted count `Number(4)` instead of `Number(8)` | `m005/wp5-keep-tool-less-entry-mutation.log` |
| WP6 | Removed `items` from the `knowledge_brief` fetch template | `knowledge_brief_templates_carry_required_keys`: `fetch template must carry items: {}` | `m005/wp6-knowledge-brief-missing-items-mutation.log` |
| WP6 | Removed `package` from the `security_search` applicability template | `next_action_template_keys_are_valid_for_target_tool`: `security_search_next_actions: action 'inspect_applicability' targets tool 'security_search' but template is missing required key 'package'` | `m005/wp6-security-applicability-missing-package-mutation.log` |

Restored SHA-256 values: `src/core/workflow.rs` `41f689412d21483991b5952c90e93dcdf952cc9adcf15c551ad617ffffb9eece`; `src/mcp/advertisement.rs` `f85d40dd329d4533057b1ac424374fb78fa5402bd5cbc3736cc309fcc7c9374e`; `src/mcp/tool_contract.rs` `b47eaab1deb3f9ae5b01f6c50317256cd8c32bd26e13529224a641a5a6b34177`; `architecture/codegg-contract.md` `1657099cd2ef7bcc0314c78e8a180b8e6e32ef1408867e9a7c6b0f335be41c98`; `src/meta/knowledge_delta/execute.rs` `ec459e003669f83d02711f7f65f531a21580f3fb1e6766e80a61b14cfbc7511c`; `src/meta/recipe_catalog.rs` `bc0abcd0238a5e48bbfa5eccac35d4838bf3122b32cfcdb20c7ffac040764217`. Logs are under `~/eggsearch-evidence/2026-12-16/m005/`.

## Focused suite results

Run on the closure source tree with `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6`; logs are under `~/eggsearch-evidence/2026-12-16/m005/focused/`.

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed |
| `cargo test --locked --all-features --test tool_inventory_parity` | 5 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_projection` | 50 passed, 0 failed |
| `cargo test --locked --all-features --test recipes_next_actions` | 17 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_http` | 15 passed, 0 failed, 1 ignored |
| `cargo test --locked --all-features --test mcp_tools` | 78 passed, 0 failed |
| `cargo test --locked --all-features --test docs_tool_names` | 5 passed, 0 failed |
| `cargo test --locked --all-features --test web_search_integration` | 92 passed, 0 failed |
| `cargo test --locked --all-features --test repo_workflow` | 123 passed, 0 failed |
| `cargo test --locked --all-features --test research_workflow` | 142 passed, 0 failed |
| `cargo test --locked --all-features --test security_workflow` | 31 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |

## Canonical gate

`RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` passed on the closure tree above `9bf1f27` with `GATE_EXIT: 0`; the log `~/eggsearch-evidence/2026-12-16/m005/gate-closing.log` records 104 test-result lines, 7,251 passed, 0 failed, and 32 ignored.

## Advertised schema, fingerprint, and documentation diff

- No tool, alias, argument, preset, provider, default, configuration key, or `WarningCode` was added or moved by M005. The advertised `tools/list` schema bytes are unchanged by M005: the five deduped discovery-graph edges are not serialized in a tool definition. The 36,861-byte full-array pin at `ec59899`/`3cfce5d` is therefore the M005-only baseline; the closure pin is 37,502 bytes (37,492 summed definitions, compact 22,111 bytes) because the same `93e8715` commit also carries the M062-M075 description work itemized in `plans/closure/mcp-tool-surface/066-status.md`.
- One plan-expectation deviation is recorded here: `contract_fingerprint` hashes `related_tools` and `next_tools` (`src/mcp/server.rs:1111`), so removing duplicate edges changes the fingerprint value even though no advertised schema byte changes. The baseline pin `6403abea5523032c` at `ec59899` became `72356b0d13a040dd` in the M005 working tree (the `before` value measured by `066-status.md`) and the combined closure pin is `27712a21c74d9329` (compact `46ab53bf0b084b9a`). `mcp_tool_contract` and `static_guards` pass against those pins; no schema change accompanies the fingerprint move.
- Documentation diff: `architecture/mcp.md:257` (preset-independent discovery text and host hydration), `:281-289` (accumulated omission total and breakdown, tool-less drop rule, `provider_status` recipe pointers), `:538-545` (executable-template producer discipline), and `:552-554` (priority sort and cap); `docs/tool-matrix.md:127-135` and `:144-149` (pointer coverage, breakdown, discovery text, priority sort); `docs/config.md:61-67` (`recommended_actions`, count and breakdown, tool-less drops); `architecture/codegg-contract.md:4-7` (nine canonical tools plus aliases); `skills/eggsearch-architecture/SKILL.md:26` (nine tool definitions). No predecessor closure record or archived plan was modified.

## Record reconciliation and recommendation

M005 corrects the closed consolidation M005/M007 and succession M004 without reopening them; their acceptance criteria remain intact. No predecessor closure record is modified by this closure. The plan's expectation that the fingerprint would not move is corrected by the measured M005 fingerprint move above; the advertised schema surface did not move.

Recommendation: close M005. All behavioral, response-contract, documentation, guard, focused-suite, negative-control, and canonical-gate criteria pass on the closure tree; the only recorded deviation is the expected fingerprint move caused by deduplicating hashed discovery metadata, with the pin re-derived and the gates green.

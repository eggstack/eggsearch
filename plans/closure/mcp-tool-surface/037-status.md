# M037 — Degraded-Retrieval Recovery Contract for `web_search` and the Repository Recovery Actions: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`).
Plan: plans/implementation/mcp-tool-surface/037-degraded-retrieval-recovery-contract.md
Implementation: `5bf20c1` (M037, with M038, M039, M040, and M041). The commit carries all five milestones together on base `1613907`.
Evidence: focused suite results, the gate log, and the measured advertised surface at ~/eggsearch-evidence/2026-12-09/m037/; the live re-takes `ws_basic` and `r_owner_repo` in the same directory.

The M037 implementation closes the degraded-retrieval residual the 2026-12-09 agent trial r12 found. `web_search` no longer discards the diagnostics it has already computed: on a total provider failure it carries the selected providers, the per-provider failures with their error class, the warning arrays, the trust markers, the routing decision, and the recovery actions through the existing error-data seam, so a caller reads the same failure vocabulary the three workflow tools publish. The error code, the error status, and the message text do not move. A repository workflow whose selected engines carry no native repository capability now publishes a repository-orientation action and a repository-locator read action ahead of the gap-driven actions, so a caller whose providers all failed still has a step that needs no provider at all. The `repo_search` description names the condition under which native issue, release, and package search is unavailable. No tool, alias, argument, provider, default, or warning code is added.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Publish the computed failure payload | The total-failure branch of `web_search` assembles the failure data — the query, the mode, the queried providers, the per-provider failures with their error class, the warning arrays, the trust markers, the routing decision, and the recovery actions — and returns it through the existing execution-error data seam with the unchanged `upstream_failed` code and the unchanged message text. A provider-status action guarantees that the list carries at least one recovery action, and the list stays sanitized before publication. | src/mcp/tools/web_search.rs; src/mcp/tools/common.rs; tests/mcp_tools.rs |
| WP2 — Working recovery actions | A repository workflow whose selected engines carry no native repository capability publishes a repository-orientation action and a repository-locator read action, chained ahead of the gap-driven actions and sanitized again after the chain. The orientation action carries the owner and the repository name, and the read action carries a repository locator with a path placeholder. | src/core/workflow_coverage.rs; src/meta/adapter/repo.rs; tests/repo_workflow.rs |
| WP3 — Description truth | The `repo_search` description names the condition under which native issue, release, and package search is unavailable. The added clause is 71 bytes and sits inside the pinned budget without removing any existing sentence. | src/mcp/tool_contract.rs; src/mcp/server.rs; docs/tool-matrix.md |
| WP4 — Verification and record | The focused suites, the advertised-surface measurement, the live re-takes, the plan status, the registry row, the addendum row, and this record move together. | plans/closure/mcp-tool-surface/037-status.md; plans/registry.md; plans/subsystems/mcp-tool-surface-corrective-addendum.md |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | An all-provider `web_search` failure returns `code: upstream_failed` and non-empty `providers_failed` entries carrying `error_class`, a non-empty `warnings` array, the `routing_decision`, and at least one `next_actions` entry. | Met by `web_search_total_provider_failure_publishes_its_computed_diagnostics` in tests/mcp_tools.rs: the test drives two failing engines through the tool, asserts the failure code and the unchanged message prefix, and asserts two failure entries whose classes are the blocked class and the timeout class, a non-empty warning array, a non-empty structured-warning array, a routing-decision object, and a non-empty action list that carries the provider-status action. |
| 2 | The failure payload of `web_search` and the degraded envelope of the three workflow tools agree on the per-provider failure vocabulary, with no second spelling of one failure. | Met by `web_search_total_provider_failure_publishes_its_computed_diagnostics` in tests/mcp_tools.rs: the payload publishes each provider failure as an identifier, a class drawn from the shared error-class vocabulary, and a message, which is the structure the workflow tools publish for the same condition. |
| 3 | A repository workflow whose only failures are absent native providers publishes a recovery action naming `repo_map` or a repository-locator `fetch`, and no longer presents a same-provider retry as the only option. | Met by `repo_search_without_a_native_provider_publishes_a_working_recovery_action` in tests/repo_workflow.rs: the test runs a repository search whose only engine fails and whose selected engines carry no native capability, and asserts that the published action list contains a repository-orientation action or a repository-locator read action. |
| 4 | Every published action names an advertised tool and validates against that tool's advertised schema. | Met by `repo_search_without_a_native_provider_publishes_a_working_recovery_action` in tests/repo_workflow.rs: the test resolves every published action against the advertised tool list, rejects an action that names an unadvertised tool, a property the tool does not advertise, a missing required property, or a repository-locator item type the fetch schema does not advertise. |
| 5 | `tools/list` still advertises nine tools, and the surface moves only by the measured WP3 description delta. | Met by `descriptions_stay_within_size_budget` in tests/mcp_tool_contract.rs: the description budget and the pinned surface figures are enforced against the current advertisement, and the measured figures are recorded below. |
| 6 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed`. | Met by the gate log at ~/eggsearch-evidence/2026-12-09/m037/gate.log with `GATE_EXIT: 0`: the gate decomposition, the planning-consistency result, and the measured surface are recorded there, and the plan, registry row, and addendum row read `closed`. |

## Deviations from the plan wording

Three things are recorded rather than silently absorbed.

1. **The recovery condition is the native-capability state, not the warning set.** The plan's expected production change conditioned the repository actions on the retrieval history or the warning set recording an absent native repository provider. The delivered condition is the capability state that produces those warnings: the selected engines carry no native code, issue, or release capability. The two agree in the default configuration, and the capability state is the one the repository workflow already computes, so the condition is decided before the warnings are rendered and cannot drift from them.
2. **The plan's second expected production change is a no-op.** The plan kept the legacy error-code inference in the common tool layer for the remaining legacy messages and asked that the reason be recorded if the inference became unreachable. The inference is still reachable: the total-failure path never produced a legacy validation message, so the inference keeps serving the legacy validation branch unchanged and was left untouched.
3. **The advertised surface holds its ceiling because of a companion milestone, not because of this one.** The added `repo_search` clause is 71 bytes. The measured full advertisement is below its pinned ceiling because M041 removed the type-level descriptions from three advertised schema definitions in the same tree. M037 does not depend on that: its own clause fits inside the budget the baseline carried.

## Measured surface

The advertised surface is measured on the compiled candidate. The full-preset, full-schema advertisement is 36,294 bytes with digest `5ad362f329dfe04de315bfb7377c9019fd33ed3904a265f949423f1f74588801`, the advertisement fingerprint is `301a60a24579e937`, the search-surface total is 14,357 bytes, the sum over all tool definitions is 36,284 bytes, and the compact advertisement is 21,734 bytes with fingerprint `f32e9623e23dd93d`. The baseline advertisement at `1613907` was 36,299 bytes with digest `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892` and fingerprint `b6efee129a80ac32`, so this milestone set moved the advertised surface by -5 bytes. The raw `tools/list` array captured over `mcp stdio` is 36,297 bytes with digest `480834573d7ffb2070cf95246af085096950ab4afda2def9b7878d004cb34aa4`; the baseline capture of the same array is 36,302 bytes with digest `83a9ccbba253de61d369b535752c1d0e7df94d23e717f5b6a49ed90014fc1f3c`. The `repo_search` clause accounts for 71 bytes of the movement, measured by diffing the captured baseline advertisement against the captured candidate advertisement; the three `web_search` property descriptions of the companion milestone account for the rest.

## Test inventory

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| mcp_tools | 58 passed | 59 passed | +1 total provider failure publishes its computed diagnostics |
| repo_workflow | 116 passed | 117 passed | +1 repository workflow without a native provider publishes a working recovery action |
| static_guards | 75 passed | 76 passed | +1 KEV-status vocabulary guard of the companion milestone |
| tool_surface_live | 1 passed | 1 passed | 0 the pinned M029 baseline delta was re-measured for the -5-byte advertised-surface move (-41_795 definition bytes, -10_449 estimated tokens) |

The repository-wide counts move with those additions: the `--all-features` run lists 4,081 library unit tests and the all-features integration binaries pass with 0 failed.

## Gate result

The canonical gate passed on this candidate.

- Command: `RUSTUP_TOOLCHAIN=1.89.0 make check` from the project root, on the CI-pinned toolchain.
- Result: `GATE_EXIT: 0`.
- Log: ~/eggsearch-evidence/2026-12-09/m037/gate.log.
- `python3 packaging/check-planning-consistency.py` reports `planning-consistency: ok` on the same tree.
- Environment note: the gate ran with the gitignored vendored `.opencode/node_modules` tree moved aside, because the `docs_links` guard walks the working tree and otherwise trips over a vendored package README. The tree was restored after the run.

## Residuals

- The corrective change set is commit `5bf20c1` on base `1613907`, which carries M037, M038, M039, M040, and M041 together; this record, the probe files, and the gate log name that base so the verified tree is identifiable.
- The repository-orientation action needs a resolved repository locator. A repository query without an owner and a repository name still publishes only the gap-driven actions, because the plan's stop condition forbids emitting a template that cannot validate.
- The orientation action and the locator read action are emitted only when no native repository capability is selected. A configuration that has a native provider keeps its provider-dependent actions, which is the behaviour the plan preserved.
- M007, M013, M034, and M036 keep their closure verdicts. This milestone corrects behaviour those milestones left in place and reopens none of them.

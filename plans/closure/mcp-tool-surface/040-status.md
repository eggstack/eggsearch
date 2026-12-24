# M040 — knowledge_brief model_resolution.model_id Identifier Semantics: Closure Record

Status: closed
Date: 2026-12-09
Baseline: 1613907d0a9adfe810fc7d3d63175ab6b47a3685 on release/v0.4.5 (eggsearch 0.4.5).
Candidate: commit `5bf20c1` on baseline `1613907`, which carries M040 together with M037, M038, M039, and M041. The five M040 files were first implemented and validated in an isolated worktree; the integrator then integrated them into the shared tree and re-measured and re-validated everything on the integrated candidate.
Plan: plans/implementation/mcp-tool-surface/040-model-resolution-identifier-semantics.md
Implementation: src/meta/knowledge_delta/execute.rs, tests/knowledge_delta_brief.rs, tests/knowledge_delta_quality.rs, tests/fixtures/m010/published-only-responses.json, docs/knowledge-delta-cutoffs.md.
Evidence: validation log ~/eggsearch-evidence/2026-12-09/m040/validation.log; raw MCP stdio probe JSON and measured tools/list at ~/eggsearch-evidence/2026-12-09/m040/.

M040 gives model_resolution.model_id one identity meaning: it is the exact canonical model_id from the uniquely matched catalog row, independent of cutoff policy. The additive supplied_model_id is the caller's ID after control-character sanitization and trimming. A matched conflicted row still reports its canonical ID; ambiguous or unmatched IDs report model_id: null; absent input reports both identifier fields as null. Resolution status, cutoff selection, candidate generation, and catalog contents are unchanged.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — One canonical identifier | The helper resolves the canonical row once and uses its ID in resolved, caller-cutoff, conflict, unknown, and published-only responses when a row matched. | src/meta/knowledge_delta/execute.rs:1391-1457 |
| WP2 — Preserve supplied spelling | Every response branch now includes supplied_model_id, sanitized and trimmed; absent input is null. Documentation describes both fields. | src/meta/knowledge_delta/execute.rs:1397-1457; docs/knowledge-delta-cutoffs.md:103 |
| WP3 — Matrix regression | Table-driven test covers exact, normalized, alias, whitespace, derived, verified, unknown-with-candidates, no-ID, and both Terminus cutoff policies. It asserts canonical/supplied IDs, status, cutoff basis/date, and candidates. The quality suite also asserts whitespace trimming. | tests/knowledge_delta_brief.rs:1980; tests/knowledge_delta_quality.rs:895 |
| WP4 — Pinned serialization and verification | The published-only full-response golden was regenerated with the additive field; its byte-for-byte assertion remains active. Required test suites, formatting, planning consistency, Clippy, and the stdio re-take passed on the isolated candidate. | tests/knowledge_delta_brief.rs:2334; validation log and probe files below |

## Measured model-resolution matrix

The caller's raw argument is shown in Supplied input; ␠ denotes one literal space. supplied_model_id publishes the sanitized/trimmed spelling (therefore m13_whitespace echoes gpt-4o). Cutoff basis/date are null where the selected policy publishes no resolved cutoff.

| Probe | Supplied input | Canonical model_id | Status | Cutoff basis | Cutoff date |
|---|---|---|---|---|---|
| m13_whitespace | ␠␠gpt-4o␠␠ | gpt-4o | resolved | published | 2023-09 |
| m21_alias_resolved | DeepSeek-V3-1-Terminus | DeepSeek-V3.1-Terminus | resolved | derived | 2025-09-29 |
| m22_alias_published_only | DeepSeek-V3-1-Terminus | DeepSeek-V3.1-Terminus | no_published_cutoff | — | — |
| m02_upper | GPT-4O | gpt-4o | resolved | published | 2023-09 |
| m03_dot | gpt.4o | gpt-4o | resolved | published | 2023-09 |
| m04_slash | openai/gpt-4o | gpt-4o | resolved | published | 2023-09 |
| m05_tilde_slash | ~openai/gpt-4o | gpt-4o | resolved | published | 2023-09 |
| m06_free | gpt-4o:free | gpt-4o | resolved | published | 2023-09 |
| m11_unknown | gpt-5-nonexistent-model | null | unknown | — | — |
| m17_no_model | no ID | null | unknown | — | — |

The no-ID row has supplied_model_id: null. The unknown row retains its existing candidate gpt-5 in model_resolution.candidates. The eight matched rows carry the supplied spellings stated in their inputs, with the whitespace row trimmed. Both Terminus policies return the same canonical ID; published-only intentionally omits cutoff date and basis.

## Live MCP stdio re-take

Each raw response is retained separately with probe_id, date, version, transport, egress class, request arguments, and the complete JSON-RPC response:

| Probe | Result | Retained response |
|---|---|---|
| m13_whitespace | canonical gpt-4o; supplied field gpt-4o | ~/eggsearch-evidence/2026-12-09/m040/m13_whitespace.json |
| m21_alias_resolved | canonical DeepSeek-V3.1-Terminus; alias preserved | ~/eggsearch-evidence/2026-12-09/m040/m21_alias_resolved.json |
| m22_alias_published_only | same canonical ID; no_published_cutoff retained | ~/eggsearch-evidence/2026-12-09/m040/m22_alias_published_only.json |
| m02_upper | GPT-4O resolves to canonical gpt-4o | ~/eggsearch-evidence/2026-12-09/m040/m02_upper.json |
| m03_dot | gpt.4o resolves to canonical gpt-4o | ~/eggsearch-evidence/2026-12-09/m040/m03_dot.json |
| m04_slash | openai/gpt-4o resolves to canonical gpt-4o | ~/eggsearch-evidence/2026-12-09/m040/m04_slash.json |
| m05_tilde_slash | prefixed spelling resolves to canonical gpt-4o | ~/eggsearch-evidence/2026-12-09/m040/m05_tilde_slash.json |
| m06_free | gpt-4o:free resolves to canonical gpt-4o | ~/eggsearch-evidence/2026-12-09/m040/m06_free.json |
| m11_unknown | model_id null, supplied ID retained | ~/eggsearch-evidence/2026-12-09/m040/m11_unknown.json |
| m17_no_model | both IDs null, status unknown | ~/eggsearch-evidence/2026-12-09/m040/m17_no_model.json |

The tools/list response is retained at ~/eggsearch-evidence/2026-12-09/m040/tools_list.json: exactly nine advertised names. That capture was taken from the isolated baseline-plus-M040 worktree, so it is the baseline advertisement: its serialized nine-tool array is 36,302 bytes (SHA-256 83a9ccbba253de61d369b535752c1d0e7df94d23e717f5b6a49ed90014fc1f3c) and its full+full contract fingerprint is the baseline `b6efee129a80ac32`, not the candidate's. The candidate advertisement was captured after the integration and is retained at ~/eggsearch-evidence/2026-12-09/m041/tools_list_current.json: its serialized nine-tool array is 36,297 bytes (SHA-256 480834573d7ffb2070cf95246af085096950ab4afda2def9b7878d004cb34aa4), its pinned contract definitions are 36,294 bytes, and its full+full contract fingerprint is 301a60a24579e937. The compact contract remains fingerprint f32e9623e23dd93d / 21,734 bytes. The contract test confirms the exact pinned advertisement of the integrated candidate.

## Validation

All successful commands below ran with Rust 1.89 and CARGO_TARGET_DIR=/tmp/egg_target_m040 in the isolated baseline-plus-M040 worktree:

| Command | Result |
|---|---|
| cargo build --locked --all-features --bin eggsearch | pass |
| cargo test --locked --all-features --test knowledge_delta_brief | 62 passed, 0 failed |
| cargo test --locked --all-features --test knowledge_delta_discovery | 10 passed, 0 failed |
| cargo test --locked --all-features --test knowledge_delta_quality | 6 passed, 0 failed |
| cargo test --locked --all-features --test mcp_tool_contract | 31 passed, 0 failed |
| cargo test --locked --all-features --test static_guards | 75 passed, 0 failed |
| cargo clippy --locked --all-targets --all-features -- -D warnings | pass, no warnings |
| cargo fmt --check | pass |
| python3 packaging/check-planning-consistency.py (isolated baseline worktree) | planning-consistency: ok for the baseline planning state only; it did not include the M040 plan/status changes |
| python3 packaging/check-planning-consistency.py (intermediate shared checkout, before the control surfaces were synchronized) | failed: the registry rows, the addendum rows, and the implementation plans disagreed on the M037-M041 status |
| python3 packaging/check-planning-consistency.py (final shared checkout, every control surface synchronized) | planning-consistency: ok |
| MCP stdio probe retake | all ten listed probes returned parseable tool responses; nine advertised tools |
| cargo test --locked --all-features --test knowledge_delta_brief (integrated candidate) | 62 passed, 0 failed |
| cargo test --locked --all-features --test knowledge_delta_quality (integrated candidate) | 6 passed, 0 failed |
| cargo test --locked --all-features --test mcp_tool_contract (integrated candidate) | 31 passed, 0 failed |

The full focused-test log is ~/eggsearch-evidence/2026-12-09/m040/validation.log. The pinned-response test initially failed against the old golden because its byte string lacked the new additive field; the golden was deliberately regenerated with EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE=1, then the full suite passed with the byte assertion intact.

## Docs proposal and deviations

The proposed prose was applied verbatim to the knowledge_brief row in docs/tool-matrix.md by the integrator: “In `model_resolution`, `model_id` is the canonical catalog ID for a matched row (null when no row matched); `supplied_model_id` is the caller's supplied ID after control-character sanitization and trimming (null when no ID was supplied).” docs/knowledge-delta-cutoffs.md contains the field contract and keeps the normalization ladder unchanged.

No product stop condition was triggered. No tool, alias, argument, provider, default, advertised description/schema, catalog, resolution ladder, cutoff decision, derivation, or separator-less spelling behavior changed. No output schema edit was needed: model_resolution remains a plain open object in the advertised contract. The contract suite pins the full advertisement and confirms it is unchanged.

## Gate and integrator handoff

The canonical gate passed on the integrated candidate, and the control surfaces are synchronized: the M040 row in plans/registry.md, the M040 row and the leading status line in plans/subsystems/mcp-tool-surface-corrective-addendum.md, the implementation plan, and this record all read `closed`. The proposed docs/tool-matrix.md wording was applied verbatim by the integrator before the gate ran. The gate log is retained at ~/eggsearch-evidence/2026-12-09/m040/gate.log. The change set is commit `5bf20c1` on base `1613907`.

## Remaining risks

- The corrective change set is commit `5bf20c1` on base `1613907`, which carries M037, M038, M039, M040, and M041 together; this record, the probe files, and the gate log name that base so the verified tree is identifiable.
- The isolated worktree the M040 implementation was first built in no longer exists as a separate tree; the integrated candidate carries the same five files plus the companion milestones' changes, and the M040 suites pass on it.
- The registry row, the addendum rows, the five implementation plans, and the five closure records read the same status for M037 through M041, and the planning-consistency check passes on the integrated candidate.
- The canonical gate passed on the final tree, and the change set is commit `5bf20c1` on base `1613907`; the residual risk is limited to that one commit carrying the five milestones together.

## Measured surface

M040 changed no advertised property name, description, or schema. The measured advertisement of the integrated candidate is 36,294 bytes with digest `5ad362f329dfe04de315bfb7377c9019fd33ed3904a265f949423f1f74588801` and fingerprint `301a60a24579e937`; the search-surface total is 14,357 bytes, the sum over all tool definitions is 36,284 bytes, and the compact advertisement is 21,734 bytes with fingerprint `f32e9623e23dd93d`. The baseline advertisement was 36,299 bytes with digest `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892` and fingerprint `b6efee129a80ac32`, so the whole M037-M041 set moved the advertised surface by -5 bytes. M040 itself contributes nothing to that movement.

## Test inventory

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| knowledge_delta_brief | 61 passed | 62 passed | +1 the model-resolution matrix |
| knowledge_delta_quality | 5 passed | 6 passed | +1 the whitespace regression |
| mcp_tool_contract | 31 passed | 31 passed | 0 |
| static_guards | 75 passed | 76 passed | +1 KEV-status vocabulary guard of the companion milestone |
| tool_surface_live | 1 passed | 1 passed | 0 the pinned M029 baseline delta was re-measured for the -5-byte advertised-surface move (-41_795 definition bytes, -10_449 estimated tokens) |

The `--all-features` run lists 4,081 library unit tests and the all-features integration binaries pass with 0 failed.

## Gate result

The canonical gate passed on this candidate.

- Command: `RUSTUP_TOOLCHAIN=1.89.0 make check` from the project root, on the CI-pinned toolchain.
- Result: `GATE_EXIT: 0`.
- Log: ~/eggsearch-evidence/2026-12-09/m040/gate.log.
- `python3 packaging/check-planning-consistency.py` reports `planning-consistency: ok` on the same tree.
- Environment note: the gate ran with the gitignored vendored `.opencode/node_modules` tree moved aside, because the `docs_links` guard walks the working tree and otherwise trips over a vendored package README. The tree was restored after the run.

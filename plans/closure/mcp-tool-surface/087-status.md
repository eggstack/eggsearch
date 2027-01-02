# M087 Brief Grouped-Search Budget Priority — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/087-brief-grouped-search-budget-priority.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M087

Implementation: M087 implementation commit `aad035c` on `release/v0.4.5` above `b817bbf` (M086 implementation; registration `c1ba0a8`, planning baseline `b67c590`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. M087 changes only the brief retention order: optional guidance and telemetry are pruned before primary records; no schema shape, field, tool, alias, provider, warning code, config key, or advertised byte changed.

## Defect

The 2026-12-18 agent trial r9 audit of `b67c590` (`~/eggsearch-evidence/2026-12-18/agent-trial-r9/`, audit summary `~/eggsearch-evidence/2026-12-18/agent-trial-r9/audit-r9.txt`) found grouped-search briefs dropped every primary `groups` record while retaining bulky optional guidance and telemetry:

- `scenario-base/scn2_repo_search.json` (brief, default 8,000-character budget) returned `groups: []`, `returned_count: 0`, `omitted_count: 5`, `output_truncated: true`, and 5,440 serialized characters while retaining `next_actions` (2,392 characters) and the budget warning; `brief32-probes/brepo32_repo_search.json` returned five groups and 19,059 characters.
- `scenario-base/scn3_security_search.json` returned `groups: []`, `returned_count: 0`, `omitted_count: 2`, and 7,302 characters while retaining `vulnerabilities` (2,547 characters), `suggested_fetches` (1,180), `next_actions` (1,353), and `excerpt_economy` (177); the 32,000-character comparison returned two groups and 18,003 characters.
- `scenario-base/scn_research_brief.json` returned `groups: []`, `returned_count: 0`, `omitted_count: 1`, and 7,168 characters while retaining `next_actions` (2,513), `evidence_gaps` (2,470), `suggested_fetches` (337), and `excerpt_economy` (175); the 32,000-character comparison returned three groups and 18,893 characters.
- Consequence: `scenario-base/scn2_bundle.json` and `scn3_bundle.json` failed validation with `at least one source or fetch input is required to build an evidence bundle` because the grouped brief returned zero sources.
- Source cause: `src/mcp/projection.rs:341-468` computed the removal target (`max_chars - 512` when over budget) and removed complete primary records from the tail until the target was reached; optional guidance and telemetry were removed only after the omission warning was inserted (`:492-531`) or in the final fallback (`:556-590`). Dense grouped payloads therefore dropped every group while retaining `next_actions`, `suggested_fetches`, `excerpt_economy`, and other optional keys.
- Existing coverage: M085 regressions (`tests/mcp_projection.rs`) pinned the typed warning pair and object shape but not the retention of primary groups ahead of optional guidance; no test reproduced a dense grouped payload at the default 8,000-character budget.

## Change

1. `src/mcp/projection/brief_budget.rs` (new, 28 lines / 651 bytes, SHA-256 `d7921d1203b529ef6bcb2c4d78ec58be3531100edb648c76716ff4c4c2f9d30f`): owns the curated optional guidance/telemetry key order (`excerpt_economy`, `suggested_fetches`, `next_actions`, `providers_queried`, `routing_summary`, `workflow_coverage`, `capability_enforcement`, `suggested_fetches_omitted`, `next_actions_omitted`, `query`) and `prune_optional_key`, which removes the first present key and reports whether it removed one; the notice fallback shares this key order. M089 later removed `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` from this list because they are protected truth markers, not optional guidance (see Correction note (M089)).
2. `src/mcp/projection.rs` (1,555 lines / 56,094 bytes, SHA-256 `7cf26fb273b4c78f841d23ee670c2a6457ddeea31f101d868f6266d3136f6e69`): after string clipping and before primary-record removal, prunes optional guidance/telemetry keys while the response exceeds `max_chars` and marks `clipped = true`; computes `max_chars - 512` and omits primary records only if it still exceeds `max_chars`; notice insertion and the final fallback keep the M085 typed-pair priority and shared key order. M085 warning shape and counts, structured evidence arrays, and count accounting are unchanged. Protected truth markers were not preserved: the pre-primary loop removed `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` when reached, which M089 corrects (see Correction note (M089)).
3. `tests/mcp_projection.rs` (64 tests, SHA-256 `f3fce23eafe2b765285b53ea1f5b6210fc005245f05374cf1ad1fb2e11f4680b`; the original closure recorded stale SHA-256 `d33249f13e3d596fc831f6981949e94b05fa262f602d3cac9b448cd420022a61`, corrected by M089 and recorded in `~/eggsearch-evidence/2026-12-18/m089/hash-correction.txt`): adds `brief_grouped_search_drops_optional_guidance_before_primary_groups` and `brief_grouped_search_omits_primary_records_only_after_optional_guidance`, reproducing dense grouped repo, research, and security briefs at the default 8,000-character budget (groups retained with optional guidance dropped, no primary omission and no budget warning) and a denser case where primary records are still omitted from the tail after optional guidance and both warning views remain within budget.
4. Documentation: `docs/features.md` updated in the M087 commit; `architecture/mcp.md:457` and `docs/tool-matrix.md:198` state the optional-guidance-first order and revised count semantics and landed in the shared M088 commit together with the M088 documentation (the same shared-docs precedent as M084 landing with M085).

## Correction note (M089)

Corrected 2026-12-18 by M089 (`plans/implementation/mcp-tool-surface/089-brief-optional-pruning-truth-marker-retention.md`; closure `plans/closure/mcp-tool-surface/089-status.md`). This record originally recorded `tests/mcp_projection.rs` SHA-256 `d33249f13e3d596fc831f6981949e94b05fa262f602d3cac9b448cd420022a61`; the file at both the M087 implementation commit `aad035c` and the M089 planning baseline `14f7aac` is 3,951 lines / 144,772 bytes and hashes `f3fce23eafe2b765285b53ea1f5b6210fc005245f05374cf1ad1fb2e11f4680b`. The stale hash also appears at `~/eggsearch-evidence/2026-12-18/m087/fix-hashes.txt:3` and `restored-hashes.txt:3`; those historical mutation logs and hash files are not rewritten, and the correction is retained at `~/eggsearch-evidence/2026-12-18/m089/hash-correction.txt`.

This record also claimed protected M084 truth markers were unchanged. In fact M087's pre-primary optional pruning treated `routing_summary`, `suggested_fetches_omitted`, and `next_actions_omitted` as optional keys and removed them before primary records when reached, as the r9/r10 probes and M089's pre-fix regression demonstrate. M089 removes those keys from `OPTIONAL_KEYS`, adds a disjointness guard, restores the retained-truth contract, and records the fresh r11 live verification. M087 remains `closed` as the historical milestone; the corrective is M089.

## Mutation evidence

- Reverting the optional-pruning loop in `src/mcp/projection.rs` made `brief_grouped_search_drops_optional_guidance_before_primary_groups` fail (0 passed; 1 failed; 63 filtered; cargo exit 101; `~/eggsearch-evidence/2026-12-18/m087/mutation-pre-prune.log`); restored byte-identically to SHA-256 `7cf26fb273b4c78f841d23ee670c2a6457ddeea31f101d868f6266d3136f6e69` (`m087/fix-hashes.txt`, `m087/restored-hashes.txt`).
- Pre-fix, both new regressions failed for the recorded reasons (0 passed; 2 failed; 62 filtered; `m087/pre-fix-mcp_projection.log`).

## Live post-fix probes

The fresh 190-probe r10 trial (`~/eggsearch-evidence/2026-12-18/agent-trial-r10/`, audit `audit-r10.txt`, verification `live-r10-verification.txt`) ran the fixed binary built from the M086-M088 implementation tree; all 14 probe directories have zero missing metadata, all 14 trial logs end `TRIAL_COMPLETE`, and every probe carries `probe_id`, `date: 2026-12-18`, `version: 0.4.5`, and `egress_class: direct`.

- M087 fixed live: `scenario-base/scn2_repo_search` returned 1 group (`returned_count` 1, `omitted_count` 4, 7,143 characters) with a matched typed budget warning, and `scn2_bundle` succeeded; `scn3_security_search` returned 1 group (`returned_count` 1, `omitted_count` 1, 1 vulnerability, 6,880 characters) with the matched warning, and `scn3_bundle` succeeded; `scn_research_brief` returned 1 group (`returned_count` 1, `omitted_count` 1, 6,755 characters) with the matched warning.
- `fixes-probes/fix_repo_search_brief_8k` returned 2 groups (`omitted_count` 2, 7,473 characters); `fix_security_search_brief_8k` returned 1 group (`omitted_count` 1, 1 vulnerability, 6,163 characters); `fix_research_search_brief_8k` returned 1 group with `omitted_count: 0`, `output_truncated: true`, no budget warning, and 7,823 characters, proving optional `excerpt_economy`/`suggested_fetches`/`next_actions` dropped before primary records while `providers_queried` and `query` remained.
- `brief32-probes` returned 4 repo groups, 2 research groups, and 2 security groups with no omissions, confirming the omitted groups existed.
- M084/M085 re-verification: 0 warning-shape, parity, fetch character-accounting, and truth-key violations; `matrix_diff_count 0` across the `knowledge_brief` model-name matrix (48 non-error kb-probes, 12 operator-probes); only the two expected trailing-spelling probes differ, now rejected by M086.
- No new live defect was found in r10.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_projection` | 64 passed, 0 failed (`m087/post-fix-mcp_projection.log`; pre-fix 0 passed, 2 failed in `m087/pre-fix-mcp_projection.log`) |
| grouped regression subset (`brief_grouped_search`) | 2 passed, 0 failed, 62 filtered (`m087/post-fix-grouped.log`) |
| `cargo test --locked --all-features --test batch_fetch_retrieval` | 42 passed, 0 failed (`m087/focused-batch_fetch_retrieval.log`) |
| shared focused suites across M086-M088 | `mcp_tools` 82, `mcp_tool_contract` 34, `mcp_schema_slimming` 38, `static_guards` 87, `docs_tool_names` 5, `docs_config_snippets` 3 passed (`m088/focused-*.log`, `m086/focused-*.log`) |
| `cargo fmt --check` | passed with no output (`m088/fmt-check.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,278 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-18/m086-m088/gate-impl.log`; closing re-run in `m086-m088/gate-closing.log`) |

Test-list measurements on 2026-12-18: `cargo test --locked --all-features -- --list` counted 7,306 tests and `-- --list --ignored` counted 32 (`m088/list-all-features.log`, `m088/list-all-features-ignored.log`); `--features mock` counted 7,252 tests and 6 ignored (`m088/list-mock.log`, `m088/list-mock-ignored.log`). `docs/test-inventory.md` records these measured totals.

## Migration, security, and documentation

- Migration: no request or response schema, config schema, default, enum, or advertised surface changed. Grouped briefs may prune optional keys before primary groups; retained truth evidence and counts keep their documented meanings. No config migration, provider change, or fixture change is needed.
- Security: no new input, output, network path, trust marker, or file write; the pruning helper only removes existing optional projection keys in a fixed order.
- Documentation: `docs/features.md`, `architecture/mcp.md`, `docs/tool-matrix.md`, and `docs/test-inventory.md` state the optional-guidance-first order, count meaning, and measured test totals.

## Known limitations

- Grouped brief `returned_count` and `omitted_count` count the primary collection (`results`, `groups`, or `entries`); retained evidence arrays such as `vulnerabilities`, `claims`, and `evidence_gaps` are reported separately and do not change those counts.
- When retained primary groups and protected truth arrays still exceed the budget after optional guidance is gone, primary records are omitted from the tail and both warning views report the omission; the default 8,000-character budget can still omit some groups for dense payloads.
- Live payload sizes vary with provider responses; deterministic regressions pin both the optional-pruning-only outcome and the primary-omission outcome, and the r10 delta checks match prior behavior outside the grouped brief fix.
- The M087 optional-pruning loop also treated protected compact truth markers as optional and could remove them before primary records; M089 corrects this and the correction is recorded above.

## Record reconciliation

M087 is corrective to M084 and M085, which remain `closed`; M079-M086 remain `closed` and unmodified. M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M087. The grouped-search brief defect is proven by pre-fix failing regressions, post-fix focused suites, a byte-identical mutation restore, the canonical gate exit 0, and the fresh r10 scenario, fixes, and brief32 probes with the search-to-bundle chain restored and no new live defect.

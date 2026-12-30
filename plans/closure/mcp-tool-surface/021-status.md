# M021 Knowledge Brief Attempt Budget Allocation — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/021-knowledge-brief-attempt-budget-allocation.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M021

Implementation: M021 implementation commit `66cafbab66c3762fe5eb6d4f924b86edfdb3e152` on `release/v0.4.5` above `dd660e0` (registration `f10d0c7`, planning baseline `eedc91e`, `eggsearch 0.4.5`). The closing tree is `fa95fac`.

Decision authority: ADR-0006 (keyless deterministic retrieval), ADR-0020 (cutoff-aware knowledge brief), and ADR-0029 (cutoff evidence tiers) are untouched. The option A change modifies only the retrieval-share divisor; M015's reserve formula, split warning text, fetch reachability, `MIN_ATTEMPT_MS` 250, `MAX_ATTEMPT_MS` 5,000, empty-state vocabulary, and advertised surface stay unchanged.

## Defect and policy decision

M015 divided the 11,250 ms retrieval share by `provider_count * remaining_subqueries`, treating a parallel per-subquery fan-out as a sequence of provider attempts. On the retained 4 subqueries x 5 providers plan (40 attempts), the first wave received `11,250 / (5 x 4) = 562` ms of an 11,250 ms retrieval share and reported a 281 ms per-attempt warning; the 2026-12-24 trial probes spent 2.20-3.11 s of that share, completed 11-15 attempts, cut 12-19, and timed out 1. Option A (wave share) was selected and implemented as written.

## Change

1. `src/meta/knowledge_delta/execute.rs`: the attempt divisor is now the remaining subquery count, `per_attempt_ms = clamp(remaining / remaining_subqueries, 250, 5000)`, keeping the remaining ceiling and both clamps. `Cargo.toml` adds `tokio` test-util for paused-clock tests.
2. `tests/knowledge_delta_brief.rs`: added `a_wave_share_reaches_the_fanout`, `a_multi_wave_plan_shares_the_window_proportionally`, `the_reserve_survives_the_wave_share`, and `a_late_wave_still_receives_the_minimum`; the existing `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split` remains unchanged and passing.
3. Documentation: `architecture/evidence-workflow.md` states the share's wave unit and arithmetic; `docs/tool-matrix.md` adds the retrieval-share-by-wave clause to the `knowledge_brief` row; `architecture/test-inventory.md` updates the `knowledge_delta_brief` count; `CHANGELOG.md` records the change.

## Residual table and clamp decision (WP2)

Measured at the shipped 15,000 ms default (11,250 ms retrieval share):

| Waves | Raw wave share | Clamp binding | Clamped share | Max spend | Disclosed residual |
|---:|---:|---|---:|---:|---:|
| 1 | 11,250 ms | yes | 5,000 ms | 5,000 ms | 6,250 ms |
| 2 | 5,625 ms | yes | 5,000 ms | 10,000 ms | 1,250 ms |
| 4 | 2,812 ms | no | 2,812 ms | 11,248 ms | 2 ms |
| 8 | 1,406 ms | no | 1,406 ms | 11,248 ms | 2 ms |

Decision: `MAX_ATTEMPT_MS` remains 5,000. The shipped planner emits at most four waves, so the 4-wave default is unconditioned by the clamp (wave share 2,812 ms); for one or two waves the clamp binds and leaves the disclosed 6,250 ms or 1,250 ms residual of the retrieval share. The residual table and decision are retained in `~/eggsearch-evidence/2026-12-24/m021/manifest.json`.

## Live post-fix probes

Evidence root `~/eggsearch-evidence/2026-12-24/m021/` with `manifest.json` and the four full responses `kb_live_m021_deepseek.json`, `kb_live_m021_gpt55.json`, `kb_live_m021_no_model.json`, and `kb_live_m021_override.json` (each carries `probe_id`, `date: 2026-12-24`, `version: 0.4.5`, and `egress_class: direct`). Baseline is the retained `~/eggsearch-evidence/2026-12-24/agent-trial/kb-live-probes/` set on `dd660e0`.

| Probe | Elapsed before → after | Completed jobs before → after | Deadline-interrupted before → after | Timed-out before → after | Selected cards before → after | Fetch attempted before → after |
|---|---:|---:|---:|---:|---:|---:|
| `kb_live_m021_deepseek` | 3.11 s → 11.82 s | 15 → 18 | 12 → 10 | 1 → 0 | 2 → 4 | 2 → 3 |
| `kb_live_m021_gpt55` | 3.00 s → 12.37 s | 11 → 14 | 19 → 14 | 1 → 0 | 2 → 4 | 2 → 3 |
| `kb_live_m021_no_model` | 2.20 s → 11.47 s | 14 → 16 | 13 → 12 | 1 → 0 | 2 → 4 | 0 → 0 |
| `kb_live_m021_override` | 2.89 s → 11.91 s | 14 → 20 | 13 → 5 | 1 → 0 | 4 → 4 | 3 → 3 |

Every probe attempted 40 jobs after the change as before; `kb_live_m021_no_model` keeps `empty_state_reason: no_cutoff_resolved`, the other three keep `deltas_emitted`, and no probe returned an error. The probes show the phase now spends its reserved retrieval window and completes more attempts while the fetch reserve stays reachable.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 84 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo fmt --check` | Passed (`m098/gate-impl-fix.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (run inside `make check`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,374 passed, 0 failed, 32 ignored (`m098/gate-impl-fix.log`) |

Focused suite counts were measured on 2026-12-30: `cargo test --locked --all-features -- --list` counted 7,402 tests and `-- --list --ignored` counted 32; `--features mock` counted 7,348 tests and 6 ignored (`~/eggsearch-evidence/2026-12-24/closing/list-all-features.log`, `list-all-features-ignored.log`, `list-mock.log`, `list-mock-ignored.log`). `architecture/test-inventory.md` records these totals.

An intermediate M021 gate run (`~/eggsearch-evidence/2026-12-24/m021/gate-impl.log`) failed only `integration_test_helpers_are_defined_once` because the added test helper duplicated the shared `state_with_engines` helper; the test file now imports it from `tests/support/mod.rs`, and the focused and canonical `static_guards` runs pass.

## Migration, security, and documentation

- Migration: none; no argument, response field, storage change, provider change, or schema change.
- Security: no new outbound path or untrusted input; the existing per-attempt and aggregate deadlines still bound every provider call.
- Documentation: `architecture/evidence-workflow.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated in the implementation commit.

## Known limitations

- With one or two waves the `MAX_ATTEMPT_MS` clamp still leaves 6,250 ms or 1,250 ms of the 11,250 ms retrieval share unreachable; the decision keeps the clamp unchanged and discloses the residual in the table above.
- The plan's translated evidence path (`~/eggsearch-evidence/2026-12-08/m021/`) is the retained `~/eggsearch-evidence/2026-12-24/m021/` root recorded here.
- `a_late_wave_still_receives_the_minimum` accepts either a minimum-budget call or an interruption record without a network call, matching the M015 contract.

## Record reconciliation

M021 is a policy corrective to closed M015 and does not reopen it or its closure record. M018's deadline labels and the empty-state vocabulary are unchanged. M021, M095, M096, M097, and M098 close together; the registry and addendum status flip in the same closure change, and the addendum closes once every registered milestone is closed.

## Recommendation

Close M021. Option A is implemented, the wave-share, reserve, and minimum-budget tests pass, the residual table records the clamp decision with the disclosed residual, the live probes show the retrieval share being used and more attempts completing with fetch reachable, and the canonical gate passed.

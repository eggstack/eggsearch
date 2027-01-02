# M080 Undated Caller Override Empty-State Priority — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/080-undated-caller-cutoff-empty-state-priority.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M080

Implementation: M079-M081 commit on `release/v0.4.5` above `481be1f` (planning baseline `0112b7c`, `eggsearch 0.4.5`).

Decision authority: ADR-0020 (cutoff-aware knowledge brief), ADR-0029 (cutoff evidence tiers and derived upper bounds), and ADR-0006 (deterministic identity and ordering) are untouched. Cutoff-resolution semantics, `index_disabled` priority, resolved-cutoff deadline and failure outcomes, warning strings and codes, response shape, the advertised surface, and fixtures stay unchanged. The live ledger branches now require a resolved cutoff date (`cutoff.as_ref().is_some_and(|item| item.date.precision != DatePrecision::Unknown)`), so an undated caller override falls through to the existing unknown-precision arm.

## Defect

`run_knowledge_brief` computed `empty_state_reason` before `empty_state_reason()`: the live deadline branch, the zero-provider live branch, and the aggregate deadline branch ran for every cutoff, including a caller override whose precision is `unknown`. The retained 2026-12-17 pre-fix probe `m080/before/kb_override_unknown.json` (`cutoff_override.precision: unknown`, no date) recorded `model_resolution.status: unknown`, `cutoff_disposition: caller_declared_unknown`, `no_temporal_claim: true`, and `empty_state_reason: retrieval_deadline_exhausted`; its `structured_warnings` carried `retrieval_deadline_exhausted` and no `no_cutoff_resolved`, and its string warnings ended with `knowledge_brief_retrieval_deadline_exhausted: ...`.

The pre-fix integration run for `an_undated_override_cut_by_the_deadline_reports_no_cutoff_resolved` panicked at `tests/knowledge_delta_brief.rs:1231` with `left: String("retrieval_deadline_exhausted")`, `right: "no_cutoff_resolved"` (`m080/pre-fix-integration.log`).

## Change

1. `src/meta/knowledge_delta/execute.rs`: added `cutoff_has_resolved_date = cutoff.as_ref().is_some_and(|item| item.date.precision != DatePrecision::Unknown)` and gated the three outer live branches (the selected-empty deadline branch, the zero-provider live branch, and the deadline-exhausted branch) on it. The `cutoff.is_none()` first branch, `index_disabled` priority inside `empty_state_reason()`, the unknown-precision arm returning `NoCutoffResolved`, and every resolved-cutoff outcome are unchanged. The file is 1,503 lines / 57,703 bytes against the 1,600-line / 81,920-byte ratchet.
2. `tests/knowledge_delta_brief.rs`: added `an_undated_override_cut_by_the_deadline_reports_no_cutoff_resolved`, with `MockEngine::success("brave", vec![])` and `MockEngine::hang("duckduckgo")` at a 200 ms adapter timeout and an undated caller override; it asserts `no_cutoff_resolved`, `no_temporal_claim: true`, `model_resolution.status: unknown`, `cutoff_disposition: caller_declared_unknown`, no `cutoff_date`, a `knowledge_brief_no_cutoff_resolved:` string warning, no `retrieval_deadline_exhausted` or `retrieval_failed` string or typed warning, a day-override control reporting `retrieval_deadline_exhausted`, and a zero-provider undated control reporting `no_cutoff_resolved`. It also extended `a_live_brief_carries_the_typed_view_beside_an_unverifiable_cutoff` to assert `no_cutoff_resolved`.

## Mutation evidence

Mutation WP1 removed `cutoff_has_resolved_date` from the first live deadline branch. The focused integration test failed: `an_undated_override_cut_by_the_deadline_reports_no_cutoff_resolved` panicked at `tests/knowledge_delta_brief.rs:1231` with `left: retrieval_deadline_exhausted`, `right: no_cutoff_resolved` (`m080/mutation.log`). The source was restored byte-identically to SHA-256 `cec38ce8bbe07d05804060fecf8373d32fdacb9a1fce0e6780e9f85fb5edeb7e` (the current file hash matches).

## Live post-fix probe

`m080/after/kb_override_unknown.json` was captured over `mcp stdio` on the fixed `target/debug/eggsearch` with the default config. It reports `empty_state_reason: no_cutoff_resolved`, `no_temporal_claim: true`, `model_resolution.status: unknown`, `cutoff_disposition: caller_declared_unknown`, and the same `model_resolution` object as the pre-fix probe. Its `structured_warnings` end with `no_cutoff_resolved` and emit no `retrieval_deadline_exhausted` or `retrieval_failed` code; its string warnings end with `knowledge_brief_no_cutoff_resolved: the caller declared a cutoff with precision: unknown, so the declaration carried no date and no date was compared; the absence of a delta is not evidence of no developments`. `_tools_list.json` matches the pre-fix and post-fix advertised surface byte-for-byte (SHA-256 recorded in the M079 closure record).

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib caller_cutoff` | 9 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 78 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`final/focused-tests.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,259 passed, 0 failed, 32 ignored (`final/gate-impl.log`; closing re-run in `final/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,287 tests and `-- --list --ignored` counted 32; `--features mock` counted 7,233 tests and 6 ignored (`final/list-*.log`). `docs/test-inventory.md` records those totals.

## Migration, security, and documentation

- Migration: only the empty-state reason and warning for an undated caller override change; no request or response shape, warning code, field, provider, config key, preset, alias, or fixture changes.
- Security: no new input, output, network path, trust marker, or file write; the change only gates existing computed branches on the existing cutoff precision.
- Documentation: `docs/tool-matrix.md` and `docs/knowledge-delta-cutoffs.md` now state that an undated caller override reports `no_cutoff_resolved` even when live retrieval ends at the deadline or with no successful provider; `docs/test-inventory.md` records the re-measured totals and the M080 coverage.

## Known limitations

- The guard is at the outer live ledger branches; an index-only read and the existing unknown-precision arm are unchanged, and `index_disabled` still takes priority.
- The live probe is timing-dependent (the observed retrieval ended at the deadline); the deterministic integration test pins the branch ordering.
- No new fixture or warning code was added.

## Record reconciliation

M080 corrects no earlier closure record. M050 and M024 remain `closed`; M050's criterion that an undated caller override reports `no_cutoff_resolved` was already true at the helper, and this change closes the outer live ledger path that preempted it for a cut retrieval.

## Recommendation

Close M080. The priority defect is proven by the pre-fix probe and mutation, the integration regression passes, the focused suites and canonical gate exit 0, and the advertised surface stays byte-identical.

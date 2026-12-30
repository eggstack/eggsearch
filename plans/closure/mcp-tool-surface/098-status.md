# M098 Warning Recommendation and Batch Budget Notice Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/098-forge-recommendation-and-batch-budget-notice-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M098

Implementation: M098 implementation commit `fb48a4c67d5de147d36abc4905e0860b590c38b1` on `release/v0.4.5` above `f10d0c7` (registration `f10d0c7`, planning baseline `dd660e0`, `eggsearch 0.4.5`). The closing tree is `fa95fac`.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The change corrects warning recommendation and batch budget-notice wording only; existing warning codes, payload counts, telemetry, and advertised surface stay unchanged.

## Defect

Two agent-facing truth defects were found live in the 2026-12-24 trial. `WarningCode::ForgeTreeTruncated`'s default recommended action said the provider truncated the tree while the emitted message said `forge_tree_truncated: entry limit reached by eggsearch` (a local entry cap; provider truncation has its own `response_truncated_by_provider` warning). Separately, a degraded but successful `batch_fetch` item emitted both `batch_payload_budget_degraded` and `batch_total_budget_exhausted: item ... was degraded; remaining budget=<before item>` with the pre-degradation budget figure although 6,356 chars remained, while `docs/features.md` and `docs/tool-matrix.md` reserve `batch_total_budget_exhausted` for an omitted item with no content remaining.

## Change

1. `src/core/warning.rs`: the default `ForgeTreeTruncated` recommended action becomes `Tree listing was truncated; results may be incomplete.` (cause-neutral); the warning message is unchanged. `src/core/warning/prefixes.rs` updates its example strings to the new allowance wording.
2. `src/mcp/tools/batch_fetch.rs` and `src/mcp/tools/batch_fetch_budget.rs`: `batch_payload_budget_degraded` now reports `payload_chars={}; item allowance={remaining}; max_total_chars={total_cap}`; `had_degraded_success` tracks degraded successes so a successful degraded item emits only `batch_payload_budget_degraded` and no `batch_total_budget_exhausted`; omitted or failed items still emit `batch_total_budget_exhausted` with the actual remaining budget; skip notices pass the actual remaining allowance; the `reached the batch limit` warning is suppressed when a degraded success occurred; `budget_changed` and aggregate telemetry stay intact.
3. Tests: `src/mcp/tools/batch_fetch_budget.rs` adds `projected_batch_budget_degraded_item_emits_only_payload_warning` and `projected_batch_budget_omitted_item_still_emits_total_warning`; `tests/batch_fetch_retrieval.rs` adds `batch_structural_budget_degradation_emits_only_payload_warning` (suite 44); `tests/forge_adapter.rs` extends `gitlab_entry_limit_warning_maps_to_repo_map_forge_tree_truncated` to pin the neutral recommendation (suite 88).
4. Documentation: `docs/features.md` and `architecture/fetch.md` state the degradation-versus-omission notice semantics and allowance wording; `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated in the implementation commit.

## Live post-fix probes

Evidence root `~/eggsearch-evidence/2026-12-24/m098/` with `plan_m098.json`, `manifest.json`, `trial.log` (`TRIAL_COMPLETE`), and four responses carrying `probe_id`, `date: 2026-12-24`, `version: 0.4.5`, and `egress_class: direct`. Manifest checks are all true: `all_probes_retain_trace_fields`, `focus_compact_emits_only_payload_warning`, `forge_recommendation_cause_neutral`, `forge_warning_message_unchanged`, `links_compact_exact_limit_emits_only_payload_warning`, and `omitted_control_still_emits_total_warning`; `failures: []`.

- `m098_repo_map_same_brief`: warning message stays `forge_tree_truncated: entry limit reached by eggsearch`; the structured warning code is `forge_tree_truncated` and its recommended action no longer names the provider and contains `results may be incomplete`.
- `m098_fetch_focus_compact`: one warning `batch_payload_budget_degraded: item https://en.wikipedia.org/wiki/Rust_(programming_language) dropped document.blocks; payload_chars=6365; item allowance=50000; max_total_chars=50000`; no `batch_total_budget_exhausted`; `ok: true`, `truncated: false`, `degraded_fields: ["document.blocks"]`, `total_payload_chars: 6365`.
- `m098_fetch_links_compact`: exact-limit probe has one payload warning with `payload_chars=2000; item allowance=2000; max_total_chars=2000`, `truncated: true`, and no batch total warning.
- `m098_fetch_omitted_control`: two identical items at cap 2,000 produce the payload warning plus `batch_total_budget_exhausted: item https://www.rust-lang.org was omitted; remaining budget=0; max_total_chars=2000`; `results[0]` is `ok: true`, `results[1]` is `ok: false` with an error beginning `batch_total_budget_exhausted:`, `fetched: 1`, `failed: 1`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test batch_fetch_retrieval` | 44 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m098/focused-suites.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test forge_adapter` | 88 passed, 0 failed (`m098/focused-suites.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test mcp_projection` | 70 passed, 0 failed (`m098/focused-suites.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m098/focused-suites.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --lib batch_fetch_budget` | 2 passed, 0 failed (unit tests `projected_batch_budget_degraded_item_emits_only_payload_warning` and `projected_batch_budget_omitted_item_still_emits_total_warning`, included in the canonical gate) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m098/focused-suites.log`, `m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test comment_house_style` | 5 passed, 0 failed (`m098/focused-suites.log`) |
| `cargo test --locked --all-features --test docs_tool_names` | 5 passed, 0 failed (`m098/focused-suites.log`) |
| `cargo test --locked --all-features --test docs_provider_inventory` | 1 passed, 0 failed (`m098/focused-suites.log`) |
| `cargo fmt --check` | Passed (`m098/gate-impl-fix.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (run inside `make check`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,374 passed, 0 failed, 32 ignored (`m098/gate-impl-fix.log`) |

Test-list measurements on 2026-12-30: `--all-features` 7,402 tests / 32 ignored; `--features mock` 7,348 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/closing/list-*.log`). `architecture/test-inventory.md` records these totals.

## Migration, security, and documentation

- Migration: none; no persisted data, argument, response schema, or provider change.
- Security: no new input or outbound path; the change is string/notice truth and projection telemetry.
- Documentation: `docs/features.md`, `architecture/fetch.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated in the implementation commit.

## Known limitations

- `batch_payload_budget_degraded` reports the remaining allowance before the item and `max_total_chars`; it is not a claim of aggregate exhaustion. `batch_total_budget_exhausted` remains the notice for omitted or failed items and for genuine aggregate-limit reach without a degraded success.
- The cause-neutral forge recommendation covers both local entry-limit and provider truncation; the provider-specific path still carries `response_truncated_by_provider` with its own wording.

## Record reconciliation

M098 is corrective to closed M012, M014, and M036 without reopening them; their fetch budget and degradation contracts remain in force. M021 and M095-M098 close together, and the addendum closes once every registered milestone is closed.

## Recommendation

Close M098. The forge recommendation is cause-neutral while the warning message stays unchanged, degraded successful items emit only the truthful payload warning with an allowance label, omission still emits the total-budget notice, the four live probes and manifest checks pass, and the canonical gate passed.

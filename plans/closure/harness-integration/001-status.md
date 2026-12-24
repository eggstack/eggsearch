# Harness Integration M001 — Adapter Registry, Scoped CLI, Readback, and Existing-Seven Migration — Status

Status: closed
Date: 2026-12-18
Milestone: M001 — Adapter registry, CLI, readback, and existing-seven migration
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above the planning baseline; no commit was created (commit and push were not requested).

## Candidate and changes

All six harness-integration milestones were implemented in one integrated uncommitted working tree above the baseline rather than as separate milestone commits. This record covers M001's adapter-contract and existing-seven scope; the twenty new harnesses are accounted for by M003-M006.

- `src/integrations/registry.rs` (new): static 27-adapter `ADAPTERS` registry, alias lookup, `Transport`, `Scope`, `Strategy`, `ReadbackState`, and uniqueness guard.
- `src/integrations/paths.rs`, `plan.rs`, `entries.rs`, `json_store.rs`, `native.rs`, `execute.rs`, `readback.rs`, `bounded.rs`, `mod.rs` (new): path/env resolution, scope/strategy selection, preview and manual rendering, strict JSON atomic backup writer, bounded process helpers, apply/verify/readback pipeline, and bounded native command templates.
- `src/integrations/common.rs`, `cursor.rs`, `opencode.rs`, `mod.rs`: compatibility facade and existing-seven migrations (Cursor `type: "stdio"` and project scope; OpenCode v1/v2 detection and JSONC refusal without native CLI).
- `src/main.rs`, `src/commands/integrate.rs`, `src/process.rs`: generic `integrate list` and `integrate <harness> [--transport] [--scope] [--apply] [--json] [--executable]` CLI replacing per-client clap variants; bounded process integration.
- `tests/integrations_contract.rs` (new, 19 tests), `tests/static_guards.rs` (3 new guards), `src/integrations/bounded.rs` (6 unit tests), `src/integrations/common.rs` (10 unit tests), `src/integrations/http_verification.rs` (6 unit tests).
- `architecture/integrations.md`, `docs/integrations.md`, `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| `integrate list` and all seven existing invocations parse, preserve legacy JSON fields, default scope to `user`, and reject unknown ids/scopes before mutation | `integrate_list_reports_full_additive_inventory`, `unknown_harness_unsupported_scope_and_list_apply_fail_closed`, `executable_safety_cli_validation_and_legacy_text_output` in `tests/integrations_contract.rs`; `IntegrationReport`/`IntegrationSummary` additive fields in `src/integrations/execute.rs` and `plan.rs` | pass |
| Registry replaces hardcoded per-client CLI variants; existing seven report paths, transports, scopes, and strategies | Static `ADAPTERS` table and generic clap `integrate` command; `integrate_list_reports_full_additive_inventory`, `all_adapters_preview_declared_scopes_and_transports`, `every_adapter_renders_both_transports` | pass |
| Cursor stdio renders `type: "stdio"` and applies to user/project `.cursor/mcp.json` with backup; OpenCode detects v1/v2, prefers native CLI, edits strict JSON, and refuses JSONC direct edit | `src/integrations/cursor.rs`, `src/integrations/opencode.rs`, `src/integrations/json_store.rs`; `opencode_handles_v1_v2_jsonc_and_native_priority`, `strict_json_apply_is_atomic_backed_up_and_idempotent`, `strict_json_preserves_unrelated_keys_permissions_and_records_backup` | pass |
| Strict JSON apply works without harness binary on PATH; native CLI fails when absent; selected strategy failure never falls through; malformed JSON stays byte-identical without backup | `strict_json_apply_is_atomic_backed_up_and_idempotent`, `malformed_json_and_non_object_roots_stay_byte_identical_without_backup`, `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `server_verification_failure_reports_mutation_path_and_backup` | pass |
| Server verification remains separate from harness readback; report states `confirmed`/`unavailable`/`not_run`/`mismatch` truthfully without claiming runtime loading | `verified` vs `harness_readback`/`harness_readback_detail` in `execute.rs`/`readback.rs`; `codex_claude_and_vscode_native_flows_and_unavailable_readback`, `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `server_verification_failure_reports_mutation_path_and_backup` | pass |
| Bounded process/timeout/sanitization invariants hold; no new parser/Node/HTTP dependency; static guards and inventory docs pass | `stdin_acknowledgement_bound_is_enforced`, `stdin_acknowledgement_is_delivered`, `timeout_terminates_process_and_returns_error`, `output_cap_breach_returns_error`, `nonzero_exit_is_detected_and_failures_are_sanitized`, `shell_join_quotes_non_simple_arguments`; guards `integrations_dependency_surface_has_no_new_parsers`, `integration_processes_route_through_bounded_helper`, `integration_writes_stay_strict_json_only`; `Cargo.toml` unchanged | pass |
| Focused suites, planning consistency, hygiene, and canonical gate pass; closure, roadmap, and registry updated together | Verification table below; closure records, roadmap, and registry updated together | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `cargo fmt` / `cargo fmt --check` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 19 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 22 passed (6 bounded, 10 common, 6 http_verification) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 90 passed |
| `cargo test --locked --all-features -- --list` / `-- --list --ignored` | 7,337 tests, 32 ignored (2026-12-18 snapshot) |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass; wrapper recorded `GATE_EXIT: 0` (the Makefile emits no native marker) |

## Deviations and design notes

- M001's non-goal excluded new harness ids, but the requested delivery implemented M001-M006 together in one working tree. The integrated registry therefore contains all 27 adapters; M001's existing-seven migration evidence is the seven legacy ids and preserved report fields.
- Strict JSON targets no longer require the harness binary on `PATH`; this is the ADR-0031 decision 5 compatibility change and is documented in `docs/integrations.md` and `architecture/integrations.md`.
- Cursor stdio entries now include `type: "stdio"` for shared `.cursor/mcp.json` compatibility.

## Recommendation

Close this milestone. All acceptance criteria pass on the reviewed working tree, ADR-0031 is accepted, the canonical gate completed with `GATE_EXIT: 0`, and the only outstanding boundary is that the candidate is uncommitted and live-harness probes were not run (fixture-only evidence).

## Limitations

- Verification is fixture-only: fake CLIs and temporary config roots; no live harness probe was run or retained for this closure. Research probes recorded in the roadmap predate implementation and are not closure evidence.
- The working tree is uncommitted above `5691e546526c9837e0e1b141e596f3a1b7cad5de`; no implementation commit SHA exists for this candidate.
- Readback confirms configuration visibility at most, never that a running harness session loaded or exercised the server.
- `integrate remove` is deferred and out of scope.

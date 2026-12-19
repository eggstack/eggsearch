# Harness Integration M003 — Wave 1a Native-CLI Harnesses — Status

Status: closed
Date: 2026-12-18
Milestone: M003 — Wave 1a native-CLI harnesses
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above the planning baseline; no commit was created.

## Candidate and changes

All six harness-integration milestones landed in one integrated uncommitted working tree above the baseline. This record covers the six Wave 1a adapters.

- `src/integrations/registry.rs`: registered `gemini`, `qwen`, `kilo`, `cline`, `amp`, and `copilot` with scopes, strategy order, binary names, and readback class; no id/alias collision with the existing seven.
- `src/integrations/paths.rs`: per-adapter paths, scope resolution, and environment overrides (`CLINE_MCP_SETTINGS_PATH`, `CLINE_DATA_DIR`, `CLINE_DIR`, `KILO_CONFIG_DIR` candidates, and standard home/config roots).
- `src/integrations/entries.rs`, `native.rs`, `plan.rs`, `execute.rs`, `readback.rs`: transport-specific entries (Gemini HTTP `type: http`, Qwen `httpUrl`, Cline `type: streamableHttp`, Amp literal `amp.mcpServers` root, Copilot `type` fields), fixture-pinned native argv, and strict JSON fallback/readback.
- `tests/integrations_contract.rs`, `docs/integrations.md`, `architecture/integrations.md`, `README.md`, `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| All six adapters registered with documented ids/aliases, paths, scopes, transports, strategy precedence, and readback; no collision with existing seven | `integrate_list_reports_full_additive_inventory`, `all_adapters_preview_declared_scopes_and_transports`, `path_overrides_resolve_per_adapter_precedence`, `registry_ids_and_aliases_are_unique` | pass |
| Native argv fixture-pinned for every documented command, including Gemini/Qwen scope flags, Cline `--yes`, Amp dotted key, and Copilot HTTP form; no shell usage | `native_commands_are_argv_pinned_for_every_native_adapter`, `http_configuration_schemas_are_pinned`; static guard `integration_processes_route_through_bounded_helper` | pass |
| Project scope applyable only where documented; Kilo and Copilot project are print-only with `--apply` rejected before mutation; unsupported scopes/transports error clearly | `print_only_preview_and_apply_rejection_cover_manual_surfaces`, `unknown_harness_unsupported_scope_and_list_apply_fail_closed`, `all_adapters_preview_declared_scopes_and_transports` | pass |
| Strict JSON fallback obeys M001 atomic/backup/malformed semantics; Kilo never edits JSONC directly; native strategy failure never falls through to JSON | `strict_json_apply_is_atomic_backed_up_and_idempotent`, `strict_json_preserves_unrelated_keys_permissions_and_records_backup`, `malformed_json_and_non_object_roots_stay_byte_identical_without_backup`, `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `opencode_handles_v1_v2_jsonc_and_native_priority` (shared JSONC rule) | pass |
| Readback truthful; server verification separate; no runtime-loading claim | `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `strict_json_apply_is_atomic_backed_up_and_idempotent`, `server_verification_failure_reports_mutation_path_and_backup`; `harness_readback`/`harness_readback_detail` report fields | pass |
| Deterministic fixture tests pass keyless/offline; existing seven and static guards green; docs/README rows truthful; inventory synced | `integrations_contract` 19 passed; `static_guards` 90 passed; `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md` updated | pass |
| Focused suites, planning consistency, hygiene, and canonical gate pass; closure, roadmap, registry updated together | Verification table below; closure records, roadmap, and registry updated together | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 19 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 90 passed |
| `cargo test --locked --all-features -- --list` / `-- --list --ignored` | 7,337 tests, 32 ignored (2026-12-18 snapshot) |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass; wrapper recorded `GATE_EXIT: 0` |

## Deviations and design notes

- All six adapters are registered on the shared 27-adapter registry delivered in the integrated working tree; M001's "no new harness ids" boundary describes a sequential handoff, while this delivery implemented M001-M006 together.
- Kilo project scope and Copilot project scope choose print-only; `--apply` fails before mutation with manual paths/snippets.
- Amp uses the literal `"amp.mcpServers"` root key for both scopes; project uses the strict JSON target.

## Recommendation

Close this milestone. All acceptance criteria pass on the reviewed working tree, ADR-0031 is accepted, the canonical gate completed with `GATE_EXIT: 0`, and the only outstanding boundary is that the candidate is uncommitted and live-harness probes were not run (fixture-only evidence).

## Limitations

- Verification is fixture-only using fake CLIs and temporary roots; no live harness probe was run or retained for this closure.
- The working tree is uncommitted above `5691e546526c9837e0e1b141e596f3a1b7cad5de`; no implementation commit SHA exists for this candidate.
- Readback confirms configuration visibility at most, not runtime loading by a running harness session.

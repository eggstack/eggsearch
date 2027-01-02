# Harness Integration M004 — Wave 1b Config and Interactive Harnesses — Status

Status: closed
Date: 2026-12-18
Milestone: M004 — Wave 1b config and interactive harnesses
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above the planning baseline; no commit was created.

## Candidate and changes

All six harness-integration milestones landed in one integrated uncommitted working tree above the baseline. This record covers the three Wave 1b adapters.

- `src/integrations/registry.rs`: registered `minimax-code` (alias `mcode`), `openclaw`, and `hermes` with scopes, strategies, and readback classes.
- `src/integrations/entries.rs`: MiniMax Code stdio `{type: "stdio", command, args, enabled: true}` and HTTP `{type: "streamable-http", url, enabled: true}`; OpenClaw entry shapes.
- `src/integrations/json_store.rs`: `McpServersPreserveEnv` for MiniMax existing `env` preservation; `OpenClaw` `mcp.servers.eggsearch` root shape.
- `src/integrations/native.rs`: OpenClaw bounded capability probes (`mcp add --help`, `mcp set --help`, `mcp --help`) selecting add-with-`--no-probe`, set, or strict JSON; Hermes `mcp add` bounded help probe for `--yes`, bounded stdin `y` acknowledgement, and manual command rendering.
- `src/integrations/bounded.rs`: bounded stdin delivery/limit for Hermes; bounded probe/readback commands.
- `src/integrations/readback.rs`: OpenClaw `mcp show`/`mcp list --json` plus strict JSON compare; Hermes `mcp list --json` or honest unavailable; MiniMax strict JSON compare.
- `tests/integrations_contract.rs`, `docs/integrations.md`, `architecture/integrations.md`, `README.md`, `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| `minimax-code`/`mcode`, `openclaw`, and `hermes` registered and match paths, overrides, scopes, transports, strategies, and readback | `integrate_list_reports_full_additive_inventory`, `all_adapters_preview_declared_scopes_and_transports`, `path_overrides_resolve_per_adapter_precedence`; registry rows | pass |
| MiniMax Code strict JSON entries match researched schema, preserve unrelated keys, back up atomically, reject malformed/non-object files without mutation, and preserve existing `env` | `minimax_code_preserves_env_and_applies_through_alias`, `strict_json_preserves_unrelated_keys_permissions_and_records_backup`, `malformed_json_and_non_object_roots_stay_byte_identical_without_backup`, `http_configuration_schemas_are_pinned` | pass |
| OpenClaw capability detection selects add-with-`--no-probe` or set or strict-JSON fallback as declared; `--no-probe` asserted in add argv; native failure never falls through; env overrides and readback fixture-tested | `openclaw_capability_drift_json_fallback_and_readback`, `native_commands_are_argv_pinned_for_every_native_adapter`, `path_overrides_resolve_per_adapter_precedence`, `native_failures_do_not_fall_through_and_readback_states_are_truthful` | pass |
| Hermes never edits YAML; bounded stdin acknowledgement and future `--yes` detection fixture-tested; prompt timeout/EOF/cancel fails closed with exact manual command; readback honest | `hermes_bounded_prompt_yes_detection_and_readback_truth`, `stdin_acknowledgement_bound_is_enforced`, `stdin_acknowledgement_is_delivered`, `nonzero_exit_is_detected_and_failures_are_sanitized`; `src/integrations/native.rs` has no YAML writer | pass |
| All failure/timeout/recovery and readback truth hold; tests offline/keyless; existing adapters/guards green | `integrations_contract` 19 passed; `static_guards` 90 passed, including `integration_writes_stay_strict_json_only` | pass |
| Documentation and README rows truthful and test inventory synced; planning consistency, hygiene, canonical gate pass; closure, roadmap, registry updated together | Verification table below; docs updated; closure records, roadmap, and registry updated together | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 19 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 22 passed (bounded stdin/process helpers included) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 90 passed |
| `cargo test --locked --all-features -- --list` / `-- --list --ignored` | 7,337 tests, 32 ignored (2026-12-18 snapshot) |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass; wrapper recorded `GATE_EXIT: 0` |

## Hermes upstream state disclosure

The 2026-12-18 research recorded Hermes PR #31979 adding `--yes` as open and issue #31970 prompting on noninteractive runs. The implementation does not assume `--yes` exists: it probes bounded help at runtime, uses bounded stdin `y` acknowledgement when `--yes` is absent, and fails closed to the exact manual command on timeout/EOF/cancel. This was not verified against a live Hermes runtime.

## Deviations and design notes

- OpenClaw probes fail closed: if neither `add` with `--no-probe` nor `set` is advertised, strict JSON is used only when the target parses as strict JSON; TOML/non-JSON remains print-only.
- OpenClaw add argv always includes `--no-probe` to avoid server launch or credential side effects.

## Recommendation

Close this milestone. All acceptance criteria pass on the reviewed working tree, ADR-0031 is accepted, the canonical gate completed with `GATE_EXIT: 0`, and the only outstanding boundary is that the candidate is uncommitted and live-harness probes were not run (fixture-only evidence).

## Limitations

- Verification is fixture-only using fake CLIs and temporary roots; no live MiniMax Code, OpenClaw, or Hermes probe was run or retained for this closure.
- The working tree is uncommitted above `5691e546526c9837e0e1b141e596f3a1b7cad5de`; no implementation commit SHA exists for this candidate.

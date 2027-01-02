# Harness Integration M005 — Wave 2a JSON/Config Harnesses — Status

Status: closed
Date: 2026-12-18
Milestone: M005 — Wave 2a JSON/config harnesses
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above the planning baseline; no commit was created.

## Candidate and changes

All six harness-integration milestones landed in one integrated uncommitted working tree above the baseline. This record covers the six Wave 2a adapters.

- `src/integrations/registry.rs`: registered `droid`, `antigravity` (alias `agy`), `kiro`, `kimi-code` (alias `kimi`), `windsurf` (alias `devin`), and `grok`.
- `src/integrations/paths.rs`: Droid `~/.factory/mcp.json`/`.factory/mcp.json`, Antigravity `~/.gemini/config/mcp_config.json`/`.agents/mcp_config.json`, Kiro `~/.kiro/settings/mcp.json`/`.kiro/settings/mcp.json`, Kimi `$KIMI_CODE_HOME/mcp.json` or `~/.kimi-code/mcp.json` and project path, Windsurf new/legacy selection, and shared `.cursor/mcp.json` for Grok.
- `src/integrations/entries.rs`: Droid/Antigravity/Kiro/Kimi/Windsurf `mcpServers` entries, Antigravity/Windsurf remote `serverUrl`, and Grok/Cursor shared `type: "stdio"` entry.
- `src/integrations/native.rs`: Antigravity `agy mcp add -t stdio|http`, Kiro `kiro-cli mcp add --name eggsearch --scope global|workspace --command ... --args mcp --args stdio` or `--url`, and Droid manual-only command rendering (never invoked for apply).
- `src/integrations/readback.rs`: strict JSON compare for JSON targets; Grok bounded `grok mcp list --json` readback with `source` inspection and `.grok/config.toml` shadowing warning, falling back to strict JSON compare with shadowing unverified when the CLI is absent.
- `tests/integrations_contract.rs`, `docs/integrations.md`, `architecture/integrations.md`, `README.md`, `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| All six adapters registered with documented ids/aliases, paths/overrides, normalized scopes, transports, strategies, readback, and caveats; no collision | `integrate_list_reports_full_additive_inventory`, `all_adapters_preview_declared_scopes_and_transports`, `path_overrides_resolve_per_adapter_precedence`, `registry_ids_and_aliases_are_unique` | pass |
| Droid applies only via strict JSON for user/project and never invokes the unsafe native single-command-string command; Antigravity/Kiro native forms and strict JSON fallback fixture-pinned; Kimi and Windsurf path/scope/schema rules fixture-pinned | `native_commands_are_argv_pinned_for_every_native_adapter`, `strict_json_apply_is_atomic_backed_up_and_idempotent`, `path_overrides_resolve_per_adapter_precedence`, `http_configuration_schemas_are_pinned` | pass |
| Grok applies only to shared `.cursor/mcp.json` with `type: "stdio"` for stdio, preserves `cursor` id/alias, never invokes native TOML add, and reports TOML shadowing via bounded `grok mcp list --json` or honest unavailable/unverified; mismatch fails truthfully | `grok_shares_cursor_config_and_reports_readback_truthfully`, `native_commands_are_argv_pinned_for_every_native_adapter`, `native_failures_do_not_fall_through_and_readback_states_are_truthful` | pass |
| Strict JSON atomic/backup/malformed preservation, native failure no-fallthrough, scope rejection, scope normalization, and Windsurf single-target selection fixture-tested; no JSONC/TOML/YAML/Bash edit or new dependency | `strict_json_apply_is_atomic_backed_up_and_idempotent`, `strict_json_preserves_unrelated_keys_permissions_and_records_backup`, `malformed_json_and_non_object_roots_stay_byte_identical_without_backup`, `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `unknown_harness_unsupported_scope_and_list_apply_fail_closed`, `integrations_dependency_surface_has_no_new_parsers`, `integration_writes_stay_strict_json_only` | pass |
| Readback states truthful; server verification separate; docs/README rows truthful; inventory synced | `grok_shares_cursor_config_and_reports_readback_truthfully`, `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `integrations_contract` 19 passed; docs updated | pass |
| Planning consistency, hygiene, canonical gate pass; closure, roadmap, registry updated together | Verification table below; closure records, roadmap, and registry updated together | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 19 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 90 passed |
| `cargo test --locked --all-features -- --list` / `-- --list --ignored` | 7,337 tests, 32 ignored (2026-12-18 snapshot) |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass; wrapper recorded `GATE_EXIT: 0` |

## Deviations and design notes

- Factory Droid's documented CLI takes one command string and is argv-unsafe for paths with spaces; it is rendered for manual use only and never selected as an apply strategy.
- Grok never writes `.grok/config.toml`; the native `grok mcp add` TOML path is documented only as a terminal-only manual alternative.
- Antigravity remote entries use the documented `serverUrl` form, pinned by fixture.
- Windsurf uses the new config path by default, selects the legacy path only when it is the only existing file, and never writes both.

## Recommendation

Close this milestone. All acceptance criteria pass on the reviewed working tree, ADR-0031 is accepted, the canonical gate completed with `GATE_EXIT: 0`, and the only outstanding boundary is that the candidate is uncommitted and live-harness probes were not run (fixture-only evidence).

## Limitations

- Verification is fixture-only using fake CLIs and temporary roots; no live Droid, Antigravity, Kiro, Kimi, Windsurf, or Grok probe was run or retained for this closure. The roadmap's earlier research probe of a locally installed `grok` predates implementation and is not closure evidence.
- The working tree is uncommitted above `5691e546526c9837e0e1b141e596f3a1b7cad5de`; no implementation commit SHA exists for this candidate.
- Readback confirms configuration visibility/effective source at most, not that an agent window loaded the entry.

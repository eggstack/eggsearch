# Harness Integration M006 — Wave 2b Config and Print-Only Harnesses — Status

Status: closed
Date: 2026-12-18
Milestone: M006 — Wave 2b config and print-only harnesses
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above the planning baseline; no commit was created.

## Candidate and changes

All six harness-integration milestones landed in one integrated uncommitted working tree above the baseline. This record covers the five Wave 2b adapters and the roadmap completion evaluation.

- `src/integrations/registry.rs`: registered `roo-code` (alias `roo`), `cline-vscode`, `junie`, `goose`, and `crush`.
- `src/integrations/paths.rs`: Roo project `.roo/mcp.json` and print-only global VS Code extension-storage manual target; Cline VS Code global-storage manual path; Junie `$JUNIE_HOME/mcp/mcp.json` or `~/.junie/mcp/mcp.json` and project path; Goose YAML config path; Crush `crushrc` manual surface. No extension-storage, YAML, or Bash writer exists.
- `src/integrations/entries.rs`, `plan.rs`, `native.rs`: strict JSON entries for Roo project and Junie (stdio `command`/`args`, Roo HTTP `type: streamable-http`, Junie HTTP `url`); exact manual paths/snippets for Roo global, Cline VS Code, Goose YAML `extensions` stdio/HTTP forms, and Crush `crushrc` stdio/HTTP forms.
- `src/integrations/readback.rs`: Roo project and Junie strict JSON compare; print-only surfaces report readback unavailable/not_run honestly.
- `tests/integrations_contract.rs`, `docs/integrations.md`, `architecture/integrations.md`, `README.md`, `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| `roo-code`/`roo`, `cline-vscode`, `junie`, `goose`, and `crush` registered and match paths, scopes, transports, strategy, readback, and caveats; no id/alias collision | `integrate_list_reports_full_additive_inventory`, `all_adapters_preview_declared_scopes_and_transports`, `path_overrides_resolve_per_adapter_precedence`, `registry_ids_and_aliases_are_unique` | pass |
| Junie strict JSON user/project apply and Roo project strict JSON apply preserve unrelated entries, back up, keep malformed files byte-identical, and report readback truthfully; env overrides/schema fixtures pass | `strict_json_apply_is_atomic_backed_up_and_idempotent`, `strict_json_preserves_unrelated_keys_permissions_and_records_backup`, `malformed_json_and_non_object_roots_stay_byte_identical_without_backup`, `http_configuration_schemas_are_pinned`, `path_overrides_resolve_per_adapter_precedence` | pass |
| All print-only surfaces (Roo global, Cline VS Code, Goose, Crush) preview exact path/snippet, reject apply before mutation, report readback unavailable/not_run; no extension-storage, YAML, or Bash write path exists or is invoked | `print_only_preview_and_apply_rejection_cover_manual_surfaces`; static guard `integration_writes_stay_strict_json_only`; `integrations_dependency_surface_has_no_new_parsers` | pass |
| Cline VS Code documented distinct from Cline CLI; Roo global path uncertainty disclosed; Goose/Crush manual surfaces match documented locations/syntax | `http_configuration_schemas_are_pinned`; `docs/integrations.md` sections for Cline CLI vs VS Code, Roo global extension storage, Goose YAML, and Crush `crushrc` | pass |
| Readback truthful; server verification separate; docs/README rows truthful; inventory synced | `native_failures_do_not_fall_through_and_readback_states_are_truthful`, `integrations_contract` 19 passed; docs updated | pass |
| Planning consistency, hygiene, canonical gate pass; closure, roadmap, registry updated together | Verification table below; closure records, roadmap, and registry updated together | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 19 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 90 passed |
| `cargo test --locked --all-features -- --list` / `-- --list --ignored` | 7,337 tests, 32 ignored (2026-12-18 snapshot) |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass; wrapper recorded `GATE_EXIT: 0` |

## Roadmap completion evaluation

ADR-0031 is accepted; M001-M006 are closed together on this candidate; all 27 harness ids in the roadmap Appendix A (seven existing plus twenty new) are present in `ADAPTERS` and covered by `tests/integrations_contract.rs`; every scope/transport resolves to a declared apply strategy or an explicit print-only/unsupported outcome; readback truth is reported separately from server verification; the installer one-command flags are implemented and tested on Unix plus behavioral PowerShell via `pwsh` on Linux; README/docs match the adapter matrix; and the canonical gate passed with `GATE_EXIT: 0`. The roadmap completion definition is therefore satisfied, with the host limitation below recorded.

## Deviations and design notes

- Roo Code declares both scopes but selects strict JSON only for project `.roo/mcp.json`; user/global is print-only because VS Code extension-storage paths vary and are never guessed or edited.
- Cline VS Code extension is a separate print-only adapter and never writes extension global storage; it is distinct from the `cline` CLI adapter that edits user settings through the CLI or strict JSON.
- Goose YAML and Crush `crushrc` remain print-only with exact snippets; `--apply` fails before mutation and no YAML/Bash writer exists.

## Recommendation

Close this milestone. All acceptance criteria pass on the reviewed working tree, ADR-0031 is accepted, the canonical gate completed with `GATE_EXIT: 0`, and the only outstanding boundary is that the candidate is uncommitted and live-harness probes were not run (fixture-only evidence).

## Limitations

- Verification is fixture-only using temporary roots and fake CLIs; no live Roo Code, Cline VS Code extension, Junie, Goose, or Crush probe was run or retained for this closure.
- The PowerShell installer behavioral tests ran on Linux `pwsh` via the actual extracted `Install-Candidate` function; the Windows-specific host path was not executed on Windows.
- The working tree is uncommitted above `5691e546526c9837e0e1b141e596f3a1b7cad5de`; no implementation commit SHA exists for this candidate.
- Readback states configuration visibility at most, never extension or harness runtime loading.

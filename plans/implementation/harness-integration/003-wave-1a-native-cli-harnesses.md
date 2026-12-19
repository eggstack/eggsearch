# M003 — Wave 1a Native-CLI Harnesses

Status: closed

Date: 2026-12-18

Owner: integrations subsystem maintainers

Subsystem: harness integration

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree

Registered by: 2026-12-18 harness integration research and proposed ADR-0031.

Why proposed: ADR-0031 is proposed and M001 is not closed; this wave becomes handoff-ready only after ADR-0031 acceptance and M001 closure.

## Source roadmap and milestone

`plans/subsystems/harness-integration-roadmap.md` M003 (Wave 1a).

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print-by-default, explicit `--apply`, atomic backed-up strict JSON edits, `eggsearch` entry only, and never register ephemeral build binaries.
- `plans/001-terminology-and-domain-model.md` §6: local binary/client setup remains deterministic and keyless; no hosted dependency.
- `plans/003-planning-process.md` §2.4, §6: bounded handoff and evidence at the stated baseline.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (proposed): registry, scope, strategy precedence, strict-JSON-only direct edits, two-stage verification/readback, and bounded process rules.
- M001's implemented adapter contract and additive report fields are the interface baseline for this wave.

## Primary class

Capability. Adds six documented harness integrations with explicit scopes, strategies, readback truth, and deterministic fixtures.

## Objective

1. Register and implement six Wave 1a adapters: `gemini` (Gemini CLI), `qwen` (Qwen Code), `kilo` (Kilo Code), `cline` (Cline CLI), `amp` (Amp), and `copilot` (GitHub Copilot CLI).
2. Match the roadmap register for paths, env overrides, normalized scopes, transports, strategy precedence, readback, and print-only/unsupported outcomes.
3. Add deterministic fake-CLI and temp-config fixtures for every adapter, including scope rejection, native argument boundaries, strict JSON fallback/backup, and readback states, with no network or installed-harness requirement.
4. Update integration docs, README support/one-command rows (coordinated with M002), and test-inventory/testing docs.

## Non-goals

- No harness outside the six listed here; no M004-M006 ids or aliases.
- No installer flag change (M002) and no change to M001 core behavior except additive hooks needed for these adapters.
- No project-scope apply for Kilo or Copilot; no project-scope native flag invention for Amp or any adapter where it was not documented.
- No JSONC/TOML/YAML/Bash direct editing; no new parser/Node dependency.
- No login/account/auth flows, extension installation, marketplace listing, or MCP tool/provider changes.
- No live harness probe requirement; unrun real-host probes must be reported honestly.

## Readiness

- Hard dependencies: ADR-0031 accepted and M001 closed. Neither is true at this baseline, so this milestone is proposed and not handoff-ready.
- Soft dependency: M002 for README matrix rows; coordinate docs edits and never advertise an adapter before it lands.
- Interface contract is ADR-0031 plus M001's `integrate <harness>` CLI and additive summary/report fields (`scope`, `strategy`, `harness_readback`, `harness_readback_detail`, list `aliases`, `scopes`, `readback`).
- Research evidence is recorded in the roadmap §4.1 and Appendix A; installed helpers may be probed only in isolated temp roots, never against the user's real home.

## Current implementation evidence at `5691e546526c9837e0e1b141e596f3a1b7cad5de`

- The baseline has `Client` with seven variants (`src/integrations/common.rs:46-78`) and seven `IntegrateCmd` variants (`src/main.rs:176-222`); none of `gemini`, `qwen`, `kilo`, `cline`, `amp`, or `copilot` exists.
- Config rendering is hardcoded per existing client in `src/integrations/common.rs:248-253`; apply, paths, and availability are hardcoded in `:266-292`, `:470-480`, and `:504-526`. Verification only checks eggsearch's MCP server at `:624-681`.
- No env-override path resolution, scope concept, readback, or fake-CLI fixture framework exists; M001 creates those seams.
- Research baseline: local `gemini 0.40.1` probe wrote `~/.gemini/settings.json` `mcpServers.eggsearch` via `gemini mcp add --scope user eggsearch /bin/echo mcp stdio`. `kilo`, `qwen`, `cline`, `amp`, and `copilot` were not installed locally; their documented contracts are recorded in the roadmap Appendix A and must be fixture-verified against primary docs at implementation.

## Adapter specifications

| ID | Harness and binary | Scopes and targets | Native strategy and transports | Strict JSON fallback and readback | Key rules |
|---|---|---|---|---|---|
| `gemini` | Gemini CLI / `gemini` | user `~/.gemini/settings.json`, project `.gemini/settings.json`; `mcpServers` | `gemini mcp add -s user` or `-s project` `eggsearch <exe> mcp stdio`; HTTP `--transport http` | Strict JSON fallback both scopes; strict JSON compare readback | Native default scope is project, so always pass scope explicitly; local 0.40.1 wrote `mcpServers.eggsearch`. |
| `qwen` | Qwen Code / `qwen` | user `~/.qwen/settings.json`, project `.qwen/settings.json`; `mcpServers` | `qwen mcp add --scope user` or `--scope project` `eggsearch <exe> mcp stdio`; HTTP `--transport http` uses `httpUrl` | Strict JSON fallback both scopes; strict JSON compare readback | Native default is user but pass scope explicitly; document that untrusted folders skip MCP. |
| `kilo` | Kilo Code / `kilo` | Global config via `Global.Path.config` or `KILO_CONFIG_DIR`, default `kilo.json`; user/global only | `kilo mcp add eggsearch -- <exe> mcp stdio`; HTTP `--url` | Strict JSON fallback only when target file parses as strict `.json`; strict JSON compare or unavailable readback | No `--scope`; project is print-only manual config; native preserves JSONC via `jsonc-parser`; never edit JSONC directly. |
| `cline` | Cline CLI / `cline` | user `~/.cline/data/settings/cline_mcp_settings.json` with `CLINE_DIR` override; user only | `cline mcp add eggsearch --yes -- <exe> mcp stdio`; HTTP `cline mcp add eggsearch <url> --transport http --yes` | Strict JSON fallback user; strict JSON compare readback | Separate from Cline VS Code extension; project unsupported; pass noninteractive `--yes`. |
| `amp` | Amp / `amp` | user `~/.config/amp/settings.json`, project `.amp/settings.json`; literal key `"amp.mcpServers"` | `amp mcp add eggsearch -- <exe> mcp stdio`; HTTP positional URL | Strict JSON fallback both scopes; strict JSON compare readback | Preserve literal dotted key `amp.mcpServers`; project apply uses strict JSON target because no project native flag was verified. |
| `copilot` | GitHub Copilot CLI / `copilot` | user `~/.copilot/mcp-config.json`; project docs name `.mcp.json` and `.github/mcp.json`, so project is print-only | `copilot mcp add eggsearch -- <exe> mcp stdio`; HTTP `copilot mcp add --transport http eggsearch <url>` | Strict JSON fallback user; strict JSON compare readback; project print-only | Two documented project locations prevent choosing silently; print both paths in manual output; no project apply. |

## Invariants that cannot regress

- All M001/ADR-0031 invariants: print default, `--apply` only, `eggsearch` entry only, strict JSON atomic/backup/malformed preservation, ephemeral path rejection, no shell, bounded process, no new parser/Node/HTTP dependency.
- Existing seven adapter ids, aliases, report fields, and CLI invocations stay unchanged; new ids/aliases are unique and do not shadow legacy ids.
- Scope is explicit; unsupported scope errors before mutation; project scope resolves from the current directory and never redirects to user.
- Native selection requires the declared binary/capability; a native failure does not fall through to JSON; JSON fallback for Kilo applies only to strict JSON files.
- Readback states remain truthful: strict JSON compare only when the target is strict JSON, native readback only when documented and bounded, otherwise unavailable; never claim runtime loading.
- Docs advertise only landed adapters and never claim a live probe for an uninstalled harness.

## Expected production changes

- Add adapter entries/modules for the six harnesses under the M001 registry; register canonical ids and aliases in the ordered registry table.
- Extend `tests/integrations_contract.rs` with fake-CLI fixtures, temp-root path cases, config fixtures, and readback cases for all six.
- Update `docs/integrations.md` (paths, scopes, commands, caveats, print-only rows), `architecture/integrations.md` (adapter table/readback notes), `README.md` (supported ids and one-command rows coordinated with M002), and any installation docs listing supported harnesses.
- Sync test counts/placement in `docs/test-inventory.md`, `architecture/testing.md`, and `skills/eggsearch-dev/SKILL.md`.
- Do not modify M001 core behavior except additive adapter hooks; if a core change is required, include regression tests and record the deviation in the closure.

## Migration and compatibility

- Purely additive ids/aliases; existing seven behavior unchanged. Default scope remains `user` for all six.
- Native CLI behavior follows documented flags with explicit scope; where a harness has no project native scope (Kilo, Copilot), project is print-only and `--apply` errors before mutation.
- Strict JSON fallback allows apply without the harness binary, consistent with ADR-0031; `available` still reports binary detection honestly.
- HTTP support is advertised only where documented; for unsupported transport/scope combinations, fail closed with accepted values rather than rendering a guessed shape.
- README/docs rows are added only when the adapter is implemented and tested; earlier waves remain valid after this wave.

## Ordered work packages

1. **WP1 — Wave fixture helpers.** Extend `tests/integrations_contract.rs` with reusable fake-CLI executables/scripts that record argv and return controlled stdout/stderr/exit/timeout behavior, plus temp-home/temp-project helpers and injected env overrides. Ensure tests are cross-platform and never depend on installed harnesses or network.
2. **WP2 — Gemini CLI and Qwen Code adapters.** Implement `gemini` and `qwen` with user/project paths, explicit native scope flags, HTTP handling (Gemini `--transport http`; Qwen `httpUrl`), strict JSON fallback and readback, and fixtures. Verify native default scope pitfalls do not redirect user applies.
3. **WP3 — Kilo Code and Cline CLI adapters.** Implement `kilo` with global path resolution (`KILO_CONFIG_DIR` / config root), native add preserving JSONC, strict JSON fallback only when parseable, project print-only, and readback truth; implement `cline` with `CLINE_DIR` override, native `--yes` argv, HTTP form, strict JSON fallback, and user-only scope.
4. **WP4 — Amp and GitHub Copilot CLI adapters.** Implement `amp` with literal `"amp.mcpServers"` key, user/project strict JSON targets and native user add; implement `copilot` with native user add/HTTP form, strict JSON user fallback, and project print-only output naming both documented paths. Add fixtures for both transports, scopes, and readback.
5. **WP5 — Readback, rejection, and no-fallthrough coverage.** For each adapter add fixture cases: strict JSON readback confirmed and mismatch, unavailable readback where no documented native/JSON path, native failure with no JSON fallback, malformed JSON untouched, unsupported scope and transport errors, and print-only project apply rejection for Kilo/Copilot.
6. **WP6 — Docs, inventory, and verification.** Update integrations/architecture/README/install docs and test inventory/testing skill counts; run focused contract suite, static guards, planning consistency, hygiene, and canonical gate; write `plans/closure/harness-integration/003-status.md` and update roadmap/registry.

## Failure, timeout, and recovery semantics

- Unknown id/alias, unsupported scope, unsupported transport, print-only scope with `--apply`, missing native binary for a native strategy, and malformed JSON fail before or without mutation as M001 specifies.
- Native command failure (nonzero, timeout, output cap) returns nonzero with sanitized output and does not fall back to strict JSON. Cline's `--yes` and other noninteractive flags are always passed to avoid prompts; a prompt/hang is a bounded timeout failure.
- Kilo JSONC without native CLI is print-only and `--apply` errors with manual guidance; do not parse comments or rewrite JSONC.
- Strict JSON write uses M001's backup/temp/fsync/rename; malformed/non-object inputs stay byte-identical with no backup.
- Readback mismatch returns nonzero and names the path and backup; readback unavailable succeeds only when server verification passes and states the limitation; failed readback command degrades to unavailable/mismatch failure without claiming confirmation.
- Gemini/Qwen native default-scope differences are fixture-pinned so no apply targets the wrong scope.
- No secret/env capture; project paths shown relative or absolute without leaking unrelated environment.

## Required tests

- Per adapter: registry id/alias resolution; user and project scope (or explicit project print-only/error); stdio and http rendering/argv; path overrides (KILO_CONFIG_DIR, CLINE_DIR where applicable); strict JSON merge/backup/malformed preservation; native command failure/no-fallthrough; readback confirmed/unavailable/mismatch; no network.
- Gemini: explicit `-s user`/`-s project` argv even though native default is project; local probe shape `mcpServers.eggsearch` fixture.
- Qwen: HTTP `httpUrl` schema; untrusted-folder caveat documented.
- Kilo: JSONC + native fixture writes without direct edit; JSONC without native CLI is print-only; strict JSON fallback; project scope print-only.
- Cline: `--yes` argv for stdio/http; `CLINE_DIR` path; separate from VS Code extension.
- Amp: literal `"amp.mcpServers"` key preserved; user native vs project strict JSON.
- Copilot: user native add and HTTP argv; project print-only names both paths; readback JSON for user.
- Existing seven regression tests remain green; no new dependency/static guard failures.

## Focused and broad verification

```sh
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_provider_inventory
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

The canonical gate must report `GATE_EXIT: 0`; record test counts in the closure record.

## Static guards and docs to update

- `tests/integrations_contract.rs`: all new adapter fixture coverage; registry uniqueness test ensures no id/alias collision with existing seven.
- `tests/static_guards.rs`: existing M001 guards continue; no new parser/Node dependency and bounded command usage checked.
- `docs/integrations.md`: six new user-facing sections/rows with paths, scopes, native commands, JSON fallback, readback meaning, print-only cases.
- `architecture/integrations.md`: adapter table/strategy/readback notes and research-driven caveats.
- `README.md` and install/deployment docs: add supported ids and (if M002 has landed) one-command matrix rows; coordinate with M002 and do not advertise before implementation.
- `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`: sync new suite cases/counts.
- `plans/subsystems/harness-integration-roadmap.md` and `plans/registry.md`: update only at closure.

## Acceptance criteria

1. All six adapters are registered with documented ids/aliases, paths, scopes, transports, strategy precedence, and readback behavior matching the roadmap register; no id/alias collides with existing seven.
2. Native argv is fixture-pinned for every documented command, including Gemini/Qwen scope flags, Cline `--yes`, Amp dotted key, and Copilot HTTP form; no shell usage.
3. Project scope is applyable only where documented; Kilo and Copilot project are print-only with `--apply` rejected before mutation; unsupported scopes/transports error clearly.
4. Strict JSON fallback obeys M001 atomic/backup/malformed semantics; Kilo never edits JSONC directly; a selected native strategy failure never falls through to JSON.
5. Readback states are truthful (confirmed/unavailable/mismatch), server verification stays separate, and no message claims runtime loading.
6. Deterministic fixture tests pass keyless/offline; existing seven and static guards remain green; docs/README rows are truthful and test inventory synced.
7. Focused suites, planning consistency, hygiene, and `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` pass with `GATE_EXIT: 0`; closure record, roadmap, and registry updated together.

## Stop conditions

- Stop before starting if ADR-0031 is not accepted or M001 is not closed.
- Stop and record a deviation if primary docs/help cannot verify a noninteractive native form or path/scope contract for an adapter; do not guess. Downgrade that adapter/scope to print-only or strict JSON only where the file is strict JSON and documented, and disclose it.
- Stop if a required behavior needs JSONC/TOML/YAML/Bash parsing or editing, or a new dependency; return to planning with evidence.
- Stop if a test requires network, installed harnesses, or user home writes; use fixtures/temp roots only.
- Do not claim a live probe for an installed harness unless retained outside the repo; never claim one for uninstalled harnesses.

## Required closure evidence

- `plans/closure/harness-integration/003-status.md` with implementation commits, requirement-to-evidence matrix for all six adapters, exact focused/broad command outputs and test counts, `GATE_EXIT: 0`, docs/inventory updates, README row coordination evidence, honest limitations (including unrun live harnesses), and recommendation.
- Optional live probe evidence, if any, retained under a named path outside the repository with probe ids/date; otherwise state fixture-only verification.
- Updated roadmap M003 row and registry status/closure link when closed.

## Handoff notes

This plan is proposed and not yet handoff-ready. Do not start until ADR-0031 and M001 close. Implement only the six adapters above; M004-M006 ids, installer changes, core M001 rewrites, and removal flows are out of scope. Coordinate README/docs edits with M002. If a primary-source detail turns out different from the roadmap register, preserve fail-closed behavior and record the discrepancy rather than inventing syntax.

# M005 — Wave 2a JSON/Config Harnesses

Status: closed

Date: 2026-12-18

Owner: integrations subsystem maintainers

Subsystem: harness integration

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree

Registered by: 2026-12-18 harness integration research and proposed ADR-0031.

Why proposed: ADR-0031 is proposed and M001 is not closed; this wave becomes handoff-ready only after ADR-0031 acceptance and M001 closure.

## Source roadmap and milestone

`plans/subsystems/harness-integration-roadmap.md` M005 (Wave 2a).

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print-by-default, explicit `--apply`, atomic backed-up strict JSON edits, `eggsearch` entry only, never register ephemeral build binaries.
- `plans/001-terminology-and-domain-model.md` §6: local deterministic client setup, no hosted dependency.
- `plans/003-planning-process.md` §2.4, §6: bounded handoff and evidence at the stated baseline.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (proposed): registry, scope, strategy precedence, strict-JSON-only direct edits, bounded native commands, two-stage verification/readback, no silent scope/strategy fallback.
- M001's implemented adapter contract, additive report fields, and strict JSON writer are the interface baseline.

## Primary class

Capability. Adds six harness integrations with argv-safe strict JSON targets, native-first behavior where documented, and truthful Grok shared-config shadowing readback.

## Objective

1. Register and implement six Wave 2a adapters: `droid` (Factory Droid), `antigravity` (alias `agy`), `kiro` (Kiro CLI), `kimi-code` (alias `kimi`), `windsurf` (alias `devin`), and `grok` (Grok Build).
2. Use strict JSON config targets where native CLIs are unsafe or absent, and native-first commands only where documented and argv-safe.
3. Implement the Grok Build decision: one shared `.cursor/mcp.json` entry (user and project) with `type: "stdio"`, preserving the `cursor` id/alias, reporting `.grok/config.toml` shadowing where Grok readback is available, and documenting native `grok mcp add` only as a terminal-only manual alternative.
4. Add deterministic fixtures for paths, env overrides, schema shapes, scopes, transports, readback, shadowing, and failure paths; update docs and test inventory.

## Non-goals

- No editing of `.grok/config.toml`, JSONC, TOML, YAML, or Bash; no Grok terminal-only TOML write path.
- No Factory Droid native single-command-string apply (argv-unsafe for paths with spaces); render it for manual use only.
- No new harnesses outside these six; no M006 ids; no installer changes (M002) or core M001 rewrites beyond additive hooks.
- No Windsurf legacy-to-new migration; never write both new and legacy config files.
- No claim that grok list readback proves Agents Window loaded the entry; readback confirms config visibility/effective source only.
- No live harness probe requirement; uninstalled harnesses rely on primary docs plus fixtures and unrun probes are disclosed.

## Readiness

- Hard dependencies: ADR-0031 accepted and M001 closed. Neither is true at this baseline, so this milestone is proposed and not handoff-ready.
- Soft dependency: M002 for README matrix rows; coordinate docs edits and advertise only landed adapters.
- Interface contract is ADR-0031 plus M001's `integrate <harness>` CLI and additive report fields (`scope`, `strategy`, `harness_readback`, `harness_readback_detail`, warnings/detail).
- Research evidence lives in roadmap §4.1 and Appendix A; local `grok 2.0.15` probe established shared-config acceptance and `grok mcp list --json` source reporting. `droid`, `agy`, `kiro-cli`, `kimi`, and Windsurf were not installed locally; fixture coverage is mandatory.

## Current implementation evidence at `5691e546526c9837e0e1b141e596f3a1b7cad5de`

- The baseline has only the seven hardcoded `Client` variants (`src/integrations/common.rs:46-78`) and seven `IntegrateCmd` variants (`src/main.rs:176-222`); none of these six harnesses exists.
- `src/integrations/cursor.rs` renders stdio without `type`, and `src/integrations/common.rs:513-526` resolves Cursor only at `~/.cursor/mcp.json`. M001 changes Cursor to emit `type: "stdio"` and adds project scope, preparing the shared Grok Build target.
- Existing verification (`src/integrations/common.rs:624-681`) checks only eggsearch's MCP server; no harness readback or shadowing concept exists.
- Grok research: Agents Window docs (`https://docs.grok.com/build/agents-window/mcp.md`) mark `type` required Yes for stdio, examples omit it, and the shared config is `.cursor/mcp.json`; Terminal reads `.cursor/mcp.json` below `.grok/config.toml` and `.claude.json`. Local `grok 2.0.15` accepted `type: "stdio"` in a temp-home `.cursor/mcp.json` and `grok mcp list --json` reported the source; `grok mcp add` wrote `~/.grok/config.toml` or project `.grok/config.toml` for terminal-only use.
- Other research: Kiro CLI syntax `kiro-cli mcp add --name <name> --scope global/workspace --command <cmd> --args ...` (repeatable, comma list, or JSON array) with `~/.kiro/settings/mcp.json` / `.kiro/settings/mcp.json`. Antigravity `agy mcp add [flags] <name> <commandOrUrl> [args...]` with `-t/--type stdio/http`, global `~/.gemini/config/mcp_config.json`, workspace `.agents/mcp_config.json` manual. Factory Droid config `mcpServers` at `~/.factory/mcp.json` / `.factory/mcp.json`, native CLI takes one command string. Kimi Code strict JSON at `~/.kimi-code/mcp.json` or `$KIMI_CODE_HOME/mcp.json` / project `.kimi-code/mcp.json`. Windsurf/Devin config at `$XDG_CONFIG_HOME/devin/mcp_config.json` (Windows `%AppData%/devin/mcp_config.json`), legacy `~/.codeium/windsurf/mcp_config.json`.

## Adapter specifications

| ID | Harness and binary | Scopes and targets | Strategy and transports | Readback | Key rules |
|---|---|---|---|---|---|
| `droid` | Factory Droid / `droid` | user `~/.factory/mcp.json`, project `.factory/mcp.json`; `mcpServers` | Strict JSON atomic with backup both scopes; stdio `{command, args}`, HTTP `{url}` (fixture-pinned schema) | Strict JSON compare | Native `droid mcp add <name> <urlOrCommand...> --type ...` takes one command string; never use for apply because paths with spaces are unsafe; render native command for manual reference only. |
| `antigravity` (`agy`) | Antigravity / `agy` | user `~/.gemini/config/mcp_config.json` (CLI global), project `.agents/mcp_config.json`; `mcpServers` | User: native `agy mcp add -t stdio ...` or `-t http` when available, else strict JSON fallback; project strict JSON apply | Strict JSON compare | Workspace config is manual in CLI but strict JSON; HTTP remote uses documented `serverUrl` field (fixture-pinned; do not emit both `serverUrl` and `url`); do not confuse with Gemini CLI `~/.gemini/settings.json`. |
| `kiro` | Kiro CLI / `kiro-cli` | user/global `~/.kiro/settings/mcp.json`, project/workspace `.kiro/settings/mcp.json` | Native `kiro-cli mcp add --name eggsearch --scope global` or `--scope workspace --command <exe> --args mcp --args stdio` (or `--url` for HTTP); strict JSON fallback both scopes | Strict JSON compare | Normalize `user` to `global` and `project` to `workspace`; repeatable `--args` form is fixture-pinned; HTTP `--url` form documented. |
| `kimi-code` (`kimi`) | Kimi Code / `kimi` | user `~/.kimi-code/mcp.json` or `$KIMI_CODE_HOME/mcp.json`, project `.kimi-code/mcp.json`; `mcpServers` | Strict JSON atomic with backup both scopes; stdio `command`/`args`, HTTP `url` | Strict JSON compare | No shell add CLI; TUI `/mcp-config` is manual; preserve unrelated entries; env override `KIMI_CODE_HOME`. |
| `windsurf` (`devin`) | Windsurf / Devin Cascade | user `$XDG_CONFIG_HOME/devin/mcp_config.json` (default `~/.config/devin/mcp_config.json`, Windows `%AppData%/devin/mcp_config.json`); legacy `~/.codeium/windsurf/mcp_config.json`; `mcpServers` | Strict JSON atomic with backup user only | Strict JSON compare | Use new path by default; if only legacy exists, target legacy and report path; never write both; remote documented `serverUrl` form fixture-pinned; project unsupported. |
| `grok` | Grok Build / `grok` | shared user `~/.cursor/mcp.json`, project `<cwd>/.cursor/mcp.json` | Strict JSON atomic with backup into shared `.cursor/mcp.json`; never invoke `grok mcp add` for apply; stdio entry includes `type: "stdio"`, HTTP `{url}` | Strict JSON compare of shared target plus optional bounded `grok mcp list --json` when available; inspect entry `source`, report `.grok/config.toml` shadowing; if CLI unavailable report shadowing unverified | Preserve `cursor` id/alias; shared file serves Cursor and Grok Build; backup touches only `eggsearch` entry; document terminal-only `grok mcp add` manual alternative; project root is current directory. |

## Invariants that cannot regress

- All M001/ADR-0031 invariants: print default, `--apply` only, `eggsearch` entry only, strict JSON atomic/backup/malformed preservation, ephemeral path rejection, no shell, bounded process, no new parser/Node/HTTP dependency.
- Existing seven, M003, and M004 ids/aliases/report fields stay unchanged; new ids/aliases unique.
- No TOML/JSONC/YAML/Bash edits; `.grok/config.toml` is never written or parsed as config; shadowing is reported only from documented bounded readback or marked unverified.
- Factory Droid apply is strict JSON only; native single-string command never used for mutation.
- Kiro/Antigravity native selection requires documented binary; native failure does not fall through to JSON; strict JSON fallback preserves backups.
- Windsurf targets exactly one path (new or legacy) and reports which; never writes both.
- Readback truth: shared strict JSON compare and Grok effective-source/shadowing detail are separate facts; no runtime loading claim.

## Expected production changes

- Add adapter entries/modules for `droid`, `antigravity` (alias `agy`), `kiro`, `kimi-code` (alias `kimi`), `windsurf` (alias `devin`), and `grok` under the M001 registry.
- Implement per-adapter path resolution (env overrides `KIMI_CODE_HOME`, `XDG_CONFIG_HOME`, Windows AppData, legacy Windsurf fallback), scope normalization (`global/workspace` for Kiro), schema renderers, and strict JSON apply hooks.
- Extend the readback seam for Grok's bounded `grok mcp list --json` parsing and shadowing detail; report unavailable/unverified honestly when CLI is absent or readback fails.
- Extend `tests/integrations_contract.rs` with fixtures for all six and Grok shadowing/effective-source cases.
- Update `docs/integrations.md`, `architecture/integrations.md`, `README.md` (coordinated with M002), and test-inventory/testing skill docs.

## Migration and compatibility

- Purely additive ids/aliases; default scope `user`; existing Cursor id remains and now shares the same `.cursor/mcp.json` target as `grok`. Applying either updates only the `eggsearch` entry with a backup; unrelated servers and `cursor`/`grok` coexistence are documented.
- Grok Build users with an existing `.grok/config.toml` eggsearch entry receive a shadowing warning where Grok readback is available; eggsearch does not delete or rewrite that TOML. Terminal-only native command is documented as manual alternative.
- Antigravity and Kiro project scopes use normalized paths; Kiro maps `user`/`project` to native `global`/`workspace`. Unsupported scope/transport combinations error clearly.
- Factory Droid apply works without `droid` on PATH; native command is only rendered for manual use. Kimi Code/Windsurf/Grok strict JSON policies likewise do not require binaries except where readback uses them.
- Windsurf legacy path is preserved only as an alternate target when the new file does not exist; docs state the selection rule and report path; no automatic migration.

## Ordered work packages

1. **WP1 — Factory Droid adapter.** Implement user/project path resolution, `mcpServers` stdio/HTTP schema fixtures, strict JSON atomic/backup/readback, and manual native-command rendering text. Test that native single-string command is never invoked for apply; verify malformed JSON preservation and scope rejection.
2. **WP2 — Antigravity and Kiro adapters.** Implement Antigravity user/project paths/schema with native `agy` user strategy and strict JSON fallback/readback, plus workspace strict JSON; choose/emit `serverUrl` for HTTP remote and pin via fixture. Implement Kiro `user/global` and `project/workspace` normalization, native repeatable `--args`/`--url` argv, strict JSON fallback, readback. Test native failure no-fallthrough and unsupported transports/scopes.
3. **WP3 — Kimi Code and Windsurf/Devin adapters.** Implement Kimi Code strict JSON user/project paths with `KIMI_CODE_HOME` override, stdio command/args, HTTP url, backup/readback. Implement Windsurf new-path/legacy-path selection, XDG/Windows AppData resolution, remote `serverUrl` fixture, backup/readback, and project unsupported. Test path precedence and never-write-both.
4. **WP4 — Grok Build adapter and shadowing readback.** Implement shared `.cursor/mcp.json` user/project apply with `type: "stdio"` and HTTP `{url}`, preserve `cursor`/aliases, and never call `grok mcp add`. Add bounded readback of `grok mcp list --json` when binary present, parse sanitized result to identify source/effective TOML shadowing, and report unverified shadowing when CLI unavailable; strict JSON compare always available. Fixtures: no grok CLI, list source cursor, list source `.grok/config.toml` shadowing, list missing entry mismatch, malformed list output, shadowing unverified. Verify Cursor and Grok target the same file safely and only `eggsearch` changes.
5. **WP5 — Docs, inventory, and verification.** Update integrations/architecture/README/install docs and test inventory/testing skill counts; run focused suite, static guards, planning consistency, hygiene, and canonical gate; write `plans/closure/harness-integration/005-status.md` and update roadmap/registry.

## Failure, timeout, and recovery semantics

- Strict JSON failures (malformed/non-object/read-only/temp/rename) leave originals byte-identical or backed up per M001; malformed creates no backup; backup path reported on mutation.
- Native Antigravity/Kiro failure (nonzero, timeout, cap) returns nonzero with sanitized output and does not fall through to strict JSON; missing native binary uses declared strict JSON fallback if strategy selection chose fallback (not after a native failure).
- Grok readback failure (binary absent, timeout, output cap, invalid JSON) does not mask successful strict JSON write: report shared JSON compare honestly and shadowing readback unavailable/unverified or mismatch as appropriate; never claim TOML inspection confirmed.
- Grok shadowing: if readback shows an effective TOML entry, report shadowing warning/detail for terminal compatibility; if effective entry is missing where shared config reports present, return mismatch failure with path/backup. Never edit/delete TOML.
- Droid never invokes unsafe native command; if manual snippet rendering is requested, output argv-safe guidance only.
- Windsurf both files exist: choose new path, report legacy also present without editing it; if only legacy, target legacy and report path; never write both.

## Required tests

- Factory Droid: user/project paths; stdio and HTTP schema; strict JSON backup/malformed preservation; readback; native CLI never invoked; manual command output exists but is not mutation.
- Antigravity: user native `-t stdio/http` argv and strict JSON fallback; project strict JSON; `serverUrl` remote fixture; readback; malformed preservation; native failure no-fallthrough.
- Kiro: scope normalization mapping user/global and project/workspace; native repeatable `--args` and `--url` argv; strict JSON fallback; readback; malformed preservation; native failure no-fallthrough.
- Kimi Code: `KIMI_CODE_HOME` override; user/project paths; stdio/HTTP; strict JSON atomic/readback.
- Windsurf: XDG/AppData override; new vs legacy selection cases including both-exist and legacy-only; remote schema fixture; readback; project unsupported; never writes both.
- Grok: shared file target with Cursor; `type: "stdio"`; user/project; no native add invocation; `grok mcp list --json` source/shadowing/missing/malformed fixtures; unavailable CLI shadowing unverified; strict JSON backup/malformed; readback truth.
- Registry uniqueness and existing suites/static guards stay green.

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

- `tests/integrations_contract.rs`: all six adapters, Grok shadowing/readback fixtures, path selection cases, registry uniqueness.
- `tests/static_guards.rs`: existing M001 guards continue; no TOML/JSONC/YAML parser or Node dependency; bounded command helper for native/readback; no shell.
- `docs/integrations.md`: per-adapter paths, scopes, commands, schema notes, Grok shared config/shadowing/native manual alternative, Droid argv-safety rationale, Windsurf path selection, Kiro scope mapping.
- `architecture/integrations.md`: adapter table/strategy/readback/shadowing notes and research caveats.
- `README.md` and install docs: supported ids and one-command rows coordinated with M002; do not advertise before implementation.
- `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`: sync counts.
- `plans/subsystems/harness-integration-roadmap.md` and `plans/registry.md`: update only at closure.

## Acceptance criteria

1. All six adapters are registered with documented ids/aliases, paths/overrides, normalized scopes, transports, strategies, readback behavior, and caveats matching the roadmap register; no id/alias collision.
2. Droid applies only via strict JSON for user/project and never invokes the unsafe native command; Antigravity/Kiro native forms and strict JSON fallback are fixture-pinned; Kimi Code and Windsurf path/scope/schema rules are fixture-pinned.
3. Grok applies only to shared `.cursor/mcp.json` with `type: "stdio"` for stdio, preserves Cursor id/alias, never invokes native TOML add, and reports `.grok/config.toml` shadowing via bounded `grok mcp list --json` or honest unverified/unavailable when CLI absent; readback mismatch fails truthfully.
4. Strict JSON atomic/backup/malformed preservation, native failure no-fallthrough, scope rejection, scope normalization, and Windsurf single-target selection all have fixture tests; no JSONC/TOML/YAML/Bash direct edit or new dependency.
5. Readback states remain truthful; server verification stays separate; docs/README rows are truthful and test inventory synced.
6. Planning consistency, hygiene, and `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` pass with `GATE_EXIT: 0`; closure record, roadmap, and registry updated together.

## Stop conditions

- Stop before starting if ADR-0031 is not accepted or M001 is not closed.
- Stop and record a deviation if primary docs/help cannot verify a native syntax, path, or schema detail; use strict JSON only where the target is strict JSON and documented, render manual-only where uncertain, and disclose the deviation rather than guessing.
- Stop if any requirement needs editing/parsing TOML, JSONC, YAML, or Bash, or a new dependency; return to planning.
- Stop if a test requires network or a live harness; fixture coverage is mandatory and live probes optional/outside repo.
- Never invoke Factory Droid's single-command-string add for mutation and never write Grok TOML.

## Required closure evidence

- `plans/closure/harness-integration/005-status.md` with implementation commits, requirement-to-evidence matrix for all six adapters (including Grok shadowing truth and Droid argv-safety rationale), exact focused/broad command outputs and test counts, `GATE_EXIT: 0`, docs/inventory updates, README row coordination, honest limitations, and recommendation.
- Optional live probe evidence, if any, retained under a named path outside the repository with probe ids/date; otherwise state fixture-only verification.
- Updated roadmap M005 row and registry status/closure link when closed.

## Handoff notes

This plan is proposed and not yet handoff-ready. Do not start until ADR-0031 and M001 close. Keep the scope to these six adapters; coordinate README/docs edits with M002. Preserve Cursor's id and shared-file behavior, never edit TOML, and prefer fixture-pinned strict JSON/manual outcomes when primary documentation is ambiguous.

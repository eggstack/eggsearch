# M001 — Adapter Registry, Scoped CLI, Readback, and Existing-Seven Migration

Status: closed

Date: 2026-12-18

Owner: integrations subsystem and CLI maintainers

Subsystem: harness integration

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree

Registered by: 2026-12-18 harness integration research and proposed ADR-0031.

Why proposed: ADR-0031 is proposed and must be accepted before implementation handoff; no code changes were made in the planning pass.

## Source roadmap and milestone

`plans/subsystems/harness-integration-roadmap.md` M001.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: `integrate` prints by default and mutates only with `--apply` (atomic, backed up, `eggsearch` entry only); never register `target/debug` binaries.
- `plans/001-terminology-and-domain-model.md` §6: distribution and client setup remain a local-binary contract; no hidden hosted or package-manager dependency.
- `plans/003-planning-process.md` §2.4, §6, §7: bounded handoff, current-baseline evidence, inline tests/docs, and honesty about limitations.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (proposed; acceptance is the hard prerequisite for this plan). It fixes the registry, scope, strategy, two-stage verification, and installer-hook contract.

No other accepted ADR changes; MCP tool, transport, and provider ownership remain unchanged.

## Primary class

Infrastructure. This milestone builds the adapter registry, scoped CLI, strategy resolution, readback seam, and contract suite, and migrates the seven existing consumers onto that machinery. New harness capability is delivered by M003-M006 and must not be claimed here.

## Objective

1. Replace the fixed `Client` enum and seven `IntegrateCmd` variants with a table-driven harness registry while preserving every existing seven invocation and JSON report field.
2. Add `eggsearch integrate list` as the read-only inventory and `eggsearch integrate <harness> [--transport stdio|http] [--scope user|project] [--apply] [--json] [--executable PATH]`, accepting existing ids and future aliases; unknown ids fail closed.
3. Resolve scope explicitly (`user` default, `project` against the current project directory), reject unsupported scopes, and never redirect one scope to another.
4. Resolve per-target strategy in the ADR-0031 order (documented native noninteractive CLI, strict JSON atomic edit with backup, print-only), decouple strict JSON apply from harness `PATH` availability, and never fall through after a selected strategy fails.
5. Add a separate harness readback stage after server verification, with honest `confirmed`, `unavailable`, `not_run`, and `mismatch` states and no claim that server verification proves harness loading.
6. Migrate the existing seven adapters: Cursor emits `type: "stdio"` and supports project scope for the shared `.cursor/mcp.json`; OpenCode detects v1 versus v2 and JSONC remains print-only without native CLI; existing paths and backups stay truthful.

## Non-goals

- No new harness ids beyond the existing seven. Preparing Cursor's shared JSON shape for Grok Build does not add the `grok` id; that arrives in M005.
- No installer flags, README one-command matrix, or PowerShell changes; those belong to M002.
- No generic JSONC, TOML, YAML, or Bash writer; no new parser dependency.
- No `integrate remove`, uninstall, auto-detection-and-apply, or harness login/auth configuration.
- No MCP tool, provider, server, or transport behavior change; no change to backup/atomic-write security posture beyond the explicit report additions.
- No claim of live harness loading; readback confirms configuration visibility at most.

## Readiness

- Hard prerequisite: ADR-0031 accepted. It is proposed at this baseline, so this milestone is not yet ready for handoff.
- No milestone dependency; M001 is the root of the workstream.
- The baseline tree is clean at `5691e54`; the implementer must inspect current source before editing and preserve unrelated changes.
- The adapter contract, schema of additive fields, scope vocabulary, and fixture strategy are fixed by ADR-0031; implementation details below are the handoff boundary.

## Current implementation evidence at `5691e546526c9837e0e1b141e596f3a1b7cad5de`

- `src/integrations/common.rs:46-78` defines `Client` with exactly seven variants and lowercase names `codegg`, `zed`, `codex`, `claude`, `cursor`, `vscode`, `opencode`.
- `src/main.rs:102-111` defines global `--json` and `--executable` on `Integrate`; `:176-222` defines `List` plus one subcommand per client, each with `--transport` defaulting to stdio and `--apply`. `src/main.rs:231-288` maps each variant to `commands::integrate::IntegrateCommand`.
- `src/commands/integrate.rs` only dispatches list or one client; no generic harness parameter, scope, or readback field exists.
- `src/integrations/common.rs:86-107` publishes `IntegrationSummary` fields (`client`, `available`, `stdio`, `http`, `apply_mode`) and `IntegrationReport` fields (`client`, `transport`, `available`, `applied`, `verified`, `apply_mode`, `config_path`, `command`, `configuration`, `message`).
- `src/integrations/common.rs:119-193` renders first, rejects print-only and ephemeral builds, gates apply on `rendered.available`, calls `apply_rendered`, then `verify`, and only then sets `applied` and `verified`.
- `src/integrations/common.rs:294-304` runs `<cli> mcp get eggsearch`, then remove/add via the bounded process helper; `:306-399` holds CodeGG, Cursor, and OpenCode JSON mutations; `:401-449` implements strict JSON parse, backup, temp file, fsync, permissions, and rename with malformed-file preservation.
- `src/integrations/common.rs:470-480` determines availability solely from executable files on `PATH`; `:504-526` declares apply modes and generic config paths, with no scope or env-override handling.
- `src/integrations/common.rs:624-681` verifies only the eggsearch MCP server (stdio initialize/tools list or HTTP verify). No harness readback exists.
- `src/integrations/cursor.rs` renders stdio as `{command, args}` without `type`; `src/integrations/opencode.rs` renders v2 `mcp.servers` entries while `common.rs:369-399` refuses JSONC.
- No dedicated integration behavioral suite exists; coverage is in `src/integrations/common.rs:684-841` unit tests (ephemeral path rejection, argv boundaries, malformed JSON preservation, unrelated-key preservation, idempotence, both-transport rendering).

## Invariants that cannot regress

- Print by default: no file or harness state changes without `--apply`.
- Only the `eggsearch` entry changes; unrelated servers, keys, and comments (in untouched files) stay intact.
- Strict JSON writes are parse-checked first, backed up when the file exists, written through a temp file with fsync, permission-preserving, and byte-identical on malformed or non-object input.
- Ephemeral `target/debug` or `target/deps` executable paths remain rejected even with explicit `--executable`.
- All native commands use argv arrays, no shell, bounded timeout, and bounded output; no secret or environment capture is printed.
- Existing seven ids and command forms remain accepted; existing JSON report fields remain present and `verified` remains server verification.
- Unsupported scopes fail clearly; project and user targets are never silently interchanged.
- No JSONC, YAML, TOML, or Bash direct edit; no new Node/parser dependency; no `reqwest` in production source.
- Readback never claims runtime loading and never masks server verification failure.

## Expected production changes

- `src/main.rs`: replace the seven `IntegrateCmd` subcommands with a generic positional harness form plus the `list` special target, keeping global `--json` and `--executable` and adding `--scope` defaulting to `user`; preserve transport default `stdio` and `--apply`.
- `src/commands/integrate.rs`: pass requested harness id, transport, scope, apply, json, and executable into the registry-based API; no per-client dispatch variants.
- `src/integrations/mod.rs` and new modules under `src/integrations/`: adapter registry/table, alias lookup, scope and strategy resolution, path resolution seam with injected roots/env overrides, readback seam, and existing seven adapter definitions. Existing renderer modules may be folded into adapters or retained behind the registry; public internal exports may change only if all repo callers move in the same change.
- `src/integrations/common.rs` (or its replacement splitting): preserve bounded process, strict JSON atomic writer, executable resolution/ephemeral rejection, and MCP server verification; add separate readback execution and additive report/summary fields. Name the additive fields `scope`, `strategy`, `harness_readback`, `harness_readback_detail` in `IntegrationReport` and `aliases`, `scopes`, `readback` in `IntegrationSummary`. Existing `apply_mode` values for the seven stay unchanged; `strategy` reports the selected per-invocation strategy.
- `src/integrations/cursor.rs`: stdio entry becomes `{type: "stdio", command, args}`; HTTP remains `{url}`; config path resolves user `~/.cursor/mcp.json` and project `<cwd>/.cursor/mcp.json`.
- `src/integrations/opencode.rs`: render and apply the v2 shape when the existing file or detected capability is v2; retain v1 support for native CLI path; JSONC remains print-only when native CLI is unavailable.
- `tests/integrations_contract.rs`: new behavioral contract suite; `tests/static_guards.rs`: guards described below; docs/inventory updates.

## Migration and compatibility

- All seven old commands (`eggsearch integrate claude --transport stdio --apply`, `eggsearch integrate list --json`, etc.) continue to parse and behave: transport defaults stdio, scope defaults user, apply remains opt-in, print/report fields remain.
- Strict JSON clients no longer require their binary on `PATH` for `--apply`: `available` still reports binary detection, but strategy selection may choose strict JSON without the binary. Native-CLI clients still fail when their binary is absent.
- Cursor gains `type: "stdio"` for stdio and project-scope targeting; the user path remains `~/.cursor/mcp.json`. This is the shared-config preparation for Grok Build (M005) and must be documented.
- OpenCode v1 versus v2 detection is additive; a user with a JSONC config and no native CLI gets the existing print-only refusal instead of a guessed edit. Strict JSON files keep backup/atomic behavior.
- New report fields are additive; consumers ignoring unknown JSON keys are unaffected. Text output adds scope, strategy, and readback lines without removing existing labels. `verified` stays server verification; readback is separate.

## Ordered work packages

1. **WP1 — Registry, ids, aliases, scopes, and paths.** Implement the static adapter registry and lookup for the existing seven ids/aliases; define per-scope target declarations and a path resolver that honors documented environment overrides and accepts injected temp roots in tests. Unknown ids and unsupported scopes fail with valid choices; project scope resolves from the current directory. Add unit tests for lookup, aliases, unsupported scopes, and path injection.
2. **WP2 — CLI and report migration.** Replace the per-client clap subcommands with generic harness parsing while keeping `list`, `--transport`, `--scope`, `--apply`, global `--json`, and global `--executable`. Preserve existing seven invocations in black-box tests using `env!("CARGO_BIN_EXE_eggsearch")`. Extend summary/report structs with the additive fields from Expected production changes; keep legacy `apply_mode` values and `verified` semantics.
3. **WP3 — Strategy resolver and safe mutation seam.** Implement explicit strategy precedence per target and transport, availability-versus-mutability separation, print-only rejection before mutation, and no-fallthrough after a selected strategy fails. Preserve bounded process execution and strict JSON atomic/backup semantics. Add tests for malformed JSON byte-identity/no backup, unrelated-key preservation, backup/permission behavior, idempotent formatted JSON, strict JSON apply with harness binary absent from PATH, native strategy failure with no JSON fallback, and print-only `--apply` rejection.
4. **WP4 — Migrate the existing seven adapters.** Define CodeGG (user strict JSON), Zed (user print-only), Codex and Claude (user native CLI), VS Code (user native CLI), Cursor (user/project strict JSON, `type: "stdio"`), and OpenCode (v1/v2 detection, native CLI primary, strict JSON fallback only when file is strict JSON, JSONC print-only). Preserve existing command argv boundaries and existing CodeGG/Vscode behavior. Add fixture tests for each id, both transports, declared scopes, config paths, native argv, and rendered JSON shape.
5. **WP5 — Two-stage verification and readback truth.** Keep existing server verification unchanged as stage one. Add stage two readback: strict JSON compare for strict JSON targets, documented bounded native readback where verified, otherwise honest `unavailable`. Preview reports `not_run`; post-apply reports `confirmed`, `unavailable`, or `mismatch` with a sanitized detail. A readback mismatch returns nonzero and names the config path/backup; an unavailable readback still succeeds when server verification passes but states the limitation in message/JSON. Never render "harness loaded" from server verification alone. Add fixture tests for confirmed, unavailable, mismatch, and failed readback command.
6. **WP6 — Contract suite, static guards, and docs.** Add `tests/integrations_contract.rs` covering all M001 behavior with keyless deterministic fixtures; retain/adapt the existing `common.rs` unit tests rather than losing coverage. Add source/manifest guards in `tests/static_guards.rs` for: no new Node/`serde_yaml`/`toml`/JSONC parser dependency; integration commands go through the bounded helper; no direct `reqwest`; no direct writes to JSONC/YAML/TOML/Bash paths. Update `architecture/integrations.md`, `docs/integrations.md`, `docs/test-inventory.md`, `architecture/testing.md`, and `skills/eggsearch-dev/SKILL.md` for the new suite and adapter contract.
7. **WP7 — Verification and closure record.** Run focused suites and the canonical gate; record the exact command outputs and test counts. Write `plans/closure/harness-integration/001-status.md` with requirement-to-evidence matrix, commits, migrations, gate `GATE_EXIT: 0`, honest limitations, and recommendation; update roadmap and registry together.

## Failure, timeout, and recovery semantics

- Preflight failure (unknown id, unsupported scope/transport, print-only apply, missing native binary, ephemeral executable) exits nonzero before any file write or native command.
- Strict JSON parse failure or non-object root exits nonzero with file byte-identical and no backup; existing file backup is created only when a change is needed; temp-write failure leaves original in place.
- Native commands use the existing bounded helper (30 s timeout, 64 KiB stdout/stderr caps, process-group termination); timeout, cap breach, or nonzero exit returns nonzero with sanitized stderr. A native failure after a selected strategy does not fall back to JSON.
- If native remove/add partially mutates state, the error message names the failed step and a manual recovery command; no automatic rollback is claimed.
- Server verification failure after mutation returns nonzero and names that mutation occurred plus the config path/backup where available.
- Harness readback mismatch after mutation returns nonzero with config path, expected/actual summary, and backup path for JSON; readback unavailable is a successful apply with explicit readback state and no overclaim. Readback timeouts/caps are treated as unavailable or mismatch failure with sanitized detail, never as confirmed.
- No command reads or prints secret values; environment overrides affect path resolution only.

## Required tests

- Registry lookup/aliases/unknown id, supported scope matrix, explicit scope default, project target resolution, env-override path resolution, injected temp roots.
- Existing seven render/apply/preview fixtures across stdio and http where supported; Cursor `type: "stdio"` and project file; OpenCode v1/v2 and JSONC print-only.
- Strict JSON atomicity/backup/malformed preservation/unrelated-key preservation/permissions/idempotence; strict JSON apply with harness absent from PATH.
- Native argv boundary and bounded failure/timeout fixture; no-fallthrough after native failure; native absent failure.
- Readback states confirmed/unavailable/not_run/mismatch and failed readback command; message truthfulness.
- CLI black-box tests for existing seven invocations, `list --json`, additive JSON fields, unknown id, and unsupported scope.
- Static/dependency guards and docs inventory checks.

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

The canonical gate must report `GATE_EXIT: 0`; record the test-binary invocation count and passed/failed/ignored totals in the closure record.

## Static guards and docs to update

- `tests/static_guards.rs`: dependency/no-new-parser guard, bounded-command guard for integration modules, no `reqwest` guard, and no direct comment-bearing format edit guard.
- `tests/integrations_contract.rs`: new behavioral contract suite; sync counts in `docs/test-inventory.md`, `architecture/testing.md`, and `skills/eggsearch-dev/SKILL.md` (per repository test placement conventions).
- `architecture/integrations.md`: registry/scope/strategy/readback contract, existing seven table, shared Cursor/Grok JSON note.
- `docs/integrations.md`: user-facing CLI syntax, scope, readback meanings, Cursor/OpenCode migration notes, print-only behaviors.
- `README.md`: only if the existing quickstart wording must change for scope/readback; the full one-command matrix belongs to M002.
- `plans/subsystems/harness-integration-roadmap.md` and `plans/registry.md`: update status only at closure; this planning pass leaves them proposed.

## Acceptance criteria

1. `eggsearch integrate list` and all seven existing invocations parse and preserve existing JSON fields; `--scope user|project` defaults to user; unknown ids and unsupported scopes exit nonzero before mutation.
2. The registry replaces hardcoded per-client CLI variants for these seven; adding a fixture adapter does not require a new clap variant. Existing seven adapters report correct paths, transports, scopes, and strategies.
3. Cursor stdio renders `type: "stdio"` and applies to user and project `.cursor/mcp.json` with backup; OpenCode detects v1/v2, uses native CLI when available, edits strict JSON safely, and refuses JSONC direct edit.
4. Strict JSON apply succeeds with the harness binary absent from PATH; native CLI apply fails when absent; a selected strategy failure never falls through to another mutator; malformed JSON stays byte-identical with no backup.
5. Server verification remains separate from harness readback; report states confirmed/unavailable/not_run/mismatch truthfully; no message claims runtime harness loading from server verification alone.
6. Bounded process/timeout/sanitization invariants hold; no new parser/Node/HTTP dependency; static guards and test inventory docs pass.
7. Focused suites, `packaging/check-planning-consistency.py`, hygiene, and `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` pass with `GATE_EXIT: 0`; closure record, roadmap, and registry are updated together.

## Stop conditions

- Stop before implementation if ADR-0031 is not accepted or if the adapter contract/field names cannot be reconciled without removing existing report fields.
- Stop and record if preserving existing seven behavior conflicts with new scope/readback semantics outside the documented Cursor and OpenCode migrations; do not silently change an existing user's target.
- Stop if a harness readback/strategy cannot be verified without network or a live harness; use `unavailable` or print-only rather than guessing.
- Stop if a implementation path requires a new YAML/TOML/JSONC parser, Node runtime, or unbounded process call; return to planning with evidence.
- Do not ship a readback claim that only server verification supports.

## Required closure evidence

- `plans/closure/harness-integration/001-status.md` with implementation commit(s), requirement-to-evidence matrix, exact focused and broad command results, test counts, `GATE_EXIT: 0`, migration/compatibility evidence for existing seven, static-guard results, docs updates, known limitations (including unrun live harnesses), and recommendation.
- Retained evidence for any optional live harness probe under a named path outside the repository; state explicitly that no live harness probe was required for M001 fixture acceptance.
- Updated `plans/subsystems/harness-integration-roadmap.md` M001 row and `plans/registry.md` status/closure link when closed.

## Handoff notes

This plan is proposed and not yet handoff-ready. After ADR-0031 acceptance, implement M001 only: do not add M003-M006 harnesses or M002 installer flags. Read the current integration modules and installers before editing; preserve unrelated user changes; use fake CLIs and injected roots so tests remain keyless and host-independent. Keep the seven legacy JSON fields stable while adding readback/scope/strategy fields.

# M004 — Wave 1b Config and Interactive Harnesses

Status: closed

Date: 2026-12-18

Owner: integrations subsystem maintainers

Subsystem: harness integration

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree

Registered by: 2026-12-18 harness integration research and proposed ADR-0031.

Why proposed: ADR-0031 is proposed and M001 is not closed; this wave becomes handoff-ready only after ADR-0031 acceptance and M001 closure.

## Source roadmap and milestone

`plans/subsystems/harness-integration-roadmap.md` M004 (Wave 1b).

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print-by-default, explicit `--apply`, atomic backed-up strict JSON edits, `eggsearch` entry only, and never register ephemeral build binaries.
- `plans/001-terminology-and-domain-model.md` §6: local deterministic client setup with no hosted dependency.
- `plans/003-planning-process.md` §2.4, §6: bounded handoff and evidence at the stated baseline.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (proposed): registry, explicit scope, strategy precedence, native-CLI-or-print-only rule for YAML/TOML/JSONC, bounded process/prompt handling, and two-stage verification/readback.
- M001's implemented adapter contract, additive report fields, and bounded-process helper are the interface baseline.

## Primary class

Capability. Adds MiniMax Code strict JSON support, OpenClaw cross-version CLI/JSON support, and Hermes Agent native-only support with bounded prompt acknowledgement and fail-closed recovery.

## Objective

1. Register and implement three Wave 1b adapters: `minimax-code` (alias `mcode`), `openclaw`, and `hermes`.
2. Match the roadmap register for config paths, environment overrides, scopes, transports, strategy precedence, readback, and unsafe-format rules.
3. Implement bounded stdin acknowledgement for Hermes's interactive prompt without editing YAML, with future `--yes` capability detection and a fail-closed manual fallback.
4. Implement OpenClaw version-drift capability detection: `mcp add ... --no-probe` when advertised, else `mcp set <name> <json>`, else strict JSON only when the file parses strictly; always pass `--no-probe` to avoid launch/credential side effects.
5. Add deterministic fake-CLI fixtures, docs, and verification evidence with no network or installed-harness requirement.

## Non-goals

- No direct YAML editing for Hermes or Goose; no JSONC/TOML rewriting; no new parser dependency.
- No Hermes login/auth/preset configuration beyond documented add flags; no editing Hermes YAML config directly.
- No OpenClaw Gateway management, server probing, OAuth flow, or credential refresh; no attempt to bypass `--no-probe`.
- No MiniMax Code login/logout or TUI work; no native `mcode mcp add` assumption.
- No new harnesses outside these three; no installer changes (M002) or core M001 changes beyond additive hooks.
- No claim that readback proves a running session loaded the server.

## Readiness

- Hard dependencies: ADR-0031 accepted and M001 closed. Neither is true at this baseline, so this milestone is proposed and not handoff-ready.
- Soft dependency: M002 for README matrix rows; coordinate docs edits and advertise only landed adapters.
- Interface contract is ADR-0031 plus M001's `integrate <harness>` CLI and additive fields (`scope`, `strategy`, `harness_readback`, `harness_readback_detail`).
- The Hermes upstream prompt behavior may change after PR #31979; the plan requires capability detection and fail-closed behavior, not fixed upstream assumptions.

## Current implementation evidence at `5691e546526c9837e0e1b141e596f3a1b7cad5de`

- The baseline has only the seven hardcoded `Client` variants (`src/integrations/common.rs:46-78`) and seven `IntegrateCmd` variants (`src/main.rs:176-222`); none of `minimax-code`, `openclaw`, or `hermes` exists.
- Existing apply/native behavior is hardcoded per client in `src/integrations/common.rs:266-292`; paths and availability are at `:470-480` and `:504-526`; server-only verification is at `:624-681`.
- Local probe observed `mcode 0.8.9` exposing only `mcode mcp login` and `logout`, with no add/list subcommand; its config contract is strict JSON at `~/.minimax/mcp.json` or `$MINIMAX_DATA_DIR/mcp.json` under `mcpServers`, stdio `type: "stdio"`, `command`, `args`, `enabled: true`, optional `env`, and remote `type: "streamable-http"`.
- Local probe observed `openclaw 2026.4.12` exposing `mcp set`, `show`, `list`, and `unset` with `--json` on list, writing `~/.openclaw/openclaw.json` under `mcp.servers.<name>`; current docs at `https://docs.openclaw.ai/cli/mcp/registry` expose `openclaw mcp add <name> --command <exe> --arg ... --no-probe`, plus `openclaw mcp show` and `list --json`, and document `OPENCLAW_CONFIG_PATH`, `OPENCLAW_STATE_DIR`, and profile overrides.
- Hermes upstream research: PR #31979 adding `-y/--yes` was open as of 2026-12-18; issue #31970 open. Current `hermes mcp add` connects and prompts `Enable all N tools? [Y/n/select]`; EOF cancels; an overwrite prompt exists for an existing server. Parser flags include `--command`, `--args` (last), `--env`, `--url`, `--auth`, `--preset`. Hermes was not installed locally, so fixture coverage is mandatory.

## Adapter specifications

| ID | Harness and binary | Scopes and targets | Strategy and transports | Readback | Key rules |
|---|---|---|---|---|---|
| `minimax-code` (`mcode`) | MiniMax Code / `mcode` | user `~/.minimax/mcp.json` or `$MINIMAX_DATA_DIR/mcp.json`; `mcpServers.<name>`; user only | Strict JSON atomic with backup; stdio entry `{type: "stdio", command, args, enabled: true}`; HTTP remote `type: "streamable-http"` | Strict JSON compare | No shell add CLI exists in 0.8.9; emit `streamable-http` not `http` alias; preserve optional `env`; user only, project unsupported. |
| `openclaw` | OpenClaw / `openclaw` | user `~/.openclaw/openclaw.json` `mcp.servers.<name>`; honor `OPENCLAW_CONFIG_PATH`, `OPENCLAW_STATE_DIR`, profile | Capability-detect: `openclaw mcp add eggsearch --command <exe> --arg mcp --arg stdio --no-probe` when advertised; else `openclaw mcp set eggsearch <json>`; else strict JSON fallback only if file parses strictly; stdio and HTTP where documented | `openclaw mcp show eggsearch --json` or `list --json` when available; strict JSON compare otherwise | Always pass `--no-probe` to avoid server launch/credential refresh; local 2026.4.12 has `set` but not `add`; current docs have `add` with `--no-probe`; never probe through Gateway. |
| `hermes` | Hermes Agent / `hermes` | Native CLI, user only | Native only (never edit YAML); `--yes` if bounded `--help` advertises it, else bounded stdin `y` acknowledgements; stdio and HTTP via documented `--command/--args` or `--url` | `hermes mcp list --json` when available and bounded; otherwise unavailable | PR #31979 open as of baseline; prompts tool-enable and overwrite; EOF cancels; fail closed with exact manual command if prompt handling cannot be satisfied. |

## Invariants that cannot regress

- All M001/ADR-0031 invariants: print default, `--apply` only, `eggsearch` entry only, strict JSON atomic/backup/malformed preservation, ephemeral path rejection, no shell, bounded process, no new parser/Node/HTTP dependency.
- Existing seven and M003 adapters/ids/report fields stay unchanged; new ids/aliases are unique.
- JSONC/YAML/TOML are never written directly; Hermes and any YAML target are native-only or print-only.
- OpenClaw never invokes a probing add without `--no-probe` and never launches the server to verify; eggsearch verification is separate.
- Hermes stdin acknowledgement is bounded in bytes/time and cannot hang the CLI; a failed/cancelled prompt leaves the tool erroring and provides manual recovery.
- Readback remains truthful: unavailable or failed readback never reports confirmed; server verification alone never claims harness load.

## Expected production changes

- Add adapter entries/modules for `minimax-code` (alias `mcode`), `openclaw`, and `hermes` under the M001 registry; declare scopes, paths, env overrides, strategies, transports, and readback.
- Add a bounded stdin acknowledgement helper (or extend the M001 bounded process seam) with timeout/output/stdin caps for Hermes; use it only for documented prompts and sanitize captured output.
- Extend `tests/integrations_contract.rs` with strict JSON fixtures for MiniMax Code, versioned OpenClaw fake CLIs (add with --no-probe, set-only, strict JSON fallback, help drift), and Hermes fake CLI prompt fixtures (prompt accepted, EOF/cancel, timeout, future --yes, readback list).
- Update `docs/integrations.md`, `architecture/integrations.md`, `README.md` (coordinated with M002), and test-inventory/testing skill docs.
- No M001 core behavior changes except additive bounded-stdin support; if core changes are needed, cover them with regression tests and record the deviation.

## Migration and compatibility

- Purely additive ids/aliases; default scope `user`; existing adapters unchanged.
- MiniMax Code strict JSON apply works without `mcode` on PATH; project scope errors as unsupported.
- OpenClaw strategy adapts to installed CLI version and docs: if `mcp add` is advertised, use it with `--no-probe`; otherwise use `mcp set` when advertised; otherwise strict JSON only if strict parse succeeds. No silent strategy fallback after a selected strategy fails.
- Hermes behavior adapts to future `--yes` if help advertises it; otherwise bounded stdin. Users on a version that cannot be driven noninteractively receive a nonzero failure and exact manual command, never a YAML edit.
- Transport/scope unsupported combinations error clearly; docs state any HTTP differences and readback limitations.

## Ordered work packages

1. **WP1 — MiniMax Code adapter.** Implement strict JSON path resolution (`MINIMAX_DATA_DIR` override), stdio and `streamable-http` schemas, optional `env` preservation, atomic backup/merge, readback compare, and project-scope rejection. Add fixtures for new/existing/malformed config and both transports.
2. **WP2 — OpenClaw capability detection and adapter.** Implement bounded help/capability probe (or documented capability detection) for `mcp add` and `mcp set`; prefer `add` with `--no-probe` when advertised, else `set` JSON, else strict JSON fallback only when the config parses strictly. Honor `OPENCLAW_CONFIG_PATH`, `OPENCLAW_STATE_DIR`, and profile path resolution; implement readback via `show eggsearch --json` / `list --json` when available and strict JSON compare otherwise. Add versioned fake-CLI fixtures and assert `--no-probe` is always present.
3. **WP3 — Hermes bounded stdin and native adapter.** Implement help capability detection for `--yes`; define exact documented `mcp add` argv for stdio and HTTP; add bounded stdin acknowledgement (at most two `y` lines, bounded bytes/time, no PTY, process-group kill on timeout); capture output and fail closed with exact manual command when prompt cannot be satisfied. Never touch YAML. Implement readback via `hermes mcp list --json` when available.
4. **WP4 — Readback and unsafe-format coverage.** Add fixture tests for readback confirmed/unavailable/mismatch across all three adapters; OpenClaw help drift and no-probe guard; Hermes EOF/cancel, prompt accepted, timeout, overwrite prompt, future --yes, and readback JSON; verify malformed strict JSON preservation for MiniMax Code and OpenClaw fallback.
5. **WP5 — Docs, inventory, and verification.** Update integration/architecture/README/install docs and test inventory/testing skill counts; run focused suite, static guards, planning consistency, hygiene, and canonical gate; write `plans/closure/harness-integration/004-status.md` and update roadmap/registry.

## Failure, timeout, and recovery semantics

- MiniMax Code: malformed/non-object JSON stays byte-identical with no backup; missing optional env is preserved; project scope errors before read/write; readback mismatch returns nonzero with path/backup, unavailable succeeds only with server verification and explicit limitation.
- OpenClaw: help detection is bounded; if `add` is selected and fails, do not fall through to `set` or JSON. If `set` is selected and fails, do not fall through to JSON. JSON fallback only runs when strict parse succeeds and no native strategy was selected. Never run a probe command or omit `--no-probe`. Malformed strict JSON stays untouched. Readback failure degrades honestly.
- Hermes: add invocation is bounded with stdin limit and timeout; EOF/cancel or unanswered prompt causes nonzero failure with the exact manual command; no partial YAML write is ever performed by eggsearch. If future `--yes` is advertised, still bound process/timeout/output. Readback timeout/absence reports unavailable, never confirmed.
- All commands use sanitized stderr/stdout excerpts; no secrets or full environment dumps.

## Required tests

- MiniMax Code: registry/path resolution with `MINIMAX_DATA_DIR` and default; stdio entry exact `type/command/args/enabled`; HTTP `streamable-http`; optional env preservation; malformed JSON untouched; atomic backup; readback; project unsupported.
- OpenClaw: fake 2026.4.12 help exposes set not add -> set path; fake current help exposes add -> add with `--no-probe`; strict JSON fallback when no native strategy; env path overrides; readback `show`/`list --json`; native failure no fallthrough; malformed JSON untouched.
- Hermes: help without --yes -> bounded stdin prompt accepted fixture; help with --yes -> flag used; overwrite prompt fixture; EOF/cancel failure; timeout failure; readback `list --json`; manual command in failure output; no YAML write/read adapter.
- Readback states and static guards continue passing; existing adapters unaffected.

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

- `tests/integrations_contract.rs`: all three adapters, fake CLIs, prompt/timeout fixtures, readback truth, registry uniqueness.
- `tests/static_guards.rs`: existing M001 guards continue; no YAML/TOML/JSONC parser dependency; bounded-process helper covers Hermes stdin helper; no shell invocation.
- `docs/integrations.md`: MiniMax Code config/schema, OpenClaw version capability and no-probe explanation, Hermes interactive/fail-closed behavior and PR status.
- `architecture/integrations.md`: strategy/readback/unsafe-format notes and bounded prompt contract.
- `README.md` and install docs: supported ids and one-command rows coordinated with M002; do not advertise before implementation.
- `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`: sync counts.
- `plans/subsystems/harness-integration-roadmap.md` and `plans/registry.md`: update only at closure.

## Acceptance criteria

1. `minimax-code`/`mcode`, `openclaw`, and `hermes` are registered and match the roadmap register for ids, paths, overrides, scopes, transports, strategy precedence, and readback.
2. MiniMax Code strict JSON entries match the researched schema (stdio type/command/args/enabled, streamable-http remote, optional env), preserve unrelated keys, backup atomically, and reject malformed/non-object files without mutation.
3. OpenClaw capability detection selects add-with-`--no-probe` or set or strict-JSON fallback exactly as declared; `--no-probe` is asserted in add argv; no native failure falls through; env overrides and readback are fixture-tested.
4. Hermes never edits YAML; bounded stdin acknowledgement and future `--yes` detection are fixture-tested; prompt timeout/EOF/cancel fails closed with exact manual command; readback reports honestly.
5. All failure/timeout/recovery semantics and readback truth hold; tests are offline/keyless; existing adapters and guards stay green.
6. Documentation and README rows are truthful and test inventory synced; planning consistency, hygiene, and `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` pass with `GATE_EXIT: 0`; closure record, roadmap, and registry updated together.

## Stop conditions

- Stop before starting if ADR-0031 is not accepted or M001 is not closed.
- Stop and record a deviation if OpenClaw or Hermes documented CLI syntax cannot be verified by primary source/help; do not invent flags. Downgrade where the ADR allows (OpenClaw strict JSON only if parseable; Hermes print-only/manual) and disclose it.
- Stop if bounded stdin cannot be made deterministic and safe without a PTY/extra dependency; leave Hermes native-only manual fallback rather than implementing an unsafe interactive hack.
- Stop if a test would launch a real OpenClaw Gateway probe, require network, require Hermes runtime, or touch user home.
- Do not edit YAML or claim live Hermes/OpenClaw probes not retained outside the repo.

## Required closure evidence

- `plans/closure/harness-integration/004-status.md` with implementation commits, requirement-to-evidence matrix for all three adapters, exact focused/broad commands/results, test counts, `GATE_EXIT: 0`, docs/inventory updates, README row coordination, Hermes upstream PR/flag state disclosure, known limitations, and recommendation.
- Optional live probe evidence under a named path outside the repo with probe ids/date; otherwise state fixture-only verification.
- Updated roadmap M004 row and registry status/closure link when closed.

## Handoff notes

This plan is proposed and not yet handoff-ready. Do not start until ADR-0031 and M001 close. Keep the scope to these three adapters; coordinate README/docs edits with M002. If OpenClaw or Hermes upstream behavior differs from the roadmap register, prefer fail-closed/manual outcomes and record the discrepancy instead of guessing or adding a format parser.

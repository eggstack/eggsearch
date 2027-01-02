# M013 — Harness Quickstart Setup Commands and OpenCode Native Target Readback

Status: closed

Date: 2026-12-21

Owner: integrations subsystem and user documentation maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `aeb710f5629f98c8609f8d4b04f59d464d87efce` on `release/v0.4.5` (clean working tree)

Registered by: 2026-12-21 README Quickstart rewrite and real-harness integration audit on `aeb710f`; repository inspection plus isolated temporary-home CLI runs. No user harness configuration was modified.

Predecessors (closed, not reopened): M001 through M012 (plans and closure records under `plans/implementation/harness-integration/` and `plans/closure/harness-integration/`). The base roadmap `plans/subsystems/harness-integration-roadmap.md` remains closed.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M013, registered as a later corrective pass after closed M012 without amending earlier scope.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print by default, explicit `--apply`, explicit scopes, no silent mutation, and no ephemeral binary registration.
- `plans/001-terminology-and-domain-model.md` §6: availability, verification, readback, and manual fallback keep distinct meanings, and reports remain truthful.
- `plans/003-planning-process.md` §7: a corrective pass is a new plan that cites predecessors, lists each defect, explains why original verification missed it, and adds regression evidence.

## Applicable ADRs

- ADR-0031 decision 1: the adapter registry owns harness metadata, scopes, strategies, and readback.
- ADR-0031 decision 2: `integrate list` and `integrate <harness>` keep stable CLI shapes and report fields.
- ADR-0031 decision 4: native CLI, strict JSON atomic backup, and print-only precedence stays explicit per target.
- ADR-0031 decision 7: server verification and harness readback stay separate and truthfully qualified.
- ADR-0031 decision 9: detection is read-only and one-command setup remains an explicit target; there is no automatic mutation of every detected harness.

## Primary class

Invariant, with a documentation/discoverability polish component.

## Objective and non-goals

- Make the README Quickstart substantially shorter and remove the 27-row harness matrix from the README; keep the full matrix in `docs/integrations.md`.
- Give every shipped harness a specific, tested setup command in the README Quickstart, using the existing `eggsearch integrate` CLI.
- Fix OpenCode native apply so readback follows the configuration target the CLI actually created instead of reporting a pre-apply missing-file mismatch.
- Audit the listed commands against the adapter registry using isolated fixture and real installed harnesses.
- Non-goals: no new CLI subcommand, no automatic apply across detected harnesses, no adapter registry changes, no new dependency, no schema or tool-surface change, and no mutation of a user's real harness configuration.

## Defects in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | High | OpenCode native apply checks the pre-apply target after the CLI creates `opencode.jsonc`, so a successful real apply exits nonzero with a missing-file readback mismatch and reports the wrong `config_path` | `src/integrations/paths.rs:145-150`, `src/integrations/execute.rs:80-94`, `src/integrations/readback.rs:93-116` | Isolated real `opencode` apply wrote `opencode.jsonc` with a valid v1 `mcp.eggsearch` entry, while eggsearch planned `opencode.json`, reported `harness_readback: mismatch`, and exited 1 with `configuration file is missing after apply`. |
| 2 | High | README Quickstart is long and centers a 27-row harness matrix instead of actionable per-harness setup commands | `README.md:55-159`, `bindings/python/PYTHON_README.md:52-165` | The section repeats scope, strategy, readback, availability, and installer prose; only Claude and Cursor commands appear; a reader still cannot see the setup command for each supported harness. |
| 3 | Medium | The README guard pins the removed matrix rows and availability note instead of registry-derived setup-command coverage | `tests/static_guards.rs:4309-4585` | Removing the matrix would fail `integration_user_docs_truth_and_discoverability_match`, and nothing would prevent a future adapter from missing a README setup command. |
| 4 | Medium | OpenCode documentation does not state that the target is re-resolved after native apply when the CLI creates a different file | `docs/integrations.md:134`, `:264-275`, `architecture/integrations.md:243` | Docs say readback detects the file shape and JSONC is unavailable, but do not say readback follows a CLI-created `opencode.jsonc` target or that the report path is updated. |

## Why the original verification did not catch these

- M008 and M011 used a deterministic fake `opencode` that always wrote `opencode.json`; no fixture wrote `opencode.jsonc` from a fresh root, and no real harness run was retained.
- M012 pinned the README matrix qualifiers as documentation truth instead of replacing the matrix with per-harness setup commands, so the guard encoded the old README shape.
- The README Quickstart had only two example harnesses; no code-derived check required every registry adapter to have a working setup command.

## Invariants that must not regress

- Print remains the default and only explicit `--apply` mutates; print-only targets fail `--apply` before mutation.
- `integrate list` stays read-only; preview writes no files and opens no network connection; OpenClaw and Hermes preview capability probes remain bounded `--help` probes.
- Existing strategies, scopes, aliases, readback states, report fields, installer flags, and the nine advertised MCP tools remain unchanged.
- Server verification and harness readback remain separate; `confirmed` never claims runtime loading.
- Native apply failure never falls through to strict JSON or another mutator.
- JSONC, TOML, YAML, and Bash files are never parsed or rewritten directly.
- A missing, wrong, or malformed OpenCode target still mismatches and exits nonzero; only a CLI-created or existing JSONC target reports `unavailable`.
- User-facing docs remain free of planning, milestone, closure, evidence, and implementation-history language.

## Expected changes

### `src/integrations/execute.rs`

- After a successful `Strategy::NativeCli` mutation, re-resolve the adapter target with the current environment and update the render specification's `config_path` and `display_path`.
- Refresh `IntegrationReport::config_path` from the refreshed target before server verification and readback so mismatch and success messages name the path the harness actually uses.
- Do not change strategy selection, native argv, verification, readback states, or report schema.

### `tests/integrations_contract.rs`

- Add one regression test where a native `opencode` fixture creates `opencode.jsonc` from a fresh or strict-JSON root whose planned target was `opencode.json`.
- Assert success, `applied: true`, `verified: true`, `harness_readback: unavailable`, detail mentions JSONC, `config_path` is the JSONC path, the JSONC file retains its bytes, and no `opencode.json` file is created.
- Keep the existing missing/wrong/malformed mismatch cases and the existing JSONC native case.

### `README.md`

- Rewrite the Quickstart to keep `doctor`, one search, one fetch, the untrusted-data warning, and the server commands concise.
- Remove the 27-row harness matrix, the availability note, and the long report/list explanation.
- List one concrete `eggsearch integrate <id>` command for every canonical adapter: print-only harnesses omit `--apply`; `roo-code` shows project-scope apply and its user print-only preview; all other adapters use `--apply`.
- Keep links to `docs/integrations.md`, `docs/deployment.md`, and `docs/service.md` for the detailed matrix, paths, aliases, HTTP transport, readback, and manual snippets.
- Mirror the same Quickstart section into `bindings/python/PYTHON_README.md`, which publishes the root README as the PyPI long description.

### `docs/integrations.md`

- State that OpenCode re-resolves its target after native apply: a CLI-created `opencode.jsonc` reports `unavailable` at that path, a strict JSON target compares its actual v1/v2 shape, and a missing target still mismatches.
- Keep the harness matrix and report-field contract otherwise unchanged.

### `tests/static_guards.rs`

- Replace the README matrix-row and availability-note assertions in `integration_user_docs_truth_and_discoverability_match` with:
  - a registry-derived canonical id list from `ADAPTERS`;
  - required README setup coverage for every adapter id;
  - print-only adapters must have a README command without `--apply`;
  - apply-capable adapters must show `--apply`, with `roo-code` pinned to `--scope project --apply`;
  - the README must not retain the removed harness matrix header or rows;
  - `bindings/python/PYTHON_README.md` must mirror the README Quickstart section;
  - the README must retain the `docs/integrations.md` link, `integrate list`, `--scope project`, `--transport http`, and `eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp`.
- Move the Kilo, Copilot, Hermes, and Roo scope/readback qualifier checks to the `docs/integrations.md` harness matrix; keep the existing availability, HTTP, installer-owner, history-phrase, and sample assertions.

### Maintainer docs and inventory

- `architecture/integrations.md`: record post-native target re-resolution, updated readback table wording for OpenCode, the 24-test `integrations_contract` suite, and the revised README guard.
- `architecture/test-inventory.md`, `architecture/testing.md`: update the `integrations_contract` count and descriptions and the `integration_user_docs_truth_and_discoverability_match` description.
- `skills/eggsearch-dev/SKILL.md`: replace the README matrix reference with the README Quickstart setup commands.
- Planning records: add M013 to the corrective addendum and registry; after verification, write `plans/closure/harness-integration/013-status.md` and close M013 without editing M001–M012 records.

## Production-code changes

`src/integrations/execute.rs` only. The change refreshes the resolved target path after a successful native apply; it adds no dependency, parser, command, schema field, or new strategy.

## Storage, protocol, and compatibility effects

- Storage and config writes: none beyond the existing native apply; no new config file is written.
- Protocol and tool surface: none; nine advertised tools and three compatibility aliases remain unchanged.
- CLI and report schema: none; `config_path` keeps its field type and now reports the actual post-apply target after native target drift.
- Installer and package behavior: none.
- Compatibility: no existing invocation, alias, scope, strategy, or readback state changes; OpenCode behavior becomes correct for a CLI-created JSONC target.

## Ordered work packages

### P1 — Fix OpenCode native target readback and add regression coverage

- Re-resolve the target after a successful native apply, update the render specification and report path, and keep readback strict for missing/wrong/malformed targets while JSONC reports `unavailable`.
- Add the fixture regression for a native `opencode` that creates `opencode.jsonc`.
- Run `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` and confirm 24 passed.

### P2 — Rewrite README Quickstart and update documentation

- Replace the Quickstart with the concise doctor/search/fetch example, the registry-ordered setup commands, the scope/HTTP notes, and the docs links.
- Update `docs/integrations.md` OpenCode readback sentences and `architecture/integrations.md` readback/static-guard sections.
- Acceptance: every canonical adapter id appears in a README `eggsearch integrate` command with the correct apply/print-only behavior, the matrix is gone from README, and `docs/integrations.md` owns the full matrix.

### P3 — Update the fail-closed guard and audit the commands

- Rewrite the README assertions in `integration_user_docs_truth_and_discoverability_match` to derive adapter ids and apply modes from `src/integrations/registry.rs` and to assert matrix removal and command coverage.
- Run the fixture-only command audit for every README command in an isolated temporary HOME/XDG root, and run isolated real-harness audits for the installed `codex`, `opencode`, `gemini`, `openclaw`, and `grok`; record the exact commands and outcomes under `~/eggsearch-evidence/2026-12-20/harness-integration/m013/`.
- Update `architecture/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`, and the planning records.
- Acceptance: the guard passes on the final tree and fails closed when a README setup command or print-only/no-`--apply` distinction is removed; real OpenCode apply now exits 0 with `harness_readback: unavailable` and the JSONC path; no real harness configuration was touched.

## Failure, timeout, and recovery semantics

- Native target re-resolution is fallible only in path resolution; on resolution failure the original spec target is kept and existing readback semantics apply unchanged.
- A missing target after native apply still reports mismatch; a created JSONC target reports unavailable only after server verification succeeds.
- No new timeout, retry, network, or dependency behavior is introduced.
- If a README command cannot work without a harness binary, the README states that native-CLI harnesses need their CLI on `PATH` and keeps the print-only manual path.

## Required tests and verification

Focused:

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links --test docs_config_snippets --test docs_tool_names --test docs_provider_inventory --test docs_keyless_contract --test docs_safety_vocabulary
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
```

Broad closure requires:

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

Command audit:

- Fixture-only: run each README setup command through a copied installed binary in an isolated temporary HOME/XDG_CONFIG_HOME/project root with deterministic fake native CLIs; assert exit 0 and expected strategy/readback state.
- Real harness: run isolated temporary-home commands for installed harnesses only; assert no files are written outside the temporary root.

## Acceptance and stop conditions

- `eggsearch integrate opencode --apply` succeeds against a fresh isolated target when the native CLI creates `opencode.jsonc`, reports `harness_readback: unavailable`, names the JSONC path in `config_path`, and exits 0; missing/wrong/malformed targets still mismatch and exit nonzero.
- README Quickstart is materially shorter, has no harness matrix, and names a concrete working command for every canonical adapter.
- The README guard derives adapter coverage from the registry, passes on the final tree, and fails closed when a setup command or print-only distinction is removed.
- The fixture command audit passes for every README command; isolated real-harness audits pass for installed codex, opencode, gemini, openclaw, and grok; no real harness configuration is touched.
- Documentation, architecture, test inventory, skill guidance, and planning records are in sync; planning consistency and hygiene pass; the canonical gate ends with `GATE_EXIT: 0`.
- Stop if a README command requires a new CLI subcommand, adapter metadata change, or policy decision; record the gap rather than inventing behavior. Stop if a real harness audit cannot be run in an isolated root.

## Required closure evidence

- Exact candidate and changed-file list, including the production `src/integrations/execute.rs` change and the new regression test.
- Requirement-to-evidence matrix for defects 1–4, including fixture/real OpenCode outcomes, README command coverage, guard fail-closed demonstration, and documentation updates.
- Focused command outcomes with counts, docs suite results, formatting, planning consistency, hygiene, measured static-guard count, and canonical gate log path with `GATE_EXIT: 0`.
- Retained audit scripts and outputs under `~/eggsearch-evidence/2026-12-20/harness-integration/m013/`.
- Closed plan, addendum, registry, and `plans/closure/harness-integration/013-status.md`; M001–M012 records untouched.

## Handoff notes

- Start from `aeb710f` on `release/v0.4.5`; do not commit or push unless explicitly asked.
- Use the installed binary copied to a temporary directory, not `target/debug`, for README-command audits so the default executable path is non-ephemeral.
- Keep the canonical adapter id list and apply-mode syntax in `src/integrations/registry.rs`; do not duplicate or invent adapter names in README.
- Update the live test counts in `architecture/test-inventory.md` and `architecture/testing.md` after measuring, not from older closure records.

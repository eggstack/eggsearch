# M006 — Wave 2b Config and Print-Only Harnesses

Status: closed

Date: 2026-12-18

Owner: integrations subsystem maintainers

Subsystem: harness integration

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree

Registered by: 2026-12-18 harness integration research and proposed ADR-0031.

Why proposed: ADR-0031 is proposed and M001 is not closed; this wave becomes handoff-ready only after ADR-0031 acceptance and M001 closure.

## Source roadmap and milestone

`plans/subsystems/harness-integration-roadmap.md` M006 (Wave 2b).

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print-by-default, explicit `--apply`, atomic backed-up strict JSON edits, `eggsearch` entry only, never register ephemeral build binaries.
- `plans/001-terminology-and-domain-model.md` §6: local deterministic client setup, no hosted dependency.
- `plans/003-planning-process.md` §2.4, §6: bounded handoff and evidence at the stated baseline.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (proposed): registry, explicit scope, strategy precedence, strict-JSON-only direct edits, no JSONC/YAML/TOML/Bash editing, two-stage verification/readback.
- M001's implemented adapter contract, additive report fields, and print-only/readback behavior are the interface baseline.

## Primary class

Capability. Adds Junie strict JSON and Roo project JSON support while making extension-storage, YAML, and Bash harnesses safe print-only manual paths with exact snippets and no false apply promise.

## Objective

1. Register and implement five Wave 2b adapters: `roo-code` (alias `roo`), `cline-vscode`, `junie`, `goose`, and `crush`.
2. Apply strict JSON only where the target is documented and safely owned (Roo project `.roo/mcp.json`, Junie user/project strict JSON); make all other surfaces print-only with explicit snippets and paths.
3. Never write VS Code extension global storage, Goose YAML, or Crush Bash; make `--apply` fail before mutation with manual guidance for print-only surfaces.
4. Add deterministic fixtures for snippets, scope behavior, malformed JSON preservation, env overrides, print-only rejection, readback truth, and docs/README rows.

## Non-goals

- No generic JSONC/YAML/TOML/Bash writer and no new parser dependency.
- No direct writes to VS Code extension global storage (Roo global `mcp_settings.json` or Cline extension storage), Goose YAML, or Crush `crushrc`.
- No stable CLI assumption for Roo Code, Cline VS Code extension, Junie, Goose, or Crush.
- No new harnesses outside these five; no installer changes (M002) or core M001 rewrites beyond additive hooks.
- No claim that readback confirms extension runtime loading; unavailable readback is explicit.
- No live harness probe requirement; fixture coverage is mandatory and unrun probes disclosed.

## Readiness

- Hard dependencies: ADR-0031 accepted and M001 closed. Neither is true at this baseline, so this milestone is proposed and not handoff-ready.
- Soft dependency: M002 for README matrix rows; coordinate docs edits and advertise only landed adapters.
- Interface contract is ADR-0031 plus M001's `integrate <harness>` CLI and additive report fields (`scope`, `strategy`, `harness_readback`, `harness_readback_detail`).
- Research evidence lives in roadmap §4.1 and Appendix A. None of these five harnesses was installed locally in the research pass; their documented contracts require fixture verification against primary docs at implementation.

## Current implementation evidence at `5691e546526c9837e0e1b141e596f3a1b7cad5de`

- The baseline has only the seven hardcoded `Client` variants (`src/integrations/common.rs:46-78`) and seven `IntegrateCmd` variants (`src/main.rs:176-222`); none of these five harnesses exists.
- Existing print-only handling is only Zed: `src/integrations/common.rs:504-526` declares `apply_mode` and paths, and `:127-131` rejects print-only apply. There is no manual-snippet payload or readback-unavailable state; M001 adds readback/strategy seams.
- Verification currently covers only eggsearch's MCP server (`src/integrations/common.rs:624-681`). No extension/YAML/Bash config handling exists.
- Research baseline: Roo Code project config is `.roo/mcp.json`, global `mcp_settings.json` lives in VS Code extension storage, and there is no stable CLI. Cline VS Code extension global storage is `.../globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json`, separate from Cline CLI. Junie strict JSON is at `~/.junie/mcp/mcp.json` or `$JUNIE_HOME/mcp/mcp.json` (user) and `.junie/mcp/mcp.json` (project). Goose uses YAML `extensions` in `~/.config/goose/config.yaml` (Windows `%APPDATA%/Block/goose/config/config.yaml`), `goose configure` is interactive, and `--with-extension` is session-only. Crush `mcp add` is a `crushrc` Bash-style builtin (§docs/configuration/06-commands.md), not a standalone subcommand, with repeatable `--args`.

## Adapter specifications

| ID | Harness and binary | Scopes and targets | Strategy and transports | Readback | Key rules |
|---|---|---|---|---|---|
| `roo-code` (`roo`) | Roo Code | project `.roo/mcp.json`; global `mcp_settings.json` in VS Code extension storage | Project strict JSON atomic with backup if file is strict JSON; global print-only; stdio and HTTP schema fixture-pinned | Project strict JSON compare; global unavailable | No stable CLI; extension storage path varies by VS Code product; never guess or edit ext storage; print-only global shows path/snippet and rejects apply. |
| `cline-vscode` | Cline VS Code extension | user-only extension global storage `.../globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json` | Print-only | Unavailable | Separate from `cline` CLI in M003; extension-owned state can be overwritten by a running extension and path varies by VS Code product; show snippet and path only. |
| `junie` | JetBrains Junie / `junie` | user `~/.junie/mcp/mcp.json` or `$JUNIE_HOME/mcp/mcp.json`, project `.junie/mcp/mcp.json`; `mcpServers` | Strict JSON atomic with backup both scopes; stdio and HTTP schema fixture-pinned | Strict JSON compare | Strict JSON; no shell add CLI required; honor `JUNIE_HOME` override; project root is current directory. |
| `goose` | Block Goose / `goose` | user `~/.config/goose/config.yaml` (Windows `%APPDATA%/Block/goose/config/config.yaml`); YAML `extensions` | Print-only | Unavailable | `goose configure` interactive; `--with-extension` session-only; never edit YAML; render extension entry/snippet with exact path. |
| `crush` | Charm Crush / `crush` | user `crushrc` builtin | Print-only | Unavailable | `mcp add` is a `crushrc` Bash-style builtin, not a standalone subcommand; `--args` repeatable; render `mcp add eggsearch --command <exe> --args mcp --args stdio` snippet only; never edit Bash. |

## Invariants that cannot regress

- All M001/ADR-0031 invariants: print default, `--apply` only, `eggsearch` entry only, strict JSON atomic/backup/malformed preservation, ephemeral path rejection, no shell, bounded process, no new parser/Node/HTTP dependency.
- Existing seven and M003-M005 ids/aliases/report fields stay unchanged; new ids/aliases unique.
- No extension storage, YAML, or Bash write path exists in code; print-only apply fails before any file operation.
- Roo project apply only edits strict JSON and preserves unrelated servers; malformed/non-object JSON stays byte-identical with no backup.
- Print-only output includes exact path/snippet and never claims integration applied; readback reports unavailable rather than fabricated confirmation.
- No direct claim of extension loading; manual instructions state harness-specific next steps without inventing commands.

## Expected production changes

- Add adapter entries/modules for `roo-code` (alias `roo`), `cline-vscode`, `junie`, `goose`, and `crush` under the M001 registry.
- Implement Junie strict JSON path/override resolution and user/project apply/readback; Roo project strict JSON apply/readback and user print-only manual payload; Cline VS Code, Goose, and Crush print-only manual snippet/path payloads with readback unavailable.
- Extend `tests/integrations_contract.rs` with fixtures for all five and manual-snippet/print-only assertions.
- Update `docs/integrations.md`, `architecture/integrations.md`, `README.md` (coordinated with M002), and test-inventory/testing skill docs.

## Migration and compatibility

- Purely additive ids/aliases; default scope `user`; existing adapters unchanged.
- Roo project scope is applyable; Roo user/global is print-only because extension storage path varies. Cline VS Code is print-only and distinct from `cline` CLI (M003); users choose the correct id for their client, and docs distinguish them.
- Junie strict JSON works without `junie` on PATH; env override changes path resolution only.
- Goose/Crush remain print-only as ADR-0031 requires for YAML/Bash; no hidden side effect.
- Docs and README rows advertise only landed adapters and clearly mark print-only vs applyable.

## Ordered work packages

1. **WP1 — Junie adapter.** Implement user/project strict JSON paths, `JUNIE_HOME` override, stdio/HTTP schema fixtures, atomic backup/merge, malformed preservation, strict JSON readback, and scope rejection cases. Add fixture tests for default/override paths and both scopes.
2. **WP2 — Roo Code adapter.** Implement project `.roo/mcp.json` strict JSON apply/readback (schema fixture-pinned) and user/global print-only payload with VS Code extension storage path description/snippet. Verify global `--apply` fails before file operations, project malformed JSON untouched, unrelated servers preserved.
3. **WP3 — Cline VS Code, Goose, and Crush print-only adapters.** Implement print-only payloads: Cline extension exact global storage path/snippet and separation note; Goose YAML extension snippet with Linux/Windows paths and interactive/session-only caveat; Crush crushrc `mcp add eggsearch --command <exe> --args mcp --args stdio` snippet with repeatable `--args`. Ensure apply is rejected before mutation and readback is unavailable.
4. **WP4 — Readback/print-only truth and manual payloads.** Add fixture tests that print-only reports strategy `print-only`, applied false, readback `not_run` (preview) or refusal error (apply), exact paths/snippets; no hidden file writes; Roo project/Junie readback confirmed/unavailable/mismatch; manual output sanitized; no runtime loading claims.
5. **WP5 — Docs, inventory, and verification.** Update integrations/architecture/README/install docs and test inventory/testing skill counts; run focused suite, static guards, planning consistency, hygiene, and canonical gate; write `plans/closure/harness-integration/006-status.md` and update roadmap/registry.

## Failure, timeout, and recovery semantics

- Print-only apply (Roo user, Cline VS Code, Goose, Crush) exits nonzero before any file operation with manual guidance and snippet/path; preview succeeds read-only and shows snippet/path; readback is unavailable/not_run and never confirmed.
- Junie/Roo project strict JSON failures follow M001: malformed/non-object leaves file byte-identical with no backup; temp/rename/permission errors fail nonzero; backup path reported on successful change; readback mismatch returns nonzero with path/backup, unavailable succeeds only with server verification and explicit limitation.
- Unsupported scopes/transports error before mutation; no adapter invents a path or format.
- No subprocess is required for these strict JSON/print-only adapters except M001 server verification; no prompt/timeout path beyond existing bounded verification.
- Manual snippets are rendered literally for display and never executed by eggsearch; no shell metacharacter interpretation.

## Required tests

- Junie: default and `JUNIE_HOME` override paths; user/project; stdio/HTTP schema; strict JSON backup/malformed preservation/unrelated-key preservation; readback confirmed/unavailable/mismatch; unsupported transport/scope.
- Roo Code: project strict JSON apply/readback/backup/malformed preservation; global user print-only preview/apply-rejection; extension storage path never written; alias `roo` resolution; schema fixture.
- Cline VS Code: print-only preview/path/snippet; apply rejection; readback unavailable; distinct from `cline` id and documented difference.
- Goose: YAML snippet/path, apply rejection, readback unavailable, interactive/session-only caveat; no file write.
- Crush: crushrc snippet with repeatable `--args`, apply rejection, readback unavailable; no standalone CLI assumption; no file write.
- Registry uniqueness, static guards, existing adapters unaffected.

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

- `tests/integrations_contract.rs`: all five adapters, print-only/manual payload fixtures, Roo/Junie strict JSON tests, registry uniqueness.
- `tests/static_guards.rs`: existing M001 guards continue; no YAML/Bash/JSONC parser dependency; no extension-storage write path; no shell.
- `docs/integrations.md`: per-adapter paths, scopes, print-only snippets, Roo/Cline extension differences, Goose/Crush caveats, readback meanings.
- `architecture/integrations.md`: adapter table/strategy/readback/print-only notes and research caveats.
- `README.md` and install docs: supported ids and one-command rows coordinated with M002; print-only labels truthful; do not advertise before implementation.
- `docs/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`: sync counts.
- `plans/subsystems/harness-integration-roadmap.md` and `plans/registry.md`: update only at closure.

## Acceptance criteria

1. `roo-code`/`roo`, `cline-vscode`, `junie`, `goose`, and `crush` are registered and match the roadmap register for ids, paths, scopes, transports, strategy, readback, and caveats; no id/alias collision.
2. Junie strict JSON user/project apply and Roo project strict JSON apply preserve unrelated entries, back up, keep malformed files byte-identical, and report readback truthfully; env override and schema fixtures pass.
3. All print-only surfaces (Roo global, Cline VS Code, Goose, Crush) preview exact path/snippet, reject apply before mutation, and report readback unavailable/not_run; no extension storage, YAML, or Bash write path exists or is invoked.
4. Cline VS Code is documented as distinct from Cline CLI; Roo global path uncertainty is disclosed; Goose/Crush manual surfaces match documented config locations/syntax.
5. Readback states remain truthful; server verification stays separate; docs/README rows are truthful and test inventory synced.
6. Planning consistency, hygiene, and `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` pass with `GATE_EXIT: 0`; closure record, roadmap, and registry updated together.

## Stop conditions

- Stop before starting if ADR-0031 is not accepted or M001 is not closed.
- Stop and record a deviation if primary docs cannot verify a path/schema/snippet detail; prefer print-only manual rather than guessing or editing unsupported formats.
- Stop if any requirement needs writing VS Code extension storage, Goose YAML, or Crush Bash, or parsing those formats; return to planning.
- Stop if a test requires network or a live harness; fixture coverage is mandatory and live probes optional/outside repo.
- Do not advertise print-only surfaces as applyable.

## Required closure evidence

- `plans/closure/harness-integration/006-status.md` with implementation commits, requirement-to-evidence matrix for all five adapters, exact focused/broad command outputs and test counts, `GATE_EXIT: 0`, docs/inventory updates, README row coordination, honest limitations, and recommendation.
- Optional live probe evidence, if any, retained under a named path outside the repository with probe ids/date; otherwise state fixture-only verification.
- Updated roadmap M006 row and registry status/closure link when closed. With M006 closed, the roadmap completion definition can be evaluated across all milestones.

## Handoff notes

This plan is proposed and not yet handoff-ready. Do not start until ADR-0031 and M001 close. Keep the scope to these five adapters; coordinate README/docs edits with M002. Never add writers for extension storage, YAML, or Bash; if upstream syntax is uncertain, print-only is the safe outcome and must be recorded as a deviation rather than guessed.

# Harness Integration Roadmap

Status: closed

Long-term references:

- `plans/000-long-term-specification.md` §6
- `plans/001-terminology-and-domain-model.md` §6
- `plans/002-long-term-roadmap.md`
- `plans/003-planning-process.md` `2.3, `2.4

Related ADRs:

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (accepted)

## 1. Purpose and ownership boundary

Own the `eggsearch integrate` CLI surface, per-harness registration metadata, config-file mutation and readback, and the installer/README one-command entry points. This workstream turns the seven-client hardcoded integration into a table-driven adapter contract covering the harnesses researched as of 2026-12-18.

Owns `src/integrations/`, `src/commands/integrate.rs`, the `integrate` CLI definition in `src/main.rs`, integration hooks in `packaging/install.sh` and `packaging/install.ps1`, and integration/install documentation. Does not own the MCP tool surface, server transport behavior, search/fetch/provider semantics, startup supervision, release asset assembly, or any harness's own runtime. No MCP tool, provider, or server protocol semantics change.

## 2. Work classification

### Invariants

- `integrate` prints by default and mutates only with `--apply`; only the `eggsearch` entry changes; mutations are atomic, backed up for strict JSON edits, and never target ephemeral `target/debug` or `target/deps` paths.
- Existing seven ids and existing `integrate <client>` invocations stay accepted; existing JSON report fields stay present and `verified` keeps its server-verification meaning.
- Untrusted harness output is bounded and sanitized; native commands use argv arrays without a shell and run through the bounded-process helper with timeouts and output caps.
- JSONC, YAML, TOML, and Bash are never parsed and rewritten by eggsearch. Strict JSON is the only direct-write format.
- No new Node, YAML, TOML, JSONC, or HTTP-client dependency; no `reqwest` in production source; keyless deterministic tests with no network or installed-harness requirement.
- Scope is explicit and never silently redirected; unsupported scopes error or are print-only according to the adapter declaration.
- Server verification and harness readback are separate facts; no message claims a harness loaded or exercised eggsearch from server verification alone.

### Capabilities

- New harness registration with explicit scope, transport, strategy, readback, and manual fallback.
- One-command setup through `eggsearch integrate <harness> --apply` and installer flags.
- Honest readback states and per-harness documentation for paths, scopes, and manual alternatives.
- Existing client migrations: Cursor `type: "stdio"` shared-config compatibility, OpenCode v1/v2 detection, and truthful readback for existing seven.

### Infrastructure

- Adapter registry and per-harness modules replacing the fixed `Client` dispatch branches and seven clap variants.
- Per-platform path resolution with documented environment overrides and injected-root test seams.
- Deterministic fake-CLI fixtures for native command/readback behavior and strict JSON fixture trees.
- Contract suite `tests/integrations_contract.rs` and installer test extensions in `packaging/test-install.sh` and `packaging/test-install.ps1`.

### Polish

- README quick-start matrix, `integrate list` display, docs cross-links, and manual snippets for print-only harnesses.

## 3. Non-goals

- No MCP tool, argument, response-shape, provider, search/fetch, or server transport change.
- No automatic mutation of every detected harness; detection is read-only.
- No generic JSONC/TOML/YAML/Bash editor and no new parser dependency for those formats.
- No Node runtime, npm package, hosted relay endpoint, marketplace plugin, or telemetry.
- No harness extension/plugin installation, no harness account/login configuration, and no editing of harness-internal state beyond the `eggsearch` entry.
- No guarantee that a running harness session has loaded the entry immediately after apply; readback confirms configuration visibility only.
- No removal/uninstall command in this roadmap; `integrate remove` is deferred until a separate contract is written.
- No release-asset or installer-download protocol change beyond the additive `--integrate / -Integrate` flags.

## 4. Current state and research findings

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree. Research date: 2026-12-18.

Current implementation evidence:

- `src/integrations/common.rs:46-78` defines `Client` with seven variants: `codegg`, `zed`, `codex`, `claude`, `cursor`, `vscode`, `opencode`. `src/main.rs:176-221` defines one clap variant per client, and `:237-286` maps each to `commands::integrate::IntegrateCommand::Client`.
- `src/integrations/common.rs:86-107` defines `IntegrationSummary` and `IntegrationReport` with `client`, `transport`, `available`, `applied`, `verified`, `apply_mode`, `config_path`, `command`, `configuration`, and `message`.
- `src/integrations/common.rs:162-165` gates every `--apply` on `rendered.available`; `:470-480` determines availability only from `PATH`. `:294-304` runs `mcp get` then remove/add through the bounded process helper. `:401-449` performs strict JSON parse, backup, temp-file write, fsync, permission preservation, and rename.
- `src/integrations/common.rs:369-399` writes OpenCode's v2 `mcp.servers` shape and refuses JSONC. `:513-526` resolves only generic `dirs::config_dir()` paths for CodeGG, Zed, and OpenCode, `~/.cursor/mcp.json` for Cursor, and no config path for Codex, Claude, or VS Code.
- `src/integrations/common.rs:624-681` verifies only eggsearch's MCP server: spawn `eggsearch mcp stdio` and list tools, or probe the loopback HTTP endpoint. No harness readback exists.
- `src/integrations/cursor.rs` renders stdio as `{command, args}` without `type`. `src/integrations/opencode.rs` renders v2 `mcp.servers` entries.
- `packaging/install.sh:15` documents only `[--version X.Y.Z] [--service]`; `packaging/install.ps1:2-5` accepts only `-Version` and `-Service`. `README.md:82-87` shows manual `integrate list` and `integrate claude --transport stdio --apply`.
- No dedicated integration contract suite exists; `src/integrations/common.rs:684-841` holds unit tests only.

### 4.1 Resolved research questions

| # | Question | Primary evidence | Decision in these plans |
|---|---|---|---|
| 1 | Does Kilo support local stdio add even though its docs list only `--url/--env/--header`? | Kilo source `packages/opencode/src/cli/cmd/mcp.ts` in `Kilo-Org/kilocode`; noninteractive branch accepts name plus either `--url` or command after `--`; writes global config via `Global.Path.config` / `KILO_CONFIG_DIR`, default `kilo.json`, preserving JSONC with `jsonc-parser`; no `--scope`. | Native local add for user/global scope; strict JSON fallback only if file is strict JSON; project scope print-only/manual; JSONC without native CLI stays print-only. |
| 2 | Is `type` required in Grok Build Agents Window MCP entries? | `https://docs.grok.com/build/agents-window/mcp.md` table marks `type` required Yes for stdio (`"stdio"`), examples omit it; local `grok 2.0.15` accepted `type: "stdio"` in `.cursor/mcp.json` and `grok mcp list --json` reported the source. | Emit `type: "stdio"` for stdio JSON entries in the shared Cursor/Grok config; remote entry stays `{url}`. |
| 3 | What are the exact Antigravity and Kiro CLI noninteractive forms? | Antigravity: `agy mcp add [flags] <name> <commandOrUrl> [args...]` with `-t/--type stdio/http`, `-e/--env`, `-H/--header`, `--`; global `~/.gemini/config/mcp_config.json`; workspace `.agents/mcp_config.json` manual. Kiro: `kiro-cli mcp add --name <name> --scope global/workspace --command <cmd> --args ...` or `--url`; `~/.kiro/settings/mcp.json` / `.kiro/settings/mcp.json`. | Native-first where documented with strict JSON fallback; normalize `user`/`project` to `global`/`workspace` for Kiro; Antigravity workspace uses strict JSON because no CLI scope was verified. |
| 4 | Is Crush `mcp add` a standalone CLI command? | Crush docs `docs/configuration/06-commands.md`: `mcp add` is a `crushrc` builtin command, not a standalone subcommand; `--args` is repeatable; `crushrc` is Bash-style. | Print-only snippet for `crushrc`; never edit Bash. |
| 5 | Can Hermes `mcp add` run noninteractively? | Hermes upstream PR #31979 adding `-y/--yes` remains open (issue #31970 open) as of 2026-12-18; current `mcp add` connects then prompts `Enable all N tools? [Y/n/select]`; EOF cancels; overwrite prompt exists for an existing server. Parser flags include `--command`, `--args` (last), `--env`, `--url`, `--auth`, `--preset`. | Use `--yes` only if bounded `--help` advertises it; otherwise bounded stdin acknowledgement with timeout; fail closed with the exact manual command; never edit YAML. |
| 6 | Which Grok Build config should eggsearch target? | Grok Build Agents Window uses shared `~/.cursor/mcp.json` (also project) and states it applies to editor or Grok Build TUI; Terminal reads `.cursor/mcp.json` below `.grok/config.toml` and `.claude.json`; `grok mcp add` writes `~/.grok/config.toml` / project `.grok/config.toml` for terminal-only use. | One shared `.cursor/mcp.json` registration for Cursor and Grok Build with `type: "stdio"`; preserve `cursor` id/alias; `grok` adapter targets the shared file, reports `.grok/config.toml` shadowing, and documents `grok mcp add` only as a terminal-only manual alternative. |
| 7 | How do comparable MCP servers handle multi-harness setup? | Context7, Tavily, `add-mcp`, Exa, and GitHub Copilot CLI documentation in §4.2. | Adopt metadata-driven per-harness capability table, read-only detection, explicit target/scope apply, one-command entry points, and per-client docs; reject Node runtime dependency, blind auto-mutation, and hosted-only setup. |
| 8 | Which OpenCode shape should be written? | Local `opencode 1.19.0` `opencode mcp add` writes `mcp.<name>` with `type: "local"` and `command` array to `$XDG_CONFIG_HOME/opencode/opencode.jsonc` and lacks `--global`. Current v2 docs use `mcp.servers.<name>`, `--global` for global local add, `disabled` rather than `enabled`, remote `type: "remote"` with `url` and `oauth:false`. Existing adapter renders v2 `mcp.servers`. | Adapter detects v1 versus v2 from existing config and command capability, uses native `opencode mcp add` first, keeps JSONC print-only without native CLI, and backs up strict JSON edits. |
| 9 | How has OpenClaw's MCP CLI drifted? | Local `openclaw 2026.4.12` exposes `mcp set`, `show`, `list`, `unset` and writes `~/.openclaw/openclaw.json` `mcp.servers.<name>`; current docs (`https://docs.openclaw.ai/cli/mcp/registry`) expose `openclaw mcp add <name> --command <exe> --arg ... --no-probe`, plus Readback `show`/`list --json` and `OPENCLAW_CONFIG_PATH`/`OPENCLAW_STATE_DIR`/profile overrides. | Capability-detect `mcp add` (always pass `--no-probe` to avoid launching the server/refreshing credentials) -> `mcp set <name> <json>` -> strict JSON fallback only if file parses strictly; readback via `show --json` / `list --json` when available; honor documented overrides. |
| 10 | Does MiniMax Code have a shell `mcp add`? | Local `mcode 0.8.9` `mcode mcp --help` exposes only `login`/`logout`. Config is strict JSON at `~/.minimax/mcp.json` or `$MINIMAX_DATA_DIR/mcp.json`, `mcpServers.<name>`, stdio `type: "stdio"`, `command`, `args`, `enabled: true`, optional `env`; remote `type: "streamable-http"` (plugin supports streamable-http/sse only; local config also accepts `http` alias). | Strict JSON adapter with atomic apply and config readback; no native CLI path; user scope only. |

### 4.2 Comparable MCP servers and setup tools

| Project | Pattern observed | Adopt / reject | Primary source |
|---|---|---|---|
| Context7 | `ctx7 setup` auto-detects installed agents and configures them; explicit `--claude`, `--cursor`, `--opencode`, `--pi`, `--project`, `--yes`, `--api-key` flags; `ctx7 remove` exists. | Adopt read-only detection in `integrate list` and explicit target/scope flags. Reject implicit mutation of all detected agents; no `--api-key` or remove command in this roadmap. | `https://context7.com/docs/clients/cli`, `https://context7.com/docs/installation` |
| Tavily | `npx @tavily/cli init` installs the CLI, signs in, sets up skills and hosted MCP for detected Claude Code/Codex/Cursor; repeatable `--agent`, `--yes`, `--json`, non-TTY defaults; delegates MCP writes to `add-mcp`. | Adopt one-command installer flag plus noninteractive default and JSON reporting. Reject hosted MCP, sign-in, skills install, and Node leg. | `https://docs.tavily.com/documentation/tavily-cli` |
| `add-mcp` 2.8.0 | 28-agent matrix with canonical config plus per-agent path/scope/schema transforms; `-a/--agent`, `--all`, `-g`, `-y`, `--env`, `--args`; capability-gated fields; Cursor remote omits `type`; OpenCode local/remote. Node required; no MiniMax Code, Roo Code, or Crush. | Adopt per-agent metadata and capability-gated field emission, verified by fixtures. Reject Node dependency, `--all` auto-write, and relying on its matrix as the source of truth for unsupported harnesses. | `https://add-mcp.com/docs/agents`, `https://add-mcp.com/docs/cli/add` |
| Exa MCP | Hosted endpoint plus marketplace/one-click installs and per-client configuration tables. | Adopt per-client documentation matrix and copy-paste snippets, especially for print-only harnesses. Reject hosted relay/marketplace because eggsearch ships a local binary and verifies local MCP. | `https://exa.ai/docs/get-started/exa-mcp` |
| GitHub Copilot CLI | Native `copilot mcp add SERVER-NAME -- COMMAND [ARGS...]` and HTTP `--transport http`; user `~/.copilot/mcp-config.json`; project `.mcp.json` / `.github/mcp.json`. | Adopt native-first add command for Copilot and documented path/readback fixtures. Project scope stays print-only because two project locations are documented and no single noninteractive scope target was verified. | `https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers` |

### 4.3 Local probes and coverage honesty

Local probes on 2026-12-18 exercised isolated temporary home/config roots for: `grok 2.0.15`, `opencode 1.19.0`, `gemini 0.40.1`, `openclaw 2026.4.12`, `mcode 0.8.9`, and `codex 0.179.0`. Observed details are recorded in §4.1 and Appendix A. Harnesses not installed locally (`claude`, `kilo`, `agy`, `kiro-cli`, `crush`, `hermes`, `qwen`, `cline`, `copilot`, `amp`, `code`, `zed`) rely on primary documentation plus deterministic fake-CLI fixtures; optional real-host probes may be retained outside the repository when a host is available and must be reported as unrun otherwise. No plan may claim a live probe that was not retained outside the repository.

## 5. Target architecture

A table-driven registry of harness adapters replaces the fixed `Client` enum and per-client clap branches. Each adapter declares canonical id, aliases, display name, binary names, supported transports, per-scope targets (normalized `user` and `project`), per-target config path and override rules, strategy order (native noninteractive CLI, strict JSON atomic edit, print-only), native command templates with argv boundaries, readback capability, and notes. The CLI resolves one harness and one scope, selects the first available strategy, renders a preview, and only mutates with `--apply`.

Mutation is split from verification. Strict JSON edits reuse the existing backup/temp/fsync/rename path and preserve unrelated keys; native CLIs run bounded argv commands and never fall through to a different mutator after a selected strategy fails. Verification runs the existing server check, then a separate harness readback (documented native read/JSON output or strict JSON comparison) and reports both facts independently. Print-only and readback-unavailable harnesses remain first-class outcomes.

The installer adds `--integrate <harness>` (Unix) and `-Integrate <harness>` (PowerShell), invoking the installed destination binary by absolute path after install. The README documents one-command install-plus-integrate plus the direct `integrate` commands, with harness availability added wave by wave only after tests land.

## 6. Dependency graph

``text
ADR-0031 (accepted; interface decision)
    |
    v
M001 adapter registry, CLI, readback, existing-seven migration (infrastructure)
    |
    +-- hard --> M002 one-command installer and README (capability)
    |
    +-- hard --> M003 wave 1a native-CLI harnesses (capability)
    |
    +-- hard --> M004 wave 1b config/interactive harnesses (capability)
    |
    +-- hard --> M005 wave 2a JSON/config harnesses (capability)
    |
    +-- hard --> M006 wave 2b config/print-only harnesses (capability)

M002 docs rows: soft dependency on M003-M006 (each wave adds its truthful README/docs row when it lands).
M003-M006 are independent of one another; all share the M001 adapter contract and fixture conventions.
``

## 7. Milestones

### M001 — Adapter registry, CLI, readback, and existing-seven migration

- Primary class: Infrastructure.
- Dependencies: ADR-0031 acceptance (hard planning prerequisite); no milestone hard dependency.
- Objective: Replace fixed enum/subcommand dispatch with the adapter registry contract; preserve the seven existing invocations and report fields; add explicit scope, strategy resolution, two-stage verification/readback, Cursor shared-config `type`, Cursor project scope, and OpenCode v1/v2 detection; decouple strict JSON apply from PATH availability.
- Deliverable boundary: `integrate list` and `integrate <harness>` generic shape, adapter framework, existing seven adapters, `tests/integrations_contract.rs`, docs/architecture updates, and static guards. No new harness ids beyond existing seven.
- User value: Existing integrations become more truthful and composable; Cursor/Grok shared config is valid; future harnesses need no new CLI subcommand; users see whether readback was confirmed or unavailable.
- Exit conditions: All criteria in `plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md` pass; focused suite and canonical gate green.
- Deferred work: New harnesses (M003-M006), installer flag (M002), `integrate remove`, and harness-specific readback beyond documented commands.

### M002 — One-command installer and README fast path

- Primary class: Capability.
- Dependencies: M001 closed (hard).
- Objective: Add `install.sh --integrate <harness>` and `install.ps1 -Integrate <harness>` invoking the installed destination by absolute path, with failure leaving the binary installed and exiting nonzero; update README/docs one-command matrix.
- Deliverable boundary: Installer scripts, installer tests, README install/quickstart guidance, docs/installation and deployment notes, packaging docs. No adapter additions.
- User value: One command installs eggsearch and configures one named harness; no PATH assumption; failures are honest and recoverable.
- Exit conditions: Installer tests prove absolute-path invocation, PATH independence, success, and failure semantics; `make packaging-check` and canonical gate green.
- Deferred work: Automatic harness detection during install (rejected), host-specific package managers, Windows signature policy changes, `--integrate all`.

### M003 — Wave 1a native-CLI harnesses

- Primary class: Capability.
- Dependencies: M001 closed (hard).
- Objective: Add Gemini CLI (`gemini`), Qwen Code (`qwen`), Kilo Code (`kilo`), Cline CLI (`cline`), Amp (`amp`), and GitHub Copilot CLI (`copilot`) with documented paths, scopes, strategies, readback truth, and fixtures.
- Deliverable boundary: Six adapters, fixtures, contract-suite extensions, README/docs rows, test-inventory sync.
- User value: Six widely used terminal harnesses configure with one command or a truthful manual fallback.
- Exit conditions: All adapter criteria and wave plan acceptance criteria pass; full gate green.
- Deferred work: Project scope for Kilo and Copilot (print-only), Cline VS Code extension (M006), native prompt flows not documented as noninteractive.

### M004 — Wave 1b config and interactive harnesses

- Primary class: Capability.
- Dependencies: M001 closed (hard).
- Objective: Add MiniMax Code (`minimax-code`, alias `mcode`) strict JSON, OpenClaw (`openclaw`) capability-detected add/set/JSON with `--no-probe`, and Hermes Agent (`hermes`) native-only with bounded prompt acknowledgement or future `--yes`.
- Deliverable boundary: Three adapters, fake-CLI fixture coverage including Hermes prompt sequence and OpenClaw version drift, contract-suite extensions, docs/README rows.
- User value: MiniMax Code gets a safe config adapter without a CLI add; OpenClaw works across 2026.4.12 and current docs; Hermes stays safe without editing YAML or hanging on prompts.
- Exit conditions: All criteria pass, including timeout/EOF fixture cases; full gate green.
- Deferred work: Direct YAML editing for Hermes (never), Hermes `--yes` support beyond capability detection, OpenClaw scope support not documented.

### M005 — Wave 2a JSON/config harnesses

- Primary class: Capability.
- Dependencies: M001 closed (hard).
- Objective: Add Factory Droid (`droid`), Antigravity (`antigravity`, alias `agy`), Kiro CLI (`kiro`), Kimi Code (`kimi-code`, alias `kimi`), Windsurf/Devin Cascade (`windsurf`, alias `devin`), and Grok Build (`grok` shared `.cursor/mcp.json` with shadowing readback).
- Deliverable boundary: Six adapters, fixtures, strict JSON path resolution tests, Grok shared config and shadowing tests, docs/README rows.
- User value: IDE/CLI config families gain argv-safe strict JSON paths where native CLIs are fragile; Grok Build works through the shared Cursor config without TOML rewriting.
- Exit conditions: All criteria pass including Droid argv-safety rationale and Grok shadowing truth; full gate green.
- Deferred work: Factory Droid single-command-string native apply (not used), Grok terminal-only TOML writes, Windsurf legacy migration.

### M006 — Wave 2b config and print-only harnesses

- Primary class: Capability.
- Dependencies: M001 closed (hard).
- Objective: Add Roo Code (`roo-code`, alias `roo`) project JSON apply with global print-only, Cline VS Code extension (`cline-vscode`) print-only, Junie (`junie`) strict JSON both scopes, Goose (`goose`) YAML print-only, and Crush (`crush`) crushrc print-only.
- Deliverable boundary: Five adapters, fixtures for manual snippets and readback-unavailable reporting, docs/README rows.
- User value: Manual paths become clear, exact, and never corrupt extension storage, YAML, or Bash.
- Exit conditions: All criteria pass; print-only apply rejection and readback-unavailable reporting verified; full gate green.
- Deferred work: Writing VS Code extension global storage, editing Goose YAML or Crush Bash, machine-wide Roo storage paths, removal commands.

## 8. Cross-cutting requirements

- **Storage and migration:** Only `eggsearch` entries change. Existing backups and atomic writes continue for strict JSON. Existing seven report fields and CLI invocations remain; additive fields carry scope, strategy, and readback. OpenCode shape detection and Cursor `type: "stdio"` are documented migrations.
- **Protocol and compatibility:** No MCP tool, argument, transport, or provider contract changes. Transports remain `stdio` and loopback `http`. Scope vocabulary is normalized to `user` and `project` at the CLI boundary and mapped per harness only where documented.
- **Security and authorization:** No shell execution; argv arrays only; bounded output; no secret/env capture in reports; no HARNESS auth/login flows; untrusted harness output is sanitized before display; no `reqwest` or new HTTP client; installer never elevates and never writes outside its install destination plus the explicitly applied harness config.
- **Failure, timeout, and recovery:** Native commands use bounded timeouts/output caps and process-group kill on timeout/cap breach; Hermes stdin acknowledgement is bounded and timed out; failed preflight leaves files byte-identical; malformed JSON leaves no backup and no partial write; JSON backup path is reported; a selected strategy failure does not silently try another mutator; native partial mutation and readback mismatch are reported with manual recovery; installer failure leaves the binary installed and returns nonzero.
- **Observability:** `integrate list` reports detection, scopes, strategies, and readback support; `integrate <harness> --json` emits stable additive fields and separate server-verified/readback states; text output never overclaims runtime loading; readback unavailable is explicit.
- **Performance and resources:** No long-lived process; each native command bounded; readback bounded; no migration scans of every harness config; list output stays small and deterministic; no new dependency increases binary size.
- **Documentation and operations:** README matrix, `docs/integrations.md`, `architecture/integrations.md`, `docs/installation.md`, `docs/deployment.md`, `packaging/README.md`, `docs/test-inventory.md`, `architecture/testing.md`, and `skills/eggsearch-dev/SKILL.md` stay in sync; docs advertise only landed adapters; print-only rows include exact snippets and paths.

## 9. Verification strategy

- **Adapter contract suite:** `tests/integrations_contract.rs` exercises every adapter with injected temporary config roots and deterministic fake CLIs: preview/apply, scopes, transports, native argv, strict JSON merge/backup/malformed preservation, JSONC/YAML/TOML/Bash print-only, readback states, bounded failures/timeouts, and no-fallthrough.
- **Existing unit tests:** preserve and extend `src/integrations/common.rs` unit tests during M001 migration; replace implementation-specific tests only when equivalent contract coverage exists.
- **Packaging:** extend `packaging/test-install.sh` and `packaging/test-install.ps1` with mock candidates that record `integrate` invocation argv, prove absolute-path invocation with install dir off PATH, success, failure preserving binary, and default no-call behavior; `make packaging-check` green.
- **Planning and hygiene:** `python3 packaging/check-planning-consistency.py`, `./packaging/check-repo-hygiene.sh`, and docs inventory checks via `make check`.
- **Canonical gate:** `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` must print `GATE_EXIT: 0`; no waived failure. Live harness probes are optional, keyless, outside the repo, and reported honestly when unrun.

## 10. Risks and decision points

- **Harness CLI drift (OpenCode v1/v2, OpenClaw add/set, Hermes open PR).** Mitigation: capability detection, fake versioned fixtures, print-only or native-only fallback, and no silent strategy fallthrough. Decision point: if a documented noninteractive syntax cannot be verified against primary source/help, keep that harness print-only rather than guess.
- **Comment/format corruption.** Mitigation: never edit JSONC/TOML/YAML/Bash; strict JSON only; static guard against new format-parser dependencies.
- **Grok shared-config and TOML shadowing.** Mitigation: one shared `.cursor/mcp.json` with `type: "stdio"`, readback via `grok mcp list --json` where available, explicit shadowing warning when `.grok/config.toml` wins, and docs describing the terminal-only native alternative.
- **Native partial failure.** Mitigation: prefer overwrite or documented remove/add; fail closed on error; report partial state and exact manual recovery; never claim atomicity for native CLI mutation.
- **Prompt-driven interactions.** Mitigation: Hermes bounded stdin fixture, timeout, and fail-closed manual command; future `--yes` detected from help, never assumed.
- **Path/platform variation and env overrides.** Mitigation: per-adapter path resolvers and injected roots; honor documented overrides; record unrun Windows/macOS live probes honestly while tests run cross-platform logic.
- **Readback overclaim.** Mitigation: separate server verification from readback with explicit states and messages; `unavailable` is a valid reported outcome.
- **Scope mis-target.** Mitigation: default `user`, explicit `--scope project` resolved from current project root, unsupported scope errors, tests for both scopes across adapters.
- **Installer PATH assumption.** Mitigation: invoke installed destination absolutely; test with install directory absent from PATH.
- **Dependency creep.** Mitigation: guard manifest/dependency usage; no Node/YAML/TOML/JSONC parsers.

## 11. Completion definition

Complete when M001-M006 are closed on verified trees; ADR-0031 is accepted; all 27 harness ids in Appendix A (seven existing plus twenty new) are covered by adapters and fixture tests; every scope/transport either applies per declared strategy or reports an explicit unsupported/print-only outcome; readback truth and print-only behavior are verified; installer one-command flags work on Unix and PowerShell test coverage with absolute-path invocation; README/docs match the code-derived adapter matrix; `make check` reports `GATE_EXIT: 0`; and every closure record names its requirement-to-evidence matrix, test counts, and honest limitations.

## 12. Milestone status

| Milestone | Primary class | Status | Implementation plan | Closure record | Blockers |
|---|---|---|---|---|---|
| ADR-0031 | Decision | accepted | `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` | — | — |
| M001 | Infrastructure | closed | `plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md` | `plans/closure/harness-integration/001-status.md` | — |
| M002 | Capability | closed | `plans/implementation/harness-integration/002-one-command-installer-and-readme.md` | `plans/closure/harness-integration/002-status.md` | — |
| M003 | Capability | closed | `plans/implementation/harness-integration/003-wave-1a-native-cli-harnesses.md` | `plans/closure/harness-integration/003-status.md` | — |
| M004 | Capability | closed | `plans/implementation/harness-integration/004-wave-1b-config-and-interactive-harnesses.md` | `plans/closure/harness-integration/004-status.md` | — |
| M005 | Capability | closed | `plans/implementation/harness-integration/005-wave-2a-json-config-harnesses.md` | `plans/closure/harness-integration/005-status.md` | — |
| M006 | Capability | closed | `plans/implementation/harness-integration/006-wave-2b-config-and-print-only-harnesses.md` | `plans/closure/harness-integration/006-status.md` | — |

## Appendix A — Harness register

### Existing seven

| ID | Harness / binary | Target and scopes | Strategy | Readback | Notes |
|---|---|---|---|---|---|
| `codegg` | CodeGG / `codegg` | `config_dir/codegg/config.json`, user only | Strict JSON atomic with backup | Strict JSON compare | Preserve existing `search.backend` and `mcp` behavior and report fields. |
| `zed` | Zed / `zed` | `config_dir/Zed/settings.json`, user only | Print-only | Unavailable | Settings may contain comments; never edit. Existing print-only behavior preserved. |
| `codex` | Codex CLI / `codex` | Native CLI, user scope | Native CLI (`mcp get`, `remove`, `add` pattern verified in current tests and local 0.179.0 probe) | Documented native read only if available; otherwise unavailable | Keep argv boundaries; no JSON/TOML direct edit. |
| `claude` | Claude Code / `claude` | Native CLI, user scope | Native CLI | Documented native read only if available; otherwise unavailable | Keep existing `integrate claude` behavior; no config file direct edit. |
| `cursor` | Cursor / `cursor` or `cursor-agent` | `~/.cursor/mcp.json` (user), `<project>/.cursor/mcp.json` (project) | Strict JSON atomic with backup | Strict JSON compare | Emit `type: "stdio"` for stdio; shared file for Grok Build compatibility; remote `{url}`. |
| `vscode` | VS Code / `code` or `code-insiders` | Native CLI, user scope | Native CLI | Unavailable unless documented | Existing command path preserved; project scope unsupported. |
| `opencode` | OpenCode / `opencode` | `$XDG_CONFIG_HOME/opencode/opencode.jsonc` or `.json`, user scope | Native CLI primary (v1/local add); strict JSON fallback only if existing file is strict JSON and shape detected | Strict JSON compare for strict JSON; unavailable otherwise | Detect v1 `mcp.<name>` versus v2 `mcp.servers.<name>`; JSONC print-only without native CLI; local 1.19.0 lacks `--global`. |

### New harnesses — M003 wave 1a

| ID (aliases) | Harness / binary | Target and scopes | Strategy | Readback | Notes |
|---|---|---|---|---|---|
| `gemini` | Gemini CLI / `gemini` | `~/.gemini/settings.json` user, `.gemini/settings.json` project; `mcpServers` | Native `gemini mcp add -s user/project eggsearch <exe> mcp stdio` or `--transport http`; strict JSON fallback | Strict JSON compare | Native default scope is project; always pass `--scope` explicitly. Local `gemini 0.40.1` wrote `mcpServers.eggsearch`. |
| `qwen` | Qwen Code / `qwen` | `~/.qwen/settings.json` user, `.qwen/settings.json` project; `mcpServers` | Native `qwen mcp add --scope user/project ...` or `--transport http` (HTTP uses `httpUrl`); strict JSON fallback | Strict JSON compare | User is native default; untrusted folders skip MCP and must be documented. |
| `kilo` | Kilo Code / `kilo` | Global config via `Global.Path.config` or `KILO_CONFIG_DIR`, default `kilo.json`; user/global only | Native `kilo mcp add eggsearch -- <exe> mcp stdio` (HTTP `--url`); strict JSON fallback only if strict `.json` | Strict JSON compare when strict JSON; unavailable otherwise | No `--scope`; project is print-only/manual; native preserves JSONC via `jsonc-parser`; never edit JSONC directly. |
| `cline` | Cline CLI / `cline` | `~/.cline/data/settings/cline_mcp_settings.json` (`CLINE_DIR` override), user only | Native `cline mcp add eggsearch --yes -- <exe> mcp stdio`; HTTP `cline mcp add eggsearch <url> --transport http --yes`; strict JSON fallback | Strict JSON compare | Separate from Cline VS Code extension (`cline-vscode` in M006); project unsupported. |
| `amp` | Amp / `amp` | `~/.config/amp/settings.json` user, `.amp/settings.json` project; literal key `"amp.mcpServers"` | Native `amp mcp add eggsearch -- <exe> mcp stdio` or positional HTTP URL; strict JSON fallback for both scopes | Strict JSON compare | Preserve literal dotted key; native user path verified by docs; project uses strict JSON target. |
| `copilot` | GitHub Copilot CLI / `copilot` | `~/.copilot/mcp-config.json` user; project docs name `.mcp.json` and `.github/mcp.json` | Native `copilot mcp add eggsearch -- <exe> mcp stdio`; HTTP `copilot mcp add --transport http eggsearch <url>`; strict JSON fallback for user | Strict JSON compare | Project scope is print-only because two project paths are documented and no single noninteractive scope target was verified. |

### New harnesses — M004 wave 1b

| ID (aliases) | Harness / binary | Target and scopes | Strategy | Readback | Notes |
|---|---|---|---|---|---|
| `minimax-code` (`mcode`) | MiniMax Code / `mcode` | `~/.minimax/mcp.json` or `$MINIMAX_DATA_DIR/mcp.json`, user only; `mcpServers` | Strict JSON atomic with backup; HTTP remote `type: "streamable-http"` | Strict JSON compare | Local `mcode 0.8.9` has only `mcp login/logout`; stdio includes `type: "stdio"` and `enabled: true`; optional `env`; emit `streamable-http` not `http` alias. |
| `openclaw` | OpenClaw / `openclaw` | `~/.openclaw/openclaw.json` `mcp.servers.<name>`, user only; honor `OPENCLAW_CONFIG_PATH`, `OPENCLAW_STATE_DIR`, profile | Capability-detect: `openclaw mcp add eggsearch --command <exe> --arg mcp --arg stdio --no-probe` when advertised; else `openclaw mcp set eggsearch <json>`; else strict JSON fallback only if strict JSON | `openclaw mcp show eggsearch --json` or `list --json` when available; strict JSON compare otherwise | Always pass `--no-probe` to avoid server launch/credential refresh; local 2026.4.12 exposes `set` but not `add`; current docs expose `add` with `--no-probe`. |
| `hermes` | Hermes Agent / `hermes` | Native CLI, user only | Native only (no YAML edits); `--yes` if bounded help advertises it, else bounded stdin `y` acknowledgement; fail closed to exact manual command | `hermes mcp list --json` when available; otherwise unavailable | PR #31979 adding `--yes` open as of 2026-12-18; prompts `Enable all N tools? [Y/n/select]` and overwrite prompt for existing server; EOF cancels. |

### New harnesses — M005 wave 2a

| ID (aliases) | Harness / binary | Target and scopes | Strategy | Readback | Notes |
|---|---|---|---|---|---|
| `droid` | Factory Droid / `droid` | `~/.factory/mcp.json` user, `.factory/mcp.json` project; `mcpServers` | Strict JSON atomic with backup both scopes | Strict JSON compare | Documented CLI `droid mcp add <name> <urlOrCommand...> --type ...` takes one command string, unsafe for paths with spaces; never use for apply; render native command for manual use only. |
| `antigravity` (`agy`) | Antigravity / `agy` | `~/.gemini/config/mcp_config.json` user (CLI global), `.agents/mcp_config.json` project; `mcpServers` | Native `agy mcp add -t stdio ...` or `-t http` for user; strict JSON fallback user; strict JSON apply project | Strict JSON compare | Workspace config is manual in CLI; remote uses documented `serverUrl`/`url` form (emit one verified form, fixture-pinned); do not confuse with Gemini CLI `~/.gemini/settings.json`. |
| `kiro` | Kiro CLI / `kiro-cli` | `~/.kiro/settings/mcp.json` user/global, `.kiro/settings/mcp.json` project/workspace | Native `kiro-cli mcp add --name eggsearch --scope global/workspace --command <exe> --args mcp --args stdio` or `--url`; strict JSON fallback | Strict JSON compare | Normalize `user` to `global` and `project` to `workspace`; `--args` accepts repeat, comma list, or JSON array, so fixtures pin repeatable form. |
| `kimi-code` (`kimi`) | Kimi Code / `kimi` | `~/.kimi-code/mcp.json` or `$KIMI_CODE_HOME/mcp.json` user, `.kimi-code/mcp.json` project; `mcpServers` | Strict JSON atomic with backup both scopes | Strict JSON compare | No shell add CLI; TUI `/mcp-config` is manual. stdio `command`/`args`; HTTP `url`. |
| `windsurf` (`devin`) | Windsurf / Devin Cascade | `$XDG_CONFIG_HOME/devin/mcp_config.json` (Windows `%AppData%/devin/mcp_config.json`) user; legacy `~/.codeium/windsurf/mcp_config.json`; `mcpServers` | Strict JSON atomic with backup | Strict JSON compare | Use new path by default; if only legacy file exists, use legacy and report path; never write both; remote `serverUrl`/`url` documented form pinned by fixture. |
| `grok` | Grok Build / `grok` | Shared `~/.cursor/mcp.json` user and `<project>/.cursor/mcp.json` project | Strict JSON atomic with backup into shared `.cursor/mcp.json`; never invoke `grok mcp add` for apply | Bounded `grok mcp list --json` when available (inspect `source`, report `.grok/config.toml` shadowing); otherwise strict JSON compare and shadowing unverified | Stdio entry includes `type: "stdio"`; terminal `grok mcp add` writes TOML `.grok/config.toml` for terminal-only use and is documented only as a manual alternative; keep `cursor` id/alias intact. |

### New harnesses — M006 wave 2b

| ID (aliases) | Harness / binary | Target and scopes | Strategy | Readback | Notes |
|---|---|---|---|---|---|
| `roo-code` (`roo`) | Roo Code | Project `.roo/mcp.json`; global `mcp_settings.json` in VS Code extension storage | Project strict JSON atomic if strict JSON; global print-only | Project strict JSON compare; global unavailable | No stable CLI; extension storage path varies by VS Code product; never guess or edit extension storage. |
| `cline-vscode` | Cline VS Code extension | VS Code global storage `.../globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json`, user only | Print-only | Unavailable | Separate from `cline` CLI; extension-owned state can be overwritten by a running extension and path varies by VS Code product; show snippet and path only. |
| `junie` | JetBrains Junie / `junie` | `~/.junie/mcp/mcp.json` or `$JUNIE_HOME/mcp/mcp.json` user, `.junie/mcp/mcp.json` project; `mcpServers` | Strict JSON atomic with backup both scopes | Strict JSON compare | Strict JSON; no shell add CLI required. |
| `goose` | Block Goose / `goose` | `~/.config/goose/config.yaml` user (Windows `%APPDATA%/Block/goose/config/config.yaml`); `extensions` YAML | Print-only | Unavailable | `goose configure` interactive; `--with-extension` session-only; never edit YAML. |
| `crush` | Charm Crush / `crush` | `crushrc` builtin, user config | Print-only | Unavailable | `mcp add` is a `crushrc` Bash-style builtin (`docs/configuration/06-commands.md`), not a standalone subcommand; `--args` repeatable; snippet only. |

## Appendix B — Deferred harnesses and features

| Item | Reason deferred |
|---|---|
| Claude Desktop | Desktop config path and extension behavior need a separate primary-source verification; not covered by the Claude Code CLI contract. |
| Pi | No primary-verified noninteractive/scope contract in this research; add only with a documented target and fixtures. |
| Mastra Code / MCPorter / fx | Client surfaces were not primary-verified in this pass; do not guess paths or flags. |
| JetBrains AI Assistant (non-Junie) | IDE-internal storage and no stable noninteractive config contract; revisit with documentation. |
| Hosted/remote MCP marketplace listings and relays | eggsearch ships a local binary and a loopback-only server; a hosted endpoint changes the trust boundary and is not part of this roadmap. |
| `integrate remove` / uninstall | Requires a separate destructive-action contract, backup/restore policy, and tests; not implied by setup. |
| Automatic detection plus apply | Rejected in ADR-0031; read-only detection stays in `integrate list`. |

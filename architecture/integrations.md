# Agent and IDE integrations

**Location:** `src/integrations/` (19 files), `src/commands/integrate.rs`

`src/integrations/` owns the client adapter layer behind `eggsearch integrate`.
It is separate from `mcp/` and `startup.rs`: MCP owns the server protocol,
startup owns the persistent process, and integrations own client registration.
The CLI wiring in `src/commands/integrate.rs` is a thin dispatcher over
`integrations::run()`, `integrations::summaries()`, and `integrations::render()`.
The registry and transition rules are documented in ADR-0031.

## File inventory

`src/integrations/` contains 19 files:

| File | Role |
|------|------|
| `mod.rs` | Module declarations plus re-exports of `render`, `run`, `summaries`, `IntegrationReport`, `IntegrationSummary`, `RenderedForTest`, `HTTP_ENDPOINT`, and registry types |
| `registry.rs` | Static 27-adapter `ADAPTERS` table (`AdapterKind`, id, aliases, display name, binaries, scopes, apply mode, readback class, strategy order), alias lookup, `Transport`, `Scope`, `Strategy`, `ReadbackState` |
| `plan.rs` | `plan_with_env`, strategy selection, scope/transport validation, executable resolution, preview spec, summaries, print-only snippets, Grok/OpenClaw warnings |
| `paths.rs` | `HostEnv` captured environment and working directory, per-adapter/per-scope target resolution, env overrides, binary availability probes |
| `entries.rs` | Per-adapter stdio/HTTP entry shapes for JSON targets |
| `native.rs` | Native command templates, OpenClaw capability detection, Hermes `--yes` detection, Droid manual command rendering |
| `json_store.rs` | Strict JSON root styles, atomic backup/fsync/rename writer, malformed/non-object preservation, strict JSON comparison readback, JSONC refusal |
| `bounded.rs` | Bounded process helpers (timeouts, output caps, bounded stdin), help/readback wrappers, sanitized failure excerpts, display-only `shell_join` |
| `execute.rs` | `run`, `IntegrationReport`, apply dispatch, native apply/remove-add/Hermes stdin, two-stage verification, failure messages with config/backup/recovery context |
| `readback.rs` | Harness readback dispatch, strict JSON compare, native read commands, OpenClaw show/list, Grok shadowing analysis |
| `common.rs` | Compatibility re-exports (`run`, `render`, `summaries`, report/summary types, `HTTP_ENDPOINT`) and retained unit tests |
| `http_verification.rs` | Private hand-rolled Streamable HTTP verification client for `--transport http` |
| `codegg.rs` | CodeGG JSON entry (`search.backend`, optional `mcp.eggsearch` remote) |
| `zed.rs` | Zed `context_servers` entry (stdio command/args/env or URL) |
| `codex.rs` | Codex native `mcp add` / `mcp remove` argv |
| `claude.rs` | Claude native `mcp add --scope user` / `mcp remove --scope user` argv |
| `cursor.rs` | Cursor/Grok shared JSON entry (`type: "stdio"`, command, args, or URL) |
| `vscode.rs` | VS Code native `code --add-mcp` argv |
| `opencode.rs` | OpenCode v1/v2 JSON entries (`type: local` command array or `type: remote`) |

No client logic lives outside these files except the thin
`IntegrateCommand` dispatch in `src/commands/integrate.rs`. `mod.rs` carries
`#![allow(missing_docs)]`; most internal modules are private, so the public
surface is `Transport`, `Scope`, `Strategy`, `ReadbackState`, the report and
summary types, `find_adapter`, `valid_harness_list`, `run`, `render`, and
`summaries`.

## Adapter registry and CLI surface

`ADAPTERS` is the single source of truth for the 27 canonical ids:
`codegg`, `zed`, `codex`, `claude`, `cursor`, `vscode`, `opencode`,
`gemini`, `qwen`, `kilo`, `cline`, `amp`, `copilot`, `minimax-code`,
`openclaw`, `hermes`, `droid`, `antigravity`, `kiro`, `kimi-code`,
`windsurf`, `grok`, `roo-code`, `cline-vscode`, `junie`, `goose`, and
`crush`. Aliases are `mcode` for `minimax-code`, `agy` for `antigravity`,
`kimi` for `kimi-code`, `devin` for `windsurf`, and `roo` for `roo-code`.
A unit guard (`registry_ids_and_aliases_are_unique`) pins uniqueness of every id,
alias, and `AdapterKind`.

```bash
eggsearch integrate list [--json]
eggsearch integrate <harness> [--transport stdio|http] [--scope user|project] [--apply] [--json] [--executable PATH]
```

`list` is the read-only special target and rejects `--apply`. It reports the
legacy fields `client`, `available`, `stdio`, `http`, and `apply_mode` plus
additive `aliases`, `scopes`, `readback`, and `strategies`. Adding an adapter
adds an `ADAPTERS` row, `AdapterKind` dispatch arms, path/entry/readback logic,
and fixtures; it does not add a clap variant.

`IntegrationReport` preserves `client`, `transport`, `available`, `applied`,
`verified`, `apply_mode`, `config_path`, `command`, `configuration`, and
`message`. Additive fields are `scope`, `strategy`, `harness_readback`,
`harness_readback_detail`, `warnings`, `manual_command`, `manual_snippet`, and
`backup_path`. `verified` remains server verification; readback is reported
independently. The seven original `apply_mode` values are unchanged.

## Scope and strategy resolution

`plan_with_env` validates the id, scope, and transport before any mutation.
`Scope::User` is the default; `Scope::Project` resolves against
`HostEnv::cwd()`. Unsupported scopes return the adapter's supported list and
never redirect. `Strategy` precedence is fixed by the adapter's declared order:

- `native-cli` when the binary is on `PATH` and any required capability is
  advertised;
- `json-atomic-backup` when the target is adapter-owned strict JSON;
- `print-only` otherwise.

Per-family selection:

| Adapters | Strategy selection |
|---|---|
| `codegg`, `cursor`, `minimax-code`, `droid`, `kimi-code`, `windsurf`, `grok`, `junie` | always `json-atomic-backup`; binary not required |
| `zed` | always `print-only` |
| `codex`, `claude`, `vscode`, `hermes` | always `native-cli`; binary required, no JSON fallback |
| `opencode` | native when binary is available; else `json-atomic-backup` for `.json` and `print-only` for `.jsonc` |
| `gemini`, `qwen`, `cline`, `kiro` | native when binary is available; else `json-atomic-backup` |
| `kilo` | project scope `print-only`; user native when binary is available; else strict JSON for `.json`; `.jsonc` `print-only` |
| `amp` | user native when binary is available; otherwise (and always for project) `json-atomic-backup` |
| `copilot` | project scope `print-only`; user native when binary is available; else `json-atomic-backup` |
| `openclaw` | native add/set when help probing finds a capability; else `json-atomic-backup` for `.json`; else `print-only` |
| `roo-code` | project `json-atomic-backup`; user `print-only` |
| `antigravity` | user native when binary is available; otherwise (and always for project) `json-atomic-backup` |
| `cline-vscode`, `goose`, `crush` | always `print-only` |

A selected strategy is never replaced after a failure: native failure never
falls through to strict JSON, `mcp set` failure never falls through to JSON, and
print-only `--apply` fails during preflight before file access. JSONC, TOML,
YAML, and Bash are never parsed or rewritten. Strict JSON apply does not require
the harness binary; native apply fails when the binary is absent. After a
successful native apply, `execute.rs` re-resolves `paths::resolve_target` for
the selected adapter and scope and refreshes `RenderSpec` and
`IntegrationReport::config_path`, so readback and failure messages follow the
file the native CLI actually created; OpenCode and Kilo JSONC targets therefore
report `unavailable` instead of a stale missing-file mismatch.

## Path resolution and environment overrides

`HostEnv` captures only `HOME`, `USERPROFILE`, `XDG_CONFIG_HOME`, `APPDATA`,
`PATH`, `PATHEXT`, `KILO_CONFIG_DIR`, `CLINE_DIR`, `CLINE_DATA_DIR`,
`CLINE_MCP_SETTINGS_PATH`, `MINIMAX_DATA_DIR`, `OPENCLAW_CONFIG_PATH`,
`OPENCLAW_STATE_DIR`, `OPENCLAW_PROFILE`, `OPENCLAW_HOME`, `KIMI_CODE_HOME`,
`JUNIE_HOME`, and the current directory, plus the host platform. No secret
values are read or printed. Config-file apply ignores `PATH` availability;
`PATH` is used for `available` and for native strategy/readback selection.
Project scope resolves from the current working directory.

`codegg`, `zed`, and `opencode` use `baseline_config_root()`: macOS
`~/Library/Application Support`, Windows `%APPDATA%`, and other Unix
`$XDG_CONFIG_HOME`/`~/.config`. New adapters use `config_root()`: the same
Windows and Unix rules, including `~/.config` on macOS. Amp remains literal
`~/.config/amp/settings.json`.`

| Adapter | User target | Project target | Overrides and selection notes |
|---|---|---|---|
| `codegg` | `<config root>/codegg/config.json` | unsupported | — |
| `zed` | `<config root>/Zed/settings.json` | unsupported | print-only |
| `cursor`, `grok` | `~/.cursor/mcp.json` | `<cwd>/.cursor/mcp.json` | shared file |
| `opencode` | `<config root>/opencode/opencode.jsonc` if present, else `opencode.json` | unsupported | JSONC print-only without CLI |
| `gemini` | `~/.gemini/settings.json` | `<cwd>/.gemini/settings.json` | — |
| `qwen` | `~/.qwen/settings.json` | `<cwd>/.qwen/settings.json` | — |
| `kilo` | `KILO_CONFIG_DIR` or `<config root>/kilo`; first existing of `kilo.jsonc`, `kilo.json`, `opencode.jsonc`, `opencode.json`, else `kilo.json` | `<cwd>/kilo.json` (print-only) | JSONC never edited directly |
| `cline` | `CLINE_MCP_SETTINGS_PATH`, else `CLINE_DATA_DIR/settings/cline_mcp_settings.json`, else `CLINE_DIR/data/settings/cline_mcp_settings.json`, else `~/.cline/data/settings/cline_mcp_settings.json` | unsupported | precedence in that order |
| `amp` | `~/.config/amp/settings.json` | `<cwd>/.amp/settings.json` | literal `"amp.mcpServers"` root key |
| `copilot` | `~/.copilot/mcp-config.json` | warning names `<cwd>/.mcp.json` and `<cwd>/.github/mcp.json`; print-only | reported path is `.mcp.json` |
| `minimax-code` | `MINIMAX_DATA_DIR/mcp.json` or `~/.minimax/mcp.json` | unsupported | preserves existing `env` |
| `openclaw` | `OPENCLAW_CONFIG_PATH`, else `OPENCLAW_STATE_DIR/openclaw.json`, else `OPENCLAW_HOME`/home with `.openclaw` or `.openclaw-<profile>` | unsupported | default `~/.openclaw/openclaw.json` |
| `droid` | `~/.factory/mcp.json` | `<cwd>/.factory/mcp.json` | manual native command only |
| `antigravity` | `~/.gemini/config/mcp_config.json` | `<cwd>/.agents/mcp_config.json` | — |
| `kiro` | `~/.kiro/settings/mcp.json` | `<cwd>/.kiro/settings/mcp.json` | native scope maps user→global, project→workspace |
| `kimi-code` | `KIMI_CODE_HOME/mcp.json` or `~/.kimi-code/mcp.json` | `<cwd>/.kimi-code/mcp.json` | — |
| `windsurf` | new `<app data>/devin/mcp_config.json` or legacy `~/.codeium/windsurf/mcp_config.json` | unsupported | legacy only when new absent and legacy exists; warns when both exist; never writes both |
| `roo-code` | virtual `VS Code extension storage: mcp_settings.json (exact path varies by VS Code product)` | `<cwd>/.roo/mcp.json` | user print-only |
| `cline-vscode` | virtual `.../User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json` | unsupported | print-only |
| `junie` | `JUNIE_HOME/mcp/mcp.json` or `~/.junie/mcp/mcp.json` | `<cwd>/.junie/mcp/mcp.json` | — |
| `goose` | `<config root>/goose/config.yaml` (Unix) or `<app data>/Block/goose/config/config.yaml` (Windows) | unsupported | YAML print-only |
| `crush` | virtual `crushrc` | unsupported | Bash builtin snippet, print-only |

Native-only adapters (`codex`, `claude`, `vscode`, `hermes`) have no
adapter-owned config path.

## JSON root shapes and atomic edits

`json_store.rs` defines the strict JSON root styles:

- `Codegg`: full root with `search.backend` and optional `mcp.eggsearch` remote.
- `McpServers`: `mcpServers.eggsearch` for Cursor, Grok, Gemini, Qwen, Cline,
  Copilot, Droid, Antigravity, Kiro, Kimi Code, Windsurf, Roo project, Cline VS
  Code preview, and Junie.
- `McpServersPreserveEnv`: MiniMax Code `mcpServers.eggsearch` with existing
  `env` preserved when the new entry has none.
- `OpenCodeV2`: `mcp.servers.eggsearch`; `OpenCodeV1`/`KiloV1`:
  `mcp.eggsearch`.
- `Amp`: `"amp.mcpServers".eggsearch`.
- `OpenClaw`: `mcp.servers.eggsearch`.

`write_json_root` rejects a `.jsonc` target outright. Otherwise
`update_json_file` reads the existing file (or starts from `{}`), parses strict
JSON, rejects a non-object root or malformed document before any backup or
write, and compares the updated tree to the original. An unchanged tree returns
without a backup. On change with an existing file it creates the backup
exclusively (`OpenOptions::create_new`) at
`<path>.bak.<YYYYMMDDTHHMMSSZ>`, trying `.1`, `.2`, and so on when a name
already exists, copies the original bytes and permissions, removes a partial
file on failure, and reports the actual path on stderr and in `backup_path`;
new files create parent directories with no backup. Tests inject a fixed stamp
through the mock-only `EGGSEARCH_TEST_BACKUP_STAMP` seam rather than sleeping.
The new
document is pretty-printed with a trailing newline into a same-directory
`NamedTempFile`, fsynced, given the original permission bits, and atomically
persisted. Only the `eggsearch` entry is merged; unrelated keys and servers are
preserved. Readback compares the expected root as a subset of the actual strict
JSON (`matches_expected`) and reports `confirmed`, `mismatch` with a sanitized
summary, `Invalid` as mismatch, or `Missing` (mismatch after JSON apply and for
OpenCode after either strategy when the resolved target is absent; unavailable
after generic native apply or when a native CLI-created target resolves to
JSONC).

## Bounded process execution and argv

All native commands and probes run through `bounded.rs` and the shared
`crate::process` bounded runner with argv arrays and no shell. Limits:
30-second timeout for native apply (`NATIVE_TIMEOUT`), 5-second timeout for help
probes and readbacks (`PROBE_TIMEOUT`/`READBACK_TIMEOUT`), 64 KiB stdout/stderr
caps for native apply, 16 KiB caps for probes/readback, and process-group kill
on timeout or cap breach. `run_process_with_input` bounds stdin to 1024 bytes
and is used for Hermes prompt acknowledgements (`y\ny\n`, no PTY). Failures and
excerpts pass through `strip_control_chars`/`bound_text` (512-character cap), so
control sequences never reach display. `shell_join` is display-only for human
output and recovery commands.

Before spawning, `paths::resolve_command` searches `PATH` and applies platform
rules: the executable bit on Unix; on Windows, the captured `PATHEXT` extensions
in order (default `.COM;.EXE;.BAT;.CMD`), explicit extensions, and
case-insensitive file matching. Native apply, capability probes, and readback
spawn the resolved executable path; report `command`, manual recovery, and
fixture-pinned argv keep the documented command token (`code` or
`code-insiders`), with `RenderSpec.native_program` carrying the resolved
spawn path. `first_available_command` selects the adapter's first binary in
declared order.

Native argv is fixture-pinned for every native adapter, including:

- Codex: `codex mcp add eggsearch -- <exe> mcp stdio` or `--url <url>`; remove:
  `codex mcp remove eggsearch`.
- Claude: `claude mcp add --scope user eggsearch -- <exe> mcp stdio`; HTTP adds
  `--transport http <url>`; remove: `claude mcp remove --scope user eggsearch`.
- VS Code: selected `code` or `code-insiders` (`code` preferred when both
  exist) with `--add-mcp '<json>'` carrying `name`, `type`, and command/URL
  fields.
- OpenCode: `opencode mcp add eggsearch -- <exe> mcp stdio` or `--url <url>`.
- Gemini: `gemini mcp add -s user|project eggsearch <exe> mcp stdio` or
  `--transport http eggsearch <url>`.
- Qwen: `qwen mcp add --scope user|project eggsearch <exe> mcp stdio` or
  `--transport http eggsearch <url>`.
- Kilo: `kilo mcp add eggsearch -- <exe> mcp stdio` or `--url <url>`.
- Cline: `cline mcp add eggsearch --yes -- <exe> mcp stdio` or
  `cline mcp add eggsearch <url> --transport http --yes`.
- Amp: `amp mcp add eggsearch -- <exe> mcp stdio` or positional URL.
- Copilot: `copilot mcp add eggsearch -- <exe> mcp stdio` or
  `copilot mcp add --transport http eggsearch <url>`.
- OpenClaw: add form uses `--command`/`--arg` or `--url` and always includes
  `--no-probe`; set form is `openclaw mcp set eggsearch <json>`; capability
  probes run `mcp add --help`, `mcp set --help`, `mcp --help` in order and
  select add only when `--no-probe` and add are advertised, or set when
  advertised. `mcp set` payload is the `McpServers`-equivalent entry
  `{"command": ..., "args": ...}` or remote shape.
- Hermes: `hermes mcp add [--yes] eggsearch --command <exe> --args mcp stdio`
  or `--url <url>`; `--yes` is included only when bounded help advertises it.
  Without `--yes`, apply sends `y\ny\n` via bounded stdin and fails closed to
  the exact manual command on EOF/cancel/nonzero/timeout.
- Antigravity: `agy mcp add -t stdio eggsearch -- <exe> mcp stdio` or
  `agy mcp add -t http eggsearch <url>`.
- Kiro: `kiro-cli mcp add --name eggsearch --scope global|workspace --command <exe> --args mcp --args stdio`
  or `--url <url>`.
- Droid: never invoked by apply; the rendered `manual_command` is
  `droid mcp add eggsearch "<exe> mcp stdio" --type stdio` (or URL/`--type http`)
  for manual reference only because its single-string command form is unsafe to
  build from untrusted paths.

Codex and Claude apply first probe `<cli> mcp get eggsearch`; if it succeeds,
they run the matching remove argv before add so re-apply is idempotent. OpenClaw
and Hermes invoke their selected native argv directly.

## Harness readback

`readback::run` executes stage two after server verification succeeds:

| Adapters | Readback behavior |
|---|---|
| `zed`, `vscode`, `cline-vscode`, `goose`, `crush` | `unavailable` with an explicit manual-review detail |
| `codex` | if `codex` is on `PATH`, bounded `codex mcp get eggsearch --json`; parses strict JSON and confirms only a structurally identified `eggsearch` entry; malformed JSON or valid JSON without the entry is `mismatch`; command failure or absent binary is `unavailable` |
| `claude` | bounded `claude mcp get eggsearch`; confirms only trimmed stdout equal to the documented `eggsearch configured` shape; any other success output is `mismatch`; command failure or absent binary is `unavailable` |
| `opencode` | after native or strict JSON apply, re-resolves the target, detects the file's current v1/v2 shape, and compares the expected root for that shape; JSONC, missing path, or no strict target is `unavailable`; missing/wrong/malformed file is `mismatch` |
| `hermes` | bounded `hermes mcp list --json` when available; valid JSON containing an `eggsearch` entry confirms, valid JSON without it mismatches, invalid JSON mismatches, command failure/absence is `unavailable` |
| `openclaw` | native strategy uses `openclaw mcp show eggsearch --json` then `openclaw mcp list --json` and compares the entry; a successful show/list response with a missing or wrong entry is immediately `mismatch`. If native probes fail or return invalid JSON, it falls back to strict JSON comparison and carries only the sanitized native failure or parse detail (as detail when strict JSON is unavailable, or as a warning when strict JSON confirms); parsed native JSON is never included; strict JSON strategy uses `strict_readback` |
| `grok` | first runs strict JSON compare on shared `.cursor/mcp.json`; only if confirmed and `grok` is on `PATH`, runs bounded `grok mcp list --json`. Missing/wrong entry is `mismatch`; a source containing `.grok/config.toml` or absent source warns about shadowing; malformed/failed output warns and marks shadowing unverified. If `grok` is absent, strict JSON confirmation stays `confirmed` with an unverified-shadowing warning. Existing `~/.grok/config.toml` or `<cwd>/.grok/config.toml` also emits a warning. |
| All other JSON/native-capable adapters | `strict_readback` against the expected root; JSONC target, missing style/entry, or absent readback path is `unavailable`; missing file after JSON apply or invalid/comparing mismatch is `mismatch` |

Readback details are sanitized excerpts bounded to 512 characters. A
`ReadbackState::Mismatch` causes the command to emit the report (when `--json`)
and exit nonzero with a message naming the adapter, config path, backup path or
`backup: none`, and the sanitized detail. `confirmed` never claims that a running
harness session loaded or exercised eggsearch.

## Transports and server verification

Stdio is the client-owned lifecycle: the client spawns `<executable> mcp stdio`
per session. HTTP is the explicit loopback remote started by
`eggsearch mcp serve` or a registered startup manager, with
`HTTP_ENDPOINT = http://127.0.0.1:11320/mcp`. No other host, port, or path is
rendered.

Every successful `--apply` ends with server verification; failure fails the
command after registration and names the mutation path plus backup where
available (`server verification failed after mutating ... configuration`). Stdio
verification spawns `<executable> mcp stdio` through
`rmcp::transport::TokioChildProcess`, runs MCP `initialize` and `tools/list`,
and cancels the child. `check_tools` requires `web_search` and `fetch`; missing
recommended tools (`repo_search`, `repo_map`, `security_search`,
`research_search`, `build_evidence_bundle`, `provider_status`) print a warning.
The success message is `registered and verified minimum MCP tool set`, with a
readback qualifier appended for `unavailable` or `mismatch`.

HTTP verification does not use rmcp's Streamable HTTP client transport.
`http_verification.rs` is a hand-rolled client built on `eggfetch-core`:

1. `GET /healthz` with a 5-second bounded client (redirects disabled, 64 KiB
   body cap), requiring `service: eggsearch` and `status: ready`.
2. `POST initialize` with protocol version `2025-06-18`, requiring the echoed
   version and capturing `Mcp-Session-Id` (bounded to 256 bytes).
3. `POST notifications/initialized` then `POST tools/list` with the session
   header.
4. `DELETE` with `Mcp-Session-Id` and `MCP-Protocol-Version` to close the
   session.

Responses accept `application/json` or `text/event-stream` (first `data:` event);
every body is read through a streaming byte cap. Missing required tools are a
hard error.

## Executable resolution

`resolve_executable` takes `--executable PATH` when given (empty values
rejected) or `std::env::current_exe()`. Both are checked for an adjacent `target`
plus `debug` or `deps` component pair; an explicit ephemeral override is
rejected, and an ephemeral current executable renders as the bare `eggsearch`
name and aborts stdio `--apply` without `--executable` with
`install eggsearch or pass --executable /path/to/eggsearch before using --apply`.
An explicit `--executable` under `target/debug` or `target/deps` is
rejected for every transport. HTTP registers a URL rather than a binary and is
exempt only from the stdio apply's current-executable ephemeral abort. Never
register `target/debug` binaries.

Availability probes check `PATH` for an executable file (executable bit on
Unix; `PATHEXT` order and case-insensitive lookup on Windows) matching the
adapter's `binaries` list: `codegg`; `zed`; `codex`;
`claude`; `cursor`/`cursor-agent`; `code`/`code-insiders`; `opencode`;
`gemini`; `qwen`; `kilo`; `cline`; `amp`; `copilot`; `mcode`; `openclaw`;
`hermes`; `droid`; `agy`; `kiro-cli`; `kimi`; `windsurf`/`devin`; `grok`;
`junie`; `goose`; `crush`. Adapters with no binary declaration (`roo-code`,
`cline-vscode`) always report `available: false` while strict JSON/print-only
behavior still works.

## Failure and recovery semantics

Preflight failures (unknown id, unsupported scope/transport, print-only apply,
missing native binary, ephemeral executable) exit nonzero before any write or
native command. Strict JSON parse/non-object failure leaves the file
byte-identical with no backup. A native command failure returns nonzero with
sanitized output and the exact manual recovery command; Codex/Claude remove/add
failures name the failed step and manual recovery command. Hermes prompt
rejection/failure reports the exact manual command. Server verification failure
after mutation names the mutation path and backup. Readback mismatch returns
nonzero with path, backup, and sanitized expected/actual detail; readback
unavailable succeeds only after server verification and states the limitation.

## Static guards and tests

Five `tests/static_guards.rs` guards enforce the integration boundary:

- `integrations_dependency_surface_has_no_new_parsers`: rejects new
  JSONC/YAML/TOML parser or Node dependencies in `Cargo.toml`/`Cargo.lock` and
  parser API usage in `src/integrations/`.
- `integration_processes_route_through_bounded_helper`: only `bounded.rs`
  constructs `std::process::Command`; `execute.rs` has the single Tokio command
  construction for rmcp stdio verification; all other integration modules use
  bounded helpers and shared readback/probe wrappers; no shell spawns.
- `integration_writes_stay_strict_json_only`: `json_store.rs` is the only
  integration writer (NamedTempFile/persist) and rejects `.jsonc`, parses strict
  JSON, fsyncs, and contains no YAML/TOML handling; no other integration module
  writes files.
- `integration_contract_feature_gate_and_preview_probe_docs_match`: reads
  `#![cfg(feature = "mock")]` from `tests/integrations_contract.rs`, requires
  `mock` in the inventory, dev skill, and architecture rows, and rejects the
  removed absolute preview-probe claims while the bounded probes remain in code.
- `integration_user_docs_truth_and_discoverability_match`: derives the
  `integrate list` text header from `src/commands/integrate.rs` and the
  `IntegrationSummary` field set from `src/integrations/plan.rs`, derives the
  canonical adapter ids and apply modes from `src/integrations/registry.rs`, pins
  a README Quickstart setup command for every adapter with print-only and
  `--apply` semantics, rejects the removed README harness matrix, pins the
  mirrored Python README Quickstart, checks the integrations-matrix scope/readback
  qualifiers and registry binary declarations, requires the HTTP recipe and cross-links, keeps Hermes upstream
  provenance only in the roadmap, and rejects removed history phrases and
  duplicated installer failure semantics.

`tests/integrations_contract.rs` (`mock`-gated, 24 tests, deterministic
fake CLIs and temp roots) exercises the full adapter matrix, scopes, transports,
aliases, path overrides, HTTP schemas, native argv, preview capability probes,
explicit ephemeral HTTP override rejection, strict JSON
atomicity/backup/permissions/idempotence/malformed preservation/`env`
preservation, same-stamp repeated-apply backup uniqueness, OpenCode v1/v2/JSONC
shape-aware native readback, a native OpenCode apply that creates
`opencode.jsonc` and reports `unavailable` at the actual path, Grok shared
config and shadowing readback,
OpenClaw capability drift, `--no-probe`, and sanitized fallback detail, Hermes
bounded stdin and `--yes` detection, Codex structured JSON and Claude
documented-shape negative readback cases, native failure no-fallthrough,
readback states and mismatch failures, VS Code `code-insiders` invocation and
`code` preference, server verification failure reporting, and executable/CLI
safety. `src/integrations/bounded.rs` unit tests cover stdin bounds/delivery,
timeout termination, output cap breach, sanitized failures, and `shell_join`
quoting; `src/integrations/paths.rs` unit tests cover host-independent
baseline/new-adapter config roots, Windows `PATHEXT`/explicit-extension
resolution and first-binary selection, and the Unix executable-bit rule;
`src/integrations/json_store.rs` unit tests cover fixed-stamp collision-safe
backups, permissions, and no-backup new/unchanged/malformed cases;
`src/integrations/common.rs` unit tests retain registry uniqueness, preview
rendering, ephemeral path rejection, native argv including selected-binary VS
Code construction, CodeGG shapes, and strict JSON update behavior.

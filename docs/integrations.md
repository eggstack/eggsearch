# MCP client integrations

`eggsearch integrate` configures MCP-capable agents and IDEs from one adapter
registry. It defaults to stdio, so the client owns the eggsearch process and no
persistent service is required. Twenty-seven harness adapters ship with this
release; the full matrix is below.

## Commands

```bash
eggsearch integrate list
eggsearch integrate list --json
eggsearch integrate <harness> [--transport stdio|http] [--scope user|project] [--apply] [--json] [--executable PATH]
```

`eggsearch integrate list` is a read-only inventory: it reports each adapter's
`client`, `available`, `stdio`/`http` support, static `apply_mode`, `aliases`,
`scopes`, `readback` class, and `strategies`. It never writes files or runs
native commands, and `integrate list --apply` is rejected.

`eggsearch integrate list` prints a tab-separated row for every adapter. This
abbreviated example assumes `codegg` is on `PATH`; `available` depends on the
host, and the selected scope and strategy for a preview or apply depend on the
host and configured files:

```text
client	available	stdio	http	apply-mode	scopes	aliases	readback	strategies
codegg	true	true	true	json-atomic-backup	user	-	strict-json	json-atomic-backup
```

With `--json`, the output is an array of objects with the same
`IntegrationSummary` fields:

```json
[
  {
    "client": "codegg",
    "available": true,
    "stdio": true,
    "http": true,
    "apply_mode": "json-atomic-backup",
    "aliases": [],
    "scopes": ["user"],
    "readback": "strict-json",
    "strategies": ["json-atomic-backup"]
  }
]
```

The first positional target is an adapter id or alias, or the special target
`list`. Unknown ids and unsupported scopes fail closed and print valid choices.
Transport defaults to `stdio` and scope defaults to `user`. Preview without
`--apply` writes no files and opens no network connection. OpenClaw and Hermes
capability detection may run bounded `--help` probes when the harness binary is
on `PATH`; `integrate list` never invokes native commands, and `--apply` is
required for registration or mutation.

## One-command installer integration

Both release installers accept an integration target and invoke the installed
destination binary by absolute path after installation:

```bash
curl -fsSL https://github.com/eggstack/eggsearch/releases/latest/download/install.sh | bash -s -- --integrate claude
```

```powershell
$installer = irm https://github.com/eggstack/eggsearch/releases/latest/download/install.ps1
& ([scriptblock]::Create($installer)) -Integrate claude
```

`--integrate`/`-Integrate` requires a release whose installer includes the
adapter registry; an older pinned version cannot use the flag.

The installer runs `<destination> integrate <harness> --apply` without relying
on `PATH`. Without the flag it performs no integration. When `--service` or
`-Service` is combined with integration, startup registration runs first; a
startup failure prevents integration. An integration failure exits nonzero,
leaves the verified binary installed, and prints the rerunnable absolute-path
command. An empty or leading-dash `--integrate`/`-Integrate` value is rejected
before any download or install.

## Scope, strategy, and readback

### Scope

`--scope` selects `user` (default) or `project`. A project target resolves
against the current directory. Unsupported scopes error with the adapter's
supported list; no adapter silently maps `project` to `user` or the reverse.
`integrate list` reports each adapter's supported scopes.

### Strategy precedence

For one harness, scope, and transport the adapter selects the first applicable
strategy from its declared order:

1. `native-cli`: the harness binary is on `PATH` and the required noninteractive
   capability is available. Native commands run with argv arrays, no shell, a
   30-second timeout, 64 KiB stdout/stderr caps, and process-group termination.
2. `json-atomic-backup`: the target is documented strict JSON owned by the
   adapter. Apply parses the whole file, changes only the `eggsearch` entry,
   preserves unrelated keys, backs up an existing file as
   `<path>.bak.<YYYYMMDDTHHMMSSZ>`, preserves permissions, writes through a
   same-directory temporary file with `fsync`, and atomically renames. Backup
   creation is exclusive: when a backup name already exists, apply uses the next
   free suffix (`.1`, `.2`, and so on) and never overwrites an earlier backup.
   Malformed or non-object roots fail before any backup or write and stay
   byte-identical. An unchanged tree is a no-op with no backup.
3. `print-only`: the adapter renders the path and configuration or manual
   snippet for the operator. `--apply` fails before mutation.

`--apply` on a strict JSON adapter does not require the harness binary to be on
`PATH`; `available` still reports binary detection. Native-CLI adapters require
the binary and fail when it is absent. A selected strategy that fails never
falls through to another mutator. JSONC, TOML, YAML, and Bash files are never
parsed and rewritten directly: those targets rely on a native command or
`print-only`. Only the `eggsearch` entry is changed.

### Availability

`available` in `integrate list` reports whether a declared harness binary is on
`PATH`; it does not report whether preview or apply can work. MiniMax Code
(`minimax-code`, alias `mcode`) declares `binaries: ["mcode"]`, so it probes
`mcode`; `available` can be `false` while strict JSON apply still works. Roo
Code (`roo-code`, alias `roo`) declares `binaries: []` and always reports
`available: false`; its project strict JSON apply and user print-only preview
still work. The Cline VS Code extension (`cline-vscode`) declares
`binaries: []` and always reports `available: false`; its print-only preview
still works. Strict JSON apply does not require a binary, and print-only
surfaces still preview without one.

### HTTP transport

Start the persistent loopback server first:

```bash
eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp
```

Then register a client against it:

```bash
eggsearch integrate <harness> --transport http --apply
```

`mcp serve` starts the server and does not register clients. The defaults are
`127.0.0.1:11320` and `/mcp`; `--bind` accepts loopback addresses only, and
the endpoint is `http://127.0.0.1:11320/mcp`. Install managed startup with
`eggsearch startup install`; see [Managed service](service.md).

### Readback and verification

Every successful `--apply` performs two separate stages:

1. Server verification keeps its existing meaning: MCP `initialize` and
   `tools/list` for stdio, or the bounded loopback HTTP verification for HTTP.
   The legacy `verified` field reports this stage only.
2. Harness readback checks the harness configuration view: a strict JSON
   comparison against the expected root, a bounded documented native read
   command, or an honest `unavailable` outcome when no readback is documented.
   Readback states are `not_run` (preview), `confirmed`, `unavailable`, and
   `mismatch`. `confirmed` means the configuration view reports the eggsearch
   entry; it does not claim that a running session loaded or exercised the
   server.

Preview reports `harness_readback: "not_run"`. Readback `unavailable` still
succeeds when server verification passes and states the limitation in
`message`, `harness_readback_detail`, and text output. A `mismatch` exits
nonzero, names the config path and backup (when one exists), and emits the JSON
report first when `--json` is requested. Native readback failures, timeouts, and
malformed output never claim `confirmed`. Codex parses
`codex mcp get eggsearch --json` and confirms only a structurally identified
eggsearch entry (malformed JSON or valid JSON without the entry is `mismatch`,
and command failure is `unavailable`). Claude confirms only the documented
`eggsearch configured` output shape; other success output is `mismatch` and
command failure is `unavailable`. OpenCode re-resolves the target after a native
apply, detects the file shape (v1 `mcp.<name>` or v2 `mcp.servers.<name>`), and
compares the expected root for that shape. A CLI-created or existing JSONC
target is `unavailable`; a missing, wrong, or malformed target file is
`mismatch` and exits nonzero.

### Report fields

JSON reports include `client`, `transport`, `available`, `applied`, `verified`,
`apply_mode`, `config_path`, `command`, `configuration`, `message`, `scope`,
`strategy`, `harness_readback`, `harness_readback_detail`, `warnings`,
`manual_command`, `manual_snippet`, and `backup_path`. `apply_mode` is the
adapter's static registration mode, while `strategy` names the selected
per-invocation strategy (`native-cli`, `json-atomic-backup`, or `print-only`).
Text output includes scope, strategy, readback, manual command or snippet,
backup, and warnings.

## Harness matrix

"Home" is `$HOME` (or `%USERPROFILE%` on Windows). "Config root" is
`$XDG_CONFIG_HOME` or `~/.config` on Unix for new adapters and
`%APPDATA%` (or `%USERPROFILE%\AppData\Roaming`) on Windows. The existing
`codegg`, `zed`, and `opencode` targets keep the baseline macOS root
`~/Library/Application Support`; Windows and Linux resolve as above. "App data"
follows the same Windows `%APPDATA%` rule and the config root on Unix. On
Windows, command lookup honors the captured `PATHEXT` order (falling back to
`.COM;.EXE;.BAT;.CMD`) and explicit extensions, and native spawns use the
resolved executable path while reports and manual commands keep the documented
command token.

| Harness (id / aliases) | Scopes | Strategy / apply | Readback | Paths and notes |
|---|---|---|---|---|
| CodeGG (`codegg`) | user | strict JSON atomic backup | strict JSON | <config root>/codegg/config.json (macOS: ~/Library/Application Support/codegg/config.json); stdio writes search.backend only, HTTP adds mcp.eggsearch remote entry |
| Zed (`zed`) | user | print-only | unavailable | <config root>/Zed/settings.json (macOS: ~/Library/Application Support/Zed/settings.json); JSONC-capable settings, never edited |
| Codex (`codex`) | user | native CLI | native CLI with JSON parsing | codex mcp get --json / add / remove; malformed or unrelated JSON mismatches; no direct file edit |
| Claude Code (`claude`) | user | native CLI | native CLI with documented shape | claude mcp add --scope user / mcp get / mcp remove --scope user; only the documented output shape confirms |
| Cursor (`cursor`) | user, project | strict JSON atomic backup | strict JSON | ~/.cursor/mcp.json or <cwd>/.cursor/mcp.json; stdio gains type:"stdio" |
| VS Code (`vscode`) | user | native CLI | unavailable | code or code-insiders --add-mcp (first available in that order); project unsupported |
| OpenCode (`opencode`) | user | native CLI, or strict JSON fallback when target is .json, else print-only for JSONC | strict JSON; missing/wrong/malformed file mismatch; unavailable for JSONC | <config root>/opencode/opencode.jsonc (macOS: ~/Library/Application Support/opencode/opencode.jsonc) if present, else opencode.json; re-resolves the target after native apply, detects v1 mcp.<name> vs v2 mcp.servers.<name>, and readback compares the shape present |
| Gemini CLI (`gemini`) | user, project | native CLI or strict JSON | strict JSON | ~/.gemini/settings.json or <cwd>/.gemini/settings.json; mcpServers; native always passes -s user or -s project |
| Qwen Code (`qwen`) | user, project | native CLI or strict JSON | strict JSON | ~/.qwen/settings.json or <cwd>/.qwen/settings.json; mcpServers; native --scope flag; HTTP fallback uses httpUrl |
| Kilo Code (`kilo`) | user, project (project print-only) | native CLI, strict JSON fallback for strict .json, else print-only | strict JSON when the target is strict JSON, else unavailable | KILO_CONFIG_DIR or <config root>/kilo; candidates kilo.jsonc, kilo.json, opencode.jsonc, opencode.json, default kilo.json |
| Cline CLI (`cline`) | user | native CLI or strict JSON | strict JSON | CLINE_MCP_SETTINGS_PATH, CLINE_DATA_DIR, CLINE_DIR, or ~/.cline/data/settings/cline_mcp_settings.json; native always passes --yes |
| Amp (`amp`) | user, project | user native CLI or strict JSON; project strict JSON | strict JSON | ~/.config/amp/settings.json or <cwd>/.amp/settings.json; literal key "amp.mcpServers" |
| GitHub Copilot CLI (`copilot`) | user, project (project print-only) | user native CLI or strict JSON; project print-only | strict JSON for user | ~/.copilot/mcp-config.json; project warns that both .mcp.json and .github/mcp.json are documented |
| MiniMax Code (`minimax-code`, alias `mcode`) | user | strict JSON atomic backup | strict JSON | MINIMAX_DATA_DIR/mcp.json or ~/.minimax/mcp.json; stdio type:"stdio", enabled:true; HTTP type:"streamable-http", enabled:true; preserves existing env; availability checks `mcode`; JSON apply does not require it |
| OpenClaw (`openclaw`) | user | native add with --no-probe, else native set, else strict JSON for .json, else print-only | strict JSON + native CLI | OPENCLAW_CONFIG_PATH, OPENCLAW_STATE_DIR, OPENCLAW_HOME/OPENCLAW_PROFILE; default ~/.openclaw/openclaw.json; mcp.servers.<name> |
| Hermes Agent (`hermes`) | user | native CLI only | native CLI | hermes mcp add; bounded stdin prompts when --yes is absent, never edits YAML |
| Factory Droid (`droid`) | user, project | strict JSON atomic backup (native command is manual reference only) | strict JSON | ~/.factory/mcp.json or <cwd>/.factory/mcp.json; mcpServers |
| Antigravity (`antigravity`, alias `agy`) | user, project | user native CLI or strict JSON; project strict JSON | strict JSON | ~/.gemini/config/mcp_config.json or <cwd>/.agents/mcp_config.json; HTTP serverUrl |
| Kiro CLI (`kiro`) | user, project | native CLI or strict JSON | strict JSON | ~/.kiro/settings/mcp.json or <cwd>/.kiro/settings/mcp.json; native scope global/workspace |
| Kimi Code (`kimi-code`, alias `kimi`) | user, project | strict JSON atomic backup | strict JSON | KIMI_CODE_HOME/mcp.json or ~/.kimi-code/mcp.json; project <cwd>/.kimi-code/mcp.json |
| Windsurf / Devin Cascade (`windsurf`, alias `devin`) | user | strict JSON atomic backup | strict JSON | <app data>/devin/mcp_config.json, or legacy ~/.codeium/windsurf/mcp_config.json when only legacy exists; HTTP serverUrl |
| Grok Build (`grok`) | user, project | strict JSON atomic backup on shared .cursor/mcp.json | strict JSON + native CLI | ~/.cursor/mcp.json or <cwd>/.cursor/mcp.json; reports ~/.grok/config.toml or <cwd>/.grok/config.toml shadowing |
| Roo Code (`roo-code`, alias `roo`) | user (print-only), project | project strict JSON; user print-only | strict JSON for project | <cwd>/.roo/mcp.json; global lives in VS Code extension storage mcp_settings.json and is never guessed or written; no binary is declared and `available` is false |
| Cline VS Code extension (`cline-vscode`) | user | print-only | unavailable | VS Code global storage .../User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json; distinct from cline CLI; no binary is declared and `available` is false |
| JetBrains Junie (`junie`) | user, project | strict JSON atomic backup | strict JSON | JUNIE_HOME/mcp/mcp.json or ~/.junie/mcp/mcp.json; project <cwd>/.junie/mcp/mcp.json |
| Block Goose (`goose`) | user | print-only | unavailable | <config root>/goose/config.yaml on Unix; %APPDATA%\Block\goose\config\config.yaml on Windows; YAML never edited |
| Charm Crush (`crush`) | user | print-only | unavailable | crushrc Bash-style builtin; snippet only, never edited |

## Core harnesses

- **CodeGG.** `codegg` keeps its existing command form, user-only scope,
  `search.backend` merge, and HTTP `mcp.eggsearch` remote entry.
- **Zed.** `zed` remains print-only because its settings may contain comments;
  preview renders the `context_servers` entry JSON.
- **Codex and Claude Code.** Native argv boundaries stay the same. Re-apply
  checks `mcp get eggsearch` and removes an existing entry before adding; no
  fallback to file editing exists. Codex readback parses
  `codex mcp get eggsearch --json` and confirms only a structurally identified
  eggsearch entry (malformed JSON or valid JSON without the entry is `mismatch`);
  Claude readback confirms only the documented `eggsearch configured` output
  shape and treats other success output as `mismatch`. Command failure or an
  absent binary is `unavailable` for either adapter.
- **VS Code.** `vscode` uses `--add-mcp` with `code`, or `code-insiders` when
  that is the first available binary; `code` is preferred when both exist.
  Project scope is unsupported and readback is `unavailable`.
- **Cursor.** Stdio entries include `"type": "stdio"` in the shared
  `.cursor/mcp.json` contract read by both Cursor and Grok Build; HTTP remains
  `{"url": "..."}`. User path is `~/.cursor/mcp.json`; project scope targets
  `<cwd>/.cursor/mcp.json`. Apply has strict JSON backup/atomic semantics and
  strict JSON readback.
- **OpenCode.** When `opencode` is on `PATH`, native `opencode mcp add` is
  selected first and no JSON edit is attempted. Without the binary, an existing
  strict JSON file is updated with the detected shape: v1 `mcp.<name>` when the
  file has a `mcp` object without `servers`, otherwise v2
  `mcp.servers.<name>`. After a successful native apply, eggsearch re-resolves
  the target path and reports it as `config_path`; readback then detects the
  shape the file actually has and compares the expected root for that shape, so a
  CLI that writes v1 where v2 was planned still confirms when the entry matches.
  If the CLI creates `opencode.jsonc` where `opencode.json` was planned, readback
  follows the JSONC file and reports `unavailable`. A missing, wrong, or
  malformed target file after apply is a `mismatch` failure. An existing
  `opencode.jsonc` is print-only without the native CLI, so comments and
  trailing syntax are never destroyed; with the CLI its readback is
  `unavailable`.

## Additional CLI and JSON harnesses

- **Gemini CLI (`gemini`).** Native command:
  `gemini mcp add -s user|project eggsearch <exe> mcp stdio` (HTTP adds
  `--transport http eggsearch http://127.0.0.1:11320/mcp`). The native default
  scope is project, so eggsearch always passes `-s` explicitly. Strict JSON
  fallback lives at `~/.gemini/settings.json` or
  `<cwd>/.gemini/settings.json` under `mcpServers`; HTTP fallback uses
  `{"url": "...", "type": "http"}`. Readback compares strict JSON.
- **Qwen Code (`qwen`).** Native command:
  `qwen mcp add --scope user|project eggsearch <exe> mcp stdio` (HTTP adds
  `--transport http eggsearch <url>`). Strict JSON fallback lives at
  `~/.qwen/settings.json` or `<cwd>/.qwen/settings.json` under `mcpServers`;
  HTTP fallback uses `{"httpUrl": "..."}`. Qwen Code skips MCP configuration in
  untrusted folders; trust the folder in Qwen before relying on an entry there.
- **Kilo Code (`kilo`).** Global path resolution honors `KILO_CONFIG_DIR` or
  `<config root>/kilo`, selecting the first existing file among
  `kilo.jsonc`, `kilo.json`, `opencode.jsonc`, and `opencode.json`, defaulting
  to `kilo.json`. Native `kilo mcp add eggsearch -- <exe> mcp stdio` (HTTP
  `--url`) preserves JSONC comments through the native CLI. Without the native
  binary, a strict `.json` file is updated under `mcp.eggsearch`; a `.jsonc`
  target is print-only. Project scope is print-only with a warning because no
  project-scope Kilo path or native flag is verified.
- **Cline CLI (`cline`).** User-only path precedence:
  `CLINE_MCP_SETTINGS_PATH`, then
  `CLINE_DATA_DIR/settings/cline_mcp_settings.json`, then
  `CLINE_DIR/data/settings/cline_mcp_settings.json`, then
  `~/.cline/data/settings/cline_mcp_settings.json`. Native stdio
  `cline mcp add eggsearch --yes -- <exe> mcp stdio`; native HTTP
  `cline mcp add eggsearch <url> --transport http --yes`. Strict JSON fallback
  writes `mcpServers.eggsearch` (HTTP `{"type": "streamableHttp", "url": "..."}`).
  This adapter is separate from `cline-vscode` (the VS Code extension).
- **Amp (`amp`).** Paths are `~/.config/amp/settings.json` (user) and
  `<cwd>/.amp/settings.json` (project). The root key is the literal
  `"amp.mcpServers"` object; unrelated top-level keys and servers are preserved.
  User scope prefers native `amp mcp add eggsearch -- <exe> mcp stdio` (HTTP
  positional URL) when `amp` is on `PATH`, otherwise strict JSON; project scope
  always uses strict JSON.
- **GitHub Copilot CLI (`copilot`).** User target is
  `~/.copilot/mcp-config.json` with native `copilot mcp add eggsearch -- <exe> mcp stdio`
  or HTTP `copilot mcp add --transport http eggsearch <url>`, falling back to
  strict JSON `mcpServers` when the binary is absent. Project scope is
  print-only and warns that both `.mcp.json` and `.github/mcp.json` are
  documented; no single project target is guessed.

## More user-scope harnesses

- **MiniMax Code (`minimax-code`, alias `mcode`).** Strict JSON only at
  `MINIMAX_DATA_DIR/mcp.json` or `~/.minimax/mcp.json`; no native CLI add is
  used. Stdio entry: `{"type": "stdio", "command": "<exe>", "args": ["mcp", "stdio"], "enabled": true}`.
  HTTP entry: `{"type": "streamable-http", "url": "http://127.0.0.1:11320/mcp", "enabled": true}`.
  An existing `env` object on `mcpServers.eggsearch` is preserved when the new
  entry has no `env`. Malformed or non-object files stay byte-identical with no
  backup; readback compares strict JSON.
- **OpenClaw (`openclaw`).** Path precedence: `OPENCLAW_CONFIG_PATH`, then
  `OPENCLAW_STATE_DIR/openclaw.json`, then `OPENCLAW_HOME` (or home) with
  `OPENCLAW_PROFILE`: default `~/.openclaw/openclaw.json`, named profile
  `~/.openclaw-<profile>/openclaw.json`. Capability detection runs bounded help
  probes in order: `mcp add --help` (requires advertised `--no-probe`),
  `mcp set --help`, then `mcp --help`. Advertised add wins with
  `openclaw mcp add ... --no-probe` (the `--no-probe` flag is always passed so
  eggsearch never launches the server during registration); otherwise
  advertised set uses `openclaw mcp set eggsearch <json>`; otherwise a strict
  `.json` target falls back to atomic JSON under `mcp.servers` and a
  non-`.json` target is print-only. Native failures never fall through to set or
  JSON. Readback uses `openclaw mcp show eggsearch --json` then
  `openclaw mcp list --json` and compares the expected entry; a successful
  show/list response with a missing or wrong entry is an immediate `mismatch`.
  If native probes fail or return invalid JSON, readback falls back to strict
  JSON comparison and carries only the sanitized native failure or parse detail
  (as detail when strict JSON is unavailable, or as a warning when strict JSON
  confirms); parsed native JSON is never included. Malformed strict JSON stays
  untouched.
- **Hermes Agent (`hermes`).** Native-only, never edits YAML. The bounded
  `hermes mcp add --help` probe decides whether `--yes` is advertised. Native
  stdio argv is `hermes mcp add [--yes] eggsearch --command <exe> --args mcp stdio`;
  HTTP uses `--url http://127.0.0.1:11320/mcp`. Without `--yes`, apply sends at
  most 1024 bytes of bounded stdin acknowledgements (`y\ny\n`), with a
  30-second process-group timeout and no PTY; EOF, cancel, timeout, or nonzero
  exit fails closed with the exact manual command. Detection is capability-based
  rather than assumed. Readback uses `hermes mcp list --json` when available,
  otherwise `unavailable`.

## Project and shared-config harnesses

- **Factory Droid (`droid`).** User path `~/.factory/mcp.json` and project path
  `<cwd>/.factory/mcp.json`, both strict JSON `mcpServers`. Droid's native add
  takes one command string rather than argv, so eggsearch never invokes it for
  mutation; preview reports a `manual_command` for reference only and applies
  through atomic JSON with backup and strict JSON readback.
- **Antigravity (`antigravity`, alias `agy`).** User path
  `~/.gemini/config/mcp_config.json`; project path
  `<cwd>/.agents/mcp_config.json`. User scope prefers native
  `agy mcp add -t stdio eggsearch -- <exe> mcp stdio` or
  `agy mcp add -t http eggsearch <url>`, falling back to strict JSON; project
  scope uses strict JSON. HTTP strict JSON uses `{"serverUrl": "..."}`.
- **Kiro CLI (`kiro`).** Paths are `~/.kiro/settings/mcp.json` (user) and
  `<cwd>/.kiro/settings/mcp.json` (project). Native CLI normalizes scope to
  `--scope global` (user) or `--scope workspace` (project) with repeatable
  `--args` for stdio (`kiro-cli mcp add --name eggsearch --scope ... --command <exe> --args mcp --args stdio`)
  or `--url` for HTTP. When `kiro-cli` is absent, strict JSON is used with
  `mcpServers`; readback compares strict JSON.
- **Kimi Code (`kimi-code`, alias `kimi`).** User path is
  `KIMI_CODE_HOME/mcp.json` or `~/.kimi-code/mcp.json`; project path is
  `<cwd>/.kimi-code/mcp.json`. Strict JSON only under `mcpServers`; HTTP entry
  is `{"url": "..."}`; readback compares strict JSON.
- **Windsurf / Devin Cascade (`windsurf`, alias `devin`).** User-only paths:
  new `<app data>/devin/mcp_config.json` and legacy
  `~/.codeium/windsurf/mcp_config.json`. Selection rule: if only legacy exists,
  target legacy with a warning; if new exists (with or without legacy), target
  new and warn when legacy is also present; otherwise target new. Eggsearch
  never writes both and never migrates automatically. HTTP strict JSON uses
  `{"serverUrl": "..."}`; project scope errors as unsupported.
- **Grok Build (`grok`).** Grok shares the Cursor strict JSON file:
  `~/.cursor/mcp.json` (user) or `<cwd>/.cursor/mcp.json` (project), with
  `"type": "stdio"` for stdio and `{"url": "..."}` for HTTP. Eggsearch never
  invokes `grok mcp add` and never edits TOML. Readback first confirms the
  shared strict JSON, then when `grok` is on `PATH` runs bounded
  `grok mcp list --json`: a missing or mismatched entry is a `mismatch` failure
  naming the config path and backup, a `.grok/config.toml` or missing reported
  source warns that terminal compatibility may be shadowed, and an unavailable,
  failed, or malformed CLI leaves the strict JSON confirmation intact with
  shadowing reported as unverified. Existing `~/.grok/config.toml` or
  `<cwd>/.grok/config.toml` files also trigger a preview/apply shadowing
  warning. For terminal-only TOML registration, `grok mcp add` remains a manual
  alternative; eggsearch never deletes or rewrites that TOML.

## Previews and manual surfaces

- **Roo Code (`roo-code`, alias `roo`).** Project scope applies strict JSON at
  `<cwd>/.roo/mcp.json` under `mcpServers` with atomic backup and strict JSON
  readback. User/global scope is print-only because global settings live in VS
  Code extension storage as `mcp_settings.json` (the exact path varies by VS
  Code product); eggsearch never guesses or writes extension storage. Preview
  shows the `mcpServers` snippet and path; `--apply` exits nonzero before any
  file operation.
- **Cline VS Code extension (`cline-vscode`).** Print-only and distinct from
  `cline` CLI. The reported location is VS Code global storage
  `.../User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json`,
  which varies by VS Code product and is owned by the extension. Preview
  renders `mcpServers.eggsearch`; `--apply` fails before mutation and readback
  is unavailable.
- **JetBrains Junie (`junie`).** User path is `JUNIE_HOME/mcp/mcp.json` or
  `~/.junie/mcp/mcp.json`; project path is `<cwd>/.junie/mcp/mcp.json`. Strict
  JSON atomic apply under `mcpServers` with strict JSON readback; HTTP entry is
  `{"url": "..."}`.
- **Block Goose (`goose`).** Print-only. Path is
  `<config root>/goose/config.yaml` on Unix and
  `%APPDATA%\Block\goose\config\config.yaml` on Windows. Goose config is YAML
  and `goose configure` is interactive, so eggsearch prints the snippet and
  never edits YAML. Stdio snippet:

  ```yaml
  extensions:
    eggsearch:
      enabled: true
      type: stdio
      name: eggsearch
      cmd: /path/to/eggsearch
      args:
        - mcp
        - stdio
  ```

  HTTP snippet:

  ```yaml
  extensions:
    eggsearch:
      enabled: true
      type: streamable_http
      name: eggsearch
      uri: http://127.0.0.1:11320/mcp
  ```

  The snippet is a manual configuration change; `--apply` rejects before
  touching the file, readback is unavailable, and no interactive or
  session-only Goose command is run by eggsearch.
- **Charm Crush (`crush`).** Print-only. `mcp add` is a Bash-style `crushrc`
  builtin rather than a standalone CLI subcommand, so eggsearch never edits
  Bash. Stdio snippet:

  ```text
  mcp add eggsearch --command /path/to/eggsearch --args mcp --args stdio
  ```

  HTTP snippet:

  ```text
  mcp add eggsearch --url http://127.0.0.1:11320/mcp
  ```

  `--args` is repeatable in `crushrc`; `--apply` fails before any file
  operation and readback is unavailable.
- **Zed (`zed`).** Print-only at `<config root>/Zed/settings.json`. Preview
  renders the `context_servers` JSON entry: stdio
  `{"command": "<exe>", "args": ["mcp", "stdio"], "env": {}}`; HTTP
  `{"url": "http://127.0.0.1:11320/mcp"}`. Paste it under `context_servers.eggsearch`
  in the settings editor; `--apply` rejects and readback is unavailable.
- **Kilo project and JSONC.** Project scope at `./kilo.json` renders the
  `mcp.eggsearch` JSON root and is print-only because no project target is
  verified. A `.jsonc` target without the native CLI renders the same root for
  manual editing and is print-only so comments are preserved. Both reject
  `--apply` before mutation.
- **GitHub Copilot CLI project scope.** Print-only; preview renders the
  `mcpServers` JSON root and warns that project configuration is documented at
  both `./.mcp.json` and `./.github/mcp.json`. Choose the file your Copilot CLI
  version reads; `--apply` rejects before mutation.
- **Roo global and Cline VS Code snippets.** Preview renders the
  `mcpServers` JSON root (`eggsearch` entry with `command`/`args` for stdio or
  `type`/`url` for HTTP) for manual insertion into the extension-owned
  `mcp_settings.json`. The extension path is displayed for reference only and
  is never written.

## Verification and executable paths

An applied registration is verified with MCP `initialize` and `tools/list`.
The minimum required tools are `web_search` and `fetch`; missing recommended
tools are reported as a warning. HTTP verification first checks `/healthz` and
rejects an unhealthy or non-eggsearch service.

When invoked from a development checkout, stdio apply requires an installed
binary or an explicit `--executable /path/to/eggsearch`; it never writes a
`target/debug` or `target/deps` path into client configuration. An explicit
`--executable` under `target/debug` or `target/deps` is rejected for every
transport, including HTTP. HTTP registers the loopback URL
`http://127.0.0.1:11320/mcp` and is exempt only from the stdio apply's
current-executable ephemeral abort (and from requiring an installed binary).

The integrations command does not install clients, install plugins or
extensions, start remote services, manage OAuth or logins, run `goose configure`,
edit extension storage, or expose eggsearch beyond its loopback endpoint.

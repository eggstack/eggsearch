# ADR-0031: Harness Integration Adapter Contract

Status: accepted
Date: 2026-12-18
Accepted: 2026-12-18 by maintainer instruction ("accept ADR-0031 and implement M001, M002, M003, M004, M005 and M006 in full.")
Decision owners: project maintainers
Affected subsystems: CLI integration; packaging and installers; documentation; integration verification.
Related: `plans/000-long-term-specification.md` §6; `plans/001-terminology-and-domain-model.md` §6; `plans/002-long-term-roadmap.md`; `plans/subsystems/binary-distribution-deployment-roadmap.md` M005; `plans/subsystems/harness-integration-roadmap.md`.

## Context and forces

`eggsearch integrate` currently serves seven fixed clients through a hand-written `Client` enum and seven clap subcommands (`src/integrations/common.rs:46`, `src/main.rs:176`). Each client owns a small renderer and a branch in `apply_rendered`, `apply_mode`, `client_available`, and `config_path`. The contract is intentionally conservative: print by default, mutate only with `--apply`, touch only the `eggsearch` entry, back up JSON files, and reject ephemeral build paths (`plans/000-long-term-specification.md` §6).

The research recorded in `plans/subsystems/harness-integration-roadmap.md` found four pressures that the fixed-enum shape cannot absorb cleanly:

1. **Harness configuration has no common schema or scope vocabulary.** Native CLIs differ from JSON files; file formats include strict JSON, JSONC, TOML, YAML, and Bash; scopes are called `user`, `project`, `global`, or `workspace`; and some clients share one config file (Cursor and Grok Build both read `.cursor/mcp.json`).
2. **Native CLIs drift faster than a fixed subcommand tree.** OpenCode's local CLI writes v1 `mcp.<name>` while current documentation describes v2 `mcp.servers.<name>`; OpenClaw 2026.4.12 exposes `mcp set` while current documentation exposes `mcp add ... --no-probe`; Hermes' noninteractive `--yes` flag is still an open pull request. Capability detection and a fail-closed fallback are more durable than hardcoded assumptions.
3. **Availability and mutability are different questions.** The current implementation gates every `--apply` on the harness binary being on `PATH` (`src/integrations/common.rs:162-165`, `:470-480`), even when the adapter edits a strict JSON file directly. A config-file adapter does not need the harness executable to write its file; a native-CLI adapter does.
4. **Server verification is not harness verification.** `verify` (`src/integrations/common.rs:624`) starts `eggsearch mcp stdio` or probes the loopback HTTP endpoint and lists tools. It proves the eggsearch server works; it does not prove that any harness has discovered or loaded the registered entry.

Comparable MCP servers and setup tools take several approaches. Context7 ships `ctx7 setup` with agent detection and an explicit per-agent flag set (`https://context7.com/docs/clients/cli`, `https://context7.com/docs/installation`). Tavily's `tavily init` detects supported agents, accepts repeatable `--agent` and `--yes`, and delegates MCP writes to `add-mcp` (`https://docs.tavily.com/documentation/tavily-cli`). `add-mcp` maintains a 28-agent path/schema matrix and capability-gated fields, but requires Node and does not cover MiniMax Code, Roo Code, or Crush (`https://add-mcp.com/docs/agents`, `https://add-mcp.com/docs/cli/add`). Exa documents a hosted endpoint with per-client configuration tables (`https://exa.ai/docs/get-started/exa-mcp`). The pattern worth adopting is a metadata-driven per-harness table with capability-gated fields and one-command entry points; the pattern to reject is blind auto-mutation of every detected harness.

## Considered alternatives

1. **Keep the hardcoded enum and add one module and one subcommand per harness.** Rejected: it multiplies CLI branches and makes scope, strategy, and readback cross-cutting edits in shared match arms; every new harness would edit the same dispatch points and the same static types.
2. **Delegate mutations to `npx add-mcp`.** Rejected: it introduces a Node runtime dependency into a Rust single-binary product, leaves no control over eggsearch's backup/verification/readback contract, covers only a subset of the target harnesses, and does not satisfy the repository's bounded-process and deterministic-fixture rules. Its metadata model remains a useful reference.
3. **Detect every installed harness and apply without an explicit target.** Rejected: installation and configuration are mutations. Detection is useful as read-only output in `integrate list`, but `--apply` must name one harness and one scope.
4. **Write a generic JSONC/TOML/YAML/Bash round-tripper.** Rejected: these formats carry comments, ordering, and semantics that a generic writer cannot preserve safely, and adding parser dependencies expands the dependency and maintenance surface. The safe rule is native noninteractive CLI or print-only for those formats.
5. **Table-driven adapter registry with native-first, strict-JSON fallback, print-only last, and two-stage verification.** **Selected.** It preserves the current seven identifiers and CLI invocations, makes scope and strategy explicit data rather than ad hoc branches, keeps comments-bearing and structured formats out of direct editing, and reports readback honestly.

## Decision

1. **One adapter registry owns harness metadata.** Each harness is described by a static adapter entry with a canonical lowercase id, aliases, display name, supported transports, per-scope targets, config paths and path-override rules, strategy precedence, native command templates, readback capability, and documentation notes. Adding a harness is adding an adapter entry and fixtures, not adding a new top-level clap variant.
2. **CLI shape is stable and target-explicit.** `eggsearch integrate list` remains the read-only inventory. `eggsearch integrate <harness>` accepts the existing seven ids (`codegg`, `zed`, `codex`, `claude`, `cursor`, `vscode`, `opencode`) and new canonical ids or aliases, with `--transport stdio|http` (default `stdio`), `--scope user|project` (default `user`), `--apply`, and the existing global `--json` and `--executable` flags. Unknown ids fail closed and print valid ids. Existing seven command forms and existing JSON report fields remain valid; new fields are additive.
3. **Scope is resolved before strategy and is never redirected.** Every adapter declares the scopes it supports. `user` is the default; `project` resolves against the current project directory. An unsupported scope returns an explicit error naming supported scopes. A scope whose documented surface is manual-only is print-only and fails `--apply` before mutation. No adapter silently maps `project` to `user` or vice versa.
4. **Strategy precedence is explicit per target.** For a given harness, scope, and transport the adapter chooses the first available strategy in this order: (a) documented noninteractive native CLI when the binary is present and the required capability is present; (b) strict JSON atomic edit with backup when the target file is owned strict JSON and the adapter declares it; (c) print-only. JSONC, YAML, TOML, and Bash are never round-tripped by eggsearch; they are reachable only through a native CLI or print-only. A selected strategy that fails does not silently fall through to a different mutator.
5. **Config-file apply does not require the harness binary on PATH.** Availability is reported separately from mutability. A strict JSON adapter may apply its backed-up atomic edit without the harness binary; a native-CLI adapter still requires the binary and fails if absent. This changes the current all-clients PATH gate and is recorded as a compatibility change.
6. **Mutations are narrow, atomic, and bounded.** All native commands run through the shared bounded-process helper with argv arrays (no shell), timeouts, and output caps. Strict JSON edits preserve unrelated keys, write through a temporary file and rename, preserve permissions, create a timestamped backup when the file exists, and leave malformed or non-object files byte-identical. Only the `eggsearch` entry is changed. Ephemeral `target/debug` or `target/deps` executables remain forbidden.
7. **Verification is two-stage and never overclaims.** Stage one is the existing server-side MCP verification (initialize and tool listing for stdio, or loopback HTTP verification). Stage two is harness readback: a documented bounded read command or a comparison of the adapter-owned strict JSON file. The report distinguishes server verification from harness readback and exposes states such as `confirmed`, `unavailable`, `not_run`, and `mismatch` (or an equivalent additive field). Readback confirms that the harness configuration view reports the eggsearch entry; it does not claim that a running harness session loaded or exercised the server. Print-only and native-CLI harnesses without a documented readback report `unavailable` honestly.
8. **Installer integration invokes the installed binary by absolute path.** `install.sh --integrate <harness>` and `install.ps1 -Integrate <harness>` run the just-installed destination executable with `integrate <harness> --apply`, never relying on `PATH`. A failure leaves the binary installed and exits nonzero with the rerunnable command; it never implies installation failure or integration success.
9. **Detection is read-only.** `integrate list` may report binary detection, config-file presence, supported scopes, strategies, and readback support. It never writes files. One-command setup is an explicit target: `eggsearch integrate <harness> --apply`, or the installer flag naming one harness.

## Consequences and tradeoffs

- **Extensibility.** M003-M006 add roughly twenty harnesses through adapter entries and fixture-backed tests rather than new enum branches and subcommands.
- **Truthfulness.** Reports become slightly larger and more honest: a client with no readback path no longer looks equivalent to a client whose entry was read back. Users see `unavailable` where evidence is absent.
- **Safety.** Refusing to edit JSONC/TOML/YAML/Bash directly limits automatic coverage for some harnesses; those harnesses rely on native CLI or manual snippets. This is the deliberate cost of preventing comment/order corruption.
- **Compatibility.** Strict-JSON clients no longer require their binary on PATH for `--apply`; Cursor gains `type: "stdio"` and project-scope support so the shared `.cursor/mcp.json` is valid for both Cursor and Grok Build; OpenCode must distinguish v1 and v2 shapes; Grok Build reports TOML shadowing. These behavior changes need explicit docs and migration notes rather than silent reclassification.
- **Dependencies.** No new Node, YAML, TOML, or JSONC parser dependency is added. The existing `serde_json`, `tempfile`, `chrono`, and bounded-process utilities cover the written formats.
- **Platforms.** Path resolution is per adapter and honors documented environment overrides; tests use injected temporary roots so the suite remains host-independent and keyless.

## Migration and compatibility

- The seven existing ids keep their names and existing `integrate <client>` invocations. Existing JSON fields (`client`, `transport`, `available`, `applied`, `verified`, `apply_mode`, `config_path`, `command`, `configuration`, `message`) remain present; `verified` retains its server-verification meaning and readback is additive.
- Existing CodeGG, Cursor, and OpenCode JSON writes keep their backup and atomic behavior. Cursor entries gain `type: "stdio"` for stdio because the shared `.cursor/mcp.json` contract is read by both Cursor and Grok Build.
- OpenCode v1 `mcp.<name>` and v2 `mcp.servers.<name>` are detected from the existing config and documented capability; JSONC remains print-only when the native CLI is unavailable.
- Zed stays print-only. The other six existing clients declare only scopes and readback capabilities verified at implementation time; unsupported scopes error rather than silently targeting the user file.
- New harnesses are additive. README and docs may advertise a harness only after its adapter and fixtures land; print-only harnesses state the manual path and never imply `--apply` works.

## Verification and status

Status is **accepted** (2026-12-18). Acceptance is a planning decision, not implementation evidence. The gates live in `plans/subsystems/harness-integration-roadmap.md` and the six milestone plans in `plans/implementation/harness-integration/`:

1. A single contract suite exercises all adapters through deterministic fake CLIs and injected temporary config roots, with no network and no host harness dependency.
2. `integrate list` and `integrate <harness>` preserve existing seven invocations and report fields while adding scope, strategy, and readback truthfully.
3. Scope rejection, malformed JSON preservation, backup/atomic write, comment-bearing format print-only, bounded command failure, and no-fallthrough rules each have failing-then-passing fixture tests.
4. Installer tests prove absolute-path invocation, PATH independence, and binary-installed-on-integration-failure behavior on Unix and the PowerShell counterpart.
5. The canonical gate passes with `GATE_EXIT: 0` after the final milestone, with focused integration, packaging, planning-consistency, and integration-contract suites green.

# M006 — Cycle 6 cross-subsystem defect correctives

Status: active
Date: 2027-01-01
Owner: repository bug-hunt maintainers
Subsystem: repository bug hunt
Planning baseline: `05ed020afaf5ec57f0fa1fb3edcc83569b8745a2` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why active and not proposed: cycle-6 interrogation confirmed six concrete defects
(C6-F1–C6-F6) against the baseline source through the reserved MCP/CLI/startup
follow-up findings, direct source tracing, and a forge URL-builder sweep across
`src/core`, `src/meta`, and `src/mcp`. All have deterministic expected behavior,
reproducible code paths, and no policy choice or external dependency blocking the
fix. The temporary interrogation file `bugs.md` is deleted once this plan
absorbs the inventory below.

## Source roadmap and milestone

`plans/subsystems/repository-bug-hunt-roadmap.md` (active). This is M006. The
corrective work spans existing closed subsystem areas without reopening their
plans or roadmaps.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 (stable MCP contract), §4 (trust and
  safety bounds), §6 (distribution and operations), and §9 (verification gates).
- `plans/001-terminology-and-domain-model.md` §§1 and 3 (typed evidence
  semantics, availability, and applicability distinctions).
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0002 (eggfetch transport ownership; no transport dependency changes).
- ADR-0006 (deterministic retrieval/identity and ordering).
- ADR-0022 (nine-tool MCP surface and response contract).
- ADR-0029 (knowledge-delta cutoff and local evidence index posture).

## Primary class

Invariant. The fixes correct forge URL encoding in permalink and suggestion
paths, no-browser CLI policy gating, config-relative knowledge-index path
resolution, Linux state-directory precedence, and advertised-versus-accepted
goal vocabulary drift so special characters, disabled features, custom config
paths, state-directory overrides, and alternative goal spellings cannot
silently misroute, reject, misplace, or mis-advertise behavior.

## Advertised-surface authorization

C6-F5 changes the advertised `goal` enum values and generated property
descriptions for `repo_search`, `research_search`, and `security_search`. This
supersedes plan M052's choice that the advertised enum stays ten values with a
ten-value repair hint: the schema now advertises the complete runtime-accepted
lowercase vocabulary (29/25/29), satisfying the M001 single-sourcing invariant
that an advertised goal enum must not reject a runtime-accepted value. The
`tests/support/advertised_surface.rs` pins are re-measured and re-pinned from
that one source of truth for all three consuming sites
(`tests/mcp_schema_slimming.rs`, `tests/mcp_tool_contract.rs`,
`tests/tool_surface_live.rs`), and the goal lists in
`docs/tool-matrix.md`, `docs/config.md`, `architecture/mcp.md`,
`architecture/overview.md`, and `skills/eggsearch-mcp/SKILL.md` are updated to
match. No other advertised tool name, tool description, response schema,
provider inventory/routing policy, fetch safety bound, or deterministic ID
semantics changes.

## Current implementation evidence at `05ed020`

Cycle-6 interrogation inspected the owning modules, their tests, and the
architecture contracts. Findings were confirmed by source tracing and existing
focused tests. Existing tests miss these cases because they encode incomplete
fixtures, assert only partial behavior, or never exercise the failure/boundary
paths. The defect inventory below records each location, observed behavior, and
required correction.

## Defect inventory and required corrections

| ID | Location | Defect and required correction |
|---|---|---|
| C6-F1 | `src/mcp/tools/repo_fetch.rs`, `src/core/repo_fetch.rs` | Codeberg/Gitea/Forgejo permalink and raw-permalink URLs interpolate raw owner/repo/sha/path segments and Gitea permalinks re-read the base URL with `unwrap_or_default`. Add encoded permalink helpers for Codeberg and Gitea/Forgejo, compute all four URLs from the validated host branch, and regress reserved-character paths and commit-pinned fetches. |
| C6-F2 | `src/commands/fetch.rs` | The no-browser CLI gate rejects `policy = "browser"` even when `browser.enabled = false`, unlike the browser-enabled CLI and MCP paths. Gate the rejection on `enabled && policy == "browser"`, update the stable-code test to enable the browser, and add a disabled-browser HTTP regression. |
| C6-F3 | `src/core/config.rs`, `src/mcp/tools/knowledge_brief.rs` | `knowledge_brief` derives its default index directory from `default_config_path()` instead of the active `--config` file. Record the loaded config path in a non-serialized `AppConfig` runtime field, resolve `config_dir()` from it, use it for the brief index directory, and regress a custom config path through the MCP tool. |
| C6-F4 | `src/startup.rs` | `cron_state_dir` prefers `dirs::data_local_dir()` before `XDG_STATE_HOME`, making the state-directory variable unreachable on Linux. Prefer `dirs::state_dir()` and fall back to `dirs::data_local_dir()`, factor the precedence for unit tests, and add a Linux environment regression. |
| C6-F5 | `src/mcp/tools/canonical.rs`, tests, docs | Advertised goal enums and repair hints omit parser-accepted aliases. Expand the three constants to the complete accepted spellings (29/25/29), gate each parser on membership in its constant, update contract tests and docs, and re-pin the advertised surface figures. |
| C6-F6 | `src/meta/repo_mapper.rs`, `src/meta/suggested_fetches.rs`, `src/core/code_evidence.rs`, `src/meta/engines/gitlab_code.rs` | Forge URL builders outside the core helpers interpolate raw segments, misrouting reserved characters. Delegate to the core encoded helpers, expose segment encoding crate-wide for the GitLab blob builder, and add reserved-character regressions. |

## Non-goals

- No change to advertised MCP tool names, response schemas, provider
  inventory/routing policy, fetch safety bounds, or deterministic content-derived
  ID semantics beyond the C6-F5 goal-vocabulary correction authorized above.
- No new dependencies, no production `reqwest`, and no live-network requirement
  in tests.
- No reopening or amendment of closed subsystem plans/roadmaps; closure is a
  new record under `plans/closure/bug-hunt/`.

## Invariants that cannot regress

- Forge URLs encode reserved characters in every locator segment while keeping
  `/` separators; plain paths keep byte-identical URLs and commit-pinned raw
  permalinks fetch the intended resource.
- A disabled browser never blocks the no-browser CLI regardless of policy; an
  enabled explicit browser request still reports `browser_not_compiled_in`.
- The default knowledge-evidence index resolves under the active config file's
  directory, runtime `config_path` never serializes, and existing config
  save/load round-trips stay unchanged.
- Linux cron state resolves under `XDG_STATE_HOME`/`~/.local/state` before the
  platform data directory, with the existing error preserved when neither exists.
- Each search tool's advertised goal enum equals the set its parser accepts, and
  all schema pins are derived from `tests/support/advertised_surface.rs`.
- Existing tool surface pins, warning/provider inventories, docs guards, style
  ratchets, and keyless tests stay green; canonical `make check` and
  `packaging/check-planning-consistency.py` pass on the closing tree.

## Work packages

1. **WP1 — Forge URL encoding (C6-F1, C6-F6).** Add Codeberg/Gitea permalink
   helpers, make segment encoding crate-visible, refactor the repo_fetch match
   and the repo-mapper, suggested-fetch, code-evidence, and GitLab blob URL
   builders, and add unit/integration regressions for reserved characters.
2. **WP2 — No-browser CLI gate (C6-F2).** Gate the rejection on enabled browser
   plus explicit policy, correct the existing stable-code test, and add the
   disabled-browser success regression; verify under `--no-default-features`.
3. **WP3 — Active config path for the knowledge index (C6-F3).** Add the
   runtime-only `AppConfig` config path and `config_dir()`, route
   `knowledge_brief` through it, update config docs, and regress a custom
   `--config` path through the MCP tool.
4. **WP4 — Cron state directory precedence (C6-F4).** Prefer `dirs::state_dir()`,
   add pure precedence tests and a Linux environment test, and document the
   state-path precedence.
5. **WP5 — Goal vocabulary single-sourcing (C6-F5).** Expand and gate the goal
   constants/parsers, update unit/contract/schema tests, re-measure and re-pin
   the advertised surface figures, and update the goal lists in docs and skills.
6. **WP6 — Docs, inventory, gate, and closure.** Update `architecture/` docs,
   `docs/`, `skills/`, `architecture/test-inventory.md`, and `CHANGELOG.md`.
   Run focused suites, canonical `make check`, planning consistency, and
   re-measure test totals. Record closure evidence mapping every finding to its
   fix and regression test; commit and push to `release/v0.4.5`.

# MCP Tool-Surface Corrective Addendum

Status: active; M005 `ready`; M006 `closed`; M007 `closed`
Date: 2026-12-03 (M007 registered 2026-12-05)
Owner: MCP tool-surface discovery, advertisement, and follow-up pointers
Planning baseline: `79656757ecae6dbccc0d263ced964de76d040d24` on `release/v0.4.5`

Controlling documents: `plans/000-long-term-specification.md` §§1, 2, 7;
`plans/001-terminology-and-domain-model.md` §§1, 3; `plans/002-long-term-roadmap.md`;
`plans/003-planning-process.md`; ADR-0016; ADR-0022.

Predecessor (closed, not reopened): `plans/subsystems/tool-surface-consolidation-roadmap.md`
M001–M007; `plans/subsystems/mcp-tool-surface-succession-roadmap.md` M001–M004; closure records
under `plans/closure/mcp-tool-surface-consolidation/` and
`plans/closure/mcp-tool-surface-succession/`.

## 1. Purpose and corrective classification

The 2026-12-03 audit of progressive tool discovery and `next_actions` found six defects that
extend delivered requirements. The affected milestones met their stated acceptance criteria; these
are follow-on omissions in the guidance contract and its documentation, not evidence that the
predecessor milestones were incorrectly closed. Keep their immutable closure history intact and
register new milestones with the regression tests or guards that would have exposed the gaps
earlier.

This addendum owns the agent-facing tool surface: the discovery graph, the advertisement and
pointer filter, the `next_actions` envelope, the response defaults and projections that shape what
a caller receives, warning classification on that surface, and their documentation. It does not own
retrieval semantics, provider selection, ranking, fetch safety, or the domain planners. M006 and
M007 extend it beyond discovery because trial-found correctness lives on the same surface: a
default that returns the wrong amount, a projection that drops an executable field, or a warning
that loses its code is the same class of agent-facing defect as a bad pointer. It may change what a
caller is pointed at, the default detail level, and the projection of a payload; it may not change
the semantic result set for the same valid input.

## 2. Observed baseline

All citations in the 2026-12-03 list are to the registration baseline; the 2026-12-05
subsection cites its own.

- **F1 — priority is not the truncation order.** `compute_coverage` appends required (P1),
  recommended (P3), then provider-failure retries (P2) and sanitizes in that order
  (`src/core/workflow_coverage.rs:648-705`); `sanitize_next_actions` truncates in insertion order
  (`src/core/workflow.rs:161-176`), while the projection cap sorts by priority
  (`src/mcp/projection.rs:100-176`). A two-required, three-recommended model plus one failure
  retry drops the P2 retry.
- **F2 — omission accounting has three meanings.** `filter_payload` counts
  `next_actions`, `steps`, `fallbacks`, and `step_tools` into one `next_actions_omitted`
  field (`src/mcp/advertisement.rs:120-150`); projection writes the same field for its over-five
  cap (`src/mcp/projection.rs:166-176`); the preset filter runs after projection
  (`src/mcp/server.rs:186-240`), so a future over-five producer would overwrite one count with
  the other. `provider_status` receives a non-zero count without any `next_actions`
  (`tests/mcp_http.rs:755`).
- **F3 — duplicate graph edges.** `fetch` appears twice in the related sets of
  `research_search`, `security_search`, and `web_search`, and twice in two `next_tools` sets
  (`src/mcp/tool_contract.rs:290`, `:315-316`, `:342-349`).
- **F4 — stale ten-tool prose.** `architecture/codegg-contract.md` says ten tools in seven
  places (`:5`, `:16`, `:47`, `:61`, `:255`, `:415`, `:417`) and
  `skills/eggsearch-architecture/SKILL.md:26` says ten tool definitions. The registry and the
  same contract's §1 say nine.
- **F5 — the pointer filter is key-name based.** `evidence_gaps[].recommended_actions`
  (`src/core/research.rs:711`; `docs/codegg-integration.md:959`) is not filtered, and an entry
  without a `tool` key is retained (`src/mcp/advertisement.rs:170`). `discovery_text()` is
  preset-independent and `related_tools` is outside the `next_tools` closure test
  (`src/mcp/advertisement.rs:384`).
- **F6 — the executable-template sentence is not centrally enforced.**
  `architecture/mcp.md:465` reads as a central guarantee, but `sanitize_next_actions` checks no
  template keys; the built-in builders omit non-executable actions by construction
  (`src/meta/repo_mapper.rs:982`, `src/meta/knowledge_delta/execute.rs:1393`,
  `src/meta/recipe_catalog.rs:260`).

### 2026-12-05 agent-trial baseline

The second agent-style trial drove 33 stdio probes at `4f5bb58` across the nine canonical tools
and three aliases on real tasks. Evidence: `~/eggsearch-evidence/2026-12-05/agent-trial-r2/`.
Ten defects are registered here; the trial's twelfth finding (empty `next_actions` templates)
belongs to M005.

- **M007 F1 (trial F1) — the default search budget is shorter than the fan-out.** Eight multi-provider
  probes ended at 8.0–8.4 s with `request_deadline_exceeded`; no search tool
  exposes `timeout_ms`. `default_search_timeout_ms` is 8,000.
- **M007 F2 (trial F2) — `knowledge_brief` cannot succeed on its default path.** Both live probes
  returned `upstream_failed`/`deadline_exhausted`; `refresh: "index"` returns an empty index.
- **M007 F3 (trial F4) — `provider_status` skips its own projection.** The omitted-detail default
  is 61,106 bytes; `brief` is 5,843.
- **M007 F4 (trial F10) — brief mode strips executable hints.** `next_actions` collapse to
  `{"tool": "fetch"}`.
- **M007 F5 (trial F5) — repository fetches duplicate the file.** `text` plus `lines`; 31,443
  bytes for a 280-line file.
- **M007 F6 (trial F6, F9, F14) — warning classification and duplication.** A forge truncation
  message maps to `unknown_warning`; one research response carried 8 entries, 3 unique.
- **M007 F7 (trial F7) — unknown fetch-item fields are ignored.** `max_lines: 20` returned the
  whole 60-line file.
- **M007 F8 (trial F3) — site inventory refuses www-to-apex.** `www.rust-lang.org` returned
  `site_map_cross_origin_redirect`.
- **M007 F9 (trial F11, F13) — alias input and error-envelope inconsistency.** `batch_fetch`
  rejects `urls`; semantic errors lack `field`/`repair`; the empty-query prefix is doubled.
- **M007 F10 (trial F8) — trust fences inside `title` and `snippet`.** Citations carry the frame.

## 3. Invariants and non-goals

**Invariant:** nine canonical tools, three callable aliases, adapter-only search, bounded
authorized fetch, deterministic IDs and tie order, trust framing, sanitization, and keyless
network-free default tests.

**Invariant:** `next_actions` remains a bounded list of known tools with priorities 1–5; the
preset filter never widens authority and never rewrites a pointer to a visible tool.

**Invariant:** the advertised schemas and the `tools/list` fingerprint do not change. Additive
response metadata is allowed only when it requires no advertised output-schema property.

**Non-goals:** new tools, aliases, arguments, presets, providers, configuration keys, or
`WarningCode`s; changing a default other than the two M007 names; changing `MAX_NEXT_ACTIONS`; a
preset-aware discovery API; a runtime template validator; retrieval, ranking, provider,
fetch-safety, or trust changes; editing archived plans or predecessor closure records.

## 4. Milestone decomposition and dependencies

| Milestone | Primary class | Status | Handoff | Dependencies | User-visible exit |
|---|---|---|---|---|---|
| M005 — Progressive discovery and next-actions contract correctives | invariant | ready | `plans/implementation/mcp-tool-surface/005-progressive-discovery-and-next-actions-correctives.md` | Hard: none. Interface: closed consolidation M005 and M007, closed succession M004, accepted ADR-0016 and ADR-0022. | A capped action list keeps the highest priorities; omission counts sum and break down; the discovery graph has no duplicate edges; the contract says nine tools; preset filtering covers every action array and drops malformed entries; the executable-template sentence matches its enforcement. No advertised-schema or fingerprint change. |
| M006 — Trial-found correctness correctives | invariant | closed | `plans/implementation/mcp-tool-surface/006-trial-correctness-correctives.md` | Hard: none. Interface: closed succession M004, accepted ADR-0011, ADR-0016, ADR-0022. | A repo fetch with no ref resolves the host default; the bundle accepts verbatim fetch and source entries and keeps `stable_id`; a span-bounded document; an item window on `max_items` truncation. No advertised-schema or fingerprint change. |
| M007 — Agent-trial default-path and context-economy correctives | invariant | closed | `plans/implementation/mcp-tool-surface/007-agent-trial-default-path-and-context-economy-correctives.md` | Hard: none. Interface: M005 (`ready`, not touched), closed M006, accepted ADR-0011, ADR-0016, ADR-0022. | The default search budget completes the default fan-out; `knowledge_brief` degenerates with a warning envelope instead of an error; `provider_status` defaults to its compact projection; brief hints stay executable and full-file repository payloads stop duplicating `lines`; forge truncation is classified and warnings are deduplicated; unknown fetch-item fields are rejected and www-to-apex site discovery works; the alias accepts `urls` and the error envelope is uniform. No advertised-schema or fingerprint change. |

M005 continues the succession sequence (M001–M004) and is not the consolidation roadmap's M005.

## 5. Cross-cutting requirements

**Protocol and compatibility.** Additive only. `next_actions_omitted` keeps its name and numeric
type; `tool_pointers_omitted` is additive. No tool, alias, or argument changes. A pointer removed
by a preset stays removed and is counted, never rewritten.

**Security and failure semantics.** No new outbound path, no new untrusted input class, no execution
on the caller's behalf. Filtering remains presentation only; hidden tools stay callable.

**Operations and performance.** No provider change. M007 moves two existing defaults
(`search.timeout_ms` and the `provider_status` detail fallback) and no other; the effect is
measured in that milestone's before/after probe table. Sorting at most five entries is bounded and
allocation-free beyond the existing list.

**Defaults and response economy.** M007 is the only milestone allowed to move an existing default:
`search.timeout_ms` 8,000 → 15,000 and the omitted `provider_status` detail from the raw
payload to the profile-aware compact projection. Brief projection keeps an executable
`next_actions` entry; a full-file repository item stops duplicating its content in `lines`;
warning views are deduplicated and classified. No configuration key, preset, provider, or
`WarningCode` is added, and the `tools/list` fingerprint stays byte-identical.

**Documentation.** `architecture/codegg-contract.md`, `architecture/mcp.md`,
`docs/tool-matrix.md`, `docs/config.md`, and `skills/eggsearch-architecture/SKILL.md` move with
the code. `AGENTS.md` stays an index.

## 6. Verification strategy and risks

Focused suites: `mcp_tool_contract`, `tool_inventory_parity`, `mcp_projection`,
`recipes_next_actions`, `mcp_http`, `mcp_tools`, `docs_tool_names`,
`web_search_integration`, `repo_workflow`, `research_workflow`, `security_workflow`,
`config_validation`, `web_fetch_integration`, `site_map`, `knowledge_delta_brief`,
`knowledge_delta_index`, `dispatch_fault_injection`, `evidence_contract`,
`docs_config_snippets`, and `static_guards`; then `python3
packaging/check-planning-consistency.py` and `make check`. Each finding gets a negative control
that fails for the named reason.

Risks: sorting changes the serialized order of actions and may disturb an order-sensitive assert;
the breakdown field could be mistaken for a rename; filtering `recommended_actions` could remove a
pointer a documented workflow expects; a count-phrase guard could produce false positives on prose.
M007 adds its own: a longer budget can hide a real latency ceiling, the compact `provider_status`
default can surprise a host that relied on the raw matrix, the `knowledge_brief` envelope change
alters `isError`, and the www-to-apex rule must not widen origin trust beyond one registrable
domain. Each is bounded by the acceptance criteria and the stop conditions in the handoff.

## 7. Completion and status

M005, M006, and M007 close independently on an exact implementation SHA with the focused and
broad tests in their handoffs, the documentation impacts, and a closure record at
`plans/closure/mcp-tool-surface/005-status.md`,
`plans/closure/mcp-tool-surface/006-status.md`, and
`plans/closure/mcp-tool-surface/007-status.md` respectively. Update this addendum and `plans/registry.md` in the same closure change; do not modify
predecessor closure records. The addendum becomes `closed` only when all three are `closed` and no
successor milestone is `ready`.

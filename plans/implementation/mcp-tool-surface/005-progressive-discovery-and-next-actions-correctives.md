# M005 — Progressive Discovery and Next-Actions Contract Correctives

Status: closed
Date: 2026-12-03
Subsystem: MCP tool surface
Milestone class: invariant (agent-facing discovery and follow-up contract; planning record accuracy)
Baseline: commit `79656757ecae6dbccc0d263ced964de76d040d24` on `release/v0.4.5`
Corrects: tool-surface consolidation M005 (CodeGG progressive disclosure, closed) and M007
(maintenance decomposition and overlap ratchet, closed), and tool-surface succession M004
(repository-read consolidation, closed). None is reopened and none of their acceptance criteria is
withdrawn; this plan records defects that extend delivered requirements.
Closure: `plans/closure/mcp-tool-surface/005-status.md` (written at closure)
Decision authority: `plans/003-planning-process.md` §7; `plans/subsystems/mcp-tool-surface-succession-roadmap.md` §2.
References: `src/mcp/tool_contract.rs`; `src/mcp/advertisement.rs`; `src/mcp/server.rs`;
`src/mcp/projection.rs`; `src/core/workflow.rs`; `src/core/workflow_coverage.rs`;
`src/meta/recipe_catalog.rs`; `src/meta/research_evidence_analysis.rs`;
`src/meta/repo_mapper.rs`; `src/meta/knowledge_delta/execute.rs`;
`docs/tool-matrix.md`; `docs/config.md`; `architecture/mcp.md`;
`architecture/codegg-contract.md`; `skills/eggsearch-architecture/SKILL.md`;
ADR-0016 (unified fetch and alias compatibility); ADR-0022 (nine-tool surface).

Registration note: registered by the 2026-12-03 progressive-discovery and `next_actions` audit.
No code changed at registration.

## Objective

Six bounded defects that extend delivered requirements. Each is a contract or guidance defect, not
a missing capability.

1. Priority does not govern truncation in the coverage next-action builder, so a higher-priority
   retry can be dropped before lower-priority recommendations.
2. `next_actions_omitted` counts more than `next_actions`, and projection and preset filtering
   can overwrite each other's count.
3. The static discovery graph repeats `fetch` entries, inflating discovery term frequency and
   publishing duplicate edges.
4. The stable contract document still describes ten tools in seven places and the architecture skill
   still describes ten tool definitions, while the registry, presets, and tests are nine.
5. Preset filtering is key-name based, so `evidence_gaps[].recommended_actions` escapes it and an
   entry without a `tool` is retained; discovery text is preset-independent although the docs do
   not say so.
6. The "a template that cannot be executed is omitted" sentence reads as a central guarantee but is
   only producer discipline.

## Observed defects and why the original verification missed them

### F1 — Priority does not govern truncation

`compute_coverage` appends missing-required actions at priority 1, then missing-recommended
actions at priority 3, then provider-failure retries at priority 2
(`src/core/workflow_coverage.rs:648-705`, failure loop at `:681`). `sanitize_next_actions`
truncates to `MAX_NEXT_ACTIONS` in insertion order, not by priority
(`src/core/workflow.rs:161-176`). Every workflow model has at most two required and three
recommended roles, so the five role actions can fill the cap and a sixth priority-2 retry is
dropped. `security_review_model` is the concrete case: two required roles
(`src/core/workflow_coverage.rs:307`), three recommended roles, then a `ProviderFailed` or
`DeadlinePreventedCompletion` retry at `:681`. The projection cap sorts by priority before it
truncates (`src/mcp/projection.rs:100-176`), so the two caps disagree and the earlier one has
already discarded the entry.

Verification missed it because `tests/recipes_next_actions.rs:172-199` and `:224-237` assert the
cap and the priority range separately, never that a capped list keeps the highest-priority entries.
The only priority-sorting test exercises the projection cap
(`tests/mcp_projection.rs:1960-2005`), which runs after producers have already capped.

### F2 — `next_actions_omitted` has three meanings and two writers

`filter_payload` increments one counter for `next_actions`, `steps`, `fallbacks`, and
`step_tools` (`src/mcp/advertisement.rs:120-150`), then writes `next_actions_omitted`. A
`provider_status` response has no `next_actions` and still receives a non-zero count from recipe
pointers; `tests/mcp_http.rs:755` and `:797` assert only `>= 1`. Separately,
`cap_prioritized_array` writes the same key for the over-five projection cap
(`src/mcp/projection.rs:166-176`), and `server.rs:186-240` applies `filter_payload` after
projection, so a future producer emitting more than five actions would replace one count with the
other. The current producers all sanitize to five first, so the overwrite is latent rather than
observable today.

The docs disagree with the behavior: `docs/tool-matrix.md:118-123` and `docs/config.md:62`
describe the field as dropped `next_actions`; `architecture/mcp.md:264-272` says "pointers".

Verification missed it because the preset test asserts a count exists, the projection test asserts
its own count, and no test asserts what the total includes or exercises both writers in one
response.

### F3 — Duplicate graph edges

`research_search.related_tools` names `fetch` twice (`src/mcp/tool_contract.rs:290`);
`security_search.related_tools` and `next_tools` name it twice (`:315-316`); `web_search`
names it twice in `related_tools` and sets `next_tools` to `["fetch", "fetch"]` (`:342-349`).
`discovery_text()` concatenates both graphs (`:114-129`), so `fetch` receives doubled term
frequency in a host BM25 corpus, and `next_tools_violations` can double-report a violation.

Verification missed it because `registry_is_sorted_unique_and_complete` checks contract names only
and `contracts_carry_progressive_disclosure_metadata` (`tests/mcp_tool_contract.rs:273`) checks
that the arrays are non-empty, not that their entries are unique or canonical.

### F4 — The contract still says ten tools

`architecture/codegg-contract.md:5`, `:16`, `:47`, `:61`, `:255`, `:415`, and `:417`
describe ten stable tools, while the same document's §1 says "Exactly nine tools" and
`src/mcp/tool_contract.rs` registers nine. `skills/eggsearch-architecture/SKILL.md:26` says
"10 tool definitions". `tests/docs_tool_names.rs` checks backticked tool-like names for presence
and phantoms but not numeric claims, and `tests/tool_inventory_parity.rs` checks the §1 table, not
surrounding prose.

### F5 — The pointer filter is key-name based

`filter_value` handles only `next_actions`, `steps`, `fallbacks`, and `step_tools`
(`src/mcp/advertisement.rs:138-150`). `evidence_gaps[].recommended_actions` is a documented
`AgentNextAction` array (`src/core/research.rs:711`; `docs/codegg-integration.md:959`) and is
not filtered. All eight current producers name only `web_search`
(`src/meta/research_evidence_analysis.rs:627-800`), which every preset advertises, so nothing
leaks today. `retain_tool_entries` also keeps an entry whose `tool` is absent
(`src/mcp/advertisement.rs:170`), so a malformed pointer survives rather than being dropped.
`discovery_text()` is a static registry method and ignores the active preset; `related_tools`
is not covered by the `next_tools` closure test (`src/mcp/advertisement.rs:384`).

Verification missed it because `tests/mcp_http.rs` covers `provider_status` and the four known
key shapes; no fixture carries `recommended_actions` or a tool-less entry, and no test states
whether discovery text is preset-scoped.

### F6 — The executable-template sentence is not centrally enforced

`architecture/mcp.md:465` says "A template that cannot be executed is omitted rather than
published with an empty body." `sanitize_next_actions` checks only the tool name, the reason code,
priority, and the count (`src/core/workflow.rs:161-176`); `bind_next_actions` only substitutes
placeholders. The behavior holds for the current builders by construction:
`repo_mapper.rs:982` uses `to_batch_item()?`, `knowledge_delta/execute.rs:1393` emits `fetch`
only when a URL exists, and `recipe_catalog.rs:260` publishes applicability only for a complete
locator. Nothing enforces it for a new builder.

Verification missed it because `tests/recipes_next_actions.rs` validates recipe templates only;
the runtime builders have no required-key test, and the sentence itself is unguarded.

## Contract and invariants

- Nine canonical tools and three callable compatibility aliases. No new tool, alias, argument
  (advertised or hidden), preset, provider, default, configuration key, or `WarningCode`.
- `next_actions` remains `Vec<AgentNextAction>`; every entry names a canonical tool, has a
  non-empty reason code and a priority in 1..=5, and the list stays capped at `MAX_NEXT_ACTIONS`
  (5).
- `next_actions_omitted` stays an additive numeric total. A new breakdown object is additive and
  must not add an advertised output-schema property or change the `tools/list` fingerprint.
- `filter_payload` never rewrites a pointer to a visible tool and never executes anything.
- `discovery_text()` stays preset-independent unless WP5 records a different decision; hosts own
  hydration policy.
- Stable IDs, sanitization, trust framing, bounds, and the adapter-only dependency flow are
  unchanged.
- No live-network evidence is required; every test remains keyless and offline.

## Work packages

### WP1 — Priority-governed truncation (invariant, S)

Make `sanitize_next_actions` perform a stable ascending sort by `priority` before the
`MAX_NEXT_ACTIONS` cut, so a higher-priority action is never dropped in favor of a lower-priority
one and the output order agrees with the documented priority meaning. Update the function's doc
comment and every document that currently says truncation preserves producer order. Do not change
the drop rules for unknown tools, empty reasons, or the clamp.

Acceptance: a six-action case in insertion order P1, P3, P2 retains the P1 and P2 actions and drops
the P3 action; the existing cap, clamp, and truncation tests stay green; an order-sensitive assert
is updated only where it assumed insertion order and the change is recorded; a test seeds the old
insertion-order cut and fails naming the dropped priority.

### WP2 — Omission accounting (invariant, M)

Keep `next_actions_omitted` as the total number of tool pointers removed. Replace the single
counter in `filter_payload` with counters for `next_actions`, `steps`, `fallbacks`, and
`step_tools`, and add an additive `tool_pointers_omitted` object with those four keys, written
only when something is dropped. Treat an existing `next_actions_omitted` written by projection as
already-counted `next_actions` and add new drops to it rather than replacing it; the breakdown's
`next_actions` carries the same accumulated value. Correct `docs/tool-matrix.md`,
`docs/config.md`, and `architecture/mcp.md` to describe the total, the breakdown, and the
`provider_status` case.

Acceptance: a payload with more than five actions and one hidden action reports the projection drop
plus the preset drop in `next_actions_omitted`, and `tool_pointers_omitted` sums to the total;
`provider_status` under `minimal` reports recipe-step, fallback, and step-tool counts with
`next_actions: 0`; no count appears when nothing drops; no advertised output-schema property and
no fingerprint changes; a test that seeds overwrite semantics fails.

### WP3 — Discovery graph dedupe (infrastructure, S)

Remove the duplicate `fetch` entries from `research_search`, `security_search`, and
`web_search` in `src/mcp/tool_contract.rs`, preserving the intended order. Add an in-crate test
that every `related_tools` and `next_tools` entry is unique and names a canonical tool.

Acceptance: no graph array contains a duplicate; the new test fails naming the tool and the entry
when a duplicate is seeded; `discovery_text()` for `web_search` contains one `fetch` edge from
`next_tools` while its related set keeps `repo_search`, `research_search`, and
`security_search`; no unrelated discovery text changes.

### WP4 — Nine-tool contract prose (invariant, S)

Correct the seven "ten" claims in `architecture/codegg-contract.md` and the "10 tool definitions"
claim in `skills/eggsearch-architecture/SKILL.md`, using nine tools plus three callable aliases
where the scope needs the aliases named. Add a focused guard in `tests/docs_tool_names.rs` that
rejects `ten stable tools`, `ten MCP tools`, and `10 tool definitions` in the scanned contract
documents and that skill file; the guard fails closed and names the file and line.

Acceptance: no stale count phrase remains in the named files; the guard fails when a phrase is
seeded and passes on the corrected tree; the §1 table and the registry still derive nine.

### WP5 — Pointer-filter coverage (infrastructure, M)

Add `recommended_actions` to the entry-key list in `filter_value`, so
`evidence_gaps[].recommended_actions` is filtered and counted like `next_actions`. Make
`retain_tool_entries` drop an entry without a string `tool` (and count it) instead of retaining
it; make `retain_tool_names` drop a non-string entry the same way. Record the discovery-text
decision in `architecture/mcp.md` and `docs/tool-matrix.md`: `discovery_text()` is registry
metadata independent of the active preset, and hosts must apply the preset before hydration. Do not
add a preset-aware discovery API in this milestone.

Acceptance: under `minimal` and `research`, an `evidence_gaps[].recommended_actions` entry
naming a hidden tool is removed and counted; a tool-less entry in `next_actions` or
`recommended_actions` is removed and counted; the four existing pointer shapes keep their current
behavior; the docs state the preset-independent scope; the closure record names any compatibility
effect on a documented workflow.

### WP6 — Executable-template claim (invariant, S)

Correct `architecture/mcp.md:465` to describe the guarantee as producer discipline enforced by a
test over the built-in builders, not by `sanitize_next_actions` or `bind_next_actions`. Extend
`next_action_template_keys_are_valid_for_target_tool` in `tests/recipes_next_actions.rs` to every
runtime builder reachable from the public API, and use the existing private unit module for
`knowledge_brief`'s builder. Do not add a runtime validator or a per-tool required-key table.

Acceptance: the revised sentence matches what the code enforces; the extended test fails when a
`fetch` builder loses `items` or a `security_search` applicability action loses `package`;
no new runtime dependency or production validation path is added.

### WP7 — Verification and closure (invariant, S)

Add the regression tests and negative controls for WP1 through WP6, run the focused suites and the
canonical gate, update the affected documents, and write the closure record.

Acceptance: the focused suites and `make check` pass on the exact candidate; every negative control
fails for the reason the plan names; the closure record carries the six-row requirement-to-evidence
matrix; the registry and addendum report `closed` in the same change; no predecessor closure record
is modified.

## Ordering and dependencies

WP3 and WP4 are mechanical and independent; land them first to keep the diff reviewable. WP1 then
WP2, because both change the response contract and WP1 changes the order WP2 counts. WP5 follows
WP2 because both touch `filter_payload`. WP6 is documentation and test-only. WP7 runs last.

Dependencies: hard — none. Interface — consolidation M005 (progressive-disclosure contract, closed)
and M007 (decomposition and overlap ratchet, closed); succession M004 (nine-tool surface, closed);
ADR-0016 (aliases stay callable and unadvertised); ADR-0022 (nine-tool count). Soft — none.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test recipes_next_actions
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_http
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test research_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

The baseline registration tree currently passes the first, second, third, and fourth focused suites
(four targets, exit 0) without the new tests.

## Acceptance criteria

- A capped `next_actions` list keeps the highest-priority entries and drops the lowest, and the
  output order is non-decreasing by priority.
- `next_actions_omitted` is a total that sums projection and preset drops; the breakdown matches
  it; `provider_status` reports its recipe pointers without claiming `next_actions` were dropped.
- No duplicate edge exists in any `related_tools` or `next_tools` array.
- No `ten stable tools`, `ten MCP tools`, or `10 tool definitions` claim remains in the named
  documents, and a guard prevents recurrence.
- `recommended_actions` and tool-less entries are filtered and counted under every non-`full`
  preset.
- The architecture sentence about executable templates matches the enforcement, and the runtime
  builders are covered by a required-key test.
- `make check` passes on the exact candidate with no advertised-schema or fingerprint change.

## Stop conditions and non-goals

Stop and return a decision if sorting in `sanitize_next_actions` changes a pinned fixture beyond
ordering; if `tool_pointers_omitted` would need an advertised output-schema property or a
fingerprint re-pin; if filtering `recommended_actions` would drop a pointer a documented workflow
relies on; or if preset-scoped discovery text would require a new public API.

Non-goals: adding a tool, alias, argument, preset, provider, default, configuration key, or
`WarningCode`; changing `MAX_NEXT_ACTIONS`; changing the sanitizer's unknown-tool or empty-reason
drop rules beyond ordering; reworking `discovery_text()` into a preset-aware index; adding a
runtime template validator; changing trust, sanitization, bounds, or stable IDs; touching archived
plans or predecessor closure records; live-network evidence.

## Closure evidence

`plans/closure/mcp-tool-surface/005-status.md` must record the exact candidate SHA, the six-row
requirement-to-evidence matrix (F1–F6), the focused suite results, `make check`, the negative
controls, the documentation diff, confirmation that no advertised schema or fingerprint moved, and
confirmation that no predecessor closure record was modified. The closure commit also updates
`plans/subsystems/mcp-tool-surface-corrective-addendum.md` and the registry rows in the same
change.

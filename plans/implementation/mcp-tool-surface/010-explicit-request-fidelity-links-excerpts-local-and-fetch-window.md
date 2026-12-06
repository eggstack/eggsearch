# M010 — Explicit-Request Fidelity: Dropped Links, Unmet Excerpt Demand, Silent Local Search, and the Item Window

Status: active
Date: 2026-12-06
Owner: MCP tool-surface request fidelity (`fetch` web items, `web_search` excerpts, `repo_search` local scope)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `f4ffdb4` plus the uncommitted M008 candidate working tree, the tree the
2026-12-06 agent trial built and drove (`agent-trial-r4`).
Predecessors (closed, not reopened): M007 and M008. This plan extends their requirements and does
not withdraw an acceptance criterion.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M010. Registered by
the 2026-12-06 agent trial, which exercised every advertised control a normal agent would reach
for and compared what the caller asked for with what the response returned. Evidence:
`~/eggsearch-evidence/2026-12-06/agent-trial-r4/` (`step1` through `step11`).

## Long-term requirements

- `plans/000-long-term-specification.md` §7: a response must not silently drop an explicit caller
  request; a capability that cannot be met is reported, not ignored.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a requested capability, a satisfied
  capability, and an unavailable capability keep distinct names.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (tool-surface discovery and advertisement).
- ADR-0022 (response and warning contract).

## Primary class

Corrective: caller-visible request fidelity. Every finding was reproduced with a schema-valid
input built from `tools/list`; none depends on a provider block or a non-default configuration.
The `brave` challenge page observed in the same probes is upstream and excluded.

## Objective

Make four explicit requests either honored or reported:

1. `fetch` with `include_links: true` returns links (bounded) instead of a silent omission.
2. `web_search` with `excerpt_count > 0` either returns excerpts or warns that none were supplied.
3. `repo_search` with `include_local: true` either searches the local workspace or warns that no
   backend is enabled.
4. The `fetch` item window reports a window and a past-end page distinctly, and never as content
   truncation.

## Readiness

- Hard dependencies: none. M007 and M008 are `closed`.
- All four paths already exist and are projected; this plan changes selection and classification,
  not the transport or the planner.
- No ADR is needed: one new warning code pair and one projection rule change are additive.

## Current implementation evidence at the baseline

### F1 — `include_links: true` is dropped by the compact projection

Probe `50-links-compact` (`step11`): `fetch` with a web item for `https://www.rust-lang.org/`,
`max_chars: 400`, `include_links: true`, and no `response_detail` (so compact). 233 ms, 3,416
bytes. The response reports `links_seen: 35`, `links: null`, and
`links_omitted_in_compact: true`.

Probe `51-links-standard` (`step11`): the identical request with `response_detail: "standard"`
returns 35 links in 7,709 bytes.

Probe `49-web-include-links` (`step10`) on `https://example.com/` reports `links_seen: 0`, which is
correct: the page has no anchors (confirmed with `curl` in the same session).

Code: the compact projection in `src/mcp/projection.rs` clears `links` and sets
`links_omitted_in_compact` without consulting the per-item request. The schema describes
`include_links` as whether to include extracted links, so the caller is entitled to expect them.
This is a silent override of an explicit request, not an economy default.

### F2 — `excerpt_count` is a no-op on every keyless provider

Probe `06-web-search-controlled` (`step2`): `web_search` with `excerpt_count: 2`, `intent: "code"`,
`include_domains: ["docs.rs", "github.com"]`, `max_results: 4`. 4,190 ms, 8,421 bytes, `isError:
false`. All four cards carry no `excerpts` key; `snippet` lengths are 183-282 characters. The
payload reports `excerpt_economy: {admitted_count: 4, budget_chars: 4000, clipped_count: 0, ...}`
and no warning that excerpt demand could not be met.

Code: only `brave_api`, `exa`, and `firecrawl_developer` populate `SourceExcerpt`
(`src/meta/engines/brave_api.rs:238`, `exa.rs:213`, `firecrawl_developer.rs:212`). Every HTML
engine returns `excerpts: Vec::new()`. `src/meta/adapter/web.rs:626` only clears excerpts when the
demand is zero; nothing reports an unmet demand. On a default keyless install the control is
therefore accepted, validated, and inert.

### F3 — `include_local: true` is ignored with no local backend

Probe `05-repo-search-local` (`step2`): `repo_search` with `query: "retry backoff"` and
`include_local: true`. 13,137 ms, 34,324 bytes, `mode: "repo_metasearch"`,
`providers_queried: ["duckduckgo", "yahoo"]`, seven remote groups, and four warnings (issue and
release native-provider fallbacks, generic untrusted context, and a `brave` cooldown). None mentions
the local workspace. `provider_status` in the same trial reports `local_workspace` with
`routable: false` and `skip_code: "disabled_by_user"`.

Code: `LocalConfig.enabled` defaults to `false` (`src/core/local.rs:26-33`), and
`src/meta/adapter/repo.rs:189` runs local search only inside
`if let Some(backend) ... if backend.is_enabled() && req.include_local_enabled()`. There is no else
branch and no warning, so a request for local evidence returns remote evidence with no signal.
This is a trust defect: the caller believes its working tree was searched.

### F4 — The item window reports itself as content truncation, and a past-end page succeeds silently

Probes `31-fetch-offset` (`step6`) and `35`-`38` (`step8`):

- One web item with `offset: 3, limit: 2` returns `results: []`, `fetched: 0`, `failed: 0`,
  `item_from: 1`, `item_to: 1`, `item_total: 1`, and
  `fetch_content_truncated: requested 1 items, processing 0 from index 1 (batch_max_items=8)`.
- Three web items with `offset: 0/1/2, limit: 1` return item 0/1/2 respectively and each carries
  `fetch_content_truncated`, even though every returned item is complete.
- Three web items with `offset: 9` returns `item_from: 3`, `item_to: 3`, `results: []`, `ok: true`.

Code: the window warning is built from `BATCH_ITEM_COUNT_TRUNCATED`
(`src/mcp/tools/batch_fetch.rs:10`) and `push_brief_warning` maps brief-mode clipping to the same
`WarningCode::FetchContentTruncated` (`src/mcp/projection.rs`). The code therefore means at least
three different things: page text clipped, brief payload clipped, and request items omitted by the
window. The request-level `offset` and `limit` properties carry no schema description, so the
zero-based half-open window and the `item_from`/`item_to` keys are undocumented; the item-level
`offset` is a different thing (a character offset into the web document) and is documented.

## Invariants that must not regress

- Compact remains the default detail; a caller that does not ask for links still gets no links.
- Link lists stay bounded and sorted, and `links_truncated` keeps its meaning.
- Excerpt demand remains opt-in (0-3) and snippets remain the default passage text.
- Local evidence keeps `local_trusted` provenance and the existing local-workspace budget and
  matching rules.
- `fetch_content_truncated` keeps its page-text meaning.
- No new tool, alias, advertised argument, provider, preset, config key, or default.
- `tools/list` stays byte-identical: `offset`/`limit` descriptions change only in M011, which owns
  the schema budget.

## In scope

- Compact honoring an explicit `include_links: true` with a bounded link list.
- A warning when excerpt demand cannot be met by the selected providers.
- A warning when `include_local` is requested without an enabled backend, and a description note
  that local search is opt-in configuration.
- Two additive warning codes for the item window and a past-end page, plus response documentation.
- Tests, documentation, registry, and addendum records.

## Out of scope

- Any change to the default detail level, the link cap, or the excerpt cap.
- Any change to local indexing, matching, scoring, or trust.
- Any change to `fetch` item shapes or transport safety.
- The request-level schema descriptions (M011) and the deadline/site findings (M009).
- Reopening M007 or M008.

## Required production changes

### WP1 — Honor an explicit link request in compact (invariant, M)

- Thread the per-item `include_links` request into the compact projection.
- When it is true, keep up to a bounded number of links (the existing cap is acceptable), set
  `links_truncated` when clipped, and do not set `links_omitted_in_compact`.
- When it is absent or false, keep today's omission and the `links_omitted_in_compact` marker.

Acceptance evidence: compact with `include_links: true` returns a non-empty bounded `links` array
and no `links_omitted_in_compact`; compact without it still omits links; `standard` is unchanged.
Negative control: the current tree returns `links: null` for the explicit request.

### WP2 — Report unmet excerpt demand (invariant, S)

- After aggregation, when `excerpt_count > 0` and no admitted card carries excerpts, emit
  `web_search_excerpts_unavailable: excerpt demand was requested but no selected provider returned
  excerpts; snippets remain the only bounded passage text`.
- Do not error, do not add a provider capability flag, and do not change `excerpt_economy`.
- Keep the warning out when at least one card carries excerpts.

Acceptance evidence: the keyless probe warns and still returns cards; a mock engine that populates
excerpts returns them with no warning.

### WP3 — Report an unavailable local workspace (invariant, S)

- In `src/meta/adapter/repo.rs`, when `req.include_local_enabled()` is true and no enabled backend
  exists, push `local_workspace_unavailable: no enabled local workspace backend; configure
  [local] enabled and roots to search the working tree`.
- Do not fail the search; remote results remain valid.
- The advertised-description sentence that local search is opt-in configuration lands with M011,
  which owns the `tools/list` byte budget; this plan keeps the schema unchanged.

Acceptance evidence: the default-config probe carries the warning; a configured mock workspace
returns local results and no warning.

### WP4 — Distinguish the item window from truncation (invariant, M)

- Add `WarningCode::FetchItemsWindowed` (`fetch_items_windowed`) for a request whose window omits
  items, and `WarningCode::FetchOffsetPastEnd` (`fetch_offset_past_end`) for an offset at or past
  `item_total`.
- Stop emitting `fetch_content_truncated` for both cases; keep it for clipped text and brief
  projection.
- Always include `item_from`, `item_to`, and `item_total` for a windowed request; keep the zero-based
  half-open convention and state it in the schema and in `docs/tool-matrix.md`.
- Keep a past-end page `ok: true` with empty `results` (pagination can end), but make the warning
  say the offset is past the end and name the valid range.

Acceptance evidence: `31` returns `fetch_offset_past_end`; `35`-`37` return
`fetch_items_windowed`; none returns `fetch_content_truncated`; a clipped-text probe still does.

### WP5 — Verification and records (S)

Run the focused suites and `make check`, re-take the four probes, write the closure record, and
update the registry and addendum in the same change.

## Ordering and dependencies

WP1, WP2, WP3, and WP4 are independent. WP5 runs last. M011 owns the schema-description budget and
the `offset`/`limit` descriptions; land M011's descriptions with M010's behavior or immediately
after, and do not duplicate the text.

## Failure, timeout, and recovery semantics

- Unmet excerpt demand and an unavailable local workspace are reports, not retries.
- A link list over the cap truncates and marks `links_truncated`; it never fails the fetch.
- A past-end window returns an empty page, not an error, so pagination terminates predictably.
- A provider that fails during a windowed request keeps the existing per-item `ok`/`error` shape.

## Compatibility and migration

- Two additive warning codes. Consumers that treated `fetch_content_truncated` as a window signal
  must switch; the release note names the replacement.
- Compact responses that requested links grow; responses that did not are unchanged.
- Two new warnings appear on requests that previously returned silently; no field is removed.
- No config migration.

## Required tests

- `tests/web_fetch_integration.rs`: compact link retention, unchanged omission, window codes,
  past-end code, and text clipping still coded as truncation.
- `tests/web_search_integration.rs`: unmet and met excerpt demand.
- `tests/repo_workflow.rs`: local-unavailable warning and configured-workspace behavior.
- `tests/mcp_tool_contract.rs`: the new codes are classified and documented.
- `tests/static_guards.rs` if the warning inventory is enumerated there.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Re-take the probes with the retained driver and the existing `calls-9.json` through
`calls-11.json` in `~/eggsearch-evidence/2026-12-06/agent-trial-r4/`.

## Documentation updates

- `docs/tool-matrix.md`: `include_links`, `excerpt_count`, `include_local`, and the window keys and
  codes.
- `architecture/fetch.md`: link retention rule and window classification.
- `architecture/mcp.md`: warning-code meanings.
- `docs/local-workspace.md` (or the local-workspace section of `docs/config.md`): local search is
  opt-in and what happens when it is requested without a backend.
- `plans/registry.md` and the addendum at action and closure time.

## Acceptance criteria

1. Compact honors an explicit `include_links: true` and still omits links when not requested.
2. `excerpt_count > 0` on a keyless install emits `web_search_excerpts_unavailable` and remains
   `isError: false`.
3. `include_local: true` without an enabled backend emits `local_workspace_unavailable`; a
   configured workspace still returns local results.
4. Windowed requests emit `fetch_items_windowed`; a past-end offset emits `fetch_offset_past_end`;
   neither emits `fetch_content_truncated`; clipped text still does.
5. `item_from`, `item_to`, and `item_total` are documented as zero-based half-open.
6. The four probes' before/after figures are recorded with call labels.
7. `make check` is green; focused suites pass keyless and offline.

## Stop conditions and non-goals

- Stop if honoring links in compact would exceed a documented response budget even at the cap;
  then emit a warning naming `response_detail: "standard"` instead, and record the substitution.
- Stop if the local-workspace warning would fire when a backend exists but is merely idle.
- Do not add a provider capability flag for excerpts in this plan.
- Do not change defaults or add arguments.
- Do not reopen M007 or M008.

## Known limitations recorded at registration

- The excerpt warning is response-derived. A provider that supports excerpts but returns none for a
  particular query also triggers it; the message says no provider returned excerpts, which remains
  true.
- `include_local` stays a best-effort enrichment; a configured but empty workspace can still return
  no local results.
- Link retention in compact is capped; a caller needing every link must use `standard`.

## Closure evidence

`plans/closure/mcp-tool-surface/010-status.md` with the WP table, the finding-to-evidence matrix,
suite counts, the `make check` figure, the four before/after probe pairs, negative controls, and
any measured caveat. Registry and addendum move in the same change.

## Handoff notes

- Read `plans/closure/mcp-tool-surface/007-status.md` and `008-status.md` first; the projection
  rules and the no-new-code stance are recorded there, and this plan departs from the latter
  deliberately for two window codes.
- Keep the request-level `offset`/`limit` and the item-level `offset` distinct in every message and
  test name.
- Do not reuse `fetch_content_truncated` for the window, even as a temporary measure; that is the
  defect.
- Cite `agent-trial-r4` call labels and byte figures; do not restate M007/M008 measurements.

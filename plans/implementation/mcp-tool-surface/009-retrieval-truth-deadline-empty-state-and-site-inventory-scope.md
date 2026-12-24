# M009 — Retrieval-Truth Correctives: the Knowledge-Brief Deadline Empty State and Site-Inventory Scope

Status: closed
Date: 2026-12-06
Owner: MCP tool-surface retrieval truth (`knowledge_brief` empty states, `fetch` site inventory)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `f4ffdb4` plus the uncommitted M008 candidate working tree. The 2026-12-06
agent trial built `target/debug/eggsearch` from that tree (`cargo build --locked --bin eggsearch`,
up to date, 0.54 s) and ran it over stdio with the default configuration.
Predecessors (closed, not reopened): M007
(`plans/implementation/mcp-tool-surface/007-agent-trial-default-path-and-context-economy-correctives.md`,
closure `plans/closure/mcp-tool-surface/007-status.md`) and M008
(`plans/implementation/mcp-tool-surface/008-m007-residual-warning-view-site-inventory-and-empty-state-correctives.md`,
closure `plans/closure/mcp-tool-surface/008-status.md`). This plan extends their requirements and
does not withdraw any acceptance criterion they recorded.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M009 of that
addendum. It was registered by the 2026-12-06 agent trial (`agent-trial-r4`), which drove all
nine advertised tools from their `tools/list` schemas on real tasks, executed returned
`next_actions` and `suggested_fetches` templates verbatim, and pushed real source cards through
`build_evidence_bundle`. Evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r4/` (`step1`
through `step11`, plus `list/tools_list.json`).

## Long-term requirements

- `plans/000-long-term-specification.md` §7: an agent-facing tool reports what it did, what it
  could not do, and why; an absence is never fabricated and never misattributed.
- `plans/001-terminology-and-domain-model.md` §§1, 3: evidence, absence, and coverage are distinct
  concepts and keep distinct names.
- `plans/002-long-term-roadmap.md`: bounded, deterministic retrieval with honest empty states.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (tool-surface discovery and advertisement).
- ADR-0022 (response and warning contract).
- ADR-0029 (cutoff upper bounds) — unchanged; this plan does not touch the ladder.

## Primary class

Corrective: response-truth defects on the agent-facing surface. Both findings were observed
through the advertised surface with valid inputs; neither is an upstream provider failure. In the
trial, `brave` and `startpage` challenge pages were upstream blocks and are not counted here.

## Objective

Make two tool responses state the truth about what happened:

1. When `knowledge_brief` exhausts its aggregate retrieval budget before it can compare dated
   evidence, say so, and stop reporting the outcome as an absence of dated sources.
2. When `fetch` is given a path-scoped site entry, return a site inventory scoped to that path (or
   an explicit empty state), instead of an unrelated domain-wide sitemap slice.

## Readiness

- Hard dependencies: none. M007 and M008 are `closed`.
- The two surfaces are stable and already projected: `coverage.empty_state_reason`
  (`src/meta/knowledge_delta/execute.rs`) and `site_map` (`src/fetch/site_map.rs`).
- No unresolved design decision requires an ADR: both changes are additive field values and
  selection rules inside existing contracts.

## Current implementation evidence at the baseline

### F1 — A deadline-exhausted brief reports `no_dated_sources`, and its own counter contradicts its warning

Probe `15-knowledge-brief` (`step4/15-knowledge-brief.json`): `knowledge_brief` with
`topic: "rust async runtime changes"`, `model_id: "gpt-4.1"`, `max_items: 5`, default refresh
(live). 15,011 ms, 3,932 bytes, `isError: false`. The payload carries:

- `coverage.empty_state_reason: "no_dated_sources"`
- `coverage.fetch_candidates: 5`, `fetch_attempted: 0`, `fetch_invoked: false`
- `warnings` including `knowledge_brief aggregate deadline interrupted live retrieval` and
  `knowledge_brief aggregate deadline reached before source fetch`
- `knowledge_brief_no_dated_sources: selected live cards contain no parseable provider-declared
  publication timestamp`
- `retrieval_summary.deadline_interrupted_count: 0` while `attempted_job_count: 5` and
  `completed_job_count: 3`

Probe `25-kb-max-items` (`step6`) reproduces the same warning pair with
`empty_state_reason: "no_cutoff_resolved"` when no cutoff resolves, which is correct. The defect
is specific to the resolved-cutoff path.

Code: `src/meta/knowledge_delta/execute.rs` pushes the interrupt warning and breaks without
recording an attempt (`:176-190`), and pushes the before-fetch warning at `:277` and `:325` without
recording one either. `build_retrieval_summary_from_attempts` can therefore never count those
interruptions. The empty-state selection at `:467-484` special-cases only `zero_provider_live`;
every other live case falls through to the date-accounting reasons, whose warning describes the
cards rather than the interrupted retrieval.

Why this is wrong, not merely terse: the same object says retrieval was interrupted and that zero
attempts were interrupted; it then tells the caller that the selected cards carry no dated
timestamp, while the fetch pass that exists to read document dates never ran. An agent reading
`no_dated_sources` concludes that no dated evidence exists, which is the one claim the tool is
required not to make. The M007 criterion for this path only required a non-error envelope
(`plans/closure/mcp-tool-surface/007-status.md:17`, `:33`), so this is a new empty-state defect,
not an unmet M007 acceptance line.

### F2 — A path-scoped site entry returns a domain-wide sitemap slice

Probe `09-fetch-site` (`step3`): `fetch` with
`items: {type: "site", url: "https://docs.rs/reqwest/latest/reqwest/", limit: 25}`. 667 ms,
3,810 bytes, `ok: true`. The payload reports `site_map.origin: "https://docs.rs"`,
`counts: {sitemap: 25, link: 0, total: 25}`, `sitemap_index_used: true`, `truncated: true`, and 25
URLs beginning `https://docs.rs/abac...` — other crates, unrelated to the requested `/reqwest/`
path. No field says the entry path was ignored.

Comparison probes `10-site-path-scoped` and `11-site-root` (same `step4`) show the other path:
when no sitemap is used, entry-page link discovery returns same-site URLs (11 for
`https://www.rust-lang.org/learn`, 16 for `https://www.rust-lang.org/`). The sitemap branch is the
one that loses the path.

Code: `src/fetch/site_map.rs` admits candidates against the entry origin (or its `www.` twin)
and never compares the candidate path with the entry path. M008 deliberately made `origin` the
entry origin and the twin admissible; this plan does not change either rule.

### F3 — An empty site inventory carries no reason

Probes `12-site-no-sitemap` and `48-site-example-explicit` (`step4`, `step10`):
`fetch` with `items: {type: "site", url: "https://example.com/", limit: 10}` and, in the second
probe, `link_discovery: true`. Both return `ok: true`, 632 bytes, `urls: []`, every count zero, and
no warning.

Zero is correct here: `curl https://example.com/` in the same session shows the current page has
no `<a href>` at all. The defect is that the payload cannot be distinguished from a parse break, a
blocked page, a robots refusal, or an all-cross-origin page. The caller is left to guess, which
the project's four-outcome rule for scraped evidence already forbids for engines.

## Invariants that must not regress

- `site_map.origin` remains the origin the caller asked for (M008).
- www/apex twin admission and `include_subdomains` behavior stay as M008 delivered them.
- `site_map` keeps sorted, deterministic URL order; duplicates and cross-origin skips stay counted.
- The `knowledge_brief` cutoff ladder, `cutoff_policy`, `model_resolution`, and
  `not_evidence_of_absence` semantics are untouched.
- `RetrievalFailed` remains the zero-provider reason; `NoCutoffResolved` remains the no-cutoff
  reason and keeps the `cutoff_override` hint.
- No new MCP tool, alias, advertised argument, provider, config key, or default.
- The `tools/list` fingerprint stays byte-identical: this plan changes response values, not the
  advertised schema.

## In scope

- One additive `coverage.empty_state_reason` value for aggregate-deadline exhaustion, with its
  `knowledge_brief_<reason>:` warning and a summary counter that agrees with the warning.
- Entry-path scoping for sitemap-derived site-inventory candidates, with a documented fallback.
- One additive `site_map.empty_state_reason` value set and its warning.
- Tests, documentation, and the registry/addendum records for both.

## Out of scope

- Any change to the cutoff ladder, date parsing, delta packaging, or `max_items`/`max_chars`.
- Any change to which providers are selected, ranking, or the search budget itself.
- Any change to `site_map.origin`, the twin rule, the URL limit, or fetch safety.
- `fetch` link handling and excerpt demand (M010). Error and description surfaces (M011).
- Reopening M007 or M008, or editing their closure records.

## Required production changes

### WP1 — Name deadline exhaustion in the brief empty state (invariant, M)

- Add `EmptyStateReason::RetrievalDeadlineExhausted` with wire value
  `retrieval_deadline_exhausted` in `src/meta/knowledge_delta/plan.rs`.
- Select it in `src/meta/knowledge_delta/execute.rs` after the zero-provider and no-cutoff checks,
  when the aggregate deadline was exhausted, a cutoff resolved, the refresh searched live, and no
  delta candidates exist.
- Record each deadline interruption so `retrieval_summary.deadline_interrupted_count` equals the
  number of warnings that say an interruption happened (or, if the summary is built from attempts,
  push a synthetic interrupted attempt for the planned subquery that was cut off).
- Add the warning through the existing `knowledge_brief_<reason>: ...` convention, naming the
  aggregate budget in force and stating that the absence is not evidence of no developments.
- Keep `budget_exhausted` and `not_evidence_of_absence` unchanged.

Acceptance evidence: a deterministic test whose adapter does not complete within the aggregate
budget returns `retrieval_deadline_exhausted`, `deadline_interrupted_count >= 1`, the matching
warning, and `not_evidence_of_absence: true`. A negative control with the current selection returns
`no_dated_sources`.

### WP2 — Scope sitemap candidates to the entry path (invariant, M)

- In `src/fetch/site_map.rs`, derive a path scope from the entry URL when its path is deeper than
  `/`. Admit sitemap candidates only under that prefix, and record the scope in the payload.
- When the filtered sitemap set is empty, fall back to the existing bounded entry-page link
  discovery and use its result (still origin- and twin-bounded).
- Keep root-entry behavior byte-identical: a `/` entry has no path scope and uses the sitemap as
  today.
- Report `site_map.scope` (the prefix used, or `null` for a root entry) so the caller can see what
  was applied.

Acceptance evidence: a `docs.rs`-shaped fixture with a sitemap whose entries lie outside
`/reqwest/` returns zero unrelated URLs; the same fixture at `/` still returns the full slice; a
path whose prefix matches returns only those entries. Negative control: the current code returns
the unrelated set.

### WP3 — Give an empty inventory a reason (polish, S)

- Add `site_map.empty_state_reason` for `total: 0`, with values that distinguish at least:
  `no_links_found` (entry read succeeded, no admissible links), `all_links_cross_origin`,
  `sitemap_empty`, `entry_unavailable`, and `parse_break`.
- Emit a matching `site_map_<reason>: ...` warning and keep `ok: true` where the read succeeded.
- Count what was examined so the reason is auditable (for example the number of anchors seen).

Acceptance evidence: `example.com` returns `no_links_found` and stays `ok: true`; a page with only
cross-origin anchors returns `all_links_cross_origin`; a 404 entry returns `entry_unavailable`.

### WP4 — Verification and records (S)

Run the focused suites and `make check`, re-take the live probes against the same driver and
calls, write `plans/closure/mcp-tool-surface/009-status.md`, and update the registry and the
addendum in the same change.

## Ordering and dependencies

WP1 and WP3 are independent; WP2 precedes WP3 because the empty-state reason must describe the
scoped candidate set, not the unscoped one. WP4 runs last. No work package depends on M010 or
M011.

## Failure, timeout, and recovery semantics

- The deadline reason is a report, not a retry: it must not lengthen the budget or retry a
  provider. The existing `timeout_ms` cap remains the only budget control.
- A sitemap fetch failure, robots refusal, or parse break keeps the current `ok`-with-warning
  behavior and maps to `entry_unavailable` or `parse_break`; it never becomes a tool error when
  the entry read succeeded.
- A path-scoped entry with an empty prefix result must not error; it returns an empty inventory
  with a reason.

## Compatibility and migration

- Additive enum value and additive `site_map` fields. No existing value is renamed or removed.
- `site_map.origin` is unchanged, so hosts that key on it keep working.
- A caller that relied on receiving unrelated sitemap URLs for a path entry now receives scoped
  URLs; this is the intended correction and is recorded in the release notes.
- No config migration.

## Required tests

- `tests/knowledge_delta_brief.rs`: deadline-exhausted reason, counter agreement, warning text,
  and the negative control.
- `tests/site_map.rs`: path scope on a sitemap fixture, root-entry parity, filtered-empty fallback,
  and the empty-state reasons.
- `tests/mcp_projection.rs` only if a projected field is added; otherwise none.
- `tests/static_guards.rs` for any new enum/documentation claim that the existing guards cover.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Re-take the live probes with the retained driver:

```bash
python3 ~/eggsearch-evidence/2026-12-06/agent-trial-r4/driver.py \
  target/debug/eggsearch calls-4.json ~/eggsearch-evidence/2026-12-06/agent-trial-r4/step4
```

## Documentation updates

- `docs/tool-matrix.md`: the `knowledge_brief` reason list and the `site_map` shape and reasons.
- `docs/knowledge-delta-cutoffs.md`: the deadline reason and the counter rule.
- `architecture/research.md`: the brief empty-state selection order.
- `architecture/fetch.md`: path scoping for sitemap candidates and the empty-state reasons.
- `plans/registry.md` and `plans/subsystems/mcp-tool-surface-corrective-addendum.md` at action and
  closure time.

## Acceptance criteria

1. A deadline-exhausted brief with a resolved cutoff reports
   `empty_state_reason: "retrieval_deadline_exhausted"`, a matching warning, and
   `deadline_interrupted_count >= 1`; it never reports `no_dated_sources` for that case.
2. A zero-provider brief still reports `retrieval_failed`, and a no-cutoff brief still reports
   `no_cutoff_resolved`.
3. A path-scoped site entry on a sitemap domain returns only URLs under the entry path; when none
   exist it falls back to link discovery and reports the scope.
4. A root-entry site request is unchanged against the retained `11-site-root` payload.
5. An empty inventory carries an accurate `empty_state_reason` and remains `ok: true` for a
   successful read.
6. The `tools/list` surface is byte-identical to `3a43c6c70ebf343d37fcf38a4952fa5dadb8a89bb11fd102df11d4765739270f`.
7. `make check` is green, and the focused suites pass keyless and offline.

## Stop conditions and non-goals

- Stop if a fix requires changing `site_map.origin`, the twin rule, or the cutoff ladder.
- Stop if a deadline reason cannot be selected without altering the delta package or the
  `not_evidence_of_absence` flag.
- Do not add a tool, alias, advertised argument, provider, preset, config key, or default.
- Do not add a `WarningCode`; use the `knowledge_brief_<reason>:` and `site_map_<reason>:` string
  conventions established by M008.
- Do not reopen M007 or M008 or edit their closure records.

## Known limitations recorded at registration

- The aggregate deadline is one budget for search plus fetch; a slow provider can still consume it
  and produce the new reason. This plan reports that honestly; it does not rebalance the budget.
- Path scoping is a lexical prefix comparison on normalized paths. A site whose sitemap uses a
  different path shape (for example, version aliases) may return an empty scoped inventory with a
  reason instead of a guess.
- `empty_state_reason` remains a closed enum; a future retrieval mode needs a new value and a new
  plan.

## Closure evidence

`plans/closure/mcp-tool-surface/009-status.md`, containing: the four WP rows with file:line
anchors, the requirement-to-evidence matrix, the focused-suite counts, the `make check` figure,
the live before/after table from `agent-trial-r4` and its re-take, the negative controls, and any
measured caveat. The registry and addendum move in the same change.

## Handoff notes

- Read `plans/closure/mcp-tool-surface/008-status.md` first; its known limitations and its
  `retrieval_failed` precedent constrain this plan.
- The deadline branch is small but sits in a long function; make the selection explicit at the
  call site rather than growing `empty_state_reason()` again (M008 precedent).
- The site-map path scope belongs in candidate admission, not in the sitemap parser, so link
  discovery and sitemap discovery share one gate.
- Record every measured figure with its call label and file; do not restate M007 or M008 figures
  under a different measurement convention.

# M012 — Fetch Retrieval Truth: Sitemap Read Truncation and Character-Budget Degradation

Status: closed
Date: 2026-12-06
Owner: MCP tool-surface fetch retrieval truth
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `49139fd` (`release/v0.4.5`, M009, M010, and M011 closed), the tree the
2026-12-06 r7 agent trial built and drove.
Predecessors (closed, not reopened): M009, M010, M011. This plan extends M009's site-inventory
truth requirement and M010's request-fidelity requirement and does not withdraw an acceptance
criterion from either.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M012. Registered by
the 2026-12-06 r7 agent trial, which used the nine advertised tools the way a normal agent does:
a path-scoped site inventory, an explicitly requested link list under a character cap, an
aggregate budget below the fixed per-item payload, and a cold `cache_only` fetch. Probe labels
below are the `label` field of the retained call records. Evidence:
`~/eggsearch-evidence/2026-12-06/agent-trial-r7/` (`out`, `out2`, `out3`, `out4`, `out5`,
`tools_list.json`, `calls*.json`, `run*.log`).

## Long-term requirements

- `plans/000-long-term-specification.md`: a bounded retrieval result states its bound; a caller
  must be able to tell a complete inventory from a cut one.
- `plans/001-terminology-and-domain-model.md` §§1, 3: truncation, omission, and an empty result
  are distinct outcomes with distinct causes.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (unified fetch discovery and legacy alias compatibility).

## Primary class

Corrective: retrieval-truth defects on the `fetch` surface. Both findings were reproduced with
schema-valid calls on a clean build; neither is an upstream provider failure and neither depends
on a blocked provider.

## Objective

1. Make a sitemap-backed site inventory disclose that a sitemap document was cut by the read cap
   before the requested scope was covered, with a reason code and counts, instead of only the
   overloaded `truncated` flag.
2. Make the character budget shorten content instead of deleting it; charge an explicitly
   requested link list against the caller's budget; and fail loudly when the aggregate budget is
   below the fixed per-item floor rather than returning an empty success.

## Readiness

- Hard dependencies: none. M009, M010, and M011 are `closed`.
- `SiteMapResponse` already carries `empty_state_reason`, `counts`, and `truncated`
  (`src/fetch/site_map.rs:28-43`); this plan adds one reason value and two counters.
- The aggregate budget path already records `degraded_fields` and emits
  `batch_payload_budget_degraded` / `batch_total_budget_exhausted` (`src/mcp/tools/batch_fetch.rs:9-16`,
  `src/mcp/tools/batch_fetch_budget.rs:6+`); this plan changes the ladder and the floor check.
- No schema change is required, so the 34,052-byte `tools/list` pin in
  `tests/mcp_schema_slimming.rs` must not move.

## Current implementation evidence at the baseline

### F1 — A sitemap read cap silently under-reports a scoped inventory

Probe `05-fetch-site`: `fetch` with one site item
`https://kubernetes.io/docs/concepts/workloads/`, limit 25. 2,046 ms, 895 bytes, `isError: false`,
`counts.total: 1`, `counts.out_of_scope_skipped: 410`, `counts.sitemap_entries_seen: 317`,
`counts.sitemap_documents_seen: 8`, `sitemap_index_used: true`, `truncated: true`, no
`empty_state_reason`, and one URL: the entry URL itself.

The scope predicate is correct: `path_is_within_scope` admits the scoped path and everything
beneath it (`src/fetch/site_map.rs:860-867`). The under-report is a read bound.

Measured source document: `https://kubernetes.io/en/sitemap.xml` is 1,062,139 bytes and carries
1,898 `<url>` elements. The first URL under `/docs/concepts/workloads/` begins at byte 75,411.
The first 65,536 bytes contain 44 entries and zero in-scope URLs, because `MAX_SITE_MAP_BYTES` is
64 KiB (`src/fetch/site_map.rs:15`) and the read is cut before the scope appears. With
`MAX_SITE_MAP_READS` at 8 the reader also consumes the sitemap index plus seven sibling language
sitemaps, none of which carry the English scope.

Probe `33-site-subdomains` shows the same effect at a root scope: limit 10 returns ten
`/releases/` URLs, `sitemap_entries_seen: 43`, `truncated: true`, `scope: null`. Limited to the
read prefix, the inventory is a stable alphabetical slice of the sitemap, not a description of
the site.

Code: `truncated` is set by six unrelated causes (`src/fetch/site_map.rs:262`, `:363`, `:421`,
`:436`, `:481`, `:487`), so it cannot tell a caller that the sitemap document itself was cut.
`SiteMapEmptyStateReason` (`:62`) has five values (`no_links_found`, `all_links_cross_origin`,
`sitemap_empty`, `entry_unavailable`, `parse_break`) and none for a read-cap cut. `architecture/fetch.md:221`
documents the scope rule and the five reasons and says nothing about the read cap.

Why M009 missed it: M009's path-scope fixture used a sitemap that fitted inside 64 KiB, so the
scope rule was exercised without the read bound. The r7 scope sits behind a 1.06 MB sitemap.

### F2 — The budget removes content instead of shortening it, and links escape the item cap

Probe `22-fetch-item-maxchars-links`: one web item, `include_links: true`, `max_chars: 800`.
`chars_returned: 8,298`, `payload_chars: 17,578`, `document.text_chars_returned: 297`,
`links: 100`, `link_truncated: true`. The caller asked for 800 characters and received 8,298,
of which roughly 13.9 KB of JSON is the link list. `MAX_LINKS` is 100
(`src/fetch/extract.rs:19`) and is the only bound the link list obeys.

Probe `37-fetch-cap-no-links`: the same URL, `max_chars: 800`, no links. `chars_returned: 1,130`,
text 297, `links: 0`. The cap is not a bound on `chars_returned` even without links, so the
returned count mixes text with envelope fields.

Probe `42-fetch-total-5000`: one web item, `max_total_chars: 5000`. The item is `ok: true`,
`truncated: true`, `payload_chars: 5000`, `chars_returned: 4,249`, and the warning reads
`batch_payload_budget_degraded: ... dropped document,title,text`. The page text the caller asked
for is gone; 4,249 characters of envelope remain. The response is a successful fetch of nothing.

Probe `38-fetch-cap-total`: `max_total_chars: 1500`. Every item is omitted
(`batch_total_budget_exhausted`), `isError: false`, `total_chars_returned: 0`. A legal small
budget therefore produces an empty success. Probe `23-fetch-total-budget` (`max_total_chars: 3000`,
two items) is the honest control: item one fills the budget and item two carries an explicit
omission error. The defect is the sub-floor case and the degradation order, not the accounting.

Code: `truncate_batch_result_to_budget_for_detail` (`src/mcp/tools/batch_fetch.rs:1009+`) drops
whole fields in a fixed order and delegates to `omit_batch_result_for_budget` when no drop frees
enough; `enforce_projected_batch_total_budget` (`src/mcp/tools/batch_fetch_budget.rs:6+`) calls it
with `ResponseDetail::Diagnostic`. The ladder prefers removing the payload over reducing it.

## Invariants that must not regress

- Sitemap I/O stays bounded: at most 64 KiB per document and at most 8 documents
  (`src/fetch/site_map.rs:15-16`); this plan does not raise either bound.
- No new tool, advertised argument, provider, preset, config key, or default.
- `tools/list` stays at 33,994 bytes and the pinned sha; the schema does not change.
- `truncated` keeps its current meaning; new disclosure is additive.
- The legacy `batch_fetch` and `repo_fetch` request shapes keep working.
- Deterministic ordering of admitted URLs is preserved.

## In scope

- A truncation reason and counters for the site inventory.
- Budget semantics: shorten text and repo lines to the remaining budget, charge links against the
  item budget, report content-level truncation distinctly, and reject a below-floor aggregate
  budget before dispatch.
- Tests, documentation, registry, and addendum records.

## Out of scope

- Raising `MAX_SITE_MAP_BYTES`, `MAX_SITE_MAP_READS`, or `MAX_LINKS`.
- Following sitemap indexes further, language selection, or sitemap prioritisation.
- Any change to the scope predicate, origin trust, or sitemap parsing.
- The warning-shape, repair-metadata, cutoff-schema, and span-enum findings; those are M013.
- Reopening M009, M010, or M011.

## Required production changes

### WP1 — Disclose a sitemap read cut (invariant, M)

- Track, per discovery run, whether any sitemap document was truncated by the byte cap while a
  scope was active.
- Add `SiteMapEmptyStateReason::SitemapReadTruncated` (wire `sitemap_read_truncated`) and set
  `empty_state_reason` when the scope admitted no sitemap-sourced candidate and at least one
  document was cut. Keep the five existing reasons for their existing cases.
- Add `sitemap_documents_truncated` to `SiteMapCounts`, and name the cap and the number of cut
  documents in the per-item warning.
- When at least one scoped sitemap candidate was admitted, do not set the reason; expose the
  counter and the existing `truncated` flag so a partial inventory is still visible.

Acceptance evidence: a probe equivalent to `05-fetch-site` reports `total: 1` with
`empty_state_reason: sitemap_read_truncated`, `counts.sitemap_documents_truncated >= 1`, and a
warning naming 64 KiB. A sitemap that fits returns its scoped candidates with no reason. A scope
with no matching URLs on a small sitemap keeps `sitemap_empty` or `no_links_found`.

### WP2 — Shorten content before dropping it (invariant, M)

- In the budget ladder, when the projected payload exceeds the remaining budget, truncate the
  content fields first: web `text`, repo `lines`, and container text parts. Truncate on a UTF-8
  boundary to the remaining content allowance and keep the field present.
- Degrade optional envelope fields (outline, metadata, links, attributes) only after content has
  been reduced to its minimum.
- Record `content_truncated_to_budget` in `degraded_fields` and keep `ok: true` only when some
  content remains. Otherwise omit the item with the existing `batch_total_budget_exhausted`
  error.

Acceptance evidence: a probe equivalent to `42-fetch-total-5000` returns a shortened
`document.text` with `document` present and `content_truncated_to_budget` recorded, instead of
`dropped document,title,text`. No item reports `ok: true` with zero content. Probe
`23-fetch-total-budget` keeps its two-item accounting.

### WP3 — Charge requested links against the item budget (invariant, S)

- When `include_links` is set, charge the projected link list against `max_chars` and
  `max_chars_per_item`, and cut the list to the remaining allowance. `MAX_LINKS` stays the hard
  ceiling.
- Distinguish a budget cut from the hard ceiling: report `links_budget_truncated` (or an explicit
  reason on `links_truncated`) so a caller can tell which bound applied.
- Make the projected content (text, outline, links) obey the requested cap; only mandatory
  identity fields (`stable_id`, `label`, `status`) may sit outside it. State that allowance in the
  `max_chars` and `max_chars_per_item` descriptions without moving the 34,052-byte pin; if the
  wording cannot fit, stop and report rather than raising the pin.

Acceptance evidence: a probe equivalent to `22-fetch-item-maxchars-links` returns a link list
bounded by the 800-character request and reports the budget cut; the same URL with no
`include_links` is unchanged; a probe with `include_links` and a large cap still returns up to
100 links and `link_truncated: true` for the ceiling.

### WP4 — Reject a sub-floor aggregate budget (polish, S)

- Compute the minimum projected payload for one item at the requested detail before dispatch.
- If `max_total_chars` is below that minimum, return `invalid_semantic_value` naming
  `max_total_chars`, the requested value, and the measured minimum, instead of an empty success.
- Keep the per-item omission message for later items once at least one item has been rendered.

Acceptance evidence: a probe equivalent to `38-fetch-cap-total` (`max_total_chars: 1500`) is
`isError: true` with `field: max_total_chars` and the minimum; `23` and `42` are unchanged by the
check.

### WP5 — Verification and records (S)

Run the focused suites and `make check`, re-take probes `05`, `22`, `23`, `33`, `37`, `38`, and
`42` with the retained driver, write `plans/closure/mcp-tool-surface/012-status.md`, and update
`plans/registry.md` and the addendum in the same change.

## Ordering and dependencies

WP1 and WP4 are independent. WP3 lands before WP2 because the link charge changes the projected
payload that the ladder measures. WP5 runs last. No work package depends on M013.

## Failure, timeout, and recovery semantics

- A sitemap that is unreadable, malformed, or cross-origin keeps its existing failure reason; the
  new reason is only for a byte-cap cut.
- Budget shortening never performs additional I/O and never re-fetches.
- A below-floor budget fails before dispatch and consumes no network time.
- Shortening is deterministic: same input, same cut.

## Compatibility and migration

- `empty_state_reason` gains one value and `counts` gains one field; both are additive.
- `max_total_chars` below the floor changes from an empty success to a validation error; the
  release note names the change and the measured minimum.
- A successful item no longer loses its content silently; hosts that read `degraded_fields` see
  the new `content_truncated_to_budget` value.
- The link list can be shorter than 100 when the caller's budget is small; `links_truncated`
  or its reason says so.

## Required tests

- `tests/site_map.rs`: truncated-sitemap reason and counter, small-sitemap control, empty-scope
  control, root-scope counter.
- `tests/batch_fetch_retrieval.rs`: content shortening, no-empty-success, below-floor error,
  two-item accounting.
- `tests/web_fetch_integration.rs`: link budget under `include_links`.
- `tests/mcp_tools.rs`: the tool error envelope for the below-floor case.
- `tests/static_guards.rs` only if a documented claim changes.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Re-take the named probes with `~/eggsearch-evidence/2026-12-06/agent-trial-r5/driver.py` and the
retained `calls*.json` in `~/eggsearch-evidence/2026-12-06/agent-trial-r7/`, writing to a new
`agent-trial-r8` directory rather than overwriting r7.

## Documentation updates

- `docs/tool-matrix.md`: the site inventory reasons and the budget semantics.
- `architecture/fetch.md`: the sitemap read cap and its disclosure; the budget ladder.
- `docs/config.md`: the character-budget table and the floor.
- `architecture/mcp.md` only if the error envelope gains a rule.

## Acceptance criteria

- A cut sitemap never yields a bare one-entry inventory without a reason and a warning.
- No successful fetch item exists without content, and `degraded_fields` records content
  truncation.
- An explicitly requested link list obeys the caller's character cap.
- A sub-floor aggregate budget is a validation error, not an empty success.
- `make check` is green and the `tools/list` bytes and sha are unchanged.

## Stop conditions

- Stop if shortening a content field requires a schema or `tools/list` change.
- Stop if the projected minimum for the floor check cannot be computed before dispatch.
- Stop if the link charge cannot be bounded without changing `MAX_LINKS` semantics.

## Closure evidence

`plans/closure/mcp-tool-surface/012-status.md` with the WP table, the finding-to-evidence matrix,
suite counts, the `make check` figure, the before/after probe pairs for all seven probes, and the
unchanged `tools/list` bytes and sha. Registry and addendum move in the same change.

## Handoff notes

- Read `plans/closure/mcp-tool-surface/009-status.md` and `010-status.md` first; this plan extends
  their site-map and budget requirements without reopening them.
- Do not raise the sitemap read bounds; disclosure is the requirement.
- `chars_returned` and `payload_chars` measure different things today; define both before editing
  the ladder, and keep `payload_chars` as the budget unit.
- The r7 evidence directory contains the exact payloads; cite the probe label, not a paraphrase.

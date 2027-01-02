# M009 — Retrieval-Truth Correctives: the Knowledge-Brief Deadline Empty State and Site-Inventory Scope: Closure

Status: closed
Date: 2026-12-06
Baseline: `90406a7` on `release/v0.4.5`
Plan: `plans/implementation/mcp-tool-surface/009-retrieval-truth-deadline-empty-state-and-site-inventory-scope.md`
Implementation commit: `38f0633` (this commit also carries the M010 implementation; see Deviations)
Live evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r4/` (baseline), `~/eggsearch-evidence/2026-12-06/agent-trial-r5/` (re-take), `~/eggsearch-evidence/2026-12-06/agent-trial-r6/` (M011 re-take of the shared site probe). The M009 and M010 steps were re-taken once more against the final candidate so that every cited payload is produced by the binary that closes; the payload bytes are unchanged and the `tools/list` line in those files now reports M011's 33,994-byte surface.

M007 and M008 stay `closed`. No M007 or M008 acceptance criterion is withdrawn, and neither
closure record is edited by this milestone.

## Delivered

| WP | Change | Files |
|---|---|---|
| WP1 | `EmptyStateReason::RetrievalDeadlineExhausted` carries the wire value `retrieval_deadline_exhausted` and is selected at the call site after the zero-provider and no-cutoff checks, when the aggregate retrieval budget was exhausted, a cutoff resolved, the refresh searched live, and no delta candidates exist. Search and source-fetch deadline events now record an interrupted attempt, so `retrieval_summary.deadline_interrupted_count` agrees with the number of interruption warnings instead of reporting zero while the response says the retrieval was interrupted. The new reason sets `not_evidence_of_absence: true`, because the source-fetch pass that reads document dates never ran. The warning follows the established `knowledge_brief_<reason>: ...` convention and names the aggregate budget in force. | `src/meta/knowledge_delta/plan.rs:13`, `:27`; `src/meta/knowledge_delta/execute.rs:176`, `:197`, `:293`, `:331`, `:355`, `:412`, `:521`, `:624`, `:686`, `:701`, `:716`, `:1120` |
| WP2 | Sitemap candidates are admitted only under the entry path when that path is deeper than `/`, and `site_map.scope` reports the applied prefix (`null` for a root entry). A root entry keeps the previous sitemap slice. When the scoped sitemap set is empty, the bounded entry-page link discovery is used instead, still origin- and twin-bounded. Admission is shared by the sitemap and link-discovery paths, so one gate covers both. | `src/fetch/site_map.rs:33`, `:40`, `:230`, `:243`, `:263` |
| WP3 | `site_map.empty_state_reason` distinguishes `no_links_found`, `all_links_cross_origin`, `sitemap_empty`, `entry_unavailable`, and `parse_break`, and each is published as a `site_map_<reason>: ...` warning while the read stays `ok: true`. The audit counts (`sitemap_documents_seen`, `sitemap_entries_seen`, `anchors_seen`, `cross_origin_links_skipped`, `out_of_scope_skipped`) make the reason auditable. | `src/fetch/site_map.rs:40`, `:230`, `:243`; `src/mcp/tools/batch_fetch_item.rs:285-300` |
| WP4 | The focused suites, the canonical gate, the live probe re-take, the test inventory, and this closure record. | `tests/knowledge_delta_brief.rs`; `tests/site_map.rs`; `docs/tool-matrix.md`; `docs/knowledge-delta-cutoffs.md`; `architecture/fetch.md`; `architecture/research.md`; `plans/closure/mcp-tool-surface/009-status.md`; `plans/registry.md`; `plans/subsystems/mcp-tool-surface-corrective-addendum.md` |

The site-map origin, the www/apex twin rule, the URL limit, the duplicate and cross-origin
accounting, the cutoff ladder, the delta packaging, and the `WarningCode` set are unchanged. No new
tool, alias, advertised argument, provider, config key, default, or warning code was added, and the
`tools/list` surface is byte-identical to the M008 baseline.

## Requirement-to-evidence matrix

The row numbers are the plan's F1–F3; each defect the plan names has its own row.

| # | Defect | Requirement | Negative control | Live evidence |
|---|---|---|---|---|
| F1 | A deadline-exhausted brief reports `no_dated_sources`, and its own counter contradicts its warning | A deadline-exhausted brief with a resolved cutoff reports `empty_state_reason: "retrieval_deadline_exhausted"`, a matching `knowledge_brief_retrieval_deadline_exhausted:` warning, `deadline_interrupted_count >= 1`, and `not_evidence_of_absence: true`; a completed live retrieval still reports `no_dated_sources` | The three `knowledge_delta_brief` tests carry the negative control in-tree: restoring the old selection makes `aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence` and `aggregate_deadline_during_source_fetch_is_counted_and_not_no_dated_sources` fail, and `completed_live_retrieval_keeps_no_dated_sources_reason` is the positive control that keeps the old reason reachable | `15-knowledge-brief`: 3,932 B → 4,651 B, `no_dated_sources` → `retrieval_deadline_exhausted`, `deadline_interrupted_count` 0 → 2, `not_evidence_of_absence` absent → `true` |
| F2 | A path-scoped site entry returns a domain-wide sitemap slice | A path-scoped site entry on a sitemap domain returns only URLs under the entry path; when none exist it falls back to link discovery and reports the scope; a root entry is unchanged | `site_discovery_scopes_docs_rs_shaped_sitemaps_and_keeps_root_inventory` and `site_discovery_falls_back_to_scoped_entry_links_when_sitemap_has_no_matches` are the deterministic fixtures; the second fails for the named reason when the scope gate is removed | `09-fetch-site`: 3,810 B → 2,231 B, 25 unrelated `https://docs.rs/abac...` URLs → 17 URLs under `/reqwest/latest/reqwest/`, `scope: "/reqwest/latest/reqwest/"`; `11-site-root` unchanged at 16 URLs with `scope: null` |
| F3 | An empty site inventory carries no reason | An empty inventory carries an accurate `empty_state_reason` and stays `ok: true` for a successful read | The five reason fixtures in `tests/site_map.rs` fail for their named reason when the reason is removed | `12-site-no-sitemap`: 632 B → 1,176 B, `empty_state_reason: "no_links_found"`, `ok: true`; `48-site-example-explicit` (r6): same 632 B → 1,176 B and the same reason |

## Regression tests

- `knowledge_delta_brief::aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence`
- `knowledge_delta_brief::aggregate_deadline_during_source_fetch_is_counted_and_not_no_dated_sources`
- `knowledge_delta_brief::completed_live_retrieval_keeps_no_dated_sources_reason`
- `site_map::site_discovery_scopes_docs_rs_shaped_sitemaps_and_keeps_root_inventory`
- `site_map::site_discovery_falls_back_to_scoped_entry_links_when_sitemap_has_no_matches`
- `site_map` empty-state reason fixtures for `sitemap_empty`, `parse_break`, `entry_unavailable`, `no_links_found`, and `all_links_cross_origin`

## Verification

`make check` exits 0 on the candidate. The gate runs `cargo fmt --check`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo check --locked --no-default-features`, the two feature-off parity suites, the full
`cargo test --locked --all-features` run (101 test binaries, 2,835 passed, 0 failed, 31 ignored),
`repo-hygiene: ok`, `dependency-policy-check: ok`, `packaged-assets: ok`, and
`planning-consistency: ok`.

The focused suites on the candidate are `knowledge_delta_brief` 36 passed, `site_map` 14
passed, `mcp_tools` 39 passed, and `static_guards` 72 passed.


The `tools/list` surface was byte-identical to the M008 baseline through this milestone: 9 tools,
32,862 bytes, sha256
`3a43c6c70ebf343d37fcf38a4952fa5dadb8a89bb11fd102df11d4765739270f`, in the baseline
`list/tools_list.json` and in the M009 re-take (`agent-trial-r5/step3`, `step4`, `step8`, `step11`).
The final candidate carries M011's budgeted description growth, so those same files were re-taken
and now report `surface_bytes=33994` with sha256
`485d34d3f2bb459f0013470c8ea2277c1d01eb8cfd1f64a6ea675ff86730c754`; every cited M009 payload is
byte-identical between the two runs.

No predecessor closure record changed status.

## Live before and after

Probes were re-taken with the retained driver and call files against a default-features debug build.
Sizes are response payload bytes.

| Probe | M008 baseline (`agent-trial-r4`) | M009 re-take (`agent-trial-r5`) |
|---|---|---|
| `09-fetch-site` (`https://docs.rs/reqwest/latest/reqwest/`) | 3,810 B; `scope` absent; 25 URLs, all `https://docs.rs/abac...`; `counts: {sitemap: 25, link: 0, total: 25}` | 2,231 B; `scope: "/reqwest/latest/reqwest/"`; 17 URLs, all under the entry path; `counts: {sitemap: 0, link: 17, total: 17, sitemap_documents_seen: 8, sitemap_entries_seen: 2203, anchors_seen: 100, out_of_scope_skipped: 2217, cross_origin_links_skipped: 13}` |
| `10-site-path-scoped` (`https://www.rust-lang.org/learn`) | 1,308 B; no scope field; entry-page links admitted from the whole site | 848 B; `scope: "/learn"`; 1 URL; `out_of_scope_skipped: 10`, `cross_origin_links_skipped: 25`, `anchors_seen: 37` |
| `11-site-root` (`https://www.rust-lang.org/`) | 1,612 B; 16 URLs; `scope` absent | 1,752 B; 16 URLs; `scope: null`; same 16 URLs, same `cross_origin_skipped: 17`, same `duplicates: 2` |
| `12-site-no-sitemap` (`https://example.com/`) | 632 B; `urls: []`; every count zero; no reason; no warning | 1,176 B; `urls: []`; `empty_state_reason: "no_links_found"`; `ok: true`; `site_map_no_links_found:` warning |
| `15-knowledge-brief` | 3,932 B; `empty_state_reason: "no_dated_sources"`; `deadline_interrupted_count: 0`; `not_evidence_of_absence` absent; warnings `knowledge_brief aggregate deadline interrupted live retrieval` and `knowledge_brief aggregate deadline reached before source fetch` alongside `knowledge_brief_no_dated_sources:` | 4,651 B; `empty_state_reason: "retrieval_deadline_exhausted"`; `deadline_interrupted_count: 2`; `not_evidence_of_absence: true`; the same two interruption warnings plus `knowledge_brief_retrieval_deadline_exhausted: aggregate retrieval budget of {budget_ms} ms was exhausted before dated evidence could be compared; the absence of a delta is not evidence of no developments` |

## Measured caveats

**The `docs.rs` re-take reached its 17 URLs through the documented fallback, not through the sitemap.**
The scoped sitemap set was empty: the payload reports `sitemap_entries_seen: 2203` and
`out_of_scope_skipped: 2217` against `sitemap: 0` and `link: 17`. The 17 admitted URLs are
entry-page link discoveries under the entry path, which is exactly the fallback the plan specifies
for an empty scoped sitemap set, so the acceptance criterion is met by the fallback branch. The
deterministic fixture `site_discovery_scopes_docs_rs_shaped_sitemaps_and_keeps_root_inventory` covers
the sitemap branch directly.

**`not_evidence_of_absence` is a new key for this reason, not a changed value.** The baseline payload
carried no `not_evidence_of_absence` key at all. The new reason sets it to `true`; every pre-existing
reason keeps its previous behaviour.

**`10-site-path-scoped` changed more than the plan's wording implies.** The plan expected the scope to
be invisible on a root entry and applied elsewhere. The `rust-lang.org/learn` entry is not a root
entry, so it is now scoped: 11 admitted URLs became 1. This is the intended correction, and the
figure is recorded here because the plan's acceptance table did not name this probe.

**The live `15-knowledge-brief` re-take exercises the search-interruption path.** `deadline_interrupted_count`
is 2 in the re-take (one search interruption and one source-fetch interruption); the deterministic
tests pin each path separately, so the live count is a provider-timing artifact and not a contract.

## Deviations from the plan wording

- **The M010 implementation landed in the same commit as the M009 implementation.** The two plans touch
  the same files (`src/mcp/projection.rs`, `src/core/warning.rs`, `src/core/warning/prefixes.rs`,
  `src/mcp/tools/batch_fetch.rs`, `src/meta/adapter/web.rs`, `src/meta/adapter/repo.rs`), so the two
  change sets were staged together and committed as one. The M010 plan status flip is its own commit.
  The M010 closure record names the same implementation commit and states the same deviation. The
  M009 closure record keeps its own plan status flip in the same commit.
- **The plan's invariant "`not_evidence_of_absence` semantics are untouched" conflicts with its own
  acceptance evidence**, which requires `not_evidence_of_absence: true` for the new reason. The
  acceptance evidence wins: the field's meaning and every pre-existing reason value are unchanged, and
  only the new reason sets the flag.
- **WP3 asks for the reasons to be distinguishable, and five values ship.** The plan names
  `no_links_found`, `all_links_cross_origin`, `sitemap_empty`, `entry_unavailable`, and `parse_break`;
  all five ship with fixtures.
- **WP2's "record the scope in the payload" is a new payload key.** `site_map.scope` is additive and is
  `null` for a root entry, so a caller can see what was applied.

## Known limitations

- Path scoping is a lexical prefix comparison on normalized paths. A site whose sitemap uses a
  different path shape (for example, version aliases) returns an empty scoped inventory with a reason
  instead of a guess.
- The aggregate deadline is one budget for search plus fetch. A slow provider can still consume it and
  produce the new reason. This milestone reports that honestly; it does not rebalance the budget.
- `empty_state_reason` remains a closed enum. A future retrieval mode needs a new value and a new plan.
- The scope gate is lexical: `/reqwest/` admits `/reqwest/latest/reqwest/`, but it does not resolve
  redirects, so a path that redirects to a different prefix is scoped against the requested prefix.
- `site_map.origin` still reports the entry origin, so a caller that needs the redirect target has no
  key for it.

## Unresolved findings, by severity

- None blocking, and none that regress a delivered requirement.
- Low: a scoped entry whose sitemap has no in-scope entries silently falls back to link discovery. The
  payload's audit counts (`sitemap_entries_seen`, `out_of_scope_skipped`) expose the fallback, but there
  is no key that says "the scoped sitemap was empty and link discovery answered instead".
- Low: the live `15-knowledge-brief` count of two interruptions is provider-timing dependent.

## Recommendation

closed. The three defects the plan names are corrected, the focused suites and `make check` are green
on the candidate, the `tools/list` surface is byte-identical to the M008 baseline,
`check-planning-consistency.py` passes, and no predecessor closure record changed status.

## Status rule

M009 closes by recording the candidate here and flipping the plan, the corrective addendum, and the
registry to `closed` in the same change. M007 and M008 stay `closed` with their records untouched, M005
stays `ready` and unstarted, M010 and M011 close on their own records, and the corrective addendum
stays `active`.

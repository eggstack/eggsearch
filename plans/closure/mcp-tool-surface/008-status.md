# M008 — M007 Residual Warning-View, Site-Inventory, and Empty-State Correctives: Closure

Status: closed
Date: 2026-12-06
Baseline: `f4ffdb49f40c042f27c0a5f4de571ee50a8fc6c3` on `release/v0.4.5`
Plan: `plans/implementation/mcp-tool-surface/008-m007-residual-warning-view-site-inventory-and-empty-state-correctives.md`
Live evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r3/` (`r2/`, `r2b/`, `r2c/`, `r3/`), re-taken with the retained M007 driver `~/eggsearch-evidence/2026-12-05/agent-trial-r2/driver.py`

Implementation is in the working tree on `f4ffdb49f40c042f27c0a5f4de571ee50a8fc6c3` on `release/v0.4.5` (commit separate). The working tree is the candidate.

M007 stays `closed`. No M007 acceptance criterion is withdrawn, and the four descriptive statements M008 corrects in the M007 closure record do not change that record's status or any of its measured figures.

## Delivered

| WP | Change | Files |
|---|---|---|
| WP1 | The object branch of `warning_identity` no longer requires a `code`: a code-less object contributes an empty code component, so the `{provider_id, message}` objects the search tools publish deduplicate among themselves. The string branch keeps its `fetch_warning` code component, so a string entry and an object entry never merge. `warnings` keeps its array-of-objects shape, gains no `count` key, and `diagnostic` is untouched. | `src/mcp/projection/warning_views.rs`; `tests/mcp_projection.rs`; `plans/closure/mcp-tool-surface/007-status.md` |
| WP2 | One `www.` twin rule in `src/fetch/origin.rs` serves both the redirect hop and candidate admission. `normalize_candidate` admits the entry origin or its `www.` twin at the same scheme and port, and under `include_subdomains` a host that is a subdomain of the entry host or the twin host. The exact-origin path keeps its scheme and port equality checks, the subdomain path keeps the IP-literal and bracket-host refusals, and the candidate scheme, userinfo, and password guards, query normalisation, the URL length bound, and the duplicate accounting are unchanged. The twin carries the same `www.` prefix semantics the redirect hop already had. `site_map.origin` stays the entry origin and no payload key is added. | `src/fetch/origin.rs`; `src/fetch/site_map.rs`; `architecture/fetch.md`; `tests/site_map.rs` |
| WP3 | `EmptyStateReason::RetrievalFailed` carries the wire value `retrieval_failed`. The reason is selected at the call site when the live branch found no successful provider, a cutoff resolved, and the refresh searched live, before the date-accounting branches. `empty_state_reason()` keeps its seven parameters. `not_evidence_of_absence` and `budget_exhausted` keep their values, and no `isError` or retrieval behaviour changes. | `src/meta/knowledge_delta/plan.rs`; `src/meta/knowledge_delta/execute.rs`; `tests/knowledge_delta_brief.rs`; `docs/tool-matrix.md`; `docs/agent-workflows.md`; `docs/knowledge-delta-cutoffs.md`; `docs/config.md`; `architecture/evidence-workflow.md`; `architecture/research.md` |
| WP4 | Six fenced `[search]` examples and the Timeout Controls Search row now state the shipped 15,000 ms search budget. A new guard parses every fenced TOML block in the four documents that carry one, requires each `[search] timeout_ms` to equal `AppConfig::default().search.timeout_ms`, and pins the four deliberate profile budgets by file path and Markdown heading. | `docs/config.md`; `docs/codegg-integration.md`; `tests/docs_config_snippets.rs` |
| WP5 | The focused suites, the canonical gate, the live probe re-take, the test inventory, and this closure record. | `docs/test-inventory.md`; `plans/closure/mcp-tool-surface/008-status.md`; `plans/registry.md`; `plans/subsystems/mcp-tool-surface-corrective-addendum.md` |

## Requirement-to-evidence matrix

The row numbers are the plan's F1–F4; each defect the plan names has its own row.

| # | Defect | Requirement | Negative control | Live evidence |
|---|---|---|---|---|
| F1 | The object-shaped `warnings` view is never deduplicated | Repeated identical `{provider_id, message}` warnings project to one entry per provider and message, with no new key and no count, and `diagnostic` is byte-identical | With the `code` requirement restored in `warning_identity`, the same fixture payload keeps 9 entries instead of 3 | `26-research-compare` re-taken three times: `warnings` holds 2 entries and 2 unique identities in every round, with no repeats; `tools/list` is byte-identical |
| F2 | The www-to-apex site inventory is still empty | The real-shape inventory returns entries; a different registrable domain, scheme, or port is still refused; `site_map.origin` still reports the entry origin | With the old admission rule the new apex-sitemap fixture admits 0 entries instead of 2 (exit 101) | `44-fetch-site`: `ok`, 16 apex URLs, `cross_origin_skipped` 35 → 17, `origin` still `https://www.rust-lang.org` |
| F3 | A retrieval failure is reported as an absence of dated sources | A zero-provider `knowledge_brief` with a resolved cutoff reports `retrieval_failed` and no `no_dated_sources` warning; a call with selected undated cards still reports `no_dated_sources` | With the old selection the same case returned `no_dated_sources` instead of `retrieval_failed` (exit 101) | `60-knowledge-zero-provider`: `coverage.empty_state_reason: "retrieval_failed"`, `deltas: []`, and the `knowledge_brief_retrieval_failed:` warning with no `no_dated_sources` warning |
| F4 | Six fenced examples and one table row still document an 8,000 ms search budget | Every fenced `[search]` example and both documented default statements agree with `default_search_timeout_ms()`, behind a guard that fails on the baseline | With the six stale `8000` values restored the guard rejected `docs/config.md` under `Keyless Coding` (`8000` against the shipped `15000`) | Not a live surface; verified by the guard and by the focused suite |

## Regression tests

- `mcp_projection::object_warning_views_deduplicate_without_codes_and_remain_disjoint`
- `site_map::site_discovery_admits_apex_sitemap_urls_and_refuses_other_origins`
- `site_map::site_discovery_includes_subdomains_of_entry_and_twin`
- `fetch::origin::tests::www_twin_is_symmetric_and_limited_to_one_prefix`
- `knowledge_delta_brief::malformed_override_is_rejected_and_total_failure_returns_warning_envelope`
- `knowledge_delta_brief::zero_provider_live_run_is_a_successful_non_absence_envelope`
- `docs_config_snippets::documented_search_timeouts_match_shipped_default_or_pinned_profile`

## Verification

Focused suites passed on the candidate:

```text
cargo test --locked --all-features --test mcp_projection        47 passed
cargo test --locked --all-features --test mcp_tools             34 passed
cargo test --locked --all-features --test mcp_tool_contract     26 passed
cargo test --locked --all-features --test tool_inventory_parity  5 passed
cargo test --locked --all-features --test web_search_integration 79 passed
cargo test --locked --all-features --test web_fetch_integration 162 passed; 1 ignored
cargo test --locked --all-features --test site_map              11 passed
cargo test --locked --all-features --test knowledge_delta_brief  33 passed
cargo test --locked --all-features --test knowledge_delta_index  15 passed
cargo test --locked --all-features --test repo_workflow         111 passed
cargo test --locked --all-features --test research_workflow     141 passed
cargo test --locked --all-features --test security_workflow      24 passed
cargo test --locked --all-features --test evidence_contract      14 passed
cargo test --locked --all-features --test dispatch_fault_injection 34 passed
cargo test --locked --all-features --test docs_config_snippets    3 passed
cargo test --locked --all-features --test docs_tool_names         3 passed
cargo test --locked --all-features --test static_guards          69 passed
```

`make check` exits 0 on the candidate: `cargo fmt --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo check --locked --no-default-features`, the `documents` feature-off parity lane, `cargo test --locked --all-features` with 6,901 tests passing, 32 ignored, and 0 failing across 105 test-result lines, `./packaging/check-repo-hygiene.sh` (`repo-hygiene: ok`), `./packaging/check-dependency-policy.sh` (`advisories ok, bans ok, licenses ok, sources ok`), and `./packaging/check-contract.sh` including `packaged-assets: ok`, `workflow-pin-check: ok`, `planning-consistency: ok`, and `catalog-verify: manifest and coverage table are current`.

The `tools/list` surface is byte-identical to the M007 baseline. The JSON-RPC `tools/list` result holds 9 tools; the compact serialization is 32,862 bytes and its sha256 is `3a43c6c70ebf343d37fcf38a4952fa5dadb8a89bb11fd102df11d4765739270f` in the M007 baseline `list/tools_list.json` and in each of the four M008 rounds `r2/`, `r2b/`, `r2c/`, and `r3/`.

No predecessor closure record changed status. The only edit to a closed record is the four corrected statements in `plans/closure/mcp-tool-surface/007-status.md`, listed below.

## Live before and after

Probes were re-taken with the retained M007 driver and call files against a default-features debug build. Sizes are response payload bytes.

| Probe | M007 fixed | M008 candidate |
|---|---|---|
| `26-research-compare` | 8 `warnings` entries and 3 structured entries; `warnings` 1,404 B, combined 2,250 B | 2 `warnings` entries and 2 structured entries; `warnings` 290 B, combined 812 B; three rounds at 26,959 B, 28,976 B, and 30,048 B |
| `44-fetch-site` | `ok`, 686 B, `urls: []`, `cross_origin_skipped: 35` | `ok`, 1,653 B, 16 apex URLs, `cross_origin_skipped: 17`, `sitemap_index_used: false`, `truncated: false` |
| `60-knowledge-zero-provider` | not probed | `ok`, 4,192 B, `coverage.empty_state_reason: "retrieval_failed"`, `deltas: []`, `budget_exhausted: true`, `not_evidence_of_absence: true` |

The byte figures in this table are the compact JSON serialization of the two view arrays read from the probe payload, one measurement applied to every column. The M007 closure record states its own figures (4,503 B and 2,286 B) under a different serialization convention; the entry counts (10, then 8, then 3) are identical under both, and the M007 record's figures are not restated here.

### Deterministic measurement of F1

The live provider outcome no longer reproduces the shape M007 recorded, so F1 is measured against the retained M007 payload. Applying the M008 identity to the retained M007 fixed payload `~/eggsearch-evidence/2026-12-05/agent-trial-r2/fixed/r2/26-research-compare.json`:

| Payload | `warnings` | `structured_warnings` | Combined |
|---|---|---|---|
| M007 baseline round `r2/` | 10 entries, 1,638 B | 10 entries, 2,771 B | 4,409 B |
| M007 fixed round `fixed/r2/` | 8 entries, 1,404 B | 3 entries, 846 B | 2,250 B |
| M008 identity applied to the M007 fixed payload | 3 entries, 529 B | 3 entries, 846 B | 1,375 B |

The `warnings` view loses 62.3 percent of its bytes (1,404 B → 529 B) and the combined view falls a further 38.9 percent (2,250 B → 1,375 B), which is 68.8 percent below the M007 baseline round. The eight M007 entries are six byte-identical `brave` objects plus one `request_deadline_exceeded` object and one `generic_context_untrusted` object; every one of them is a `{provider_id, message}` object, and the M008 identity collapses the six into one.

## The four corrections to the M007 closure record

`plans/closure/mcp-tool-surface/007-status.md` described the object-shaped `warnings` entries as string entries in four places. The record's status and every measured figure are unchanged.

| Line | Before | After |
|---|---|---|
| 20 | the `warnings` and `structured_warnings` views are deduplicated by code and provider with an occurrence count | `structured_warnings` is deduplicated by code and provider with an occurrence count, M007 did not collapse the six repeated `brave` `{provider_id, message}` objects in `warnings` |
| 37 | warnings are deduplicated with counts | `structured_warnings` is deduplicated with counts, but M007 did not collapse the six repeated `brave` `{provider_id, message}` objects in `warnings` |
| 123 | 8 string / 3 structured warnings | 8 `{provider_id, message}` warning objects (six repeated `brave`) / 3 structured warnings |
| 138 | The fixed response carries 8 string entries and 1,419 bytes | The fixed response carries 8 `{provider_id, message}` objects in `warnings` and 1,419 bytes |

The F8 row and the `44-fetch-site` caveat in that record describe M007's state accurately and were left alone.

## Measured caveats

Four acceptance figures did not land exactly as the plan worded them. They are recorded here rather than restated as met.

**The live `26-research-compare` re-take no longer reproduces the M007 warning shape.** All three M008 rounds report 2 `warnings` entries and 2 unique identities, with no repeats, because today's provider outcome is a single `brave` challenge-page block plus the `generic_context_untrusted` system warning. The six identical `brave` failures M007 recorded are not reproducible live. The deterministic evidence for F1 is the fixture test and the retained-payload measurement above, not the live probe.

**The M007 byte figures are not directly comparable to the figures in this record.** The M007 record's 4,503 B and 2,286 B were measured under a different serialization convention than the compact one used here. The entry counts agree; the byte totals differ by the convention. The M007 record's figures were not restated.

**`44-fetch-site` returns apex URLs while `site_map.origin` still reports the requested origin.** The response carries `origin: https://www.rust-lang.org` and 16 URLs on `https://rust-lang.org/`. The alternative, a redirect-target key, is a payload-shape change this milestone does not take.

**The zero-provider probe measures the retrieval-failure path, not a provider outage.** It ran against a temporary config carrying `[search] timeout_ms = 1`, so every provider timed out and the aggregate deadline expired before any response completed. The five provider timeout warnings and the `date_range_unenforced` system warning in that payload are the probe's mechanism, not the defect.

## Deviations from the plan wording

- WP4's acceptance sentence, that no fenced `[search]` block carries a value other than the shipped default, is not satisfiable as written: four fenced blocks document deliberate profile budgets. The plan's stop condition returns a decision in that case, and the decision was to allowlist those four. They are pinned by file path and Markdown heading to their exact value with a stated reason, so a pinned block that changes value also fails and any new unexplained value fails.
- The guard covers four documents, not the two the plan names. `docs/provider-setup.md` and `architecture/overview.md` also carry fenced `[search]` examples, both at the shipped default. The plan's acceptance requires every fenced `[search]` example to agree with the default, so the coverage was widened to match.
- The plan's documentation section calls the M007 record edit two corrections; four statements were corrected, at lines 20, 37, 123, and 138.
- The M007 payload simulation is reported as the deterministic measurement for F1 because the live probe cannot reproduce the shape the defect needs.

## Known limitations

- The `warnings` view still carries no occurrence count. `structured_warnings` keeps its codes and counts and `providers_failed` keeps its id list, so a deduplicated warning is never the sole record of an event.
- An explicit `response_detail: "diagnostic"` returns the unprojected payload, so the repeated entries are still present there. The default search path resolves an omitted detail through `from_opt_for_profile` to the compact projection, where the deduplication applies, and the plan requires `diagnostic` to stay untouched.
- `tests/knowledge_delta_brief.rs` is 1,624 lines, above the 1,600-line ceiling. The ceiling guard in `tests/static_guards.rs` covers `src/` paths only, so no guard fails; `tests/mcp_projection.rs` was already 2,311 lines. Splitting the test files is new work and is not M008's.
- The documentation guard covers fenced configuration blocks and the two default statements. Prose that mentions a budget in a sentence is not covered.
- The site inventory admits the twin host under the entry scheme and port only. A caller that asks for `www.<host>` may receive `<host>` URLs, and `site_map.origin` still reports the origin it was asked for.

## Unresolved findings, by severity

- None blocking, and none that regress a delivered requirement.
- Low: prose that states a search budget outside a fenced block or a table is not guarded.
- Low: the site inventory's URL host and `site_map.origin` can differ by the `www.` label, by design.

## Recommendation

closed. The four defects the plan names are corrected, the focused suites and `make check` are green on the candidate, the `tools/list` surface is byte-identical to the M007 baseline, `check-planning-consistency.py` passes, and no predecessor closure record changed status.

## Status rule

M008 closes by recording the candidate here and flipping the plan, the corrective addendum, and the registry to `closed` in the same change. M007 stays `closed`, M005 stays `ready` and unstarted, and the corrective addendum stays `active`.
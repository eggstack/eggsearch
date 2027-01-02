# M008 — M007 Residual Warning-View, Site-Inventory, and Empty-State Correctives

Status: closed
Date: 2026-12-06
Subsystem: MCP tool surface
Milestone class: invariant (agent-facing payload honesty and discovery correctness); one polish package
Baseline: commit `f4ffdb49f40c042f27c0a5f4de571ee50a8fc6c3` on `release/v0.4.5`
Corrects: `plans/implementation/mcp-tool-surface/007-agent-trial-default-path-and-context-economy-correctives.md`
and its closure record `plans/closure/mcp-tool-surface/007-status.md`. M007 stays `closed`; no
acceptance criterion of it is withdrawn; this plan records defects that extend its delivered
requirements.
Closure: `plans/closure/mcp-tool-surface/008-status.md` (written at closure)
Decision authority: `plans/003-planning-process.md` sections 2.4 and 7; `plans/002-long-term-roadmap.md`.
References: `src/mcp/projection/warning_views.rs`; `src/core/result.rs`; `src/fetch/site_map.rs`;
`src/fetch/origin.rs`; `src/fetch/client.rs`; `src/meta/knowledge_delta/plan.rs`;
`src/meta/knowledge_delta/execute.rs`; `tests/mcp_projection.rs`; `tests/site_map.rs`;
`tests/knowledge_delta_brief.rs`; `tests/docs_config_snippets.rs`; `docs/tool-matrix.md`;
`docs/agent-workflows.md`; `docs/config.md`; `docs/codegg-integration.md`;
`docs/knowledge-delta-cutoffs.md`; `architecture/fetch.md`; `architecture/mcp.md`; ADR-0011
(bounded fetch); ADR-0016 (unified fetch and alias compatibility); ADR-0022 (nine-tool surface).

Evidence: `~/eggsearch-evidence/2026-12-05/agent-trial-r2/`, the trial M007 already retained,
re-read against the closure record: `fixed/r2/26-research-compare.json`,
`fixed/r3/44-fetch-site.json`, and `fixed/r1/08-knowledge-brief.json`.

Registration note: registered by the 2026-12-06 post-closure review of `4f5bb58..f4ffdb4`. No code
changed at registration.

## Objective

Four bounded defects that survive M007. Each is a residual of a requirement M007 recorded as
delivered, found by reading the M007 diff against its own acceptance criteria and re-reading the
retained trial output rather than by re-running the trial.

1. The `warnings` view is deduplicated only for entries that carry a `code`. Every search tool
   publishes `{provider_id, message}` objects, so six byte-identical warnings reach the caller.
2. The www-to-apex site inventory still returns an empty list, because candidate admission is bound
   to the entry origin while the sitemap is served from the apex origin.
3. A zero-provider `knowledge_brief` with a resolved cutoff reports `no_dated_sources` and its
   warning, although no card was selected and no date was examined.
4. Six fenced configuration examples and one table row still document an 8,000 ms search budget.

Seven other M007 requirements were checked in the same review and hold at the baseline: the 15,000
ms search budget and its deadline warning; the compact `provider_status` default; brief
`next_actions` executability; the repository full-file payload reduction; forge truncation
classification; the `batch_fetch` `urls` alias and the repair envelope; and the citation-clean
`display_title` with unchanged `stable_id`. They are not in scope here.

## Observed defects and why verification missed them

### F1 — The object-shaped `warnings` view is never deduplicated

`warning_identity` resolves an identity for a warning string, and for an object only when that
object carries a string `code` (`src/mcp/projection/warning_views.rs:21-23`). `SearchWarning`
carries `provider_id` and `message` and no code (`src/core/result.rs:36-42`), and all four search
tools publish `warnings` as an array of those objects. `deduplicate_warning_array(warnings, false)`
therefore receives `None` for every entry and keeps all of them
(`src/mcp/projection/warning_views.rs:47-96`).

In `fixed/r2/26-research-compare.json` the `warnings` view carries eight objects: six
byte-identical `{"message": ..., "provider_id": "brave"}` entries plus two distinct `_system`
entries. `structured_warnings` collapses the same six into one `provider_failed` entry with
`provider_ids: ["brave"]` and `count: 6`. The deduplicated view is the one a caller is less likely
to read first.

Verification missed it because
`warning_views_deduplicate_without_changing_diagnostics_or_provider_failures`
(`tests/mcp_projection.rs:2176-2270`) exercises string warnings and object warnings that carry
`code`; no case carries a `SearchWarning`. The closure record then described the measured entries
as string entries (`plans/closure/mcp-tool-surface/007-status.md:138`) and recorded that both views
are deduplicated by code and provider with an occurrence count (`:20`), which the `warnings` view
cannot do because it has no count slot and its entries have no code.

This is also why the M007 acceptance target "`26-research-compare` warning bytes fall by at least
half" was recorded as unmet: the combined figure moved from 4,503 to 2,286 bytes, and the untouched
`warnings` view is the remainder. WP1 closes that unmet target.

### F2 — The www-to-apex site inventory is still empty

`site_origin(&site_url)` binds the origin to the entry URL and passes it to `discover_bounded`
(`src/fetch/site_map.rs:142-143`). `normalize_candidate` admits a candidate only when its host is
`same_site` with the entry host and its scheme and port equal the entry scheme and port
(`:703-711`, with `same_site` at `:735-753`). The fetch client follows the ordinary www-to-apex hop
under `OriginKey::same_site_map_redirect_origin` (`src/fetch/client.rs:1939-1962`;
`src/fetch/origin.rs:27-34`), so the sitemap body is read from the apex, but the URLs it lists are
apex URLs and every one of them fails admission against the www entry host.

In `fixed/r3/44-fetch-site.json` the result is `ok` with `urls: []`,
`counts.cross_origin_skipped: 35`, and `origin: "https://www.rust-lang.org"`.

Verification missed it because `site_discovery_follows_one_www_to_apex_sitemap_redirect`
(`tests/site_map.rs:396-430`) redirects the sitemap request from `www` to the apex and then serves
a sitemap whose single entry is `{www_base}/found` — the entry host, which the pre-existing rule
already accepts. The fixture reproduces the redirect but not its consequence, so the test passes on
the unfixed code, and the M007 acceptance sentence "the www-to-apex site inventory returns entries"
was met by a fixture that never carried the observed shape.

### F3 — A retrieval failure is reported as an absence of dated sources

When no provider returns a result, the live branch sets `zero_provider_live`, clears `cards`, and
records the retrieval-failure warning (`src/meta/knowledge_delta/execute.rs:213-217`). Execution
continues, and `empty_state_reason` is computed from the cutoff and the date accounting alone
(`:470-478`, `:889-915`). With a resolved cutoff and no cards, `candidate_delta_count` is zero and
`accounting.dated` is zero, so the answer is `NoDatedSources` (`:912-913`) and the envelope carries
`coverage.empty_state_reason: "no_dated_sources"` plus
`knowledge_brief_no_dated_sources: selected live cards contain no parseable provider-declared
publication timestamp` (`:966-994`) — while the same envelope states
`not_evidence_of_absence: true`. No card was selected and no date was examined, so both statements
describe an examination that did not happen.

Verification missed it because
`malformed_override_is_rejected_and_total_failure_returns_warning_envelope`
(`tests/knowledge_delta_brief.rs:469-516`) drives exactly this path — a failing mock engine with a
resolved `2024-06-01` override — and asserts only the failure warning, the empty `deltas`, and the
envelope flags. It never reads `empty_state_reason` or the reason warning. The sibling test without
an override (`:518-553`) does assert `no_cutoff_resolved`, which is the other branch. The retained
live probe `fixed/r1/08-knowledge-brief.json` cannot reach the branch at all because it completes
with `selected_cards: 5`.

### F4 — The documented search budget is stale

Six fenced `[search]` examples still set `timeout_ms = 8000` where they mean the shipped default:
`docs/config.md:384`, `:447`, `:484`, `:510`, and `docs/codegg-integration.md:212`, `:243`. The
Timeout Controls row reads `8,000` for Search (`docs/codegg-integration.md:1295`); the Fetch row
is correctly 8,000. The authoritative statements already agree with the code: the Search Defaults
table (`docs/config.md:150`) and the Keyless Default block (`:348`) both read 15,000. The defect is
in copies, which is why it survived the M007 documentation pass.

Verification missed it because `tests/docs_config_snippets.rs` parses every fenced block into
`AppConfig` and calls `validate()`, which checks shape and bounds and never compares a documented
value against the shipped default, and no test reads the Markdown tables.

## Contract and invariants

- Nine canonical tools, three callable compatibility aliases, adapter-only search, bounded
  authorized fetch, content-derived stable IDs, deterministic tie order, trust framing,
  sanitization, and keyless offline tests.
- No new tool, alias, advertised argument, preset, provider, or configuration key. No default moves.
- The advertised schemas and the `tools/list` fingerprint do not change; the surface stays
  byte-identical to the baseline.
- `warnings` keeps its array-of-objects shape. No `count` key is added to it, and the two views keep
  disjoint identities so a `SearchWarning` entry can never merge with a typed `structured_warnings`
  entry.
- `site_map.origin` stays the origin the caller named, and no payload key is added. Content from
  the entry origin and its `www.` twin only, at the entry scheme and port.
- `coverage.empty_state_reason` gains one value. The enum name, the `knowledge_brief_<reason>:`
  warning convention, and the `WarningCode` set are unchanged.
- `diagnostic` detail is untouched: deduplication is a projection behaviour, not a record rewrite.

## Required production changes

| File | Change |
| --- | --- |
| `src/mcp/projection/warning_views.rs` | Object identity no longer requires `code`; a missing code contributes an empty component so object entries deduplicate among themselves. |
| `src/fetch/origin.rs` | One twin rule shared by the redirect hop and candidate admission. |
| `src/fetch/site_map.rs` | Candidate admission accepts the entry origin or its `www.` twin at the same scheme and port. |
| `src/meta/knowledge_delta/plan.rs` | `EmptyStateReason::RetrievalFailed` with the wire value `retrieval_failed`. |
| `src/meta/knowledge_delta/execute.rs` | Select the new reason for the zero-provider live case, and its warning text. |
| `tests/mcp_projection.rs`, `tests/site_map.rs`, `tests/knowledge_delta_brief.rs`, `tests/docs_config_snippets.rs`, `tests/web_search_integration.rs` | Regression tests and negative controls below. |
| `docs/` and `architecture/` | The documentation updates below. |

## Work packages

### WP1 — Deduplicate the object-shaped `warnings` view (invariant, M)

Extend `warning_identity` so the object branch does not require `code`: when the key is absent, use
an empty code component and the object `provider_ids` or `provider_id` plus `message`, keeping the
existing sort and dedup of provider ids. Leave the string branch unchanged: a warning string keeps
the `fetch_warning` code component, so a string and an object carrying the same text never merge.
`deduplicate_warning_array(warnings, false)` keeps its no-count behaviour, and `structured_warnings`
keeps the count merge it already has. Every object entry in a `warnings` array is a `SearchWarning`
by construction: the search, repo, security, forge, and evidence-bundle responses carry
`Vec<SearchWarning>` (`src/meta/response.rs:37`), while the fetch and batch paths push
`Value::String` through `warning_short_form` (`src/core/warning.rs:980`) and
`src/mcp/tools/batch_fetch_budget.rs:189`. Confirm that producer set before accepting the fallback,
because a future object shape that carries `message` without `code` would deduplicate under the
same identity.

Correct the four M007 closure-record statements that misdescribe the measured evidence: the WP5 row
(`plans/closure/mcp-tool-surface/007-status.md:20`), the F6 row (`:37`), the probe table (`:123`,
which reads "8 string / 3 structured warnings"), and the measured paragraph (`:138`) must say that
the repeated `brave` entries are `{provider_id, message}` objects in `warnings`, that they were not
collapsed by M007, and that the 49.2 percent combined figure is the result of the structured view
alone. Do not change the record status, the milestone status, or any evidence figure, and do
not reopen M007.

Acceptance: a projected payload with six identical `{provider_id, message}` entries carries one;
two entries with the same message and different providers stay separate; an object entry and a
string entry with the same text stay separate; `diagnostic` output is byte-identical to the input;
the four search tools report no repeated identical warning; `26-research-compare` carries 3
`warnings` entries instead of 8, loses at least 55 percent of that view, and the combined warning
bytes fall by at least half from the 4,503-byte baseline, closing the M007 target its closure
record records as unmet.

### WP2 — Admit the www/apex twin in site-inventory candidates (invariant, M)

Express the twin rule once in `src/fetch/origin.rs` and use it for both the redirect hop and
candidate admission, instead of a second `www.` comparison in `site_map.rs`. A candidate is
admitted when its `OriginKey` equals the entry `OriginKey` or its `www.`-toggled twin with the same
scheme and port, and, under `include_subdomains`, when its host is a subdomain of the entry host or
of the twin host. Keep the IP-literal and userinfo refusals, the query normalization, the URL length
bound, the duplicate accounting, and every other cross-origin refusal unchanged.

Acceptance: an entry at `www.<host>` whose sitemap is served from `<host>` and lists `<host>` URLs
returns those entries; the existing inverse fixture still passes; a sitemap listing a different
registrable domain, a different scheme, or a different port is still counted as cross-origin;
`site_map.origin` remains the entry origin; `site_map_cross_origin_redirect` remains for a hop
outside the twin; the 35 counted refusals in `44-fetch-site` become admitted entries and the live
re-take returns a non-empty `urls`.

### WP3 — Name the retrieval failure in the brief empty state (invariant, S)

Add `EmptyStateReason::RetrievalFailed` with the wire value `retrieval_failed`, and select it at the
call site when the live branch found no successful provider, a cutoff resolved, and the refresh
searched live, before the date-accounting branches. Keep `empty_state_reason()` at seven parameters
so the clippy argument-count lint is not tripped. When no cutoff resolved, `NoCutoffResolved` stays,
because the existing `cutoff_override` recovery hint is the actionable message there. Add the
warning message `no selected provider returned a result, so no dated evidence was compared` to
`empty_state_warning`. No test enumerates the full vocabulary — `tests/knowledge_delta_brief.rs`
pins three individual values — so the addition breaks no enumeration and needs its own assertion.
The existing failure warning keeps naming the failed providers, and
`not_evidence_of_absence` and `budget_exhausted` keep their documented values; no `isError` and no
retrieval behaviour changes.

Acceptance: the zero-provider payload with a resolved cutoff carries `retrieval_failed`, no
`knowledge_brief_no_dated_sources` warning, one `knowledge_brief_retrieval_failed` warning, and the
failure warning; the zero-provider payload with no cutoff still carries `no_cutoff_resolved` and its
`cutoff_override` hint; an ordinary live run with selected undated cards still carries
`no_dated_sources`; an `index` refresh is unaffected.

### WP4 — Correct the documented search budget and guard it (polish, S)

Replace the six stale example values with the shipped default, or remove the `timeout_ms` line from
example blocks that do not discuss timeouts, keeping the Keyless Default block as the one complete
statement. Correct the Timeout Controls Search row.

Add a guard in `tests/docs_config_snippets.rs` that parses every fenced configuration block in
`docs/config.md` and `docs/codegg-integration.md` — including the `parse-only` blocks the current
extractor skips — and asserts that a present `[search] timeout_ms` equals
`default_search_timeout_ms()`, and that both documented default statements carry that value, the
Search Defaults table row and the Timeout Controls Search row, formatted from the constant rather
than typed by hand. The assertion reads the parsed `[search]` table and never matches the text
`timeout_ms = 8000`, so the correct 8,000 ms `[fetch]` default in the same files is not caught.

Acceptance: no fenced `[search]` block in the two files carries a value other than the shipped
default; both default statements are rendered from the constant; the guard fails on the baseline
strings and passes after the correction; `docs_config_snippets` stays keyless and offline.

### WP5 — Verification and closure (invariant, S)

Add the regression tests and negative controls for WP1 through WP4, run the focused suites and the
canonical gate, update the documentation, re-take the probes, and write the closure record.

Acceptance: the focused suites and `make check` pass on the exact candidate; each negative control
fails for the reason the plan names; the closure record carries the four-row requirement-to-evidence
matrix and the before/after probe figures; the registry and the addendum describe M008 as `closed`
in the same change; no predecessor closure record changes status.

## Ordering and dependencies

WP1, WP2, and WP3 are independent code changes and may land in any order; WP1 lands first because it
changes the warning bytes the other probes report. WP4 is documentation and its guard, and lands
after the code packages so the guard is written against final values. WP5 runs last.

Dependencies: hard — none, because M007 is `closed` on `744570b` and its closure record is present.
Interface — closed M007 and its closure record; M005 (`ready`, untouched); ADR-0011, ADR-0016, and
ADR-0022, all accepted. Soft — none.

## Failure, timeout, and recovery semantics

No new outbound path. WP2 admits only hosts inside the origin the caller named or its one `www.`
twin, at the same scheme and port, so the existing redirect policy, circuit breaker, retry budget,
and byte bounds still govern every request; a hop outside the twin keeps its current refusal and
count. WP3 changes no retrieval attempt, no deadline, and no `isError`: the zero-provider branch
already returned a successful envelope, and only the reason and its warning change. WP1 is
presentation only, and a deduplicated `warnings` array is never the sole record of an event, because
`structured_warnings` keeps its codes and counts and `providers_failed` keeps its id list.

## Compatibility and migration

- `warnings` may carry fewer entries for a caller that counted duplicates. No key is added, removed,
  or renamed, and entry order follows first occurrence.
- `coverage.empty_state_reason` gains `retrieval_failed`. This is a new value only for the
  zero-provider live case with a resolved cutoff, which previously reported `no_dated_sources`.
- Site inventory may return entries where it previously returned none, and those entries can carry
  the twin host. This is the intended correction; the adverse consequence is recorded as a known
  limitation.
- No configuration migration, cache invalidation, `renderer_version` bump, dependency change, or
  Python binding change. `empty_state_reason` is a response value, not an input-schema property, so
  `tool_inventory_parity` must stay green without an edit; if it fails, stop and report.

## Required tests

- `tests/mcp_projection.rs`: object warnings deduplicate by provider and message without a count;
  object and string entries never merge; `diagnostic` is unchanged; the six-identical case collapses
  to one. Negative control: with the `code` requirement restored, the same payload keeps six entries.
- `tests/site_map.rs`: the real-shape fixture — entry at `www`, sitemap served from the apex listing
  apex URLs, entries returned; a different registrable domain, scheme, or port still refused; the
  existing inverse fixture unchanged. Negative control: the unmodified admission rule admits fewer
  entries than the fixture lists.
- `tests/knowledge_delta_brief.rs`: the zero-provider payload with a resolved override carries
  `retrieval_failed` and no date-reason warning; the no-cutoff case keeps `no_cutoff_resolved`; the
  undated-card case keeps `no_dated_sources`. Negative control: the unfixed selection returns
  `no_dated_sources` for the zero-provider case.
- `tests/docs_config_snippets.rs`: the timeout guard, with its baseline failure recorded.
- `tests/web_search_integration.rs` and the four search surfaces: any assertion that counts repeated
  provider warnings must assert the deduplicated shape.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test research_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test dispatch_fault_injection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_config_snippets
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-take, using the retained driver and call files: `26-research-compare` for the warning
views, and `44-fetch-site` for the site inventory. For the zero-provider brief, use a probe whose
`[search] timeout_ms` is small enough that the aggregate deadline expires before any response, and
record the resulting `empty_state_reason`. Retain the fixed round beside the existing one and put
the before/after table in the closure record.

## Documentation and record updates

- `docs/tool-matrix.md:13` and `docs/agent-workflows.md:254` list the reason vocabulary; add
  `retrieval_failed` with the condition that produces it.
- `docs/config.md:812-820` lists the live reasons; add `retrieval_failed`.
- `docs/knowledge-delta-cutoffs.md:110` says a manual cutoff with undated cards still reports
  `no_dated_sources`; qualify it for the case where no provider returned a card.
- `docs/config.md` and `docs/codegg-integration.md` carry the corrected examples and tables of WP4.
- `architecture/fetch.md` § Site discovery redirect rule gains one sentence: candidate admission
  applies the same twin rule to the URLs a sitemap lists, not only to the hop that fetched it.
- `architecture/mcp.md:19` already describes `warning_views.rs` as owning the deduplicated views;
  extend that line only if it now overstates the string-only case.
- `plans/closure/mcp-tool-surface/007-status.md`: the two WP1 record corrections. Status unchanged.

## Acceptance criteria

- A search payload with repeated identical `{provider_id, message}` warnings projects to one entry
  per provider and message, with no new key and no count, and `diagnostic` is byte-identical.
- The real-shape www-to-apex site inventory returns entries; a different registrable domain, scheme,
  or port is still refused; `site_map.origin` still reports the entry origin.
- A zero-provider `knowledge_brief` with a resolved cutoff reports `retrieval_failed` and no
  `no_dated_sources` warning; a call with selected undated cards still reports `no_dated_sources`.
- Every fenced `[search]` example and both documented default statements agree with
  `default_search_timeout_ms()`, behind a guard that fails on the baseline.
- `make check` is green, the `tools/list` surface is byte-identical, and
  `check-planning-consistency.py` passes.

## Stop conditions and non-goals

Stop and return a decision if deduplicating `warnings` would require a new key on the search-tool
output schema or a fingerprint re-pin; if the twin rule would admit any host outside the entry
origin and its one `www.` twin, span a scheme or port change, or follow more than the existing hop;
if the new reason would need a Python binding change; or if the documentation guard can only be
written with an allowlist of intentional overrides.

Non-goals: adding a count to `warnings`; changing `site_map.origin` or adding a redirect-target key;
adding a `timeout_ms` argument to any tool; `batch_fetch` unknown-field validation; the character
clamp documentation wording; the empty `next_actions` templates owned by M005; any new tool, alias,
advertised argument, preset, provider, configuration key, `WarningCode`, or default; retrieval,
ranking, provider-selection, or fetch-safety changes; reopening M007, withdrawing any of its
criteria, or editing archived plans.

## Known limitations recorded at registration

- The `warnings` view still has no occurrence count. The M007 wording "with an occurrence count" is
  met on `structured_warnings` only, because adding a key to the search-tool `warnings` objects is
  an output-shape change this milestone does not take.
- A caller that requests `www.<host>` may receive `<host>` URLs in `site_map.urls` while
  `site_map.origin` reports the requested origin. The alternative, a redirect-target key, is not
  added.
- The WP4 guard covers fenced configuration blocks and the two default statements, not prose that
  mentions a budget in a sentence.
- The `44-fetch-site` and `26-research-compare` re-takes need network access. If a re-take cannot be
  produced, the fixture-driven test is the evidence and the closure record says so.

## Closure evidence

`plans/closure/mcp-tool-surface/008-status.md` must record the exact candidate SHA, the four-row
requirement-to-evidence matrix (F1 to F4), the focused suite results, `make check`, the negative
controls with the reason each one fails, the before/after probe figures for the three probes, the
byte-identical `tools/list` confirmation, the two M007 record corrections with their anchors, and an
explicit statement that no predecessor closure record changed status. The closure commit updates
this plan, `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, and the registry rows in the
same change.

## Handoff notes

- Read `src/mcp/projection/warning_views.rs` before touching identity: the string and object
  branches must stay disjoint, and the existing test asserts exact array equality at three detail
  levels.
- `normalize_candidate` is called for sitemap entries, child sitemaps, and crawled links. The twin
  rule must apply uniformly, or a child sitemap discovers entries the page crawl then refuses.
- `empty_state_reason()` is a pure function with one call site; prefer selecting the new reason at
  the caller over growing the parameter list.
- `docs/config.md` has intentionally non-default providers in most example blocks. Only the search
  `timeout_ms` is being normalized, not the rest of each block.
- The repository forbids code comments; keep the diff to code, tests, and these documents.


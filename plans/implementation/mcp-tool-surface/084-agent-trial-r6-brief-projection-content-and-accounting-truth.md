# M084 — Agent-trial r6 brief projection content fidelity and character accounting

Status: closed
Date: 2026-12-17
Owner: brief projection content fidelity, fetch character accounting, and nested truth markers
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `6ba8619` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M079-M083 (`plans/closure/mcp-tool-surface/079-status.md` through `083-status.md`), plus closed M012/M014 (brief projection and truncation truth), M010 (explicit request fidelity), M036 (readable-text character measure), and M044 (advertised description contract). This plan registers the defects found by the fresh 121-probe base, 13-probe operator, and supplementary brief probes in the 2026-12-17 agent trial r6.
Registered by: the 2026-12-17 agent trial r6 against `6ba8619`; retained evidence is under `~/eggsearch-evidence/2026-12-17/agent-trial-r6/`.

Why ready and not proposed: all findings are fixed by existing contracts. `docs/features.md:24-31` defines `chars_returned` as the M036 readable-text measure: Unicode scalar values in `text` plus bounded visible metadata; `src/mcp/tools/batch_fetch.rs:1474-1536` implements that measure across web, repo, and site payloads, and `src/core/batch_fetch.rs` records `total_chars_returned` as the sum across items. `docs/tool-matrix.md:198` and `architecture/mcp.md:454-465` state that brief is a lossy view, never a filter, that keeps identity, status, trust, warnings, applicability, citation, and failure-vs-absence truth. `docs/tool-matrix.md` tool rows and output schemas name `site_map`, `entries`, `claims`, `security_context`, `vulnerabilities`, and the reserved truth markers. `docs/tool-matrix.md` and `docs/features.md` document explicit `include_links` fidelity, and `docs/tool-matrix.md:198` documents `repo_map` entries and truncation accounting. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M084.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: an agent must receive the evidence the request asked for, and each flag and count must state its actual meaning.
- `plans/001-terminology-and-domain-model.md` §§1, 3: `chars_returned`, `total_chars_returned`, `returned_count`, `omitted_count`, `output_truncated`, and `response_detail: brief` keep their stated meanings across tools.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. The brief projection silently erases requested and primary structured content, reports character counts that do not match the documented readable-text measure or its own telemetry, and strips nested failure/absence/truncation truth markers that the compact projection had already computed.

## Current implementation evidence at `6ba8619`

### A1 — brief fetch `chars_returned` ignores visible metadata and disagrees with telemetry

- Probe `fetch_detail_brief` (`~/eggsearch-evidence/2026-12-17/agent-trial-r6/probes/fetch_detail_brief.json`) returns `results[0].chars_returned: 226` and top-level `total_chars_returned: 226` while its visible framed `title` is 85 characters and `telemetry.total_chars_returned` stays `311` (226 + 85).
- Probe `fetch_brief_repo` (`edge-brief-probes/fetch_brief_repo.json`) clips repository text to 4,000 characters and reports `chars_returned: 4000` and `total_chars_returned: 4000`, while visible `locator` metadata is kept in the response and `telemetry.total_chars_returned` still reports `9770`. Probe `fetch_brief_links` (`edge-brief-probes/fetch_brief_links.json`) reports 2,230 against telemetry 4,436 because links were stripped (A2).
- `src/mcp/projection.rs:705-739` `recompute_brief_fetch_chars` counts only `response.text` characters and never updates `telemetry.total_chars_returned`. The canonical measure in `src/mcp/tools/batch_fetch.rs:1474-1536` (`batch_returned_chars`) counts text plus bounded visible metadata: title, description, link URL/text, site map origin and URL source/lastmod, and repo locator values plus citation URLs. Moving that shared helper into `src/core/batch_fetch.rs` lets the projection reuse the exact same measure and omits mcp-to-mcp duplication.

### A2 — brief fetch silently strips requested structured content and repo citation truth

- Probe `fetch_brief_site` (`edge-brief-probes/fetch_brief_site.json`) returns `response: {}` for a successful site item although `fetched: 1`, `ok: true`, and `chars_returned: 121`; the compact site response `probes/fetch_shared_site_scope.json` shows the producer emits `site_map` with `origin`, `scope`, `counts` (including `anchors_seen`, `sitemap_entries_seen`, `out_of_scope_skipped`), `robots_sitemaps`, `sitemap_index_used`, `empty_state_reason`, `truncated`, and `urls[].url/source/lastmod`.
- Probe `fetch_brief_links` dials `include_links: true` and receives `chars_returned: 2230` with no `links`, no `links_seen`, no `links_truncated`, and no link markers, while compact `probes/fetch_links_compact.json` honors the explicit request with 37 links (each `url`, `text`, `link_kind`, `same_domain`) and markers.
- Probe `fetch_brief_repo` retains only `locator: {"kind":"remote","path":"README.md"}`, dropping `host`, `owner`, `repo`, and `ref_name`; compact `probes/alias_repo_fetch.json` also carries `browser_url`, `ref_resolved`, `selected_span`, `code_span`, `returned_line_start`, `returned_line_end`, `total_lines`, `representation`, and token/text markers absent from the brief.
- `src/mcp/projection/brief_fields.rs` is an allowlist that lacks `site_map`, `links`, `links_seen`, `links_truncated`, `links_truncated_reason`, `links_omitted_in_compact`, `link_kind`, `same_domain`, `representation`, `browser_url`, `raw_url`, `permalink_url`, `raw_permalink_url`, `fetched_url`, `ref_resolved`, `returned_line_start`, `returned_line_end`, `total_lines`, `selected_span`, `code_span`, and nested document keys; `reduce_brief_fields` (`src/mcp/projection.rs:753-770`) recursively strips every nested key absent from the allowlist, and only `change`/`input_template` bypass recursion. A focused or container fetch brief also loses the entire `document` object (metadata, outline, and content-bearing `parts`) because `document` is not allowed at all.

### A3 — brief `repo_map` erases entries and repository identity

- Probe `repo_map_brief` (`edge-brief-all-probes/repo_map_brief.json`) returns `returned_count: 0`, `omitted_count: 0`, `output_truncated: false` with no `entries` and no `host`, `owner`, `repo`, `ref_name`, `resolved_ref_name`, `default_branch`, `tree_sha`, `provenance_pinned`, or `projection_entries_truncated`, although `mode: native`, `commit_sha`, and the provider warning are present. Compact `probes/repo_map_tokio.json` emits 42 entries with `path`, `kind`, `url`, `raw_url`, `language`, `size` plus the full repository identity and `projection_entries_truncated`.
- `src/mcp/projection/brief_fields.rs` lacks `entries`, `host`, `owner`, `repo`, `ref_name`, `resolved_ref_name`, `default_branch`, `tree_sha`, `provenance_pinned`, and `projection_entries_truncated`, and `src/mcp/projection.rs:314-323` omits `entries` from the brief primary-array key list, so `returned_count`, `omitted_count`, and `output_truncated` cannot account for entry omission.

### A4 — brief research and security projections erase primary evidence

- Probe `research_search_brief_claims` (`edge-brief-rs-probes/research_search_brief_claims.json`) drops all `claims` that compact `probes/research_search_runtimes.json` and `probes/research_search_api_docs.json` publish (claim id, type, confidence, supporting/conflicting source ids, missing evidence, source-quality notes, text) and drops `research_domain`; `evidence_gaps` retains only `kind`/`message`, losing `affected_claim_ids`, `affected_source_ids`, and `recommended_actions`.
- Probe `security_search_brief_kev` (`edge-brief-rs-probes/security_search_brief_kev.json`) reduces `vulnerabilities` to `[{"severity":"critical","source":"osv"}]` and drops `security_context` and `resolved_identifiers`; compact `probes/security_search_kev_guidance.json` carries `security_context.query_kind`, `identifiers`, `source_quality`, `vulnerability_summaries[].kev`, `affected_packages`, and vulnerability records with `cve_ids`, `ghsa_ids`, `osv_ids`, `cvss_score`, `kev`, `summary`, versions, and ranges.
- `brief_fields.rs` lacks `claims`, `research_domain`, `security_context`, `resolved_identifiers`, `kev`, `cve_ids`, `ghsa_ids`, `osv_ids`, `rustsec_ids`, `summary`, `cvss_score`, `cvss_vector`, `affected_ranges`, `patched_ranges`, `vulnerable_versions`, `patched_versions`, `published_at`, `modified_at`, `affected_claim_ids`, `affected_source_ids`, `recommended_actions`, and nested structured action inputs (`batch_item`, `structured_repo_fetch`), and the recursive filter strips nested objects even when the outer key is kept.

### A5 — brief nested truth and truncation markers are stripped

- Compact live probes emit `retrieval_status` with `empty_state_reason`/`selection_counts`, `routing_summary` with `selected_count`/`skipped_count`, `capability_summary` with enforced/approximated/not-enforced counts, `projection_excerpts_trimmed`, `derived_intent`, `resolved_hints_summary`, and complete `trust_markers` (`injection_hits`, `control_chars_removed`, `text_framed`, `text_sanitized`, `text_truncated`); brief probes retain only a subset, and `src/mcp/projection.rs:852-905` already builds `retrieval_status_minimal`/`routing_summary`/`capability_summary` with those fields only for `reduce_brief_fields` to remove them. The reserved markers `projection_excerpts_trimmed`, `suggested_fetches_omitted`, and `next_actions_omitted` are missing from the allowlist.
- This violates the documented rule that brief never erases failure-vs-absence state or truncation truth (`architecture/mcp.md:454-465`, `docs/tool-matrix.md:198`).

### A6 — why earlier verification did not catch it

- `tests/mcp_projection.rs:1990-2055` asserts brief `chars_returned` equals `text` for fixtures with no visible metadata (no title/links/locator/site map), so the canonical readable-text measure and telemetry agreement were never exercised.
- `tests/mcp_projection.rs:2197-2269` tests `repo_map` compact root-entry dedup and caps, but asserts only that brief drops `root_entries`; it never asserts brief retains `entries` or identity.
- `tests/mcp_projection.rs` brief preservation tests cover applicability, PDF coordinates, stable IDs, and warning normalization, but not `site_map`, explicit `links`, repo citation fields, focused/container `document` metadata/parts, research `claims`, security `security_context`/KEV identity, or nested truth markers.
- The live r6 matrix exercised those response paths but the earlier review treated compact/brief differences as lossy projection rather than checked brief output against the documented content/measure contract.

## Objective

1. Move the canonical readable-text measure from `src/mcp/tools/batch_fetch.rs` into `src/core/batch_fetch.rs` as `pub(crate) fn batch_returned_chars` with its private metadata helpers, update all callers (tools/batch_fetch.rs, tools/batch_fetch_item.rs, tools/tests.rs), and make `recompute_brief_fetch_chars` in `src/mcp/projection.rs` measure each emitted result's projected `response` with that helper using the item type (`web`/`repo`/`site`), set each item's `chars_returned`, set top-level `total_chars_returned` to the sum, and update `telemetry.total_chars_returned` when telemetry is present. Failed/omitted items with null response contribute 0.
2. In `src/mcp/projection/brief_fields.rs`, add the missing content/citation/truth keys and document metadata/outline/parts keys; in `src/mcp/projection.rs`, treat evidence/structure containers (`site_map`, `links`, `locator`, `code_span`, `selected_span`, `entries`, `claims`, `security_context`, `resolved_identifiers`, `kev`, `selection_counts`, `capability_summary`, `batch_item`, `structured_repo_fetch`, `declared_dates`) as structural passthroughs alongside `change`/`input_template`. Keep `document` allowlisted so brief retains its identity/metadata/outline/content parts without duplicating bulky `blocks`/`chunks`; keep explicit `links` and site map fully visible up to the brief budget.
3. Add `entries` to the brief primary-array key list so `repo_map` brief reports `returned_count`, `omitted_count`, and `output_truncated` from the retained entries and emits the existing omission warning when the budget removes entries.
4. Add all missing research/security evidence keys and structured action inputs so `research_search` brief keeps `claims`, `research_domain`, and gap identifiers/actions, and `security_search` brief keeps `security_context`, `resolved_identifiers`, and the full vulnerability evidence including KEV/ids/CVSS/versions/ranges/summary.
5. Retain the nested truth markers from compact (`empty_state_reason`, `selection_counts`, `selected_count`, `skipped_count`, `capability_summary` counts, `derived_intent`, `resolved_hints_summary`, `projection_excerpts_trimmed`, `projection_entries_truncated`, `suggested_fetches_omitted`, `next_actions_omitted`, and complete `trust_markers`).
6. Update `docs/tool-matrix.md`, `architecture/mcp.md`, and `docs/features.md` to state the brief fetch measure/telemetry rule and the retained structured content and truth markers.

## Non-goals

- Do not change tool names, aliases, request/response schemas, advertised descriptions, providers, warning codes, config keys, default budgets, or the diagnostic/compact/standard projections; no advertised-surface re-pin is expected.
- Do not widen brief to retain ranking/quality metadata that the brief contract intentionally reduces (search card `metadata`/`quality`/`providers`/`score`, group `quality_summary`, repository categorized duplicate sections `ci`/`docs`/`tests`/`examples`/`manifests`/`important_*`, document `blocks`/`chunks` duplicates); the existing reduction tests stay valid.
- Do not change omission accounting order for existing primary arrays, the omission warning wording, the brief budget floor, warning normalization, or the M083 fixes.
- Do not add a fixture, warning code, tool, alias, provider, config key, or dependency; do not edit closed plans or closure records.

## Invariants that cannot regress

- For every brief fetch/batch_fetch result with a non-null response, `chars_returned` equals the M036 readable-text measure on that projected response (Unicode scalar values in `text` plus bounded visible metadata: title, description, link URL/text, site map origin/URL source/lastmod, repo locator values plus citation URLs). `total_chars_returned` equals the sum over emitted items, and `telemetry.total_chars_returned` matches when telemetry exists; failed/omitted items contribute 0. Payload character accounting (`payload_chars`/`total_payload_chars`) stays the serialized projected response count.
- Brief `fetch`/alias item responses never replace a successful site response with `{}`, never drop explicit `include_links` links/markers, never drop repository locator identity/citation URLs/line-span truth/representation, and retain document identity/metadata/outline/content parts without duplicate block/chunk bodies.
- Brief `repo_map` retains repository identity and `entries`; `returned_count` equals retained entries, `omitted_count` counts entries dropped by the brief budget, and an over-budget map warns and sets `output_truncated`.
- Brief `research_search` retains `claims`/`research_domain`/gap evidence; brief `security_search` retains `security_context`/`resolved_identifiers` and vulnerability identifiers/CVSS/KEV/versions/ranges/summary; structured action inputs survive brief reduction.
- Brief never strips nested failure-vs-absence, routing, capability, truncation, or trust markers that compact published.
- `diagnostic` passthrough, compact/standard byte behavior, warning normalization truth, and existing budget/omission tests remain unchanged; `cargo fmt --check`, focused suites, and `make check` exit 0; edited source files stay at or below 1,600 lines and 80 KB.

## Expected production changes

- `src/core/batch_fetch.rs`: shared `pub(crate) fn batch_returned_chars` plus private metadata helpers.
- `src/mcp/tools/batch_fetch.rs`: remove the local helpers and import the core helper; keep `finish_batch_result` behavior identical.
- `src/mcp/tools/batch_fetch_item.rs`, `src/mcp/tools/tests.rs`: update imports to the core helper.
- `src/mcp/projection.rs`: canonical brief fetch char/telemetry recomputation; structural passthrough keys and `entries` primary key.
- `src/mcp/projection/brief_fields.rs`: add fetch/document/repo_map/research/security/truth keys.
- `tests/mcp_projection.rs`: add the pre-fix regressions for A1-A5 and the document/metadata guard.
- `docs/tool-matrix.md`, `architecture/mcp.md`, `docs/features.md`: state the measure/telemetry agreement and retained brief content/truth.
- `docs/test-inventory.md`, `plans/closure/mcp-tool-surface/084-status.md`, `plans/registry.md`, `plans/subsystems/mcp-tool-surface-corrective-addendum.md`.

## Migration and compatibility

No request or response schema changes. Brief fetch responses keep their existing fields and add the previously dropped structured content/truth markers; `chars_returned`/`total_chars_returned` now follow the already documented M036 measure and agree with `telemetry.total_chars_returned`, so numeric values may increase when visible metadata is present (they describe more returned content) or decrease to the clipped value when brief clips text. Brief `repo_map` responses now include `entries`/identity and account for them in `returned_count`/`omitted_count`; brief search responses retain structured evidence and nested markers. Diagnostics, compact, standard, schemas, and advertised surface are unchanged. No config migration, provider change, or new fixture is needed.

## Ordered work packages

1. **WP1 — Regress.** Add the M084 regression tests; on the pre-fix tree confirm each fails for the recorded reason and retain logs under `~/eggsearch-evidence/2026-12-17/m084/`.
2. **WP2 — Accounting fix.** Move the shared char measure into `src/core/batch_fetch.rs`, update callers, recompute brief fetch item/top/telemetry chars.
3. **WP3 — Brief content/truth.** Extend `brief_fields.rs` and structural passthroughs; add `entries` primary key; verify site/links/repo/document/repo_map/research/security/truth regressions.
4. **WP4 — Focused suites.** Run `mcp_projection`, `batch_fetch_retrieval`, `mcp_tools`, `static_guards`, `mcp_tool_contract`, `mcp_schema_slimming`, `docs_tool_names`; run `cargo fmt --check`.
5. **WP5 — Mutation.** Revert each fix category in turn (char/telemetry recompute, fetch structured allowlist/passthrough, repo_map entries/primary key, research/security allowlist, nested truth keys), confirm the matching regression fails, restore byte-identically, and retain hashes and logs.
6. **WP6 — Live re-run.** Build the fixed binary and run the fresh r7 base trial, operator trial, and supplementary brief probes under `~/eggsearch-evidence/2026-12-17/agent-trial-r7/`; verify r6 parity for probe errors and `model_resolution`, verify all M084 fixes live, and audit the r7 brief matrix for any new defect.
7. **WP7 — Verify, document, record.** Update docs/test inventory, run the canonical gate, write the closure record, flip plan/registry/addendum statuses, verify planning consistency, commit as work progresses, and run a closing gate on the closed tree.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_tool_names
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/tool-matrix.md:198` brief paragraph and fetch/brief rows; `architecture/mcp.md:454-465` brief bullet and per-tool reducer notes; `docs/features.md:24-31` unified fetch budget note.
- `docs/test-inventory.md` suite counts, focus sentences, and measured totals; closure, registry, addendum.
- Module ratchets: `src/mcp/projection.rs`, `src/mcp/projection/brief_fields.rs`, `src/core/batch_fetch.rs`, `src/mcp/tools/batch_fetch.rs` stay at or below 1,600 lines and 80 KB; test files are not source ceilings.

## Acceptance criteria

1. A brief fetch item with visible title/locator/link/site-map metadata reports `chars_returned` equal to the M036 readable-text measure of its projected response, `total_chars_returned` equals the sum over emitted items, and `telemetry.total_chars_returned` matches; a clipped oversized item's chars describe the clipped returned text plus metadata; failed/omitted items contribute 0; fixtures without telemetry stay without telemetry.
2. A successful site fetch brief keeps its `site_map` inventory (origin/scope/counts/empty state/URLs), an explicit `include_links` brief keeps `links` and link markers/fields, a repo fetch brief keeps locator identity, citation URLs, `representation`, `ref_resolved`, span/line truth, and a focused or container document brief keeps document metadata/outline/content parts while omitting duplicate `blocks`/`chunks`.
3. A `repo_map` brief keeps `entries` and repository identity, reports `returned_count` equal to retained entries with `omitted_count: 0` and `output_truncated: false` when they fit, and reports exact omitted count, `output_truncated: true`, and an omission warning when the budget removes entries.
4. A `research_search` brief keeps `claims`, `research_domain`, and gap affected ids/recommended actions; a `security_search` brief keeps `security_context`, `resolved_identifiers`, and vulnerability ids/CVSS/KEV/versions/ranges/summary; structured action inputs survive.
5. Brief keeps `empty_state_reason`, `selection_counts`, routing selected/skipped counts, `capability_summary` counts, `derived_intent`, `resolved_hints_summary`, projection/excerpt/action omission markers, and complete `trust_markers`; diagnostic/compact/standard behavior and existing budget tests stay unchanged.
6. Pre-fix regressions fail, post-fix focused suites and `make check` exit 0, each mutation fails its regression and restores byte-identically, and fresh r7 base/operator/supplementary brief trials show the fixes live with r6 error/model-resolution parity and no new live defect.

## Stop conditions

- If moving `batch_returned_chars` changes M036 values or breaks batch budget tests, stop and reconcile the shared helper before changing projection behavior.
- If retaining structured content causes brief budget violations or omits a successful fetch item in the live probes, stop and add a bounded reduction rather than widening the budget silently.
- If retaining nested truth keys changes compact/standard/diagnostic bytes or any existing projection test beyond expected brief output, stop and record the conflict.
- If the r7 live audit finds a new defect, register it as a separate corrective plan rather than folding it into M084.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored file hashes, focused suite logs, canonical gate log ending in `GATE_EXIT: 0`, measured test counts, closure record, registry/addendum updates, planning consistency log.
- Fresh post-fix r7 base, operator, and supplementary brief trials under `~/eggsearch-evidence/2026-12-17/agent-trial-r7/`, each probe JSON carrying probe id, date, version, and egress class, with r6 baseline retained unchanged, plus an r6/r7 parity and fix verification summary.

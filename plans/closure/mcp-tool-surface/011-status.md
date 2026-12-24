# M011 — Request-Surface Honesty: Unnamed Item Errors, a Misattributed Repo Failure, Ignored Unknown Fields, and the Description Budget: Closure

Status: closed
Date: 2026-12-06
Baseline: `90406a7` on `release/v0.4.5`
Plan: `plans/implementation/mcp-tool-surface/011-request-surface-errors-unknown-fields-and-descriptions.md`
Implementation commit: `d347b10`
Live evidence: `~/eggsearch-evidence/2026-12-06/agent-trial-r4/` (baseline), `~/eggsearch-evidence/2026-12-06/agent-trial-r6/` (re-take, `step6`, `step9`, `step10`, `step12`)
Follow-up commits after the implementation commit: the hidden-argument-key alias fix, the `knowledge_delta` module split, and the CSV content-type documentation correction (all folded into this closure change)

M007 and M008 stay `closed`. No M007 or M008 acceptance criterion is withdrawn, and neither
closure record is edited by this milestone.

## Delivered

| WP | Change | Files |
|---|---|---|
| WP1 | A rejected `fetch` item names the offending field and its accepted values. The item's present keys are pre-validated against the discriminated shape, so the error carries `items[<index>].<key>`, the accepted values for that key, and a repair that keeps the rest of the item unchanged. An unknown item key is still rejected and is named. The error when the `type` discriminator itself is missing or unknown is unchanged, and the error `code` stays `invalid_request`. | `src/mcp/tools/fetch.rs:158-181`, `:201-222`, `:284-371`; `src/mcp/tools/common.rs:528+`; `src/mcp/tools/fetch.rs:684-686`; `tests/mcp_tools.rs:218` |
| WP2 | A missing repository is reported honestly. The host-selection hint is appended only when the failure is host-ambiguous; for `repository_not_found` the message names the repository and the host and stops. When the fallback produces no entries, the tool returns `upstream_failed` with the cause instead of a success-shaped empty layout. The `fallback_search` mode is kept for the cases where the fallback produced content. | `src/mcp/tools/repo_map.rs:225-243`, `:367`; `tests/mcp_tools.rs:319` |
| WP3 | Unknown top-level request fields are rejected. The shared dispatch boundary compares the raw argument keys with the tool's advertised schema properties plus a per-tool table of schema-hidden legacy keys, and rejects an unknown key with `invalid_request`, the key named, and the accepted field list. Keys beginning with `_` are tolerated. The hidden legacy keys keep working for their owning tools; a unit test derives that table from each tool's own argument struct so the two cannot drift. | `src/mcp/server.rs:31-101`, `:141-181`, `:1105+`; `src/mcp/tools/knowledge_brief.rs:19`; `tests/mcp_tools.rs:256` |
| WP4 | The request-level knobs are described and the documented response claim is corrected. The eight `fetch` request-level properties, the `response_detail` property on the four search tools, and the `include_local` property carry a non-empty description; `cache_policy` lists `cache_only`; the `repo_search` tool description says that local workspace search is opt-in configuration; and the container-document sentence in `docs/tool-matrix.md` states the content-type rule that decides whether a CSV is extracted as a container or rendered as text. | `src/mcp/tool_contract.rs:254`; `src/mcp/server.rs:333-337`, `:591-593`, `:927-931`; `src/mcp/tools/fetch.rs:529`; `docs/tool-matrix.md`; `architecture/fetch.md`; `tests/mcp_schema_slimming.rs:349`, `:421`; `tests/mcp_tools.rs:1775` |
| WP5 | The focused suites, the canonical gate, the live probe re-take, the test inventory, and this closure record. | `tests/mcp_tools.rs`; `tests/web_fetch_integration.rs`; `tests/repo_workflow.rs`; `tests/mcp_schema_slimming.rs`; `tests/mcp_tool_contract.rs`; `tests/tool_surface_live.rs`; `tests/static_guards.rs`; `docs/tool-matrix.md`; `docs/test-inventory.md`; `architecture/mcp.md`; `architecture/fetch.md`; `plans/closure/mcp-tool-surface/011-status.md`; `plans/registry.md`; `plans/subsystems/mcp-tool-surface-corrective-addendum.md` |

No tool, alias, advertised argument, provider, preset, config key, or default was added, and no
`response_detail` value or default changed.

## The description budget

The plan caps the `tools/list` growth at 1,200 bytes over the 32,862-byte M008 baseline and requires
the exact figure and sha to be pinned.

| Measurement | Value |
|---|---|
| M008 baseline `tools/list` | 32,862 bytes, sha256 `3a43c6c70ebf343d37fcf38a4952fa5dadb8a89bb11fd102df11d4765739270f` |
| M011 `tools/list` | 33,994 bytes, sha256 `485d34d3f2bb459f0013470c8ea2277c1d01eb8cfd1f64a6ea675ff86730c754` |
| Delta | **+1,132 bytes**, 68 bytes inside the +1,200 cap |
| Full+full advertisement fingerprint | `b5745252c85075cb` |
| Full+compact advertisement | 22,110 bytes, fingerprint `740b13082e47d09e` |

The pins live in `tests/mcp_schema_slimming.rs` (bytes, sha, and the exemption-list guard) and
`tests/mcp_tool_contract.rs` (fingerprints and bytes).

One further pin moved with the same delta. `tests/tool_surface_live.rs` records the tool-definition
byte reduction against the M029 baseline constants; the +1,132 bytes moved the recorded reduction
from -45,227 to -44,095 definition bytes and from -11,307 to -11,024 estimated tokens. The file
documents the re-measurement in its baseline comment, in the same style as the earlier
re-measurements it already carried.

The delta was kept inside the cap by reclaiming redundant prose rather than by deferring a
description: the `fetch` tool description dropped the sentence that duplicated "without fetching
discovered targets", and the `fetch.limit` property description was compressed. The canonical
`repo_search` description is now:

> Discover repository evidence across source, docs, issues, releases, and packages. A `symbol`
> requires a non-empty `query` or `owner`+`repo`. Local workspace search is opt-in configuration.

The compact profile's `repo_search` description carries the shorter clause "Local search is
opt-in.", because the compact surface had no headroom and the compact projection strips property
descriptions, so the tool description is the only place the fact can live there. This matches the
established pattern where `web_search`, `fetch`, and `research_search` already carry
compact-specific descriptions.

## Requirement-to-evidence matrix

The row numbers are the plan's F1–F4; each defect the plan names has its own row.

| # | Defect | Requirement | Negative control | Live evidence |
|---|---|---|---|---|
| F1 | A rejected `fetch` item never names the field | A web item with an invalid optional field returns a field-specific error naming the key and its accepted values; an unknown item key is still rejected and named | `fetch_item_rejections_name_the_field_and_accepted_values` asserts both the `items[0].<field>` path and the accepted-values list; the pre-M011 shape error is the negative control it replaces | `42-fetch-render`: 689 B → 347 B, `field: "items"` → `field: "items[0].render"`, `accepted: ["http_only","auto","browser"]`; `43-fetch-pdf`: 689 B → 594 B, `field: "items[0].pdf"`, accepted `object with optional fields: pages:string; pdf_password:string; include_media:boolean; pdf_ocr:never|auto|always` |
| F2 | A nonexistent repository reports success and blames the host | `repo_map` for a nonexistent repository returns `isError: true` with `repository_not_found`; the rate-limited and auth-required fallbacks keep their current shape and hint | `repo_map_missing_repository_is_upstream_failed_without_host_hint` asserts the error, the cause text, and the absence of the host-selection hint | `24-repo-map-missing`: 845 B, `isError: false`, `mode: "fallback_search"` → 134 B, `isError: true`, `{"code":"upstream_failed","message":"repository_not_found: repository eggstack/definitely-not-a-repo-xyz-404 was not found on github"}` |
| F3 | Unknown top-level fields are ignored | An unknown top-level argument key is rejected with the key named on all nine tools; `_`-keys are tolerated; the aliases still work | `unknown_top_level_fields_are_rejected_and_metadata_and_aliases_are_tolerated` covers the rejection, the `_` exemption, and the alias set; `every_hidden_argument_key_is_accepted` and `the_knowledge_brief_near_miss_keys_are_accepted` in `src/mcp/server.rs` derive the hidden-key table from each tool's own argument struct | `20-unknown-field`: 15,525 B, `isError: false`, ten results → 717 B, `isError: true`, `{"code":"invalid_request","field":"foo","message":"invalid arguments for \`web_search\`: unknown field \`foo\`; accepted fields: date_range, excerpt_count, exclude_domains, freshness, include_domains, intent, language, max_results, providers, query, region, response_detail, safe_search, timeout_ms", ...}` |
| F4 | Request-level knobs are undescribed, and one documented response claim is wrong | Every advertised request-level property has a non-empty description except a documented exemption list; `cache_policy` lists `cache_only`; the container-document documentation matches the measured CSV fixtures | `every_advertised_request_property_is_described_or_explicitly_exempt` compares the observed undescribed set against an exact ten-property exemption list, so a newly undescribed property fails the guard; `csv_document_includes_detected_format_and_parts` and `a_csv_served_as_text_plain_keeps_the_rendered_document_shape` are the two feature-on fixtures, and `csv_without_the_feature_keeps_the_table_preview` is the feature-off fixture; `container_document_docs_match_csv_content_type_contract` pins the documented rule against all three | `44-fetch-csv`: 3,401 B, byte-identical to the baseline, `kind: "csv"`, `parts_total: 0`, no `format`, no `parts` — the probe served the CSV as `text/plain`, so it exercised the rendered path, not the container path |

The exemption list is exactly: `build_evidence_bundle.fetches`, `build_evidence_bundle.sources`,
`provider_status.response_detail`, `repo_search.goal`, `research_search.goal`,
`research_search.research_domain`, `security_search.goal`, `web_search.freshness`,
`web_search.intent`, and `web_search.safe_search`.

## Regression tests

- `mcp_tools::fetch_item_rejections_name_the_field_and_accepted_values`
- `mcp_tools::unknown_top_level_fields_are_rejected_and_metadata_and_aliases_are_tolerated`
- `mcp_tools::repo_map_missing_repository_is_upstream_failed_without_host_hint`
- `mcp_tools::csv_document_includes_detected_format_and_parts`
- `mcp_tools::a_csv_served_as_text_plain_keeps_the_rendered_document_shape`
- `mcp_schema_slimming::request_surface_properties_have_nonempty_descriptions`
- `mcp_schema_slimming::every_advertised_request_property_is_described_or_explicitly_exempt`
- `static_guards::container_document_docs_match_csv_content_type_contract`
- `src/mcp/server.rs`: `every_hidden_argument_key_is_accepted` and `the_knowledge_brief_near_miss_keys_are_accepted`
- `src/mcp/tools/fetch.rs`: `a_rejected_item_shape_publishes_the_accepted_shapes_for_repair`, and the
  unit test that asserts the error names `items[0].<field>` and lists the accepted fields

## Verification

`make check` exits 0 on the candidate. The gate runs `cargo fmt --check`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo check --locked --no-default-features`, the two feature-off parity suites, the full
`cargo test --locked --all-features` run (101 test binaries, 2,835 passed, 0 failed, 31 ignored),
`repo-hygiene: ok`, `dependency-policy-check: ok`, `packaged-assets: ok`, and
`planning-consistency: ok`.

The focused suites on the candidate are `mcp_tools` 39 passed, `mcp_tool_contract` 29 passed,
`mcp_schema_slimming` 30 passed, `web_fetch_integration` 166 passed and 1 ignored,
`repo_workflow` 113 passed, `static_guards` 72 passed, and `tool_surface_live` 1 passed and
1 ignored.


The `tools/list` surface is 33,994 bytes with sha256
`485d34d3f2bb459f0013470c8ea2277c1d01eb8cfd1f64a6ea675ff86730c754`, which is +1,132 bytes over the
M008 baseline and inside the plan's +1,200-byte cap. Every M011 re-take reports the same figure:
`agent-trial-r6/step6`, `step9`, `step10`, and `step12` all record `tools/list count=9 surface_bytes=33994`
with that sha256.

No predecessor closure record changed status.

## Live before and after

Probes were re-taken with the retained driver and call files against a default-features debug build.
Sizes are response payload bytes.

| Probe | M008 baseline (`agent-trial-r4`) | M011 re-take (`agent-trial-r6`) |
|---|---|---|
| `20-unknown-field` (`web_search` with `foo: 1`) | 15,525 B; `isError: false`; ten results; no warning about `foo` | 717 B; `isError: true`; `code: "invalid_request"`; `field: "foo"`; the message names the key and lists the fourteen accepted fields, including the two schema-hidden legacy keys `providers` and `timeout_ms` |
| `24-repo-map-missing` (`owner: eggstack`, `repo: definitely-not-a-repo-xyz-404`) | 845 B; `isError: false`; `mode: "fallback_search"`; a `repo_ref_not_found` warning that blamed the host and suggested passing `host` | 134 B; `isError: true`; `code: "upstream_failed"`; `repository_not_found: repository eggstack/definitely-not-a-repo-xyz-404 was not found on github` |
| `42-fetch-render` (web item with `render: true`) | 689 B; `field: "items"`; the three accepted item shapes | 347 B; `field: "items[0].render"`; `accepted: ["http_only","auto","browser"]` |
| `43-fetch-pdf` (web item with `pdf: true`) | 689 B; `field: "items"`; the three accepted item shapes | 594 B; `field: "items[0].pdf"`; accepted `object with optional fields: pages:string; pdf_password:string; include_media:boolean; pdf_ocr:never|auto|always` |
| `44-fetch-csv` | 3,401 B; `kind: "csv"`; `parts_total: 0`; no `format`; no `parts` | 3,401 B; byte-identical; the document block is unchanged, which is what makes the documentation correction verifiable |
| `52-fetch-render-browser` (positive control, `render: "browser"`) | 4,426 B; `status: 200` | 4,426 B; byte-identical |
| `53-fetch-pdf-valid` (positive control, `pdf: {}`) | 2,925 B; `document.kind: "pdf"` | 2,925 B; byte-identical |

The two positive controls are the negative control for WP1: the error path changed, and the working
paths did not.

## Measured caveats

**The `tools/list` growth is +1,132 bytes, not the +1,188 the first implementation measured.** The
first pass left only 12 bytes of headroom and the canonical `repo_search` opt-in sentence was still
missing. Redundant prose was reclaimed and the sentence added, which brought the delta down to
+1,132 bytes with the sentence included. The recorded figure is the final measured one.

**The unknown-field rejection is a behavior change for hosts that sent extra keys.** A host that sent
an argument key the schema does not advertise now receives an error instead of a silently ignored
key. The `_`-prefix exemption and the alias set bound the risk; the release note names the change.

**The compact `repo_search` description is shorter than the full one.** The compact surface had no
headroom, so the compact entry says "Local search is opt-in." rather than "Local workspace search is
opt-in configuration." The fact is present in both; the wording differs.

**`44-fetch-csv` is byte-identical before and after.** That is the point: the CSV document block never
carried `format` or `parts`, so the documentation sentence was wrong and the response was right. The
correction is to the prose, not to the payload.

**The corrected CSV sentence names the content type, not only the feature flag.** The first correction
scoped the omission to a build with `documents` disabled. The live probe disproved that scope: the
probe ran against the default features and still saw no `format` and no `parts`, because the CSV was
served as `text/plain`. `detect_document_format` recognises `text/csv`, `application/csv`,
`text/tab-separated-values`, and `application/tsv` as container formats, and a `text/*` content type
that is not one of them stops the detection before the URL extension is consulted. The documented rule
now states both conditions, and a feature-on regression test pins the rendered shape for a
`text/plain` CSV so the sentence cannot drift back to the feature-only scope.

**The unknown-field rejection initially rejected the schema-hidden legacy keys.** The first
implementation compared the raw argument keys only with the advertised schema properties, so a host
that sent a documented legacy alias such as `repo_search.workflow` received `invalid_request`. The
accepted set is now the advertised properties plus a per-tool table of hidden legacy keys, and a unit
test derives that table from each tool's own argument struct so the two cannot drift apart.

## Deviations from the plan wording

- **The exemption list is enforced as an exact set, not as a count.** The plan asks for "a documented
  exemption list"; the guard compares the observed undescribed properties against the exact ten-entry
  list, so a new undescribed property fails the test and an exemption that is no longer needed also
  fails it.
- **WP4's description work reclaimed bytes from the same schema rather than raising the pin.** The plan
  allowed either; reclaiming kept the growth at +1,132 bytes, inside the cap, without deferring a
  description.
- **The compact profile's `repo_search` description is a separate, shorter string.** The plan did not
  name it; the compact surface has its own description map, and the compact projection strips property
  descriptions, so the opt-in fact needs a compact-specific clause.
- **`repo_map`'s failure classification lives in `src/mcp/tools/repo_map.rs`, not in
  `architecture/fetch.md`.** The architecture document records the rule; the code owns the branch.
- **The accepted-field set is the advertised properties plus a hidden-key table, not the advertised
  properties alone.** The plan asked for the schema to be the comparison basis. Comparing against the
  advertised schema alone rejected the documented legacy aliases, because those keys are
  `#[schemars(skip)]` and therefore absent from the advertised schema. The accepted set now carries the
  hidden keys as well, and the guard for that table derives its entries from the argument structs.
- **The container-document sentence states the content-type rule rather than the feature-flag rule.**
  The plan's defect was that one documented response claim was wrong; the measured cause was the
  content type, so the correction names the content type. The feature-off case remains true and is
  stated as a special case of the same rule.

## Known limitations

- Unknown-field rejection cannot catch a typo that collides with a real key, such as `max_result` for
  `max_results`.
- `repo_map`'s fallback remains best-effort for failures other than a missing repository. A
  rate-limited or auth-required forge still yields the fallback shape with its hint.
- The item-field error reports the first mismatch. An item with two invalid fields is corrected one
  field at a time.
- The exemption list is a maintenance obligation. A property added without a description fails the
  guard, which is the intended pressure, but the guard message tells the reader to update the list and
  the byte budget in the same change.
- The description budget is a hard agent-context tradeoff. The next request-level knob needs its own
  measured delta against the +1,200-byte cap.

## Unresolved findings, by severity

- None blocking, and none that regress a delivered requirement.
- Low: the item-field error names one field at a time.
- Low: the compact and full `repo_search` descriptions differ in wording.

## Recommendation

closed. The four defects the plan names are corrected, the focused suites and `make check` are green
on the candidate, the `tools/list` growth is +1,132 bytes against a +1,200-byte cap and is pinned by
figure and sha, `check-planning-consistency.py` passes, and no predecessor closure record changed
status.

## Status rule

M011 closes by recording the candidate here and flipping the plan, the corrective addendum, and the
registry to `closed` in the same change. M007 and M008 stay `closed` with their records untouched, M005
stays `ready` and unstarted, M009 and M010 close on their own records, and the corrective addendum
stays `active`.

# M031 — M027–M029 Record, Citation, and Claim Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: 4ec0d48 (release/v0.4.5) plus the uncommitted M023–M030 change set
Plan: plans/implementation/mcp-tool-surface/031-m027-m029-record-citation-and-claim-truth.md
Evidence: ~/eggsearch-evidence/2026-12-09/m031/ (citation scans, focused suite logs, gate logs)
Registered by: the 2026-12-09 audit of the M027–M029 implementation
  (~/eggsearch-evidence/2026-12-09/audit-m027-m029/findings.md).

The M027–M029 records now agree with the tree. The M028 record names the six delivered discovery
tests and the BOM strip at `src/fetch/site_map.rs:625`; the M027 record declares the empty-state
warning dedup and quotes the narrowed `no_selected_sources` clause; and the M029 record states the
byte-equality provenance gate. A new planning check fails closed when a closure record cites a
function that does not exist, and the documentation passages that repeated the old claims are
narrowed.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — M028 citations | The criteria now name the delivered functions (`site_discovery_parses_bom_prefixed_xml_sitemap`, `site_discovery_admits_the_first_url_in_a_bom_prefixed_text_sitemap`, `site_discovery_treats_a_comment_first_url_list_as_text`, `site_discovery_counts_a_whitespace_only_sitemap_as_an_empty_document`, `site_discovery_keeps_unrecognized_malformed_xml_as_parse_break`, `binary_and_non_url_bodies_report_unsupported_format`); the BOM-strip anchor is `src/fetch/site_map.rs:625`; and the WP2 cell names `tests/site_map.rs:333-440` plus `src/fetch/site_map.rs:1158` instead of claiming unit coverage that was not added. | plans/closure/mcp-tool-surface/028-status.md |
| WP2 — Citation guard | `check_closure_test_citations` reads every `plans/closure/**/*.md` line containing `Met by`, takes each `in tests/<file>.rs` or `in src/<file>.rs` reference, and requires every backticked lowercase snake_case token since the previous reference to match `fn <token>` in that file; a missing file or function fails closed. | packaging/check-planning-consistency.py; ~/eggsearch-evidence/2026-12-09/m031/citation-pre.txt, citation-post.txt |
| WP3 — M027 declared change | The WP1 row names `warnings.contains(&warning)` at `src/meta/knowledge_delta/execute.rs:626-635` and the duplicate `knowledge_brief_index_disabled:` sentence the disabled-index path pushes at `:518-521`, and records that the plan's Expected production changes omitted the dedup. The WP3 row cites `disabled_index_refresh_reports_disabled_and_creates_no_file` as the pin. | plans/closure/mcp-tool-surface/027-status.md |
| WP4 — M027 warning truth | The `no_selected_sources` warning now reads "live retrieval returned no selectable card, so no live card was date-compared"; the reason and its condition are unchanged. `architecture/evidence-workflow.md` states the narrowed definition and the `prefer_live` index-rejection scope, and `prefer_live_index_rejection_does_not_claim_no_dated_comparison` pins an open index with a retained at-or-before-cutoff hit and zero live cards. | src/meta/knowledge_delta/execute.rs:1030; tests/knowledge_delta_brief.rs:1452; architecture/evidence-workflow.md:318-324 |
| WP5 — M027 adjacent docs | `architecture/research.md:297` states the ladder the code implements (no cutoff, the ledger-deadline branch, zero-provider failure without the aggregate signal, aggregate-deadline exhaustion, then date/index accounting), and `architecture/evidence-workflow.md` lists `no_matching_index_hits` among the reasons reachable only under `refresh == Index`. | architecture/research.md:297; architecture/evidence-workflow.md:322-324 |
| WP6 — M029 provenance | `text_from_envelope` is now a byte-equality test: no supplied text with envelope text, or a supplied text equal to the envelope's, adopts the envelope's `trust` and `trust_markers`; a different text keeps the conservative default. The unit case covers identical and different text, and the handoff case asserts identity is unchanged for identical text and moves with a different text. | src/core/evidence_bundle.rs:476-481; tests/evidence_bundle_handoff.rs:591; unit case at src/core/evidence_bundle.rs:954 |
| WP7 — Verification and closure | The focused suites, both gate runs, the inventory re-measure, and this record. | this record |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | No closure record in `plans/closure/mcp-tool-surface/` cites a `Met by … in tests/…` function that does not exist; `028-status.md` names the six delivered functions and `src/fetch/site_map.rs:625`. | Met: `planning-consistency: ok` after the correction, and the scan retained in `citation-post.txt` reports no failure. The pre-correction scan (`citation-pre.txt`) reports exactly the six A1 names. |
| 2 | The new citation check fails when a cited name is changed to a non-existent one and passes on the corrected records. | Met: changing `site_discovery_parses_bom_prefixed_xml_sitemap` back to `bom_prefixed_xml_sitemap_parses` makes the check exit 1 with `closure citation names a missing function: ... 028-status.md -> bom_prefixed_xml_sitemap_parses in tests/site_map.rs`; restoring it returns `planning-consistency: ok`. Both runs are retained. |
| 3 | `027-status.md` names the warning dedup, its site, and the disabled-index duplicate it suppresses; no delivered production change is left undeclared. | Met: the WP1 row names `warnings.contains(&warning)`, `:626-635`, and the duplicate at `:518-521`, and states the plan omission; the WP2 row quotes the narrowed clause. |
| 4 | A `prefer_live` brief with a retained at-or-before-cutoff hit and zero live cards reports `no_selected_sources` with a warning that does not claim no dated evidence was compared; `architecture/evidence-workflow.md` states the same scope. | Met by `prefer_live_index_rejection_does_not_claim_no_dated_comparison` in tests/knowledge_delta_brief.rs:1452: `index_status: open`, `selected_cards: 0`, `no_selected_sources`, exactly one warning, containing "no live card was date-compared" and not "no dated evidence was compared". The architecture page states the same scope. |
| 5 | `architecture/research.md` states the ladder order the code implements, and `architecture/evidence-workflow.md` lists `no_matching_index_hits` among the index-refresh-only reasons. | Met: `architecture/research.md:297` carries the five-step ladder; `architecture/evidence-workflow.md:322-324` names all four reasons reachable only under `refresh == Index`. |
| 6 | A byte-identical caller text adopts the envelope's `trust` and `trust_markers`; a different text does not; `bundle_id`, `source_id`, and `original_id` are unchanged for identical text. | Met by `verbatim_and_foreign_text_envelopes_preserve_identity_and_scope_markers` in tests/evidence_bundle_handoff.rs:591 and by `fetch_input_trust_resolution_notes_single_variant_limit` in src/core/evidence_bundle.rs:954: the identical-text case adopts both fields and keeps `bundle_id`, `source_id`, `original_id`, and `fetch_id`; the different-text case reports `text_framed: false` and `text_sanitized: false` and moves `fetch_id` and `bundle_id` while `source_id` and `original_id` stay fixed. |
| 7 | `make check` exits 0; `planning-consistency: ok`; the surface stays 34,050 / `b564b005…`. | Met; see Gate result and Measured surface. |

## Citation guard proof

```
pre-correction: python3 packaging/check-planning-consistency.py -> EXIT:1, six missing functions, all in 028-status.md
mutation: site_discovery_parses_bom_prefixed_xml_sitemap -> bom_prefixed_xml_sitemap_parses -> EXIT:1, one missing function
post-correction: python3 packaging/check-planning-consistency.py -> planning-consistency: ok, EXIT:0
```

## Focused validation

```
cargo test --locked --all-features --test knowledge_delta_brief       58 passed; 0 failed; 0 ignored
cargo test --locked --all-features --lib evidence_bundle             52 passed; 0 failed; 0 ignored (filtered)
cargo test --locked --all-features --test evidence_bundle_handoff     21 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test static_guards               74 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test mcp_schema_slimming         33 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test evidence_contract           14 passed; 0 failed; 0 ignored
cargo fmt --check                                                     clean
```

## Measured surface

The advertised surface does not move: full `tools/list` 34,050 bytes, SHA-256
b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, fingerprint 340dde5144f22b34;
compact `tools/list` 21,734 bytes; all tool definitions 34,040 bytes; 12 bytes below the
34,062-byte ceiling (`mcp_schema_slimming`, `--nocapture`).

## Test inventory

`cargo test --locked <features> -- --list` re-measured 7,043 all-features tests with 32 ignored
and 6,989 `--features mock` tests with 6 ignored, one more than the M030 tree in each combination
for the new `prefer_live` regression. `docs/test-inventory.md` carries the new figures.

## Gate result

The canonical gate passed on the tree that carries this change: **GATE_EXIT: 0**; 105
test-binary invocations; 7,016 passed, 0 failed, 32 ignored; `planning-consistency: ok`;
`repo-hygiene: ok`. Logs: `~/eggsearch-evidence/2026-12-09/m031/gate-impl.log` (the
implementation tree) and `gate-closing.log` (the closing tree with this record and the status
flips in place); both runs carry the same totals.

## Residuals

- The citation check is deliberately narrow: it reads only `Met by … in tests|src/<file>.rs`
  citations and only backticked lowercase snake_case tokens before each reference. A prose
  reference without a path, or a citation whose name is mixed case, is not checked.
- The M029 live probe's foreign-text case copied the envelope text byte for byte, so it measured
  the pre-M031 presence test. The identical-text and different-text cases are pinned by the unit
  and handoff tests; no new live probe was taken.
- `architecture/research.md:297` also corrects the `retrieval_deadline_exhausted` attribution in
  the same sentence (the attempt ledger, not only the aggregate deadline), and
  `docs/knowledge-delta-cutoffs.md:124` narrows the same causal clause as
  `architecture/evidence-workflow.md`; the plan named only the ordering clause and the
  architecture page, so these two adjacent corrections are recorded here.
- `docs/tool-matrix.md` was not changed: its reason list already carries every value. The
  guidance example list's omission of `fetch` and `repo_map` stays a recorded audit nit.

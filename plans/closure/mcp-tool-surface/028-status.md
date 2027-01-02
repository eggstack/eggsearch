# M028 — Site Inventory Format Classification Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: 4ec0d48 (release/v0.4.5) plus the uncommitted M023–M026 change set
Plan: plans/implementation/mcp-tool-surface/028-site-inventory-format-classification-truth.md
Evidence: ~/eggsearch-evidence/2026-12-09/m028/ (live probes and probe summary)
Registered by: the 2026-12-08 post-closure review of the M023–M026 tree
  (~/eggsearch-evidence/2026-12-08/review/findings.md §F2–F4).
Corrected 2026-12-09: M031 (`plans/implementation/mcp-tool-surface/031-m027-m029-record-citation-and-claim-truth.md`) corrects the six test citations, the BOM-strip anchor, and the WP2 coverage cell; audit `~/eggsearch-evidence/2026-12-09/audit-m027-m029/findings.md`.

The sitemap classifier now classifies a body by the format it actually is. A BOM-prefixed XML
sitemap parses instead of being reported as an unsupported format, a comment-first URL list is text
instead of a parse break, and an empty body is counted as a document with zero entries instead of
being rejected as an unsupported format. `parse_break` again means malformed XML and
`sitemap_format_unsupported` again means neither XML nor a URL list.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Classifier | `parse_sitemap` strips one optional UTF-8 BOM, returns an empty document for an empty or whitespace-only body, takes the XML path when a bounded 4 KiB prefix contains `<urlset` or `<sitemapindex`, otherwise prefers the text path when it admits at least one absolute HTTP(S) URL, otherwise falls back to the XML path when the first non-whitespace byte is `<`, and otherwise reports `site_map_format_unsupported`. | src/fetch/site_map.rs:586-656 |
| WP2 — Parser tests | BOM plus `urlset` parses; BOM plus a text list admits its first URL; a comment-first text list parses with no parse break; XML with a leading comment still parses; a whitespace-only body is an empty document; malformed XML without a root still reports `site_map_malformed`; a binary body still reports `site_map_format_unsupported`. | The six discovery shapes at tests/site_map.rs:333-440; the binary unit test at src/fetch/site_map.rs:1158 |
| WP3 — Inventory tests | The empty-document outcome is pinned through `discover()`: `sitemap_documents_seen: 1`, zero entries, and no format warning. The existing text, XML, and malformed cases still hold. | tests/site_map.rs |
| WP4 — Documentation | The fetch architecture page states that the classifier is BOM-tolerant and root-tag aware, that a comment-first URL list is text, and that an empty document is counted rather than rejected. The tool-matrix rule at docs/tool-matrix.md:8 already agreed and is unchanged. | architecture/fetch.md:236; docs/tool-matrix.md:8 |
| WP5 — Verification and closure | Focused suites, both live re-probes, the canonical gate, and this record. | this record |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | A BOM-prefixed valid XML sitemap is parsed, not reported as unsupported. | Met by `site_discovery_parses_bom_prefixed_xml_sitemap` in tests/site_map.rs:333 and `site_discovery_admits_the_first_url_in_a_bom_prefixed_text_sitemap` in tests/site_map.rs:354, and by the classifier's BOM strip at src/fetch/site_map.rs:625. |
| 2 | A text URL list whose first non-blank line is a comment is parsed as text, with no `site_map_parse_break` warning. | Met by `site_discovery_treats_a_comment_first_url_list_as_text` in tests/site_map.rs:370: the text path is preferred before the `<` fallback. |
| 3 | A whitespace-only sitemap body is counted as a document with zero entries and no format warning. | Met by `site_discovery_counts_a_whitespace_only_sitemap_as_an_empty_document` in tests/site_map.rs:408 and by the empty-document result in the inventory. |
| 4 | Malformed XML still reports `site_map_parse_break`, and a body that is neither XML nor a URL list still reports `site_map_sitemap_format_unsupported`. | Met by `site_discovery_keeps_unrecognized_malformed_xml_as_parse_break` in tests/site_map.rs:427 and `binary_and_non_url_bodies_report_unsupported_format` in src/fetch/site_map.rs:1158; the reason mapping in `record_site_map_failure` is unchanged apart from M025's own `SitemapFormatUnsupported` arm. |
| 5 | The two live site inventories keep their measured tallies. | Met; see Live probes. |
| 6 | The canonical gate passes. | Met; see Gate result. |

## Focused validation

```
cargo test --locked --all-features --lib                            4072 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test site_map                     26 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test mcp_tools                    50 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test web_fetch_integration       170 passed; 0 failed; 1 ignored
```

## Live probes

Both site inventories were re-run through `mcp stdio` against the closing tree and retained under
~/eggsearch-evidence/2026-12-09/m028/, with the tallies in `live-probe-summary.json`:

| Probe | Request | Documents seen | Entries seen | Out-of-scope skipped | URLs | Warnings | Retained response |
|---|---|---:|---:|---:|---:|---:|---|
| m028-site-book | `fetch` site item, https://doc.rust-lang.org/book/, limit 20 | 1 | 3 | 4 | 6 | none | m028/m028-site-book.json |
| m028-site-blog | `fetch` site item, https://blog.rust-lang.org/, limit 12 | 1 | 627 | 0 | 12 | none | m028/m028-site-blog.json |

Both match the plan's expected tallies. Neither probe reported an empty state, a format warning, or a
parse break. The pre-change behaviour that motivated this milestone is retained at
~/eggsearch-evidence/2026-12-08/review/format-probe.txt, which recorded the BOM, comment-first, and
empty-body misclassifications on the reviewed tree.

## Measured surface

| File | Baseline 4ec0d48 lines | Closing lines | Note |
|---|---:|---:|---|
| src/fetch/site_map.rs | 1,108 | 1,213 | The classifier, inside the ordinary 1,600-line ceiling; the file has no ratchet entry. |
| tests/site_map.rs | 964 | 1,141 | Six new inventory regressions plus the existing twenty. |

The closing tree also carries the M023–M026 change set, so the column delta is not attributable to
this milestone alone.

The advertised surface is unchanged: full `tools/list` 34,050 bytes, SHA-256
b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, fingerprint 340dde5144f22b34;
compact `tools/list` 21,734 bytes; all tool definitions 34,040 bytes; 12 bytes below the
34,062-byte ceiling.

## Gate result

The canonical gate passed on the tree that carries this change: **GATE_EXIT: 0**; 105
test-binary invocations; 7,015 passed, 0 failed, 32 ignored. Logs:
`~/eggsearch-evidence/2026-12-09/gate-impl.log` (the implementation tree) and
`~/eggsearch-evidence/2026-12-09/gate-closing.log` (the closing tree with this record in place);
both runs carry the same totals.

## Residuals

- The bounded 4 KiB root-tag window means an XML sitemap whose root tag appears only after 4 KiB of
  leading content falls to the text path and then to the `<` fallback, which still reaches the XML
  parser. The outcome is the same as before for that shape.
- An ambiguous body that is neither valid XML nor an admissible URL list keeps the conservative
  outcome the plan names: the XML path when it starts with `<`, otherwise an unsupported format.

# M025 — Site Inventory Plain-Text Sitemap and Format Truth: Closure Record

Status: closed
Date: 2026-12-08
Baseline: `4ec0d48` (`release/v0.4.5`)
Plan: `plans/implementation/mcp-tool-surface/025-site-inventory-plain-text-sitemap-and-format-truth.md`
Evidence: `/Users/davidbowman/eggsearch-evidence/2026-12-08/m025/`
Reviewed 2026-12-08: ~/eggsearch-evidence/2026-12-08/review/findings.md; gate re-run ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 7,004 passed, 0 failed, 32 ignored).

This record captures the bounded parser change, focused verification, and both live re-probes. The integrating session applied the synchronized row and guard pair, and the canonical gate passed on the closed tree carrying M023-M026 (`GATE_EXIT:0`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`).

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | `parse_sitemap` selects the existing XML path for bodies whose first non-whitespace byte is `<`; other bodies are parsed as UTF-8 URL lines, skipping blanks/comments and admitting only absolute HTTP(S) URLs. Unsupported non-XML/binary bodies receive `SitemapFormatUnsupported`; `SiteMapUrl.source` remains `sitemap`. | `src/fetch/site_map.rs:586`, `:624`, `:1108`, `:1134` |
| WP2 | Successful text sitemap documents and their admitted lines flow through the existing document/entry counts and candidate scope filter; 64 KiB, 8-document, and `MAX_LINKS` bounds are unchanged. | `src/fetch/site_map.rs:396`, `:469`; `tests/site_map.rs:321`; live summary below |
| WP3 | `SitemapFormatUnsupported` maps to `site_map_sitemap_format_unsupported:`; `ParseBreak` remains the malformed-XML outcome and keeps `site_map_parse_break:`. | `src/fetch/site_map.rs:941`; `src/mcp/tools/batch_fetch_item.rs:308`; `tests/mcp_tools.rs:104`; `tests/site_map.rs:238` |
| WP4 | Fetch architecture documentation now states the text-line format, unsupported-format reason, and XML-only `parse_break`. The synchronized tool-matrix row and static guard pair were applied at integration; both contracts pass. | `architecture/fetch.md:236`; `docs/tool-matrix.md:8`; `tests/static_guards.rs:2911`; guard pair ("SitemapFormatUnsupported", "sitemap_format_unsupported") |
| WP5 | Added parser and MCP/site discovery coverage, ran the four focused test commands, Clippy, and the required live probes. | Evidence logs and probe JSON under the evidence root |

## Deviations and integration handoff

- The integrating session applied the synchronized `docs/tool-matrix.md` row and the `("SitemapFormatUnsupported", "sitemap_format_unsupported")` guard pair; both contracts pass.
- The fetched raw sitemap contains three top-level channel URLs at `/stable/`, `/beta/`, and `/nightly/` (one each), not three URLs all under `/stable/`. All three are outside `/book/` and are included in the out-of-scope count; the live result has one additional out-of-scope entry-page link.
- The canonical gate passed on the integrated tree carrying M023-M026.

## Requirement-to-evidence matrix

| # | Requirement | Evidence |
|---|---|---|
| 1 | `doc.rust-lang.org` reads at least one sitemap document, counts every admissible text URL line, and emits no `site_map_parse_break` warning. | `live-probe-summary.json` asserts 1 document, 3 entries equal to the 3 admissible lines, no parse-break warning, and all 8 live checks pass. |
| 2 | The XML probe stays at 627 entries seen and 12 URLs returned. | `x03-site-xml/x03-site-xml.json`; live summary asserts both exact counts. |
| 3 | Malformed XML remains `parse_break` with `site_map_parse_break:`. | `tests/site_map.rs:238-318`; `tests/mcp_tools.rs:104-165`; parser unit test `malformed_and_external_entity_xml_are_rejected`. |
| 4 | A non-XML body with no admissible URL line reports the format-specific reason, not `ParseBreak`. | Parser unit test `binary_and_non_url_bodies_report_unsupported_format`; `tests/site_map.rs:353`; `tests/mcp_tools.rs:104`. |
| 5 | Scoped text entries preserve count and scope semantics. | `tests/site_map.rs:321` pins 1 document, 6 entries, 3 out-of-scope skips; live probe counts 3 sitemap entries and 4 out-of-scope skips total, including all three top-level sitemap URLs. |
| 6 | Canonical integrated gate passes. | Met on the closed integrated tree; reproduced review log ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored). |

## Focused verification

All Cargo commands used `RUSTUP_TOOLCHAIN=1.89.0` and the isolated `CARGO_TARGET_DIR=/Users/davidbowman/eggsearch-evidence/2026-12-08/builds/m025/target`.

| Command | Result | Retained evidence |
|---|---:|---|
| `cargo test --locked --all-features --lib fetch::site_map` | 6 passed, 0 failed | `parser-unit-test.log` |
| `cargo test --locked --all-features --test site_map` | 20 passed, 0 failed | `site-map-test.log` |
| `cargo test --locked --all-features --test mcp_tools` | 50 passed, 0 failed | `mcp-tools-test.log` |
| `cargo test --locked --all-features --test web_fetch_integration` | 170 passed, 0 failed, 1 ignored | `web-fetch-integration-test.log` |
| `cargo clippy --locked --all-features --all-targets` | exit 0; no warnings | `clippy.log` |
| `cargo build --locked` | exit 0 | `build.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 rustfmt --edition 2021` on the four owned Rust files | exit 0 | Command output |

The parser unit suite ran 6 tests: XML URL set/index extraction, malformed and external-entity XML rejection, text URL extraction, binary/non-URL unsupported-format rejection, candidate normalization, and subdomain policy. The malformed XML case continues to be asserted through MCP in the integration suites.

## Live re-probes

The copied `mcp_client.py` at `/Users/davidbowman/eggsearch-evidence/2026-12-08/m025/mcp_client.py` spawns `/Users/davidbowman/eggsearch-evidence/2026-12-08/builds/m025/target/debug/eggsearch`.

| Probe | Retained JSON | Observed result |
|---|---|---|
| `w07-fetch-site` — `https://doc.rust-lang.org/book/` | `/Users/davidbowman/eggsearch-evidence/2026-12-08/m025/w07-fetch-site/w07-fetch-site.json` | `sitemap_documents_seen=1`, `sitemap_entries_seen=3` (all 3 admissible lines), `out_of_scope_skipped=4` (all three top-level sitemap URLs plus one entry-page link), 6 URLs returned; no `site_map_parse_break` warning. |
| `x03-site-xml` — `https://blog.rust-lang.org/` | `/Users/davidbowman/eggsearch-evidence/2026-12-08/m025/x03-site-xml/x03-site-xml.json` | `sitemap_documents_seen=1`, `sitemap_entries_seen=627`, 12 URLs returned; no warnings. |

Raw bytes: `/Users/davidbowman/eggsearch-evidence/2026-12-08/m025/doc-rust-sitemap.txt`; SHA-256: `829c42ba55701d5a6457984dab83ee5a2ab9038017538793b5dff1e97bbcccfa` (digest file: `doc-rust-sitemap.txt.sha256`). `live-probe-summary.json` records the raw lines and 8/8 assertion results.

## Updated reason vocabulary

`no_links_found`, `all_links_cross_origin`, `sitemap_empty`, `entry_unavailable`, `parse_break`, `sitemap_format_unsupported`, and `sitemap_read_truncated`. `parse_break` is XML-only. The additive guard mapping pair is `("SitemapFormatUnsupported", "sitemap_format_unsupported")`; the literal warning prefix is `site_map_sitemap_format_unsupported:`.

## Gate result

`GATE_EXIT: 0 (canonical gate on the closed tree carrying M023-M026; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored)`

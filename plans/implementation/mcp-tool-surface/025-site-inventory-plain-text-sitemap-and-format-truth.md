# M025 — Site Inventory Plain-Text Sitemap and Format Truth

Status: closed
Date: 2026-12-08
Owner: `fetch` site-item sitemap parsing and its empty-state reason
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` (`release/v0.4.5`, M022 closed).
Predecessor (closed, not reopened): M012 (site-inventory read bounds) and M009
(site-inventory empty-state reasons). This plan adds a format the earlier
correctives did not consider.

Why `ready`: the failure is reproduced live, the document is valid and its
bytes are public, the XML path is proven working on the same run, and the
change is a bounded parser addition with a test fixture.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is
M025. Evidence: `~/eggsearch-evidence/2026-12-08/agent-trial-r10/`
(`out/w07-fetch-site.json`, `out-extra/x03-site-xml.json`, `findings.md` §F5,
`manifest.json`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a bounded fetch reports
  what it actually read; a valid document is not a structural break.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an explicit empty state,
  a structural break, a blocked page, and a format the runtime does not
  support are four outcomes.
- `AGENTS.md` § Conventions: an HTML/XML scraper that reports zero results on
  a shape change is a correctness defect, and the required outcomes are
  enforced by `finalize_scrape()`; the site inventory's parser is the same
  class of contract.

## Applicable ADRs

- ADR-0011 (fetch document addressing).
- ADR-0016 (unified fetch discovery and legacy alias compatibility).

## Primary class

Invariant: the inventory's stated cause and its source counts must match the
document it read. The new format is a small capability inside that invariant.

## Objective

Parse a robots-declared plain-text sitemap as a URL list, and reserve
`site_map_parse_break` for a document that is XML-shaped and malformed.

## Current evidence at the baseline

### F5 — a valid `sitemap.txt` is reported as an XML parse break

`w07-fetch-site` inventories `https://doc.rust-lang.org/book/`. Its robots.txt
declares `Sitemap: https://doc.rust-lang.org/sitemap.txt`; the document is a
well-formed four-line plain-text URL list beginning
`https://doc.rust-lang.org/stable/`. The response reports:

```json
{"counts": {"anchors_seen": 11, "sitemap": 0, "sitemap_documents_seen": 0,
             "sitemap_entries_seen": 0, "total": 6},
 "warnings": ["site_map_parse_break: sitemap XML could not be parsed"]}
```

`src/fetch/site_map.rs:585 parse_sitemap` accepts only a `<urlset>` or
`<sitemapindex>` document; the tool maps the failure at
`src/mcp/tools/batch_fetch_item.rs:306` to `SiteMapEmptyStateReason::ParseBreak`
with the message above.

The XML path is proven on the same run: `x03-site-xml` on
`https://blog.rust-lang.org/` returned `sitemap_entries_seen: 627`,
`sitemap_documents_seen: 1`, 12 URLs, and no warning.

## Invariants

- Bounded reads stay at the 64 KiB per-document cap and the 8-document bound.
- Scope filtering, subdomain policy, link discovery, query normalization, and
  the `MAX_LINKS` ceiling do not move.
- XML `urlset` and `sitemapindex` handling is unchanged, including the
  sitemap-index recursion.
- `site_map_parse_break` keeps its meaning: XML-shaped content that fails to
  parse.
- No new tool or argument; one additive empty-state reason is permitted.

## Expected production changes

- `src/fetch/site_map.rs`: classify a sitemap body before parsing. XML-shaped
  bodies (first non-whitespace byte `<`) keep the current path. Non-XML bodies
  are split into lines, trimmed, and admitted only when they are absolute
  `http(s)` URLs; comments and blank lines are skipped. A non-XML body with no
  admissible URL line returns a new
  `SiteMapEmptyStateReason::SitemapFormatUnsupported` (or an equivalent
  format-specific value), not `ParseBreak`.
- Count a parsed text document in `sitemap_documents_seen` and its URLs in
  `sitemap_entries_seen`; apply the existing scope filter to each URL and
  record out-of-scope skips in `out_of_scope_skipped`.
- `src/mcp/tools/batch_fetch_item.rs`: map the new reason to a
  `site_map_sitemap_format_unsupported:` warning; keep
  `site_map_parse_break:` for malformed XML only.
- `SiteMapUrl.source` gains no new value if `sitemap` already covers the text
  entries; if it does, the additive value must be documented.

## Work packages

1. **WP1 — Format detection and text parsing.** Implement the split, the
   line parser, and the new reason; unit-test a text sitemap, a malformed XML
   body, and a binary body.
2. **WP2 — Counts and scope.** Pin `sitemap_documents_seen`,
   `sitemap_entries_seen`, and `out_of_scope_skipped` for a scoped text
   sitemap.
3. **WP3 — Warning mapping.** Add the new reason's warning and a test that the
   XML break still reports `site_map_parse_break`.
4. **WP4 — Documentation.** Update the site-item sentence in
   `docs/tool-matrix.md:8` (the empty-state reason list) and the fetch
   architecture page that owns the parser.
5. **WP5 — Verification and closure.** Live re-probe both sites, run the
   focused suites and `make check`, write
   `plans/closure/mcp-tool-surface/025-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the live re-probes under `~/eggsearch-evidence/<date>/m025/`:
`https://doc.rust-lang.org/book/` and `https://blog.rust-lang.org/`, one JSON
file each, plus the raw `sitemap.txt` bytes with their digest.

## Static guards and docs to update

- `docs/tool-matrix.md` site-item row: add the new reason and state the
  plain-text format.
- `architecture/fetch.md` (or the page that lists the site-inventory reasons):
  same.
- `tests/mcp_tools.rs`: the site-inventory assertions must include the new
  reason and keep the XML case.

## Acceptance criteria

1. A robots-declared plain-text sitemap produces `sitemap_documents_seen >= 1`
   and `sitemap_entries_seen` equal to its admissible URL lines, with no
   `site_map_parse_break` warning.
2. The XML sitemap probe is unchanged (`627` entries seen, `12` returned for
   `blog.rust-lang.org`).
3. Malformed XML still reports `site_map_parse_break`.
4. A non-XML body with no URL line reports the format-specific reason, not a
   parse break.
5. Scope filtering still excludes sitemap URLs outside the entry path; the
   text sitemap's three top-level URLs are counted as out of scope for
   `/book/`.
6. `make check` exits 0.

## Stop conditions

Stop if the text format cannot be admitted without changing the 64 KiB or
8-document bounds, or if it requires fetching a second document per sitemap.

## Closure evidence

`plans/closure/mcp-tool-surface/025-status.md` with both retained probes, the
parser unit-test tally, `GATE_EXIT`, and the updated reason vocabulary.
Evidence root: `~/eggsearch-evidence/<date>/m025/`.

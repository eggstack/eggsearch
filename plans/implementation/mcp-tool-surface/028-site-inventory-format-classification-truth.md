# M028 — Site Inventory Format Classification Truth

Status: closed
Date: 2026-12-08
Owner: `fetch` site-item sitemap format classification
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` plus the uncommitted M023–M026 change set that this review
examined; the review gate on that tree exited 0.
Predecessor (closed, not reopened): M025
(`plans/closure/mcp-tool-surface/025-status.md`), and M012/M009 before it.
Registered by the 2026-12-08 post-closure review
(`~/eggsearch-evidence/2026-12-08/review/findings.md` §F2–F4).

Why `ready`: the three misclassifications are reproduced by a parser-level probe on the
delivered tree (`~/eggsearch-evidence/2026-12-08/review/format-probe.txt`), the pre-change
XML path is proven to have accepted a BOM by the same probe, the correction is a bounded
classification function, and no product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M028.
Review evidence: `~/eggsearch-evidence/2026-12-08/review/format-probe.txt`,
`findings.md` §F2–F4, and the retained M025 live summary
(`~/eggsearch-evidence/2026-12-08/m025/live-probe-summary.json`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a bounded fetch reports what it read;
  a valid document is not a structural break, and a document it did not read is not an
  empty one.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a supported format, an explicit
  empty state, a structural break, and an unsupported format are four outcomes.
- `AGENTS.md` § Conventions: an XML/HTML scraper that reports zero results on a shape
  change is a correctness defect; the site inventory's classifier is the same contract.

## Applicable ADRs

- ADR-0011 (fetch document addressing).
- ADR-0016 (unified fetch discovery and legacy alias compatibility).

## Primary class

Invariant. No new format, reason, or warning; the classifier stops mislabeling documents.

## Objective

Classify a sitemap body by the format it actually is — BOM-tolerant, root-tag aware,
comment tolerant, and empty aware — so `parse_break` means malformed XML and
`sitemap_format_unsupported` means a document that is neither XML nor a URL list.

## Current implementation evidence at the reviewed tree

### F2 — a BOM-prefixed `<urlset>` is reported as an unsupported format

`parse_sitemap` treats a body as XML only when its first non-ASCII-whitespace byte is
`<` (`src/fetch/site_map.rs:624-632`). A UTF-8 BOM (EF BB BF) is not ASCII whitespace,
so a valid document takes `parse_text_sitemap` and returns
`site_map_format_unsupported` ("neither supported XML nor a text URL list").

Probe on the delivered tree:

```
BOM_PARSE=Err(SiteMapError { code: "site_map_format_unsupported", ... })
BOM_QUICKXML_FIRST=Ok("Decl(... xml version=\"1.0\" encoding=\"UTF-8\" ...)")
```

quick-xml strips the BOM and reads the declaration as its first event, so the pre-M025
path (`git show 4ec0d48:src/fetch/site_map.rs`, no sniffing) parsed this document. M025
introduced a regression.

### F3 — a text list whose first non-blank line is an HTML comment is a parse break

The text parser skips blank lines and `#` comments only (`:594-596`). The probe shows
`<!-- generated -->\nhttps://example.com/a` → `site_map_malformed` ("sitemap XML is
empty") → `ParseBreak` → `site_map_parse_break: sitemap XML could not be parsed`
(`:940-944`, `src/mcp/tools/batch_fetch_item.rs:305-310`). The plan's own WP1 says
comments are skipped. This is the M025 defect (a valid document reported as an XML parse
break) surviving on a different shape.

### F4 — an empty body is reported as an unsupported format

A whitespace-only body has no `<`, admits no URL line, and returns
`site_map_format_unsupported`; a valid empty `<urlset/>` is instead counted as a document
with zero entries. The probe records `EMPTY_BODY=Err(site_map_format_unsupported)`.

## Why the M025 verification missed it

M025's parser tests covered a plain ASCII URL list, malformed XML, and a binary body. None
prefixed a BOM, none put a comment before the first URL, and none used an empty body; the
sniff was validated against the one shape the plan named (a `sitemap.txt` starting with
`https://`).

## Invariants

- The 64 KiB per-document read, the 8-document bound, the candidate limit, scope filtering,
  subdomain policy, and query normalization do not move.
- XML `urlset` and `sitemapindex` handling, including index recursion, is unchanged.
- `site_map_parse_break` keeps meaning malformed XML; `sitemap_format_unsupported`
  keeps meaning neither XML nor a URL list. No new `SiteMapEmptyStateReason` or warning
  code.
- A successfully parsed document, including an empty one, is counted in
  `sitemap_documents_seen`; entries are counted per admissible URL line.
- `SiteMapUrl.source` stays `sitemap`.

## Expected production changes

1. `src/fetch/site_map.rs`: introduce a classification step before parsing.
   - Strip one optional UTF-8 BOM at entry; use the stripped slice for both paths.
   - If the stripped body is empty or whitespace-only, return an empty
     `SitemapDocument` (no pages, no sitemaps, `is_index: false`, the read's
     `truncated` flag) so the inventory counts the document and reports its normal
     no-links outcome, exactly as for `<urlset/>`.
   - If a bounded prefix (first 4 KiB of the stripped body) contains `<urlset` or
     `<sitemapindex`, take the XML path.
   - Else, if `parse_text_sitemap` admits at least one absolute HTTP(S) URL line, return
     that document. The text parser may keep skipping blank and `#` lines; comment-first
     bodies are handled by this ordering rather than by a special case.
   - Else, if the first non-whitespace byte is `<`, take the XML path so a malformed XML
     document without a recognizable root still reports `site_map_malformed` →
     `parse_break`.
   - Else return `site_map_format_unsupported`.
2. No change to `record_site_map_failure`, the reason mapping, or the warning text.
3. `architecture/fetch.md:236` (and the site-inventory paragraph that lists the
   reasons): state that the classifier is BOM-tolerant and root-tag aware, that a
   comment-first URL list is text, and that an empty document is counted rather than
   rejected as unsupported. `docs/tool-matrix.md:8` keeps its current plain-text rule.

## Migration and compatibility

No response shape or vocabulary change. A BOM-prefixed XML sitemap returns to its pre-M025
result; a comment-first text list gains its URLs and loses a false `site_map_parse_break`
warning; an empty body stops reporting an unsupported format and reports the ordinary
no-links outcome.

## Work packages

1. **WP1 — Classifier.** Implement the BOM strip, empty-document result, root-tag window,
   text admission, and `<` fallback.
2. **WP2 — Parser tests.** Add: BOM + `urlset` parses (entries counted); BOM + text list
   admits its first URL; comment-first text list parses with no parse-break; XML with a
   leading comment still parses; whitespace-only body is an empty document; malformed XML
   without a root still returns `site_map_malformed`; binary body still returns
   `site_map_format_unsupported`.
3. **WP3 — Inventory tests.** Pin the empty-document outcome through `discover()`
   (`sitemap_documents_seen: 1`, zero entries, no format warning) and keep the existing
   text/XML/malformed cases.
4. **WP4 — Documentation.** Update the fetch architecture paragraph; confirm the
   tool-matrix row already states the format rule.
5. **WP5 — Verification and closure.** Focused suites, both live re-probes, `make check`,
   and `plans/closure/mcp-tool-surface/028-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain `https://doc.rust-lang.org/book/` and `https://blog.rust-lang.org/` under
`~/eggsearch-evidence/<date>/m028/`, one JSON file per probe, plus the raw sitemap bytes
and digest.

## Static guards and docs to update

- `architecture/fetch.md` site-inventory paragraph.
- No new `docs/tool-matrix.md` reason is required; confirm the row still agrees.
- No new static guard is required if WP2/WP3 pin each classification outcome.

## Acceptance criteria

1. A BOM-prefixed valid XML sitemap is parsed, not reported as unsupported: the inventory
   counts the document and its entries.
2. A text URL list whose first non-blank line is `<!-- … -->` is parsed as text: its URLs
   are counted and no `site_map_parse_break` warning is emitted.
3. A whitespace-only sitemap body is counted as a document with zero entries and no
   `site_map_sitemap_format_unsupported` warning.
4. A malformed XML sitemap still reports `site_map_parse_break`, and a body that is
   neither XML nor a URL list still reports `site_map_sitemap_format_unsupported`.
5. `https://doc.rust-lang.org/book/` still yields 1 document, 3 entries, 4 out-of-scope
   skips, 6 URLs, and no warnings; `https://blog.rust-lang.org/` still yields 627 entries
   and 12 URLs.
6. `make check` exits 0.

## Stop conditions

Stop if the classifier would need a second fetch, a larger read bound, a new reason, or a
change to the XML parser; a body that is ambiguous between malformed XML and text keeps
the XML path (the conservative outcome).

## Closure evidence

`plans/closure/mcp-tool-surface/028-status.md` with both retained probes, the parser and
inventory tallies, `GATE_EXIT`, and the unchanged reason vocabulary. Evidence root:
`~/eggsearch-evidence/<date>/m028/`.

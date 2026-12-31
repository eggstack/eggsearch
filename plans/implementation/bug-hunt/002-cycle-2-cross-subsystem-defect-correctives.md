# M002 — Cycle 2 cross-subsystem defect correctives

Status: closed
Date: 2026-12-31
Owner: repository bug-hunt maintainers
Subsystem: repository bug hunt
Planning baseline: `96bc74c7ff2f9bca2319d75ebec01c8fac556273` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why active and not proposed: cycle-2 interrogation confirmed 21 concrete defects
(C2-F1–C2-F21) against the baseline source. All have deterministic expected
behavior, reproducible code paths, and no policy choice or external dependency
blocking the fix. The temporary interrogation file `bugs.md` is deleted once
this plan absorbs the inventory below.

## Source roadmap and milestone

`plans/subsystems/repository-bug-hunt-roadmap.md` (active). This is M002. The
corrective work spans existing closed subsystem areas without reopening their
plans or roadmaps.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 (stable MCP contract), §4 (trust and
  safety bounds), §6 (distribution and operations), and §9 (verification gates).
- `plans/001-terminology-and-domain-model.md` §§1 and 3 (typed evidence
  semantics, availability, and applicability distinctions).
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0002 (eggfetch transport ownership; no transport changes here).
- ADR-0004 (typed dependency evidence semantics).
- ADR-0006 (deterministic retrieval/identity and ordering).
- ADR-0014 (browser artifact/render bounds).
- ADR-0022 (nine-tool MCP surface and response contract).
- ADR-0030 (browser backend/resource posture).

## Primary class

Invariant. The fixes correct parser, API-query, accounting, render, and safety
boundary truth so malformed or edge-case inputs cannot be silently dropped,
misclassified, or accepted outside documented bounds.

## Current implementation evidence at `96bc74c`

Cycle-2 interrogation inspected the owning modules and their tests. GitHub
Advisory, RustSec, and OSV endpoint shapes were additionally probed against the
live public APIs. The defect inventory below records each exact source location,
observed behavior, and required outcome. Existing tests miss these cases because
they assert local struct shapes or canonical inputs instead of the wire shapes,
extreme keys, nested constructs, and boundary combinations exercised here.

## Defect inventory and required corrections

| ID | Location | Defect and required correction |
|---|---|---|
| C2-F1 | `src/meta/engines/github_advisory.rs` (`GhAdvisoryResponse`, list paths) | `GET /advisories` returns a top-level JSON array, but every list path deserializes `GhAdvisoryResponse { advisories }`, so valid list responses fail parsing. Parse list responses as `Vec<GhAdvisory>` and keep the single-advisory endpoint as an object. |
| C2-F2 | `src/meta/engines/github_advisory.rs:275,302` | Package lookup sends `affects={ecosystem}:{package}` instead of separate mapped `ecosystem=<github-name>&affects=<package>`; keyword search sends prose as `affects=...` even though no keyword parameter exists. Map eggsearch/OSV ecosystem names to GitHub ecosystem names, send the correct parameters for package lookup, and stop misusing `affects` for keyword queries. |
| C2-F3 | `src/meta/engines/rustsec.rs:195` | `lookup_by_id` requests `https://rustsec.org/advisories/{id}.json`, which returns 404 and is mapped to an empty result, so every RUSTSEC lookup silently reports nothing. Query the structured OSV vuln endpoint (`https://api.osv.dev/v1/vulns/{id}`) or another verified structured source and map it into `VulnerabilityMetadata` preserving `VulnerabilitySource::Rustsec`; keep missing IDs as empty results. |
| C2-F4 | `src/meta/engines/cisa_kev.rs:180` | `trimmed[..4]` byte-slices a trimmed query and panics when byte 4 is not a char boundary. Use a byte/char-safe ASCII case-insensitive `CVE-` prefix check and add a multibyte regression test. |
| C2-F5 | `src/meta/engines/semantic_scholar.rs:25-41,62` | Requested `paperId`, `externalIds`, `abstract`, `citationCount`, and `openAccessPdf` do not map to struct fields (`paper_id`, `external_ids`, `abstract_text`, `citation_count`, `openAccessPdf`), so DOI fallback, abstracts, citation labels, and OA PDF URLs never populate. Add exact serde renames and real-shaped JSON tests. |
| C2-F6 | `src/meta/engines/crossref.rs:38,40,59,68` | Wire names `container-title`, `abstract`, `date-parts`, and `content-type` lack serde renames, dropping venue, year, abstract snippet, and PDF links. Add renames and real-shaped JSON tests. |
| C2-F7 | `src/meta/engines/hn_algolia.rs:61-78` | Inclusive `SearchDateRange.end` is converted to 00:00:00 UTC and used with `created_at_i<=end`, excluding the rest of the end day. Use an end-of-day/next-day-exclusive bound, update the test that encodes the old value, and add an inclusive-contract test. |
| C2-F8 | `src/meta/knowledge_delta/execute.rs:648`, `retain.rs:68-89` | `retain::plan` is computed from post-budget `emitted`, not the selected pre-budget deltas, so budget-omitted selected deltas vanish from `retain.skipped` and can trigger a false "no delta candidate was selected" warning. Plan retention from the selected candidates (or record budget omissions explicitly) so retained plus skipped accounts for the full selection; update contract docs if needed. |
| C2-F9 | `src/mcp/tools/common.rs:1158,1193-1194,1200` and tool call sites | Selection-stage skipped-provider attempts fabricate a fingerprint from the provider id because no request/query fingerprint is passed. Pass the real normalized fingerprint into skipless-attempt construction at research/security/web/repo search call sites and test the recorded fingerprint. |
| C2-F10 | `src/fetch/extract.rs:647-651` | `iso_date_time_prefix` calls `raw.split_at(10)` without a char-boundary check, panicking on multibyte HTML metadata. Return `None` safely when byte 10 is not a boundary and add a multibyte regression test. |
| C2-F11 | `src/fetch/pdf_stream.rs:117-160` | The preflight stream budget estimates only a subset of filters and returns `Ok(peak)` for unknown ones, while `lopdf` also decodes RunLengthDecode, ASCIIHexDecode, and BrotliDecode. Account for every decoded filter (or conservatively bound them) and test an over-budget filtered stream. |
| C2-F12 | `src/fetch/render/code.rs:260-283,302` | Plaintext rendering can drop trailing paragraphs via `truncate_to_budget(..., 0) -> None` while both truncation flags stay false. Set a truncation flag when content cannot fit or emit it without loss; add a regression test. |
| C2-F13 | `src/fetch/span.rs:148-186`, `src/mcp/tools/repo_fetch.rs:417-434,784-800` | Explicit single-bound line ranges fall through to whole-file behavior because only `(Some, Some)` is handled. Treat `(Some(start), None)` as `start..=EOF` and `(None, Some(end))` as `1..=end` with tests for both. |
| C2-F14 | `src/fetch/render/markdown_source.rs:38-50,142-168` | A single `in_item`/`item_text` state causes nested list items to overwrite outer item text (dropping outer text and/or duplicating inner text). Use an item buffer stack so each item's text is emitted once in order; add a nested-list test. |
| C2-F15 | `src/fetch/render/code.rs:55-125` and diff path | Code and diff renderers count a phantom trailing newline per line and set `block_truncated` unconditionally on fallback, marking fully returned content as truncated. Count only real line terminators and set truncation only when content is actually omitted; add exact-fit and fallback tests. |
| C2-F16 | `src/fetch/pdf_quality.rs:76-118` | The scan reads only direct page `/Resources` (missing inherited Resources) and counts every XObject as an image instead of checking `/Subtype /Image`. Walk ancestor Resources and count only resolved image XObjects; test inherited resources and a non-image Form XObject. |
| C2-F17 | `src/fetch/documents/extract.rs:445-473,1109-1180` | Manifest `href` values are percent-encoded per EPUB/OPF but archive lookup uses raw hrefs, so encoded chapter names are missed. Percent-decode before path-safety checks and archive lookup; test an encoded filename. |
| C2-F18 | `src/fetch/limits.rs:238-248,292-310`, `src/fetch/client.rs:443-448` | `max_url_len` is enforced only on the initial URL; redirect hops bypass the length check. Enforce the limit for each redirect target and test an overlong redirect URL. |
| C2-F19 | `src/fetch/detect.rs:500-510`, `src/fetch/documents/extract.rs:241-257` | `.tsv` detection uses `ends_with(".tsv")` on the raw URL, so query strings and fragments defeat it. Inspect the parsed URL path (mirroring other extensions) and test query/fragment variants. |
| C2-F20 | `src/fetch/detect.rs:320-335` | The bash shebang branch matches a substring containing `node`, classifying `#!/usr/bin/env node` as Bash. Order or narrow the shebang checks so node scripts classify as JavaScript/Node while bash remains bash; test both. |
| C2-F21 | `src/fetch/detect.rs:533-548`, mirror in `src/fetch/documents/extract.rs` | `source_extension_from_url` (and its mirror) slices from a slash and returns bogus leading-slash extensions such as `/readme` for dotless URLs. Only a dot in the last path segment yields an extension; test dotless, query/fragment, and normal paths. |

## Non-goals

- No change to MCP tool names, descriptions, schemas, response shapes, provider
  inventory, routing, ranking, or fetch safety policy.
- No new dependencies, no production `reqwest`, no live-network requirement in
  tests.
- No change to deterministic content-derived ID semantics.
- No reopening or amendment of closed subsystem plans/roadmaps; closure is a
  new record under `plans/closure/bug-hunt/`.

## Invariants that cannot regress

- Response parsers accept the documented upstream wire shapes and drop no
  requested fields; lookup misses stay explicit empty results.
- Renderers and span selection never silently lose content and never report
  truncation for fully returned content.
- Safety bounds (`max_url_len`, stream budgets, date slicing) hold for every
  untrusted input without panics.
- Existing tool surface pins, warning/provider inventories, docs guards, and
  keyless tests stay green; canonical `make check` and
  `packaging/check-planning-consistency.py` pass on the closing tree.

## Work packages

1. **WP1 — Advisory and academic search engines (C2-F1–C2-F7).** Fix GitHub
   Advisory list-array parsing, ecosystem mapping, and query parameters; switch
   RustSec lookup to a working structured endpoint and map the response while
   preserving RustSec identity; make CISA KEV prefix normalization multibyte
   safe; add Semantic Scholar and Crossref serde renames; make the HN Algolia
   inclusive end date cover the full day. Add inline unit tests using
   real-shaped upstream JSON and wire-level URL assertions.
2. **WP2 — Knowledge-delta retention and MCP skip attempts (C2-F8–C2-F9).**
   Compute retention accounting from the full selected delta set before output
   budgeting (or record budget omissions so retained plus skipped is complete)
   and pass the true request fingerprint into selection-stage skip attempts for
   all search tools. Extend retention tests in `tests/knowledge_delta_brief.rs`
   (or inline tests) and MCP tool tests that inspect attempt fingerprints.
3. **WP3 — Fetch extraction, rendering, and PDF limits (C2-F10–C2-F16).** Fix
   multibyte-safe ISO date prefix slicing, PDF stream filter budget coverage,
   plaintext trailing-paragraph loss, single-bound span selection, nested
   Markdown list buffering, code/diff truncation truth, and inherited-resource
   image counting in PDF quality. Add focused inline unit tests plus the owning
   fetch/PDF regression suites.
4. **WP4 — Fetch documents, redirect limits, and content detection
   (C2-F17–C2-F21).** Percent-decode EPUB hrefs before lookup, enforce
   `max_url_len` on redirect hops, detect `.tsv` on URL paths, fix Node shebang
   classification, and derive extensions only from the last path segment in
   both URL helpers. Add focused tests in `detect.rs`, `extract.rs`, `limits.rs`,
   and the client redirect suite.
5. **WP5 — Integration, docs, inventory, gate, and closure.** Run focused unit
   and integration suites, `cargo fmt`, clippy, test-list measurements, update
   affected architecture/docs and `architecture/test-inventory.md` (and
   `CHANGELOG.md` under Unreleased `### Fixed`), run canonical `make check` with
   retained evidence, write `plans/closure/bug-hunt/002-status.md` mapping every
   C2-F1–C2-F21 to its change and test, update plan/roadmap/registry to closed
   together, run `python3 packaging/check-planning-consistency.py` and the final
   gate on the closing tree, then commit and push to `origin/release/v0.4.5`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --bin eggsearch
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo clippy --locked --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

## Acceptance criteria

1. All 21 findings C2-F1–C2-F21 are fixed with regression tests that fail on the
   baseline behavior and pass after the change; no finding is silently dropped.
2. No advertised tool/schema/provider change, no new dependency, and no test
   requires network or credentials.
3. Updated architecture/docs and test inventory agree with the code; closure
   record maps each finding to its change and test.
4. Canonical `make check` passes on the exact closing tree (`GATE_EXIT: 0`) and
   `python3 packaging/check-planning-consistency.py` reports ok.
5. Plan, roadmap, registry, and closure records are updated consistently and the
   closing commit is pushed to `release/v0.4.5`.

## Required closure evidence

- Implementation commit SHA and closing tree SHA.
- Retained focused-suite and canonical-gate logs under
  `~/eggsearch-evidence/2026-12-24/m001-bughunt/` with `GATE_EXIT: 0`.
- Test-list totals measured after the added tests and reflected in
  `architecture/test-inventory.md`.
- Per-finding change/test mapping and any deviations from the planned fix
  directions recorded in `plans/closure/bug-hunt/002-status.md`.

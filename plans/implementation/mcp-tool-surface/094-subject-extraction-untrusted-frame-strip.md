# M094 — Subject extraction strips the untrusted frame

Status: closed
Date: 2026-12-23
Owner: knowledge-index subject extraction from framed stored text
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `53a31e3646abc1e5b6dfffe5eb6a1895a4af3982` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M013, M023, M071, and M090, not reopened): M013 (`plans/implementation/mcp-tool-surface/013-cross-tool-warning-shape-repair-metadata-and-schema-descriptions.md`), M023 (`plans/implementation/mcp-tool-surface/023-security-search-kev-enrichment-identifier-truth.md`), M071 (`plans/implementation/mcp-tool-surface/071-knowledge-brief-bounded-fetch-source-id-and-tool-matrix-timestamp-truth.md`), and M090 (`plans/implementation/mcp-tool-surface/090-cutoff-date-year-range-strictness-and-record-reconciliation.md`), which delivered the index schema and truthful subject/label handling; their records are not reopened.
Registered by: the 2026-12-23 agent trial at `53a31e3`; trial report `~/eggsearch-evidence/2026-12-23/agent-trial/TRIAL.md` and retained index `kb/index-db/knowledge.sqlite` (5 documents, 5 candidate_events, 10 subjects, schema v2).

Why ready and not proposed: the stored title and excerpt are sanitized with `sanitize::frame` when `sanitize_output` is enabled, and the frame is a display/transport marker, not source evidence. `extract_subjects` scans the raw stored field and turns `EXTERNAL_UNTRUSTED` and URL path segments in the frame header into package/repository subjects and edges. Stripping the outer frame before scanning preserves the real title/excerpt subjects and keeps offsets relative to the stored field; no policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M094.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: stored truth markers must inform, not corrupt, derived evidence metadata.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: subjects and evidence edges represent source-declared entities, not sanitizer chrome.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `extract_subjects` (`src/meta/knowledge_delta/discovery.rs:59-70`) scans raw stored `title` and `excerpt` strings. Stored titles and excerpts are framed as `<<<EXTERNAL_UNTRUSTED field=... id=...>>>\n{body}\n<<<END>>>` by `sanitize::frame` (`src/core/sanitize.rs:304-324`), with `<<<` escaped in the body. The scanner tokenizes `EXTERNAL_UNTRUSTED`, `field`, `id`, and URL hosts/paths in the header into subjects, edges, and `primary_subject`.

## Current implementation evidence at `53a31e3`

- `src/core/sanitize.rs:304-324` `frame` writes `<<<EXTERNAL_UNTRUSTED field=... id=...>>>\n` + escaped body + `<<<END>>>`, adding a newline when the body lacks one; `:327-334` `frame_if_sanitized` applies when `sanitize_output` is enabled; `:340-365` `escape_frame_body` escapes `<<<` to `<\<\<`.
- `src/meta/adapter/normalization.rs:422` frames titles/snippets with `sanitize_field` (field and id) before storage; trial titles are framed as in the example `<<<EXTERNAL_UNTRUSTED field=title id=https://ladybird.org/posts/adopting-rust/>>>\nLadybird adopts Rust, with help from AI - Ladybird\n<<<END>>>`.
- `src/meta/knowledge_delta/discovery.rs:59-70` `extract_subjects` calls `collect_field("title", title, ...)` and `collect_field("excerpt", excerpt, ...)` on the raw strings; `:72-79` `collect_field` runs backtick, `pkg:`, repository, version, and title-candidate scanners; those scanners format spans as `{field}:{start}-{end}` in byte offsets of the scanned text.
- `src/meta/knowledge_delta/index.rs:385-465` `insert_record` clips the stored title/excerpt then calls `extract_subjects` and writes `subjects`, `primary_subject`, and `subject_evidence_edges`; `:620-730` `migrate_schema_v1` rebuilds subjects from every stored candidate_events title/excerpt; `src/meta/knowledge_delta/execute.rs:1431` calls `extract_subjects(topic, &delta.excerpt)` for live evidence.
- Retained trial index `kb/index-db/knowledge.sqlite` has 5 documents, 5 candidate_events, 10 subjects, all `verified = 0`, no `primary_subject`; subject tokens include `EXTERNAL_UNTRUSTED`, `ladybird.org`, and `adopting-rust` from the framed title `https://ladybird.org/posts/adopting-rust/`, alongside real tokens such as `Dependency-Toolchain`.

## Why original verification did not catch it

- `src/meta/knowledge_delta/discovery.rs:310-326` unit tests use plain titles and excerpts; none uses `sanitize::frame`.
- `tests/knowledge_delta_index.rs:356-435` `schema_v1_scrubs_query_text_and_rebuilds_source_subjects` writes plain titles/excerpts, so the migration test never observes a frame.
- `tests/knowledge_delta_discovery.rs` exercises unframed generic and backtick text; no test asserts that sanitizer frame tokens are absent from `subjects` or edges.

## Non-goals

- No change to `sanitize::frame`, the frame header/footer format, body escaping, or the stored title/excerpt text; no unescaping of the body beyond stripping the outer frame markers.
- No change to the subject kinds, tokens, generic list, verified flag rules, `MAX_SUBJECTS_PER_SOURCE`, `MAX_EDGES_PER_SOURCE`, schema, index search, or API response shapes.
- No change to unframed extraction; unframed text keeps exactly current behavior and spans.
- No automatic cleanup of an existing polluted index database; a fresh seed or a schema-v1 rebuild after the fix repairs rows.
- No reopening of M013, M023, M071, or M090.

## Invariants that cannot regress

- A framed field is scanned only inside its body, and the returned span offsets are relative to the original stored field: `{field}:{body_offset + start}-{body_offset + end}`.
- An unframed field yields identical subjects, tokens, verified flags, spans, ids, and ordering as before.
- Real title/excerpt subjects (including `pkg:`, backtick, repository URL, version, and title-candidate tokens) keep extracting and keep their verified flags; generic tokens stay excluded.
- Title and excerpt framing, escaping, clipping, schema version, subject limits, edge identity input, and advertised bytes stay unchanged.

## Expected production changes

1. `src/meta/knowledge_delta/discovery.rs`: add local frame constants and a helper `fn unframed(text: &str) -> (usize, &str)` that, when `text` starts with `<<<EXTERNAL_UNTRUSTED`, finds the header close `>>>`, starts the body after one following newline, strips a trailing `<<<END>>>` (use the last occurrence) and the separator newline before it, and returns the byte offset of the body plus the body slice; otherwise returns `(0, text)`. `extract_subjects` calls `unframed` per field and passes the base offset into `collect_field` and every collector so span formatting adds the offset; `GENERIC` and the extraction rules stay unchanged.
2. `src/meta/knowledge_delta/discovery.rs` tests: add unit tests using `crate::core::sanitize::frame`: (a) `frame("Ladybird adopts Rust, with help from AI - Ladybird", "title", "https://ladybird.org/posts/adopting-rust/")` yields no `EXTERNAL_UNTRUSTED`, `ladybird.org`, or `adopting-rust` subject; (b) a framed title containing `Dependency-Toolchain` yields that subject with `verified = false` and no frame/URL tokens; (c) a framed excerpt containing `pkg:public-package` yields the verified package with its span equal to the body-relative offsets plus the frame body offset in the stored field; (d) a framed body containing escaped `<<<` keeps its real token and strips the outer frame.
3. `tests/knowledge_delta_index.rs`: add a self-contained test that (a) retains a record with framed title and excerpt (via `sanitize::frame`, short id, adequate `max_excerpt_chars`) and asserts the fresh index has the real subjects (`Dependency-Toolchain` unverified, `public-package` verified) and primary subject `public-package` with no `EXTERNAL_UNTRUSTED`/`ladybird.org`/`adopting-rust` token; (b) rewrites the stored candidate_events title/excerpt to framed values, sets schema version to 1, reopens the index, and asserts the same rebuilt subjects and primary subject. Before the fix both assertions fail with frame tokens present.
4. Documentation: `docs/config.md:886` states that schema v1 rebuilds subjects from public titles and excerpts after the external-untrusted frame is stripped; `docs/test-inventory.md` updates the `knowledge_delta_discovery` and `knowledge_delta_index` counts.

## Work packages

1. **WP1 — Pre-fix regressions.** Add the discovery unit tests and the index fresh/migration test; run before the extraction fix and retain failures (frame tokens present, spans offset wrong if body-relative).
2. **WP2 — Unframed extraction.** Add `unframed` and thread the byte offset through the collectors; verify real subjects, verified flags, spans, edges, and unframed behavior are unchanged.
3. **WP3 — Focused suites.** Run `knowledge_delta_discovery`, `knowledge_delta_index`, `knowledge_delta_brief`, `knowledge_delta_catalog`, `knowledge_delta_quality`, `mcp_tool_contract`, `mcp_schema_slimming`, `static_guards`, `comment_house_style`, `cargo fmt --check`, planning consistency, and the canonical gate.
4. **WP4 — Mutation.** Revert `unframed` at the title field, then at the excerpt field, confirming the matching regression fails; restore byte-identically and retain hashes and logs.
5. **WP5 — Docs, records, gate.** Update `docs/config.md` and `docs/test-inventory.md`, registry/addendum, write the closure record, commit implementation, then close and run the closing gate.
6. **WP6 — Live re-run.** Build the fixed binary, seed a fresh private index under `~/eggsearch-evidence/2026-12-23/m094/`, and query the `subjects`, `candidate_events`, and `subject_evidence_edges` tables; verify no subject token contains `EXTERNAL_UNTRUSTED` or frame header URL hosts/paths, real title subjects remain, and every span offset points into the original stored field. Verify the model-name matrix is unchanged. Retain probe id, date, version, and egress class in every probe file.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_discovery
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_index
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_catalog
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test knowledge_delta_quality
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test comment_house_style
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `docs/config.md:886`, `docs/test-inventory.md`, closure record `plans/closure/mcp-tool-surface/094-status.md`, registry row/control cell, and addendum status/date/Revised paragraph/table row.
- Advertised surface stays byte-identical; no schema pins move.

## Acceptance criteria

1. Fresh index writes and schema-v1 migration produce subjects and edges from framed stored titles/excerpts without `EXTERNAL_UNTRUSTED`, frame header hosts, or URL path segments, while real title/excerpt subjects keep extracting with their verified flags; spans remain offsets in the original stored field, and the primary subject comes from real verified evidence.
2. Unframed inputs produce byte-identical subjects, tokens, ids, ordering, and spans; existing discovery, index, and brief suites pass; pre-fix regressions fail; the mutations fail and restore byte-identically; `make check` exits 0.
3. Docs state the frame strip in schema v1 rebuild; `docs/test-inventory.md` matches measured counts; planning consistency prints `planning-consistency: ok`; fresh seeded-index query probes are retained under `~/eggsearch-evidence/2026-12-23/m094/` with probe id, date, version, and egress class.

## Stop conditions

- If a stored body legitimately contains an unescaped `<<<END>>>` or a frame header without a close, stop and inspect the stored value before changing the frame helper.
- If stripping the frame drops a real subject, changes a verified flag on unframed input, or breaks an edge or span assertion, stop and reconcile.
- If the frame format itself must change, or stored titles/excerpts must be rewritten, stop and register a separate corrective.
- If a fresh live probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression logs, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured test counts, `planning-consistency: ok`, and fresh seeded-index query probes under `~/eggsearch-evidence/2026-12-23/m094/` carrying probe id, date, version, and egress class.

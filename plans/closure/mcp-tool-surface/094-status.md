# M094 Subject Extraction Strips the Untrusted Frame — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/094-subject-extraction-untrusted-frame-strip.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M094

Implementation: M094 implementation commit `6f6c549011eb1978b387a916444fcc94c2d9a40a` on `release/v0.4.5` above `b981931` (registration `b981931`, planning baseline `53a31e3`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. M094 changes only subject extraction from framed stored text; `sanitize::frame`, the frame header/footer format, body escaping, stored title/excerpt text, subject kinds, tokens, generic exclusions, verified-flag rules, subject and edge limits, schema version, index query, response shapes, unframed extraction, engine and provider behavior, and advertised bytes stay unchanged.

## Defect

`extract_subjects` in `src/meta/knowledge_delta/discovery.rs` scanned raw stored `title` and `excerpt` strings. Titles and excerpts are stored inside `sanitize::frame` markers (`<<<EXTERNAL_UNTRUSTED field=... id=...>>>`, body, `<<<END>>>`), so the scanner treated `EXTERNAL_UNTRUSTED` and frame-header URL hosts and path segments as subjects, edges, and primary-subject candidates. The retained baseline trial index (`kb/index-db/knowledge.sqlite`, 5 documents, 5 candidate_events, 10 subjects) contained all-unverified subjects with no primary subject, including `EXTERNAL_UNTRUSTED`, `ladybird.org`, and `adopting-rust` from the framed title `https://ladybird.org/posts/adopting-rust/`, beside real tokens such as `Dependency-Toolchain`. Existing discovery and index tests used plain titles and excerpts and never observed a frame.

## Change

1. `src/meta/knowledge_delta/discovery.rs`: added private `unframed(text: &str) -> (usize, &str)`. For text starting with `<<<EXTERNAL_UNTRUSTED`, it finds the header close, starts the body after one following newline, strips a trailing `<<<END>>>` at its last occurrence and the separator newline, and returns the body byte offset and body slice; otherwise it returns `(0, text)`. The helper never unescapes the body and uses checked slicing so the production-subscript ratchet stays at 845. `extract_subjects` calls `unframed` per field and threads the base offset through `collect_field` and the five collectors (`collect_backticks`, `collect_pkg`, `collect_repos`, `collect_versions`, `collect_title_candidates`) so every span remains an offset in the original stored field; generic exclusions, verified rules, limits, and unframed behavior are unchanged.
2. Unit tests in `src/meta/knowledge_delta/discovery.rs`: `framed_title_does_not_yield_frame_header_subjects`, `framed_title_keeps_real_subject_without_frame_tokens`, `framed_excerpt_reports_spans_in_the_stored_field`, and `framed_body_with_escaped_frame_marker_keeps_its_real_token`.
3. `tests/knowledge_delta_index.rs`: added `fresh_and_rebuilt_subjects_strip_the_untrusted_frame`, which writes framed title/excerpt values on a fresh index and through a schema-v1 rebuild, asserts real title and verified package subjects and the primary subject come from the body, asserts no frame-header tokens survive, and keeps the excerpt case framed with a URL (`https://github.com/example/framed`) so frame-host extraction is covered.
4. Documentation in the same commit: `docs/config.md` states that schema-v1 migration rebuilds subjects and edges from public titles and excerpts after the external-untrusted frame is stripped and that extraction spans stay offsets in the stored field; `architecture/test-inventory.md` updates the `knowledge_delta_discovery` and `knowledge_delta_index` descriptions and measured counts.

## Mutation evidence

- Pre-fix regressions failed as retained: `m094/pre-fix-unit.log` (`framed_title_does_not_yield_frame_header_subjects` and `framed_title_keeps_real_subject_without_frame_tokens` failed; 3 passed; 2 failed; 4,211 filtered) and `m094/pre-fix-index.log` (`fresh_and_rebuilt_subjects_strip_the_untrusted_frame`, 0 passed; 1 failed; 17 filtered).
- Removing the title frame strip made `framed_title_does_not_yield_frame_header_subjects` fail (exit 101; `m09x/mutation-m094-title-title.log`); `src/meta/knowledge_delta/discovery.rs` restored byte-identically to SHA-256 `18cf4ab0c18731744dbf64be714368561446af5b8ee6a96f4de89d85ec6ea6d0`.
- The first excerpt mutation passed the initial assertion (exit 0; `m09x/mutation-m094-excerpt-excerpt.log`); the excerpt expectation was strengthened to a framed URL host/path case, and the rerun failed as required (exit 101; `m09x/mutation-summary.txt`, `m09x/rerun_m094_excerpt_mutation.py`), restoring the then-current file byte-identically at SHA-256 `2f7ace5d6a401463ce9ac78bec8da1428bc246c79813519d349fbf56c859aadb`.

## Live post-fix probes

The fixed full-feature binary (`m09x/build.log`, `BUILD_EXIT: 0`; `target/debug/eggsearch` SHA-256 `2b456bf33756b3d404fb1393913eac2ae5b3e7aed1d5e4f3bb62c5f8bef5cf62`; `eggsearch 0.4.5`) seeded and queried a fresh private index under `~/eggsearch-evidence/2026-12-23/m094/` using `m094/index.toml` (hn_algolia and wikipedia, `max_excerpt_chars: 500`, database `m094/index-db/knowledge.sqlite` at directory mode 700 and database mode 600) and `m094/plan_kb_live3.json`. The 7 named probes (10 files including metadata) each carry `probe_id`, `date: 2026-12-23`, `version: 0.4.5`, and `egress_class: direct`; `m094/trial.log` ends `TRIAL_COMPLETE`.

- `m094/query_probe.py` wrote `m094/db-audit.json` and `m094/db-audit.log` with `probe_id: m094-db-audit`, `date: 2026-12-23`, `version: 0.4.5`, and `egress_class: direct`. The audit reports `schema_version: 2`, `documents: 8`, `candidate_events: 8`, `subjects: 6`, `framed_fields: 9`, `subject_edges: 0`, `primary_subjects: 2`, `title_derived_subjects: 4`, `verified_subjects: 2`, and `errors: []`.
- The two verified subjects are `version` `0.1.0` (Servo release page) and `repository` `github.com/distr-sh/distr`; real title-derived subjects include `Dependency-Toolchain`, and no frame token (`EXTERNAL_UNTRUSTED`) or frame-header URL path segment appears as a subject; primary subjects are selected from the verified evidence.
- No single live source yielded two distinct verified tokens, so the seeded live index has `subject_edges: 0`; the deterministic `fresh_and_rebuilt_subjects_strip_the_untrusted_frame` integration test covers fresh and schema-v1 rebuild subject, primary-subject, and edge derivation, and the edge derivation code itself was unchanged.
- `m09x/audit.py` reports zero errors across the retained M091-M094 evidence (`m09x/audit-m09x.txt`), including baseline compact `tools/list` SHA-256 `a317cb917bdea574340445b3424711a99f882b708a03740cfe5d30083af98c83` and 48 model-matrix probes compared with zero differences.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,216 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_discovery` | 10 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_index` | 18 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 80 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_catalog` | 41 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test knowledge_delta_quality` | 6 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test mcp_projection` | 66 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test comment_house_style` | 5 passed, 0 failed (`m09x/focused.log`) |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 0 failed, 1 ignored (`m09x/focused.log`) |
| `cargo fmt --check` | Passed with no output (`m09x/fmt-check.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (`m09x/planning-consistency.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,351 passed, 0 failed, 32 ignored (`m09x/gate-impl.log`; closing re-run `m09x/gate-closing.log`) |

An intermediate canonical gate run on the implementation tree failed only `style_conformance` (`production subscript sites 847 exceed the ratchet of 845`, `m09x/gate-impl-ratchet-fail.log`, `GATE_EXIT:2`); `unframed` was rewritten to use checked `.get(...)` slicing without raising the 845 ratchet, and the rerun passed (`m09x/gate-impl.log`).

Test-list measurements on 2026-12-23: `cargo test --locked --all-features -- --list` counted 7,379 tests and `-- --list --ignored` counted 32 (`m09x/list-all-features.log`, `m09x/list-all-features-ignored.log`); `--features mock` counted 7,325 tests and 6 ignored (`m09x/list-mock.log`, `m09x/list-mock-ignored.log`). `architecture/test-inventory.md` records these totals and the updated suite descriptions.

## Migration, security, and documentation

- Migration: existing stored data is not rewritten automatically; a fresh seed or the schema-v1 migration rebuilds subjects and edges from framed titles and excerpts after stripping the outer frame, with spans still offsets into the stored field. No schema version bump, config key change, or API change is required; an existing polluted index needs a fresh seed or rebuild.
- Security: frame markers and stored text keep their sanitizer treatment; extraction now scans only the body and never treats frame chrome as evidence, and no new input, output, network path, or trust marker is introduced.
- Documentation: `docs/config.md` states the frame-stripped schema-v1 rebuild and stored-field span rule; `architecture/test-inventory.md` updates the `knowledge_delta_discovery` and `knowledge_delta_index` descriptions and measured counts.

## Known limitations

- No automatic cleanup of an already polluted index is performed; a fresh seed or schema-v1 rebuild is required to remove frame-derived subjects from old data.
- The live seeded index reports `subject_edges: 0` because no single live source yielded two distinct verified tokens in the probe window; deterministic unit and integration tests cover frame-stripped subjects, spans, primary-subject selection, and edge rebuild from fresh and migrated indexes, and edge derivation code is unchanged.
- `unframed` strips only the outer frame header and footer; body escaping and real body tokens are preserved unchanged.

## Record reconciliation

M094 is corrective to M013, M023, M071, and M090, all `closed` and left unmodified; M091, M092, and M093 close with it on implementation commit `6f6c549`. M021 stays `proposed`, so the corrective addendum stays `active`. No closed record was reopened.

## Recommendation

Close M094. The defect is proven by retained pre-fix unit and index failures, title and strengthened excerpt mutations fail and restore byte-identically, the focused suites and canonical gate passed (`GATE_EXIT: 0`), and the fresh seeded-index audit shows frame-stripped subjects, real verified and title-derived subjects, stored-field spans accepted by the probe validation, and the advertised surface unchanged.

# M069 build_evidence_bundle trust_summary Scope — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/069-evidence-bundle-trust-summary-scope.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M069

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M069.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Recorded 2026-12-14 under Option A: the `trust_summary` count fields explicitly count `sources` only, while marker totals and the `any_text_*` booleans explicitly cover both `sources` and fetched items; runtime counts, marker behavior, bundle IDs, and the response schema shape stay unchanged. Options B (count fetched items too), C (additive fetched-item schema fields), and removing fetched items from marker flags were rejected in the plan Readiness and Options sections: Option A is the smallest truthful correction, preserves the existing bundle identity and the semantics M002/M029/M031 verified, and no consumer has asked for a combined count; Option B would change the meaning of existing fields and identity-owned values, Option C would expand the response schema for information already exposed through the marker booleans and `fetches`, and removing fetched items from marker flags would contradict M029/M031 marker scope.

## Defect

The before probes under `m069/before-*.json` showed counts tracking sources only while marker flags also inspected fetched items:

| Before probe | `sources` | `fetched_items` | `external_untrusted_count` | `local_trusted_count` | `any_text_framed` | `any_text_sanitized` | `any_text_truncated` |
|---|---:|---:|---:|---:|---|---|---|
| `before-bundle_from_fetch.json` | 0 | 1 | 0 | 0 | true | true | false |
| `before-bundle_both.json` | 1 | 1 | 1 | 0 | true | true | false |
| `before-bundle_sources_minimal.json` | 1 | 0 | 1 | 0 | false | false | false |
| `before-bundle_fetches_minimal.json` | 0 | 1 | 0 | 0 | false | false | false |
| `before-bundle_identical_a.json`, `before-bundle_identical_b.json` | 10 | 0 | 10 | 0 | true | true | false |

1. `src/core/evidence_bundle.rs` documented the trust summary as an aggregate across all sources and fetched items, while the count field docs described source counts. `src/meta/evidence_bundle.rs` `compute_trust_summary` iterated sources only for `external_untrusted_count` and `local_trusted_count` but folded both `sources` and `fetch_items` into `total_injection_hits`, `total_control_chars_removed`, and the `any_text_*` booleans.
2. `docs/codegg-integration.md` described the aggregate without stating the split scope and told a receiving agent to check `trust_summary` for aggregate trust levels; `docs/tool-matrix.md` did not state the count/marker scope either. A fetch-only bundle therefore reported zero source counts beside true framing and sanitization markers, and no test compared those fields.
3. Existing tests exercised sources only for trust counts; no test pinned a fetch-only bundle's zero source counts with true marker flags, or a source+fetch bundle's source counts with markers folded from both lists.

## Change

1. `src/core/evidence_bundle.rs` corrects the `EvidenceTrustSummary` and field doc comments: the trust summary states that counts cover `sources` only while marker totals and flags cover both `sources` and fetched items; `external_untrusted_count` and `local_trusted_count` state fetched items are excluded; `total_injection_hits`, `total_control_chars_removed`, `any_text_sanitized`, `any_text_truncated`, and `any_text_framed` state they fold both `sources` and fetched items. `compute_trust_summary` runtime logic is unchanged; no field was added, removed, or renamed.
2. `docs/codegg-integration.md` updates the Evidence Bundle Trust passage, the bundle example's `trust_summary` block (including the three `any_text_*` flags and `total_control_chars_removed`), and the Receiving Agent Responsibilities step to state source-only counts and whole-bundle marker scope. `docs/tool-matrix.md` updates the `build_evidence_bundle` response wording to the same ratio of scopes.
3. Tests in `tests/evidence_bundle_handoff.rs`: `bundle_fetch_only_trust_summary_counts_zero_sources_and_folds_markers` pins a fetch-only bundle with 0 source counts and true framing/sanitization markers; `bundle_source_and_fetch_trust_summary_counts_sources_and_folds_both_lists` pins a source+fetch bundle whose counts reflect the source and whose marker totals fold both lists, and asserts deterministic identical-input `bundle_id`. The existing `bundle_preserves_trust_labels` continues to pin the sources-only counts.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The selected option is recorded and every `trust_summary` doc/description states the count scope and marker scope consistently | The 2026-12-14 Readiness entry in the plan records Option A and its rationale, and the Decision authority above mirrors it; `src/core/evidence_bundle.rs:236-252` states source-only counts and both-list markers; `docs/codegg-integration.md` and `docs/tool-matrix.md` state the same split scope. The advertised output schema carries `trust_summary` as a generic object (`src/mcp/output_schema.rs:62`), so there is no schema-description text to update. |
| 2 | A fetch-only bundle's counts and marker flags are mutually explainable under the chosen contract, and a test pins the behavior | `m069/after/bundle_from_fetch.json` has `bundle_id bundle_5d67595592ccc829`, `sources` 0, `fetched_items` 1, `external_untrusted_count` 0, `local_trusted_count` 0, `total_injection_hits` 0, `total_control_chars_removed` 0, `any_text_framed` true, `any_text_sanitized` true, `any_text_truncated` false; `m069/after/bundle_fetches_minimal.json` has `bundle_id bundle_376b1963d1b3172a`, 0 sources, 1 fetched item, 0/0 counts, and false markers. Met by `bundle_fetch_only_trust_summary_counts_zero_sources_and_folds_markers` in `tests/evidence_bundle_handoff.rs`. |
| 3 | Source-only and source+fetch bundles produce the documented counts/markers; bundle identity is deterministic and any change is recorded with before/after evidence | `m069/after/bundle_sources_minimal.json` has `bundle_id bundle_083c11aaa9973256`, 1 source, 0 fetched items, counts 1/0, flags false/false/false; `m069/after/bundle_both.json` has `bundle_id bundle_95b616cb5484b86a`, 1 source, 1 fetched item, counts 1/0, flags true/true/false; `m069/after/bundle_identical_a.json` and `bundle_identical_b.json` both have `bundle_id bundle_6294ffafd793fed2`, 10 sources, counts 10/0, flags true/true/false. The before probes report the same IDs, counts, and marker flags for all six inputs, so identity did not change. Met by `bundle_preserves_trust_labels` and `bundle_source_and_fetch_trust_summary_counts_sources_and_folds_both_lists` in `tests/evidence_bundle_handoff.rs`. |
| 4 | If schema descriptions/fields change, the advertised surface is re-pinned with measured bytes/headroom; otherwise zero byte change is proven | No schema field or schema description changed: `src/core/evidence_bundle.rs` changes Rust doc comments only, `compute_trust_summary` is unchanged, and `src/mcp/output_schema.rs:62` advertises `trust_summary` as a generic object. The shared measurement constants remain the combined M062–M069 values: serialized nine-tool array 37,502 bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), summed per-tool definitions 37,492 bytes, compact schema 22,111 bytes, four-search schema sum 15,044 bytes, full fingerprint `27712a21c74d9329`, compact fingerprint `46ab53bf0b084b9a`. Met by `search_four_schema_bytes_stay_slim` in `tests/mcp_schema_slimming.rs`. Met by `descriptions_stay_within_size_budget` in `tests/mcp_tool_contract.rs`. Met by `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. |
| 5 | `make check` exits 0 | The focused suites in `m069/focused.log` pass (`evidence_bundle_handoff` 23, `evidence_contract` 14, `mcp_schema_slimming` 36), the full all-features run passes 7,224 tests (7,192 passed, 0 failed, 32 ignored), `python3 packaging/check-planning-consistency.py` reports `planning-consistency: ok`, and `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`. |

## After-probe

All after probes are under `m069/after/`; the before probes in `m069/before-*.json` have identical bundle IDs, counts, and marker flags.

| Probe | `bundle_id` | `sources` | `fetched_items` | Counts (external / local) | `total_injection_hits` / `total_control_chars_removed` | `any_text_framed` / `any_text_sanitized` / `any_text_truncated` |
|---|---|---|---:|---:|---|---|---|
| `bundle_from_fetch.json` | `bundle_5d67595592ccc829` | 0 | 1 | 0 / 0 | 0 / 0 | true / true / false |
| `bundle_both.json` | `bundle_95b616cb5484b86a` | 1 | 1 | 1 / 0 | 0 / 0 | true / true / false |
| `bundle_sources_minimal.json` | `bundle_083c11aaa9973256` | 1 | 0 | 1 / 0 | 0 / 0 | false / false / false |
| `bundle_fetches_minimal.json` | `bundle_376b1963d1b3172a` | 0 | 1 | 0 / 0 | 0 / 0 | false / false / false |
| `bundle_identical_a.json` | `bundle_6294ffafd793fed2` | 10 | 0 | 10 / 0 | 0 / 0 | true / true / false |
| `bundle_identical_b.json` | `bundle_6294ffafd793fed2` | 10 | 0 | 10 / 0 | 0 / 0 | true / true / false |

The contrasting fetch-only case (`bundle_from_fetch`) shows zero source counts beside true framing/sanitization markers, while the matching minimal fetch case (`bundle_fetches_minimal`) shows false markers because the input carried no trust markers; the source+fetch case reports its source count and folds markers from both lists. Identical inputs produce the same bundle ID in both the before and after probes.

## Advertised surface

Zero advertised-surface change. The `trust_summary` outputSchema entry is the generic `{"type": "object"}` at `src/mcp/output_schema.rs:62`; the corrected scope lives in Rust doc comments and operator/agent documentation, not in advertised schema bytes. The shared measurement constants and pins are unchanged at 37,502 serialized array bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed definition bytes, 22,111 compact bytes, and 15,044 four-search-schema bytes, with full fingerprint `27712a21c74d9329` and compact fingerprint `46ab53bf0b084b9a`; the focused `mcp_schema_slimming` run and the full all-features run pass with those pins.

## Mutation evidence

No mutation work package was defined by the M069 plan; no mutation claim is made for this milestone.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test evidence_bundle_handoff` | 23 passed, 0 failed |
| `cargo test --locked --all-features --test evidence_contract` | 14 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 36 passed, 0 failed |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m069/focused.log`.

## Migration, security, and documentation

- Migration: no runtime response, count, marker, bundle ID, field, or schema shape changes for any bundle input. Callers now have explicit documentation that `external_untrusted_count` and `local_trusted_count` cover `sources` only, while `total_injection_hits`, `total_control_chars_removed`, and the `any_text_*` flags cover `sources` and `fetched_items`. Callers needing fetched-item counts inspect `fetched_items`.
- Security: no change to trust classification, text framing, sanitization, truncation, input bounds, network calls, or file writes. The docs continue to state that bundles never elevate trust and external untrusted inputs remain external untrusted.
- Documentation: `src/core/evidence_bundle.rs` `EvidenceTrustSummary` and field doc comments, `docs/codegg-integration.md` (Evidence Bundle Trust, bundle example, Receiving Agent Responsibilities), and `docs/tool-matrix.md` (`build_evidence_bundle` row) state the split count/marker scope; `docs/test-inventory.md` updates counts and coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- The count fields still count `sources` only; the marker totals and boolean flags fold both `sources` and fetched items. A caller that needs the number of fetched items must inspect `fetched_items` (or `source_links` for links), as Option A records.
- The advertised `trust_summary` outputSchema is a generic object, so the corrected scope is carried in code documentation and docs rather than in an advertised schema description; the zero-byte surface change is proven by unchanged shared constants and passing pin tests, not by a schema-text update.
- Bundle identity is unchanged under Option A, so existing bundle IDs remain valid and identical-input probes match before and after.
- No mutation work package was defined by the M069 plan; mutation evidence is not claimed.

## Recommendation

Close M069. Option A is recorded with its rationale, every `trust_summary` doc and documentation passage now states source-only counts and both-list marker scope, fetch-only and source+fetch behavior is pinned by tests, bundle IDs and runtime counts are unchanged with before/after evidence, the advertised surface change is proven zero, and the focused, full, planning, and gate evidence pass.

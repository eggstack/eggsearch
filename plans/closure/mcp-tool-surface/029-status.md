# M029 — Evidence Bundle Trust-Marker Scope Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: 4ec0d48 (release/v0.4.5) plus the uncommitted M023–M026 change set
Plan: plans/implementation/mcp-tool-surface/029-evidence-bundle-trust-marker-scope-truth.md
Evidence: ~/eggsearch-evidence/2026-12-09/m029/ (live probes and probe summary)
Registered by: the 2026-12-08 post-closure review of the M023–M026 tree
  (~/eggsearch-evidence/2026-12-08/review/findings.md §F5–F7).
Corrected 2026-12-09: M031 (`plans/implementation/mcp-tool-surface/031-m027-m029-record-citation-and-claim-truth.md`) makes the provenance gate a byte-equality test and records the identical-text and different-text cases; audit `~/eggsearch-evidence/2026-12-09/audit-m027-m029/findings.md`.

Envelope trust markers now describe the text the bundle actually carries. The envelope's `trust` and
`trust_markers` are adopted only when the item's text came from that envelope, which M031 makes a
byte-equality test: a caller-supplied `text` that differs from the envelope's leaves both fields at
the caller's own value or absent, while a text identical to the envelope's adopts them. The guidance states the
profile-aware default only for the projecting tools and names the bundle's mode-independent output.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Provenance gate | `EvidenceFetchInput::deserialize` resolves the envelope text once and computes `text_from_envelope` as a byte-equality test: true when no top-level `text` was supplied and the envelope carries text, or when the supplied text equals the envelope's. The envelope's `trust` and `trust_markers` are adopted only when it is true; a caller-supplied `trust` or `trust_markers` still wins. M031 replaced M029's presence test (`wire.text.is_none() && text.is_some()`), which reported a byte-identical caller text as unframed. | src/core/evidence_bundle.rs:476-481, :510-528 |
| WP2 — Unit coverage | The markers precedence case is kept; a top-level `text` different from the envelope's adopts none; a top-level `text` identical to the envelope's adopts both; the envelope as the only text source adopts both; and the unobservable `trust` precedence assertion is replaced with the observable nested-valid, nested-invalid, and top-level-valid cases, with the single-variant limit stated. M031 added the identical-text case beside the existing different-text case. | src/core/evidence_bundle.rs unit tests (`fetch_input_trust_resolution_notes_single_variant_limit`, :954) |
| WP3 — Handoff regression | The verbatim case keeps the envelope's markers; the different-text case asserts that a caller-supplied text acquires none of them and that the text-derived ids move with the text; the identical-text case asserts that the envelope's markers are adopted and that `bundle_id`, `source_id`, `original_id`, and `fetch_id` are unchanged. M031 added the identical-text case and the identity-move assertions. | tests/evidence_bundle_handoff.rs (21 tests) |
| WP4 — Guidance and guard | The three guidance files state the profile-aware default for the projecting tools and the bundle carve-out; the guard requires the corrected wording in all three and rejects the blanket claim. | skills/eggsearch-mcp/SKILL.md:20; docs/tool-matrix.md:174; docs/agent-workflows.md:12; tests/static_guards.rs `eggsearch_mcp_skill_response_detail_matches_tool_surface` |
| WP5 — Verification and closure | Focused suites, the live bundle re-probe, the canonical gate, and this record. | this record |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | A verbatim fetch `results[]` entry produces a bundle item whose `trust` and `trust_markers` equal the inner `response` values, with `text_framed` true for framed text. | Met by `verbatim_and_foreign_text_envelopes_preserve_identity_and_scope_markers` in tests/evidence_bundle_handoff.rs and by the live probe in Live probes below. |
| 2 | A caller-supplied `text` that differs from the envelope's never acquires the envelope's markers; the item reports its own value or none. | Met by the same test: the different-text item's markers differ from the envelope's and carry `text_framed: false` and `text_sanitized: false`, because the bundle materialises the caller's own (default) markers rather than the envelope's. M031 narrows this to a differing text; the byte-identical text is the identical-text case in criterion 4. |
| 3 | A caller-supplied top-level `trust_markers` still wins for envelope text. | Met by the unit case `fetch_input_trust_resolution_notes_single_variant_limit`: a top-level valid value with a nested invalid value resolves to the top-level value. |
| 4 | `bundle_id`, `source_id`, and `original_id` are identical for a byte-identical caller text, and the text-derived ids move with the text when it differs. | Met by the same test: for a byte-identical text the derived `fetch_id`, `source_id`, `original_id`, and `bundle_id` are unchanged while the envelope's markers are adopted; for a different text the 64-character text prefix moves `fetch_id` and `bundle_id`, while `source_id` and `original_id` follow the URL and locator and stay fixed. The gate does not touch identity derivation. |
| 5 | The three guidance files state the projection default only for projecting tools, name the bundle's mode-independent output, and the guard fails if the blanket claim returns. | Met: all three files carry "Projecting tools except `knowledge_brief` accept optional `response_detail`", the four accepted values, the two profile defaults, and "`build_evidence_bundle` accepts it but returns an identical bundle in every mode, so its resolved default is unobservable". The guard asserts all of them in all three files and asserts that none of the three retains "Every tool except `knowledge_brief` accepts optional `response_detail`". |
| 6 | The canonical gate passes and the advertised surface does not move. | Met; see Gate result and Measured surface. |

## Focused validation

```
cargo test --locked --all-features --lib                            4072 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test evidence_bundle_handoff     21 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test evidence_contract           14 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test static_guards                74 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test mcp_schema_slimming          33 passed; 0 failed; 0 ignored
```

## Live probes

One live `fetch` of https://doc.rust-lang.org/book/ch16-00-concurrency.html was taken through
`mcp stdio`, then packaged twice with `build_evidence_bundle` — verbatim, and with the same text
supplied by the caller. Both bundles and the assertions are retained in
~/eggsearch-evidence/2026-12-09/m029/bundle-reprobe.json.

| Assertion | Result |
|---|---|
| Verbatim markers equal the envelope markers | true |
| Verbatim trust equals the envelope trust | true |
| Verbatim `text_framed` | true |
| Foreign-text markers differ from the envelope markers | true |
| Foreign-text `text_framed` | false |
| Foreign-text `text_sanitized` | false |
| Foreign-text body is the caller's text | true |
| `bundle_id` identical across the two shapes | true (`bundle_db58d8dc9517b446`) |
| `source_id`, `original_id`, `fetch_id` identical across the two shapes | true |

The probe's "foreign" case copied the envelope text byte for byte, so it measured M029's presence
test. Under M031 that shape adopts the envelope's markers, which the handoff test's identical-text
case pins; a genuinely different caller text is the conservative case and is pinned beside it.

## Measured surface

| File | Baseline 4ec0d48 lines | Closing lines | Note |
|---|---:|---:|---|
| src/core/evidence_bundle.rs | 927 | 1,017 | The provenance gate and the reworked unit tests. |
| tests/evidence_bundle_handoff.rs | 619 | 693 | The foreign-text case. |
| skills/eggsearch-mcp/SKILL.md | — | — | Prose only; not part of `tools/list`. |

The closing tree also carries the M023–M026 change set, so the column delta is not attributable to
this milestone alone.

The advertised surface is unchanged: full `tools/list` 34,050 bytes, SHA-256
b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, fingerprint 340dde5144f22b34;
compact `tools/list` 21,734 bytes; all tool definitions 34,040 bytes; 12 bytes below the
34,062-byte ceiling. The guidance files are not part of `tools/list`.

## Gate result

The canonical gate passed on the tree that carries this change: **GATE_EXIT: 0**; 105
test-binary invocations; 7,015 passed, 0 failed, 32 ignored. Logs:
`~/eggsearch-evidence/2026-12-09/gate-impl.log` (the implementation tree) and
`~/eggsearch-evidence/2026-12-09/gate-closing.log` (the closing tree with this record in place);
both runs carry the same totals.

## Residuals

- `FetchTrust` has one variant, so the `trust` field's precedence is not observable at the
  response level. The gate still applies to it, and the test names the limit.
- The bundle materialises `trust` and `trust_markers` as non-optional fields, so a different-text
  item reports the caller's own default markers rather than omitting the keys. The scope rule is
  unchanged: the envelope's markers are carried over only for the envelope's own bytes, and M031
  makes that a byte-equality test rather than a presence test.
- `truncated`, `content_type`, `language`, `fetched`, and `warnings` resolution are outside
  this milestone; the plan records them as a residual rather than widening the change.

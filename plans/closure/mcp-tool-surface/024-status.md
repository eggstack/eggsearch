# M024 — Knowledge Brief Empty-State and Published-Only Resolution Truth: Closure Record

Status: closed
Date: 2026-12-08
Baseline: 4ec0d48 (release/v0.4.5; M022 closed)
Plan: plans/implementation/mcp-tool-surface/024-knowledge-brief-empty-state-and-published-only-resolution-truth.md
Evidence: /Users/davidbowman/eggsearch-evidence/2026-12-08/m024/ (plus the original R10 evidence at /Users/davidbowman/eggsearch-evidence/2026-12-08/agent-trial-r10/)
Reviewed 2026-12-08: ~/eggsearch-evidence/2026-12-08/review/findings.md; gate re-run ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 7,004 passed, 0 failed, 32 ignored).

The M024 result classification, cutoffless-known model resolution, disabled-index empty state, and compact schema description are implemented. Four live MCP stdio re-probes were run against the default binary built from this worktree and retained. The integrating session applied the excluded `docs/tool-matrix.md` and `tests/static_guards.rs` edits, and the canonical gate passed on the closed tree carrying M023-M026 (`GATE_EXIT:0`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`).

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Aggregate empty state | Classifies a live zero-card brief as deadline-exhausted from the attempt ledger when at least one attempt was interrupted/timed out and none completed with results; reserves no_dated_sources for at least one selected card with no date. The per-attempt warning does not assert aggregate deadline expiry. | src/meta/knowledge_delta/execute.rs:610-614, :950-951, :1021-1027; tests/knowledge_delta_brief.rs:946-949, :974-994 |
| WP2 — Published-only resolution | A listed non-conflicted row without a published cutoff reports no_published_cutoff and its policy/disposition; an unlisted ID remains unknown without disposition/candidates. | src/meta/knowledge_delta/execute.rs:1400-1403; tests/knowledge_delta_brief.rs:1956; retained m23 and m21 responses below |
| WP3 — Disabled index | Adds index_disabled for index refresh while the index is disabled and preserves the existing disabled-index warning. | src/meta/knowledge_delta/execute.rs:520, :939, :1043; tests/knowledge_delta_brief.rs:1331 |
| WP4 — Description, docs, fixtures, surface | Revises model_id description, cutoff-policy docs and workflow semantics, published-only fixture, and full/compact surface pins. | src/mcp/tools/knowledge_brief.rs:30; docs/knowledge-delta-cutoffs.md:57, :82, :127; architecture/evidence-workflow.md:315-328; tests/fixtures/m010/published-only-responses.json:4-5; tests/mcp_schema_slimming.rs:569-582; tests/mcp_tool_contract.rs:721-735 |
| WP5 — Live re-probes | All four MCP stdio calls returned is_error=false and their records include probe_id, date, binary version, and egress_class. | Evidence paths in the Live probes table |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | Zero selected cards plus cut attempt(s), with no completed-with-results attempt, reports retrieval_deadline_exhausted; warning does not falsely claim aggregate expiry. | Met by w19-kb-canonical: selected_cards=0, deadline_interrupted_count=9, empty_state_reason=retrieval_deadline_exhausted. Its warning says provider attempts timed out or were interrupted and does not claim aggregate deadline expiry. |
| 2 | no_dated_sources requires at least one selected card. | Met by DateAccounting.selected_cards guard at src/meta/knowledge_delta/execute.rs:950-951 and tests/knowledge_delta_brief.rs:974-994, :1230-1245, :1301. |
| 3 | Known cutoffless published-only row is distinct; unknown ID remains unknown without invented disposition/candidates. | Met by m23-kb-published-only-derived and m21-kb-unknown, plus tests/knowledge_delta_brief.rs:1956. |
| 4 | Disabled index refresh reports index_disabled and retains knowledge_brief_index_disabled warning. | Met by x09-kb-index; coverage.index_status=disabled and the warning is present. |
| 5 | Canonical make check passes on the integrated tree; surface remains within the ceiling. | Met: the integrated gate passed with the surface at 34,050 bytes; reproduced review log ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored). |

## Focused validation

All commands used RUSTUP_TOOLCHAIN=1.89.0 and CARGO_TARGET_DIR=/Users/davidbowman/eggsearch-evidence/2026-12-08/builds/m024/target for Cargo invocations.

| Suite / check | Result |
|---|---:|
| lib knowledge_delta::execute | 8 passed, 0 failed |
| knowledge_delta_brief | 56 passed, 0 failed |
| knowledge_delta_catalog | 36 passed, 0 failed |
| mcp_tools | 50 passed, 0 failed |
| mcp_schema_slimming | 33 passed, 0 failed; measured values below |
| static_guards | 73 passed, 0 failed |
| mcp_tool_contract | 30 passed, 0 failed |
| cargo clippy --locked --all-features --all-targets | passed, no warnings |
| cargo build --locked --all-features | passed |
| cargo build --locked | passed; produced the probe binary, version 0.4.5 |
| rustfmt --edition 2021 --check (six M024 Rust files) | passed |

The integrated gate passed on the closing tree; see Gate result for the reproduced review log and identical totals.

## Live probes

All used the built binary at /Users/davidbowman/eggsearch-evidence/2026-12-08/builds/m024/target/debug/eggsearch, version 0.4.5, through MCP stdio. Ambient environment variables were cleared except HOME, PATH, and EGGSEARCH_BIN. Egress class: public egress available.

| Probe | Result | Retained response |
|---|---|---|
| w19-kb-canonical | is_error=false; retrieval_deadline_exhausted; selected_cards=0; 9 deadline interruptions; truthful per-attempt warning | /Users/davidbowman/eggsearch-evidence/2026-12-08/m024/out/w19-kb-canonical.json |
| m23-kb-published-only-derived | is_error=false; status=no_published_cutoff; cutoff_disposition=no_published_cutoff; policy=published_only | /Users/davidbowman/eggsearch-evidence/2026-12-08/m024/out/m23-kb-published-only-derived.json |
| m21-kb-unknown | is_error=false; status=unknown; no cutoff_disposition or candidates | /Users/davidbowman/eggsearch-evidence/2026-12-08/m024/out/m21-kb-unknown.json |
| x09-kb-index | is_error=false; empty_state_reason=index_disabled; index_status=disabled; knowledge_brief_index_disabled warning present | /Users/davidbowman/eggsearch-evidence/2026-12-08/m024/out/x09-kb-index.json |

The copied R10 client is /Users/davidbowman/eggsearch-evidence/2026-12-08/m024/mcp_client.py; requests are in probes.json and run metadata is in manifest.json. Each retained response JSON carries the probe identifier, date, version, and egress class.

## Measured surface

| Value | Measured |
|---|---:|
| Full tools/list bytes | 34,050 |
| Full tools/list SHA-256 | b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab |
| Full advertisement fingerprint | 340dde5144f22b34 |
| All tool definitions bytes | 34,040 |
| Compact tools/list bytes | 21,734 |
| Compact advertisement fingerprint | f32e9623e23dd93d |

The full surface is 12 bytes below the 34,062-byte ceiling.

## Changed files and baseline diff counts

Final executor size: 1,521 lines / 58,437 bytes (src/meta/knowledge_delta/execute.rs).

Tracked M024-owned paths measured against 4ec0d48: 163 additions and 309 deletions.

| File | + / - |
|---|---:|
| architecture/evidence-workflow.md | 14 / 12 |
| docs/knowledge-delta-cutoffs.md | 3 / 2 |
| src/mcp/tools/knowledge_brief.rs | 1 / 1 |
| src/meta/knowledge_delta/execute.rs | 51 / 284 |
| src/meta/knowledge_delta/plan.rs | 2 / 0 |
| tests/fixtures/m010/published-only-responses.json | 2 / 2 |
| tests/knowledge_delta_brief.rs | 84 / 2 |
| tests/mcp_schema_slimming.rs | 4 / 4 |
| tests/mcp_tool_contract.rs | 2 / 2 |

## Integration handoff and gate result

- The integrating session applied `docs/tool-matrix.md:13` and `:178`: the row now lists `index_disabled` and the known cutoffless `no_published_cutoff` shape, and the measured-surface paragraph records 34,050 bytes at the 12-byte margin.
- The integrating session added `("IndexDisabled", "index_disabled")` to the empty-state mapping in `tests/static_guards.rs`; the guard passes.
- Other M023/M025/M026 work is present in the shared worktree. Do not attribute or overwrite those unowned changes during integration.

The canonical gate passed on the integrated tree carrying M023-M026.

GATE_EXIT: 0 (canonical gate on the closed tree carrying M023-M026; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored)

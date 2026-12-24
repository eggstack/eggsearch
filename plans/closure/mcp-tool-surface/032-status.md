# M032 — Knowledge Brief Cutoff Provenance and Model-Id Contract: Closure Record

Status: closed
Date: 2026-12-09
Implementation commit: `0733dd0427a5f6ef17d972030180b0f00a970e7a`
Plan: `plans/implementation/mcp-tool-surface/032-knowledge-brief-cutoff-provenance-and-model-id-contract.md`
Evidence: `~/eggsearch-evidence/2026-12-09/m032/` (six candidate probes and focused validation logs)
Baseline: `bf61699`
Candidate: `eggsearch 0.4.5`, source commit `0733dd0427a5f6ef17d972030180b0f00a970e7a`

The implementation corrects caller-override provenance, narrows the model-id description to the implemented normalization behavior, documents the two coverage fields, and pins the bundled catalog's reachable derived rung. No cutoff derivation, normalization behavior, catalog row, retrieval budget, absence-guard trigger, or advertised tool was changed.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| Caller override has its own basis and keeps unknown confidence and non-official provenance. | Met by `caller_override_basis_serializes_as_caller_override` in `src/core/knowledge_delta.rs`; Met by `caller_override_reports_caller_override_basis_and_unknown_confidence` in `tests/knowledge_delta_brief.rs`; retained probe `kb-override.json` reports `cutoff_basis: caller_override`, `confidence: unknown`, `provider_official: false`. |
| The model-id description is limited to supported trimming/casefolding, dot/hyphen separator folding, tilde/free/provider-prefix handling, and unresolved space/underscore spellings. | The `knowledge_brief.model_id` description names `.↔- separators`, `~`, `:free`, `prefix before /`, `Space/_ unresolved`, `near-miss candidates`, and `cutoff_override`. Met by `space_separated_model_id_hints_candidates_without_resolving` in `tests/knowledge_delta_brief.rs`; Met by `underscore_separated_model_id_hints_candidates_without_resolving` in `tests/knowledge_delta_brief.rs`; retained probes `kb-spaces.json` and `kb-underscores.json` both report `status: unknown` without candidates. M059 renamed these two tests from `space_separated_model_id_has_no_resolution_candidates` and `underscore_separated_model_id_has_no_resolution_candidates`: a space or underscore spelling still stays `unknown` and resolves nothing, and the candidate list now offers hint-only dash spellings instead of staying empty. |
| A deadline-exhausted brief with a resolved cutoff reports `no_temporal_claim: false` beside `not_evidence_of_absence: true`; both fields are defined. | Met by `aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence` in `tests/knowledge_delta_brief.rs`; `architecture/evidence-workflow.md` defines both fields; retained probe `kb-deadline-warning.json` has the required pair. |
| The shipped catalog reaches only rung 3 and the docs disclose that rungs 2, 4, 5, and 6 are unreachable from current rows. | Met by `bundled_catalog_reaches_only_the_release_date_derived_rung` in `tests/knowledge_delta_catalog.rs`; documented in `docs/knowledge-delta-cutoffs.md`. `kb-verified-day.json` retains `published`; `kb-nopub-release.json` retains `derived` with `release_date_upper_bound`. |
| Six live probes were retained separately with probe ID, date, version, commit, and egress class. | `kb-override.json`, `kb-spaces.json`, `kb-underscores.json`, `kb-verified-day.json`, `kb-nopub-release.json`, and `kb-deadline-warning.json`; all six returned `isError: false`. |
| Surface was measured and stayed within the existing ceilings. | On the merged tree the full advertised surface is 36,299 bytes, SHA-256 `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892`, fingerprint `b6efee129a80ac32`; all tool definitions are 36,289 bytes; compact tools/list is 21,734 bytes, fingerprint `f32e9623e23dd93d`; the four search schemas are 14,362 bytes. M032 moved the surface by +10 bytes over the 34,050-byte M031 baseline (its own branch measured 34,060 bytes, SHA-256 `766887d4908580fbe38daea9c78ebc371ff25767a151c514ff49c8c68ec3ec94`, fingerprint `130fd6ae8f05730d`); the larger merged movement is M033's and is recorded in `033-status.md`. The merged surface sits 12 bytes below the 36,311-byte ceiling and the definitions 12 bytes below the 36,301-byte budget. |

## Focused validation

```text
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all                         EXIT:0
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check              EXIT:0
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings  EXIT:0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief  61 passed; 0 failed; 0 ignored
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_catalog  37 passed; 0 failed; 0 ignored
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality  5 passed; 0 failed; 0 ignored
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta  29 passed; 0 failed; 0 ignored; 4,046 filtered
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming -- --nocapture  33 passed; 0 failed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract  31 passed; 0 failed
```

The two MCP suites pass on the merged tree. The parent-owned exact advertisement pins were re-measured and re-pinned against the merged candidate (36,299 bytes, SHA-256 `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892`, fingerprint `b6efee129a80ac32`), so the 34,050-byte expectations this worker measured against no longer apply.

## Gate result

`GATE_EXIT: 0` — the canonical `make check` passed on the merged tree that carries this change: 103 test-binary invocations, 7,030 passed, 0 failed, 32 ignored, plus 4 feature-off parity tests; `planning-consistency: ok`; `repo-hygiene: ok`; `advisories ok, bans ok, licenses ok, sources ok`. Log: `~/eggsearch-evidence/2026-12-09/gate-closing-m032-m034-m078-closed.log`.

## Residuals

- The registry row, the corrective addendum row, and the plan header for M032 read closed, and `docs/test-inventory.md` carries the re-measured counts.
- The advertised surface content changed as intended; the parent-owned contract pins now carry the merged bytes, digest, and fingerprint recorded above.
- Live retrieval attempts encountered blocked providers and aggregate deadline interruptions. These are retained observations only; the responses do not claim absence of developments.

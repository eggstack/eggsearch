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
| The model-id description is limited to supported trimming/casefolding, dot/hyphen separator folding, tilde/free/provider-prefix handling, and unresolved space/underscore spellings. | The `knowledge_brief.model_id` description names `.↔- separators`, `~`, `:free`, `prefix before /`, `Space/_ unresolved`, `near-miss candidates`, and `cutoff_override`. Met by `space_separated_model_id_has_no_resolution_candidates` in `tests/knowledge_delta_brief.rs`; Met by `underscore_separated_model_id_has_no_resolution_candidates` in `tests/knowledge_delta_brief.rs`; retained probes `kb-spaces.json` and `kb-underscores.json` both report `status: unknown` without candidates. |
| A deadline-exhausted brief with a resolved cutoff reports `no_temporal_claim: false` beside `not_evidence_of_absence: true`; both fields are defined. | Met by `aggregate_deadline_reports_interrupted_live_retrieval_without_claiming_absence` in `tests/knowledge_delta_brief.rs`; `architecture/evidence-workflow.md` defines both fields; retained probe `kb-deadline-warning.json` has the required pair. |
| The shipped catalog reaches only rung 3 and the docs disclose that rungs 2, 4, 5, and 6 are unreachable from current rows. | Met by `bundled_catalog_reaches_only_the_release_date_derived_rung` in `tests/knowledge_delta_catalog.rs`; documented in `docs/knowledge-delta-cutoffs.md`. `kb-verified-day.json` retains `published`; `kb-nopub-release.json` retains `derived` with `release_date_upper_bound`. |
| Six live probes were retained separately with probe ID, date, version, commit, and egress class. | `kb-override.json`, `kb-spaces.json`, `kb-underscores.json`, `kb-verified-day.json`, `kb-nopub-release.json`, and `kb-deadline-warning.json`; all six returned `isError: false`. |
| Surface was measured and stayed within the existing ceilings. | Full definitions: 34,050 bytes; compact definitions: 21,734 bytes; full advertised surface: 34,060 bytes, SHA-256 `766887d4908580fbe38daea9c78ebc371ff25767a151c514ff49c8c68ec3ec94`, fingerprint `130fd6ae8f05730d`. The full surface is 2 bytes below the 34,062-byte ceiling; definitions are 2 bytes below the 34,052-byte budget. The parent-owned exact pins still expect 34,050 bytes / SHA-256 `b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab` / fingerprint `340dde5144f22b34`. |

## Focused validation

```text
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all                         EXIT:0
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check              EXIT:0
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings  EXIT:0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief  61 passed; 0 failed; 0 ignored
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_catalog  37 passed; 0 failed; 0 ignored
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality  5 passed; 0 failed; 0 ignored
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta  29 passed; 0 failed; 0 ignored; 4,044 filtered
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming -- --nocapture  32 passed; 1 failed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract  29 passed; 1 failed
```

The two MCP suite failures are the parent-owned exact advertisement pins: `mcp_schema_slimming` expects 34,050 bytes and observes 34,060; `mcp_tool_contract` expects fingerprint `340dde5144f22b34` and observes `130fd6ae8f05730d`. Their ceiling/budget assertions pass. The owning integrating session must update/reconcile those pins; this worker did not edit either test.

## Gate result

`GATE_EXIT: pending` — the canonical `make check` was not run in this worker scope. No gate pass is claimed. The integrating session owns the canonical gate and central registry/roadmap/inventory synchronization.

## Residuals

- `plans/registry.md`, `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, and `docs/test-inventory.md` were not modified because they are centrally owned by the integrating session.
- The advertised surface content changed as intended; its exact pinned bytes, digest, and fingerprint remain for the parent-owned contract tests to reconcile.
- Live retrieval attempts encountered blocked providers and aggregate deadline interruptions. These are retained observations only; the responses do not claim absence of developments.

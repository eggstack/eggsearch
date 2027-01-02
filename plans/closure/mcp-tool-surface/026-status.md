# M026 — Agent Guidance and Handoff Trust-Marker Truth: Closure Record

Status: closed
Date: 2026-12-08
Baseline: `4ec0d48` (`release/v0.4.5`) 
Plan: `plans/implementation/mcp-tool-surface/026-agent-guidance-and-handoff-trust-marker-truth.md`
Evidence: `/Users/davidbowman/eggsearch-evidence/2026-12-08/m026/` and isolated build target `/Users/davidbowman/eggsearch-evidence/2026-12-08/builds/m026/target/`.
Reviewed 2026-12-08: ~/eggsearch-evidence/2026-12-08/review/findings.md; gate re-run ~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 7,004 passed, 0 failed, 32 ignored).

M026 implements the trust-envelope fallback, handoff regression, corrected canonical integration guidance, and baseline-sensitive static guard. The implementation and focused behavior suites pass. The measured `tools/list` drift was M024's registered `model_id` description edit, re-pinned there; the out-of-scope workflow guide is corrected beside this record. The canonical gate passed on the closed tree carrying M023-M026 (`GATE_EXIT:0`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`).

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | `EvidenceFetchInput` now uses nested `response.trust` and `response.trust_markers` only when their top-level values are absent; top-level values win. `EvidenceBundleFetchedItem` serialization and ID inputs are unchanged. | `src/core/evidence_bundle.rs:506-517`, `:941-979`; unit log `evidence-bundle-unit.log` |
| WP2 | The existing verbatim fetch handoff case includes framed response text plus nested trust and markers, and asserts the bundle fields match. | `tests/evidence_bundle_handoff.rs:591-643`; `evidence-bundle-handoff.log` |
| WP3 | The canonical MCP skill now names `knowledge_brief` as the exception, lists all four modes, records the full/compact profile defaults, and says `provider_status` accepts the field. The existing identity-preserving sentence remains. | `skills/eggsearch-mcp/SKILL.md:20`; `docs/tool-matrix.md:174` |
| WP4 | One guard was appended at EOF. It rejects both stale claims and requires the corrected exception, values, defaults, provider, and bundle identity text. | `tests/static_guards.rs:3010-3028`; baseline and fixed logs below |
| WP5 | Focused suites, formatting, clippy, default build, live fetch-to-bundle re-probe, and the integrated canonical gate passed on the closed tree. | Logs and probe JSON under the evidence root; reproduced review gate log `~/eggsearch-evidence/2026-12-08/review/gate-review.log` (GATE_EXIT: 0; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored). |

## Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| A verbatim fetch envelope fills both trust fields from `response` and preserves framed-text markers. | Unit test `src/core/evidence_bundle.rs:941`; handoff test `tests/evidence_bundle_handoff.rs:591`; live payload `bundle-reprobe.json`. | Met; inner and bundled marker objects are equal, `text_framed` and `text_sanitized` are true. |
| Caller-provided top-level values take precedence. | `src/core/evidence_bundle.rs:941-979` tests top-level `trust` and a marker object that differs from the nested object. | Met. |
| Guidance names the exception, all modes, both profile-aware defaults, `provider_status`, and bundle identity. | `skills/eggsearch-mcp/SKILL.md:20`; `tests/static_guards.rs:3010-3028`. | Met for the canonical skill. |
| The new guard fails on baseline and passes after the skill correction. | `guard-baseline-failure.log`; `guard-fixed-pass.log`. | Met: baseline 0 passed / 1 failed; fixed 1 passed / 0 failed. |
| M026 adds no advertised byte. | Pin at `tests/mcp_schema_slimming.rs:652-655`; full suite log `mcp-schema-slimming.log`. | Met for this milestone. The integrated tree measures 34,050 bytes because M024's registered `model_id` description edit moves the definition total by one; M024 re-pinned that surface. |
| Canonical integrated gate. | Integration-owned `make check`. | Met: `GATE_EXIT:0` on the integrated tree (105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored). |

## Focused verification

| Command | Result | Log |
|---|---:|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib evidence_bundle` | 52 passed, 0 failed | `evidence-bundle-unit.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_bundle_handoff` | 21 passed, 0 failed | `evidence-bundle-handoff.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract` | 14 passed, 0 failed | `evidence-contract.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards` | 73 passed, 0 failed | `static-guards.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming` | 33 passed, 0 failed on the earlier shared-tree snapshot | `mcp-schema-slimming.log` |
| Targeted fresh full-schema fingerprint assertion with `-- --nocapture` | 0 passed, 1 failed on the earlier shared-tree assertion: 34,050 bytes, SHA-256 `b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab`; superseded by M024’s accepted re-pin below. | `mcp-schema-surface-recheck-current.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-features --all-targets` | Exit 0; one `too_many_arguments` warning in non-owned `src/meta/knowledge_delta/execute.rs:926` | `clippy.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo build --locked` | Exit 0 | `cargo-build.log` |
| `RUSTUP_TOOLCHAIN=1.89.0 rustfmt --check --edition 2021 src/core/evidence_bundle.rs tests/evidence_bundle_handoff.rs tests/static_guards.rs` | Exit 0 | `rustfmt-check.log` |

The integrated tree's passing full tools/list re-pin is 34,050 bytes, SHA-256 `b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab`, fingerprint `340dde5144f22b34`; M024's registered model_id description edit accounts for the one-byte shift and re-pinned surface. Compact tools/list is 21,734 bytes and all tool definitions are 34,040 bytes.

## Guard before and after

| State | Observed result | Log |
|---|---|---|
| Baseline skill sentence | Expected failure: 0 passed, 1 failed at the stale `provider_status` exclusion assertion; cargo test exit 101. | `/Users/davidbowman/eggsearch-evidence/2026-12-08/m026/guard-baseline-failure.log` |
| Corrected skill sentence | 1 passed, 0 failed; cargo test exit 0. | `/Users/davidbowman/eggsearch-evidence/2026-12-08/m026/guard-fixed-pass.log` |

## Live bundle re-probe

The copied MCP client is `/Users/davidbowman/eggsearch-evidence/2026-12-08/m026/mcp_client.py` and pins `BIN` to the isolated M026 executable. Driver: `m026_reprobe.py`. Saved raw fetch, verbatim `results[0]`, bundle call, and comparison: `/Users/davidbowman/eggsearch-evidence/2026-12-08/m026/bundle-reprobe.json`; console log: `probe-reprobe.log`.

- One live `fetch` call returned `results[0]`, which was passed verbatim to `build_evidence_bundle`.
- `fetched_items[0].trust_markers` equals inner `response.trust_markers`: `text_framed: true`, `text_sanitized: true`, `text_truncated: false`, `control_chars_removed: 0`, `injection_hits: 0`.
- The fetched text begins `<<<EXTERNAL_UNTRUSTED field=text ...>>>`; the framing and sanitization flags no longer contradict the text.
- `bundle_id` is `bundle_1fb07c99f41aeb92` both with envelope marker fill and in the same-result comparison without envelope trust fields.

## Deviations and remaining risks

- The integrator corrected `docs/agent-workflows.md:12` and extended the static guard; the plan's premise that the guide already stated the correct rule was false.
- On branch `release/v0.4.5`, M024's registered `model_id` description edit moved full tools/list to 34,050 bytes / SHA-256 `b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab`, fingerprint `340dde5144f22b34`; M024 re-pinned this integrated value and the pin passes.
- Clippy's sole warning is in non-owned `src/meta/knowledge_delta/execute.rs`; it was left untouched.
- `.opencode/skills/eggsearch-mcp` and `.agents/skills/eggsearch-mcp` are symlink directories resolving to `../../skills/eggsearch-mcp`; only the canonical `skills/eggsearch-mcp/SKILL.md` was edited.

## Gate

GATE_EXIT: 0 (canonical gate on the closed tree carrying M023-M026; log `~/eggsearch-evidence/2026-12-08/integrated/gate-5.log`; 105 test-binary invocations, 7,004 passed, 0 failed, 32 ignored)

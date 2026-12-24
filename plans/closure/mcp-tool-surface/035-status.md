# M035 — Post-Closure Audit Residuals: Alias Error Parity, Cutoff-Basis Vocabulary, Contract Coverage, and Record Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `2633354f580f2f0fad7f149d123afe48501a7db7` on `release/v0.4.5` (`eggsearch 0.4.5`).
Plan: plans/implementation/mcp-tool-surface/035-post-closure-audit-residuals-alias-error-parity-cutoff-basis-and-record-truth.md
Implementation: `bf704d4` (M035, with M036).
Evidence: live probe pair at ~/eggsearch-evidence/2026-12-09/m035/; gate log at ~/eggsearch-evidence/2026-12-09/gate-closing-m035.log.

The M035 implementation gives the unadvertised `repo_fetch` alias the same 404 locator and discovery sentence the canonical `fetch` repo item already produced, from one shared helper; names every `cutoff_basis` value the code emits in the tool matrix and pins that sentence against the `CutoffBasis` enum; replaces the envelope contract test hand-written allowlist with mocked-forge and compact `repo_map` fixtures that emit the properties the test had allow-listed; and corrects the three record statements and the unreleased surface figure that the M032-M034 and M078 closures left stale. No closed milestone is reopened, no tool, alias, argument, provider, or warning code is added, and the advertised surface does not move.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Alias 404 parity | One shared helper decorates a 404 with the forge, the `owner/repo@ref:path` locator, and the `repo_map` discovery step. The batch repo-item path and the alias remote error arm both call it, and a message that already carries the locator is returned unchanged, so the batch route cannot decorate twice. The alias keeps its request and response shapes, its line-span selection, and its `workspace://` path. | src/mcp/tools/common.rs; src/mcp/tools/repo_fetch.rs; src/mcp/tools/batch_fetch_item.rs; tests/repo_workflow.rs |
| WP2 — Cutoff-basis vocabulary | The tool matrix names `published`, `derived`, and `caller_override`, and a guard fails when a serialized `CutoffBasis` value is absent from that sentence. | docs/tool-matrix.md:13; tests/static_guards.rs |
| WP3 — Contract coverage | The allowlist no longer names a property the tool does not advertise, every remaining entry names its emitting condition, and the mocked-forge and compact `repo_map` fixtures emit `entries`, `important_files`, `commit_sha`, `tree_sha`, and `projection_entries_truncated`. | tests/mcp_tool_contract.rs |
| WP4 — Record and release-note truth | The M034 and M078 closure records no longer state the gate, the re-trial, or the planning check as pending or unrun, and the unreleased changelog carries one current-tense surface figure. | plans/closure/mcp-tool-surface/034-status.md; plans/closure/agentic-retrieval-integrity/078-status.md; CHANGELOG.md |
| WP5 — Verification | Focused suites, the live alias-versus-`fetch` 404 probe pair, the advertised-surface measurement, and the canonical gate. | Focused validation and Gate result below |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | The tool matrix names every `cutoff_basis` value the code emits, and a test fails when a serialized value is absent from that sentence. | Met by `tool_matrix_names_every_cutoff_basis_value` in tests/static_guards.rs: the guard serializes each `CutoffBasis` variant and requires its value inside the sentence that documents `cutoff_basis`. |
| 2 | The alias and the canonical `fetch` repo item produce the same locator and `repo_map` sentence from one shared function, and the alias keeps its request and response shape, its line-span behavior, and its `workspace://` path. | Met by `repo_fetch_alias_and_fetch_repo_item_share_one_missing_locator_sentence` in tests/repo_workflow.rs, which mocks one 404 for both routes and asserts one identical sentence. The live pair retained beside this record reports the same sentence from the shipped binary. |
| 3 | The contract test has no allowlist entry for a non-advertised property, every advertised property of the seven tools the test covered is emitted by a fixture or carries an entry naming its emitting condition, and the `repo_map` fixtures emit the five properties the old allowlist carried. | Met by `advertised_properties_are_emitted_or_explicitly_conditional` in tests/mcp_tool_contract.rs, whose mocked-forge and compact fixtures exercise those properties and whose assertions reject an entry that names a non-advertised property or one a fixture already emits. At closure the test inspected `repo_search`, `research_search`, `security_search`, `build_evidence_bundle`, `repo_map`, `provider_status`, and `knowledge_brief`; the `fetch` and `web_search` coverage is added by M036. |
| 4 | The two closed records and the unreleased note state what the retained evidence shows. | Met by the corrected statements in `plans/closure/mcp-tool-surface/034-status.md`, `plans/closure/agentic-retrieval-integrity/078-status.md`, and `CHANGELOG.md`; the planning checker reports `planning-consistency: ok`. |
| 5 | The unreleased block carries one current-tense surface figure, 36,299 bytes. | Met by the historicized measurement in `CHANGELOG.md`; the pinned surface assertion in the slimming suite still passes unchanged. |
| 6 | The canonical gate exits 0 and the closure, registry, and addendum rows read `closed`. | Met by the gate log at ~/eggsearch-evidence/2026-12-09/gate-closing-m035.log with `GATE_EXIT: 0`. |

## Live probe pair

Both probes ran against the built binary over `mcp stdio` on `tokio-rs/axum` path `src/lib.rs`, a path the forge does not serve, and each retained file names the probe, the date, the version, the base commit, and the egress class:

- `~/eggsearch-evidence/2026-12-09/m035/repo-fetch-404.json` — the `repo_fetch` alias.
- `~/eggsearch-evidence/2026-12-09/m035/fetch-repo-404.json` — the canonical `fetch` repo item.
- The calls file and the raw harness output are retained beside them as `calls-m035.json` and `out-m035.json`.

Both files carry the same message, and each carries it once:

`http_status: HTTP error: 404; repo locator github:tokio-rs/axum@default-ref:src/lib.rs was not found; use repo_map to inspect the repository and discover valid paths before retrying`

The alias reports it as the `message` of an `upstream_failed` result and the canonical route reports it as the item `error` of a failed `fetch` envelope. The retained `tools/list` from the same run advertises exactly nine names.

## Focused validation

```
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo clippy --locked --all-targets --all-features -- -D warnings -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract --test mcp_tools --test repo_workflow --test mcp_schema_slimming -> exit 0
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta -> exit 0
python3 packaging/check-planning-consistency.py -> planning-consistency: ok
```

## Measured surface

M035 changed no advertised property name, description, or schema, so the surface is the one the M033 and M034 records measured: full tools/list 36,299 bytes, SHA-256 a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892, fingerprint b6efee129a80ac32; compact tools/list 21,734 bytes, fingerprint f32e9623e23dd93d. The slimming suite passed unchanged, and the retained live `tools/list` advertises exactly nine names.

## Test inventory

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| mcp_tool_contract | 31 passed | 31 passed | 0 |
| mcp_tools | 58 passed | 58 passed | 0 |
| repo_workflow | 114 passed | 115 passed | +1 alias-versus-fetch 404 parity regression |
| mcp_schema_slimming | 33 passed | 33 passed | 0 |
| static_guards | 74 passed | 75 passed | +1 cutoff-basis value-set guard |
| lib knowledge_delta | 29 passed | 29 passed | 0 |

The repository-wide counts move with those two additions: `--all-features` 7,061 to 7,063 listed tests with 32 ignored, and `--features mock` 7,007 to 7,009 listed tests with 6 ignored, both re-measured on this tree.

## Gate result

`GATE_EXIT: 0` — the canonical `make check` passed on the tree that carries this change: 105 test-result lines, of which the first two are the 4 feature-off parity tests and the remaining 103 are the all-features runs with 7,032 passed, 0 failed, and 32 ignored; `planning-consistency: ok`; `repo-hygiene: ok`; `dependency-policy-check: ok`; `catalog-verify` current. Log: `~/eggsearch-evidence/2026-12-09/gate-closing-m035.log`.

## Residuals

- The corrective change set is commit `bf704d4` on base `2633354`, which carries M035 and M036 together; the closure record, the probe files, and the gate log name that base so the verified tree is identifiable.
- The decoration applies to the remote error arm. The local `workspace://` path and the local-backend redirect keep their own outcomes, and a non-404 upstream failure keeps its original message.
- The contract test still carries a hand-written allowlist for properties no minimal fixture produces. Each entry now names its emitting condition, and the new assertions reject an entry that names a property the tool does not advertise or that a fixture already emits, so the list cannot drift back into covering what the fixtures prove.
- M032, M033, M034, and M078 keep their closure verdicts; this record corrects statements in two of them and does not reopen them.

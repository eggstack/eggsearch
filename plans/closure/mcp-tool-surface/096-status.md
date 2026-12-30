# M096 Semantic Enum and Token Validation Field-Scoped Repair Metadata — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/096-semantic-enum-validation-repair-metadata.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M096

Implementation: M096 implementation commit `df6854ba33d4ed99aa6228d08919f1defc585576` on `release/v0.4.5` above `f10d0c7` (registration `f10d0c7`, planning baseline `dd660e0`, `eggsearch 0.4.5`). The closing tree is `fa95fac`.

Decision authority: ADR-0022 (the MCP tool surface and its response contract) is untouched. Strict enum, freshness, severity, include-token, and workflow failures now carry field-scoped repair metadata; existing error codes, message text, parsing behavior, valid request paths, and the advertised surface stay unchanged.

## Defect

`parse_strict_enum_arg`, `parse_strict_freshness`, `parse_symbol_kind_arg`, the legacy `severity_min` parser, the `desired_source_types` parser, and the canonical workflow/include parsers returned `ToolError::Validation` strings with no structured repair. `error_payload`/`validation_repair` inferred field and accepted values only for a small set of message patterns, so strict-enum failures produced `{code: "invalid_semantic_value", message, repair: {field: null, accepted: []}}` and omitted top-level `field`/`accepted` for documented accepted vocabularies. The retained 2026-12-24 probes `research_search_bad_depth`, `research_bad_domain`, `research_bad_include`, `security_search_bad_include`, and `security_bad_severity` reproduced the empty repair metadata.

## Change

1. `src/mcp/tools/common.rs` and `src/mcp/tools/canonical.rs`: strict parsers now produce `RepairHint` values with closed vocabularies derived from shared constants (`WORKFLOW_KIND_VALUES`, `RESEARCH_WORKFLOW_VALUES`, `SYMBOL_KIND_VALUES`, `FRESHNESS_VALUES`); `error_payload`/`validation_repair` populate top-level `field`, `accepted`, and matching `repair` metadata; conflict rejections return `conflicting_arguments` with a named field. The legacy message-inference fallback remains for unrecognized producers and is audited by `legacy_validation_messages_carry_field_scoped_repair`.
2. `src/mcp/tools/fetch.rs`, `src/mcp/tools/research_search.rs`, `src/mcp/tools/security_search.rs`, and `src/mcp/tools/tests.rs`: legacy enum, severity, include, and fetch-item producers were converted to field-scoped repairs; existing tests were aligned.
3. Tests: `tests/mcp_2026_protocol.rs` adds `research_search_semantic_rejections_carry_field_scoped_repair`, `security_search_semantic_rejections_carry_field_scoped_repair`, `repo_search_semantic_rejections_carry_field_scoped_repair`, and `fetch_envelopes_and_wrapped_batch_rejections_carry_repair`; `tests/security_workflow.rs` has the matching repair updates.
4. Documentation: `architecture/mcp.md` states the validation contract for strict enum/token/freshness repairs, `docs/tool-matrix.md` carries the repair-contract sentence, and `architecture/test-inventory.md` and `CHANGELOG.md` were updated in the implementation commit.

## Live post-fix probes

Evidence root `~/eggsearch-evidence/2026-12-24/m096/` with `manifest.json` (33 probes: 27 invalid and 6 valid controls) and full response files carrying `probe_id`, `date: 2026-12-24`, `version: 0.4.5`, and `egress_class: direct`. Manifest checks: `all_invalid_probes_have_field_and_repair: true`, `all_valid_controls_succeeded: true`, `failures: []`.

- Research probes: `m096_research_bad_depth` (`field: depth`, accepted `quick`/`standard`/`deep`), `m096_research_bad_domain` (`research_domain`), `m096_research_bad_freshness` (`freshness`), `m096_research_bad_include` (`include`, four values), `m096_research_bad_sources` (`desired_source_types`, thirteen values), and `m096_research_bad_workflow` (`workflow`) all populate top-level `field`/`accepted` and matching `repair`.
- Security probes: `m096_security_bad_include` (`include`, four values), `m096_security_bad_severity` (`severity_min`, `critical`/`high`/`medium`/`low`), `m096_security_bad_freshness`, and `m096_security_bad_workflow` populate the same metadata.
- Repo probes: `m096_repo_bad_ecosystem` (`ecosystem`, ten values), `m096_repo_bad_freshness`, `m096_repo_bad_sources`, `m096_repo_bad_workflow`, `m096_repo_bad_host`, and `m096_repo_fetch_bad_symbol_kind` populate the same metadata; `m096_batch_bad_symbol_kind` and `m096_batch_bad_host` populate wrapped batch repairs.
- Fetch and web-search probes: `m096_fetch_bad_extract_mode` names `items[0].extract_mode` with accepted `text`/`markdown`/`metadata_only`; `m096_fetch_empty` names `items` with the three tagged item shapes; `m096_web_search_bad_freshness` names `freshness` with five values.
- Conflict probes: `m096_repo_goal_workflow_conflict`, `m096_repo_sources_conflict`, `m096_research_goal_workflow_conflict`, `m096_research_include_conflict`, `m096_security_goal_workflow_conflict`, and `m096_security_include_conflict` return `conflicting_arguments` with the named field (`workflow`, `include_docs`, `include_counterpoints`, or `include_kev`) and matching `repair.field`.
- Six valid controls (`m096_fetch_valid`, `m096_repo_fetch_valid`, `m096_repo_search_valid`, `m096_research_valid`, `m096_security_valid`, and `m096_web_search_valid_freshness`) succeeded with unchanged response shapes.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_2026_protocol` | 18 passed, 0 failed (`~/eggsearch-evidence/2026-12-24/m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test repo_workflow` | 123 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test security_workflow` | 38 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed (`m098/gate-impl-fix.log`) |
| `cargo fmt --check` | Passed (`m098/gate-impl-fix.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` (run inside `make check`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 107 test result lines: 7,374 passed, 0 failed, 32 ignored (`m098/gate-impl-fix.log`) |

Test-list measurements on 2026-12-30: `--all-features` 7,402 tests / 32 ignored; `--features mock` 7,348 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/closing/list-*.log`). `architecture/test-inventory.md` records these totals.

## Migration, security, and documentation

- Migration: none; no argument, response schema, storage, or provider change. The advertised surface bytes stay unchanged.
- Security: repair metadata is presentation only; validation still rejects the same inputs before dispatch and no new input or outbound path is introduced.
- Documentation: `architecture/mcp.md`, `docs/tool-matrix.md`, `architecture/test-inventory.md`, and `CHANGELOG.md` were updated in the implementation commit.

## Known limitations

- The plan's WP4 named a `web_fetch` bad-freshness probe, but `web_fetch` has no freshness field; coverage used `m096_web_search_bad_freshness` plus the repo, research, and security freshness probes and six valid controls.
- `parse_code_host_arg` deliberately keeps the `provider_unavailable` code for an unknown forge host while adding structured `field: "host"` and the accepted host aliases; only vocabulary-repair failures use `invalid_semantic_value`.

## Record reconciliation

M096 is corrective to closed M013, M017, M034, and M081 without reopening them; their repair-field work remains in force and is extended to the remaining semantic validation producers. M021 and M095-M098 close together, and the addendum closes once every registered milestone is closed.

## Recommendation

Close M096. Every audited semantic rejection now returns field-scoped `field`/`accepted`/`repair` metadata, conflicts name their field, existing messages and codes are unchanged, the 33-probe live manifest reports no failures with six valid controls, and the focused and canonical gates passed.

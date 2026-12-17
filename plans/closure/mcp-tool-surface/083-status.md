# M083 Advisory Routing, Repo Budget Propagation, Brief Truncation Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/083-agent-trial-r4-advisory-routing-repo-budget-and-brief-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M083

Implementation: M083 commit on `release/v0.4.5` above `820d171` (planning baseline `ffb37e2`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The three behaviour fixes bring delivered behaviour back to the documented contracts; the `security_search` description correction re-pins the measured advertised surface at equal byte length, without changing any schema shape, field, tool, alias, provider, warning code, or config key.

## Defect

The 2026-12-17 agent trial r4 (`~/eggsearch-evidence/2026-12-17/agent-trial-r4/`) exercised all nine canonical tools, three compatibility aliases, and the `knowledge_brief` model matrix and found three runtime defects and two truth gaps:

- A1: `security_search_query_only` resolved `CVE-2021-44228` but queried only `duckduckgo`, `brave`, and `yahoo` with `vulnerabilities: []`. `src/mcp/tools/security_search.rs` expanded the default advisory providers only on explicit fields and never parsed query text, although `SecurityIdentifiers::parse` extracts CVE, GHSA, OSV, and RustSec identifiers.
- A2: `batch_fetch_multi` `max_chars_per_item: 400` returned 9,679 repository text characters (9,770 `chars_returned`, `truncated: false`) because `src/mcp/tools/batch_fetch_item.rs` computed `effective_max` but did not write it into the `RepoFetchArgs` target; validation and execution disagreed.
- A3: `fetch_detail_brief` returned `output_truncated: true` with `omitted_count: 0`, `truncated: false`, and 1,544 response characters because `clip_warning_text` in `src/mcp/projection.rs` normalized `untrusted_external_content: ...` to its stable code prefix and unconditionally marked clipping.
- A4: the advertised `security_search` description denied the working `package`+`ecosystem` no-query path, and `docs/tool-matrix.md` omitted advertised `repo_map` and `security_search` inputs and the query-text advisory-routing rule.
- Pre-fix regressions failed for the recorded reasons: `tests/security_workflow.rs:1505` (`m083/pre-fix-security.log`), `tests/batch_fetch_retrieval.rs:1012` (`m083/pre-fix-batch.log`), and `tests/mcp_projection.rs:337` (`m083/pre-fix-projection.log`); each cargo run exited 101.

## Change

1. `src/mcp/tools/security_search.rs` (452 lines / 16,927 bytes): computes `SecurityIdentifiers::parse` before routing and adds enabled native advisory providers when `providers` is empty and either an explicit field, a resolved CVE/GHSA/OSV/RustSec identifier, or a visible parsed package is present. Explicit caller `providers` stays authoritative and a plain query still adds no advisory provider.
2. `src/mcp/tools/batch_fetch_item.rs` (396 lines / 17,627 bytes): clones the target into `repo_target`, sets `repo_target.max_chars = Some(effective_max.max(1))`, and passes it to `RepoFetchArgs.target`, matching the validation pass for workspace and remote paths and every detail level.
3. `src/mcp/projection.rs` (1,502 lines / 54,014 bytes): `clip_warning_text` returns `(String, bool)` where the bool is true only when the stable code prefix itself is truncated; `clip_brief_strings` ORs that bool into `changed`, so `code: message` normalization stays `output_truncated: false` while code truncation, content clipping, and omission still set it. Output bytes are otherwise unchanged.
4. Description correction in `src/mcp/tool_contract.rs` and `src/mcp/server.rs: "Find vulnerability and advisory evidence. Requires a non-empty `query`, one of `cve_id`, `ghsa_id`, `osv_id`, or `rustsec_id`, or a `package` with `ecosystem`; use `web_search` for background." Re-pinned the unchanged-length surface: 37,502 serialized array bytes (SHA-256 `6d4d27aeffebef43a329e7f40da9706cb7ba03ab1c69622147c56036cfaa44ab`; full fingerprint `19862bf217948801`), 37,492 summed definitions, 22,111 compact bytes (fingerprint `1e3afd9a8970f6e2`), 15,044 four-search sum; all ceilings unchanged (`m083/surface-measure.log`). Updated `tests/support/advertised_surface.rs`, `tests/static_guards.rs`, the ceiling rationale messages in `tests/mcp_schema_slimming.rs`, `architecture/mcp.md`, and `docs/tool-matrix.md`.
5. Regressions added: `query_text_identifiers_route_to_advisory_provider` (`tests/security_workflow.rs`, suite 32), `batch_repo_item_respects_request_max_chars_per_item` (`tests/batch_fetch_retrieval.rs`, suite 42), and `brief_warning_code_normalization_is_not_output_truncation` (`tests/mcp_projection.rs`, suite 52).
6. `docs/tool-matrix.md`: `repo_map` lists `commit_sha`, `include_files`, `include_directories`, `include_ci`, `include_security`, `timeout_ms`, `response_detail` and the hidden/rejected `providers`; `security_search` lists `osv_id`, `rustsec_id`, `max_results`, `max_per_group`, `freshness`, `dependency_files`, `response_detail`, states query-text identifier routing and the package+ecosystem path, and records the M083 surface values and brief warning-normalization clarification. `architecture/mcp.md` records the same brief clarification and surface paragraph.

## Mutation evidence

Three mutations reverted each production fix in turn and ran its regression; all failed with exit 101 and were restored byte-identically:

- Advisory routing removed: `query_text_identifiers_route_to_advisory_provider` failed (0 passed; 1 failed; 31 filtered; `MUT_SEC_EXIT:101`, `m083/mutation-security.log`); restored `src/mcp/tools/security_search.rs` SHA-256 `32c3e4ac55026fceaf3af8bae79088e80c2d1673f4af12a99a69e5eeb16f68fd`.
- Repo target budget write removed: `batch_repo_item_respects_request_max_chars_per_item` failed (0 passed; 1 failed; 41 filtered; `MUT_BATCH_EXIT:101`, `m083/mutation-batch.log`); restored `src/mcp/tools/batch_fetch_item.rs` SHA-256 `f7f595e6b41e0dc71324775ebb68279d280fa1936aba22c49e76dabed593305e`.
- Warning-code truncation truth reverted: `brief_warning_code_normalization_is_not_output_truncation` failed (0 passed; 1 failed; 51 filtered; `MUT_PROJ_EXIT:101`, `m083/mutation-projection.log`); restored `src/mcp/projection.rs` SHA-256 `2edf526f53c123cb463a30b7301ca4a1f5a416b5a9e2f82026d78066b4940c6d`.

Original and restored hashes match in `m083/mutation-original-sha.txt` and `m083/mutation-restored-sha.txt`.

## Live post-fix probes

The same 121-probe base trial and 13-probe operator trial were run against r4 (`ffb37e2`) and r5 (fixed binary) under `~/eggsearch-evidence/2026-12-17/agent-trial-r4/` and `agent-trial-r5/`, egress class `direct`, binary version `0.4.5`. Both runs retain 124 base files and 16 operator files, `trial.log` and `operator-trial.log` end `TRIAL_COMPLETE`, and every probe JSON carries `probe_id`, `date`, `version`, and `egress_class`. Summary documents: `agent-trial-r4/TRIAL.md` and `agent-trial-r5/TRIAL.md`.

- Coverage: all nine advertised tools (`build_evidence_bundle`, `fetch`, `knowledge_brief`, `provider_status`, `repo_map`, `repo_search`, `research_search`, `security_search`, `web_search`) and all three compatibility aliases (`web_fetch`, `batch_fetch`, `repo_fetch`) were exercised. Both runs returned the same 24 expected validation `is_error: true` responses and 0 unexpected errors (0 `is_error` differences).
- Model-name resolution: 49 `knowledge_brief` matrix probes plus 6 validation probes matched r4 in every `model_resolution` field with 0 anomalies: published (`gpt-5.5` `2025-12-01`, month-precision `claude-sonnet-5-5` `2026-06`, secondary `claude-sonnet-5` `2026-01-31`, snapshot `claude-haiku-4-5-20251001` `2025-02-28`), derived (`DeepSeek-V3.1-Terminus` `2025-09-29`, `MiniMax-M2` `2025-10-27`), alias/prefix/slash/free/tilde/whitespace/case-fold/dotted spellings, conflicts (`unresolved_conflict`), published-only (`no_published_cutoff`), ambiguity/collision/near-miss/unknown, and caller overrides.
- A1 fixed live: `security_search_query_only` reports `providers_queried: ["duckduckgo","brave","yahoo","osv"]`, carries the OSV advisory (`GHSA-JFH8-C2JP-5V3Q`, CVSS 10.0, `osv_ids: ["CVE-2021-44228"]`), and has no `native_advisory_search_unavailable` warning.
- A2 fixed live: `batch_fetch_multi` returns a 400-character repository `text` (`chars_returned: 491`, `truncated: true`, warning `remote_repo_fetch_truncated_by_max_chars`); batch `total_chars_returned` fell from 10,081 to 802 while the web item stayed at 311.
- A3 fixed live: `fetch_detail_brief` reports `output_truncated: false`, `omitted_count: 0`, item `truncated: false`, 1,545 response characters, and preserved `warnings: ["untrusted_external_content"]`.
- A4 fixed live: the r5 `_tools_list.json` (61,361 bytes, SHA-256 `721c57b99fa6a57bf66195fad39b28de0a935a1fb7d5fe5c5bc682a2148f7312`, vs r4 `eca686137a1ffc46974e565d2d16195af740f0e2b8cecebc94f8427899a50a4f`) carries the corrected `security_search` description.
- Operator trial: `agent-trial/yahoo-60s.toml`; 13/13 probes succeeded with models resolving identically to r4 (operator record `2025-06-15`, `gpt-5.5` `2025-12-01`, derived `2025-09-29`, published-only and unknown/override behavior). `kb_operator_default_budget` has 3 warnings instead of 2 because live `yahoo` timed out in r5; its delta count (1) and coverage are unchanged, which is live provider variability rather than a defect.
- No new live defect was found.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test security_workflow` | 32 passed, 0 failed (`focused-security_workflow.log`) |
| `cargo test --locked --all-features --test batch_fetch_retrieval` | 42 passed, 0 failed (`focused-batch_fetch_retrieval.log`) |
| `cargo test --locked --all-features --test mcp_projection` | 52 passed, 0 failed (`focused-mcp_projection.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`focused-mcp_tool_contract.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 37 passed, 0 failed (`focused-mcp_schema_slimming.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`focused-static_guards.log`) |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 0 failed, 1 ignored (`focused-tool_surface_live.log`) |
| `cargo test --locked --all-features --test mcp_tools` | 82 passed, 0 failed (`focused-mcp_tools.log`) |
| `cargo test --locked --all-features --test docs_tool_names` | 5 passed, 0 failed (`focused-docs_tool_names.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,263 passed, 0 failed, 32 ignored (`m083/gate-impl.log`; closing re-run in `m083/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,291 tests and `-- --list --ignored` counted 32 (`m083/list-all-features.log`, `m083/list-all-features-ignored.log`); `--features mock` counted 7,237 tests and 6 ignored (`m083/list-mock.log`, `m083/list-mock-ignored.log`). `batch_fetch_retrieval` counts 42 tests with PDF/browser and 37 without PDF/browser (documents on); `m083/list-batch-nopdfbrowser-documents.log` and `m083/list-batch-nodefault.log` retain the feature-off measurements. `docs/test-inventory.md` records the measured totals and suite counts.

## Migration, security, and documentation

- Migration: query-only identifier requests now include the enabled native advisory provider by default, matching the already documented contract; explicit `providers` callers are unaffected. Repository batch items now respect the documented per-item budget and may carry `truncated: true` with the existing truncation warning. Brief `output_truncated` becomes false for in-budget warning-prefix normalization while response text bytes are unchanged. The advertised surface moves only by the equal-length `security_search` description correction and is re-pinned. No config migration, new fixture, schema property, warning code, or provider change is needed.
- Security: no new input, output, network path, trust marker, or file write; the advisory-provider expansion uses the existing configuration and the projection change only reports existing clipping state.
- Documentation: `architecture/mcp.md` and `docs/tool-matrix.md` record the corrected description surface values, the brief warning-normalization rule, and the complete advertised inputs; `docs/test-inventory.md` records the measured suite counts and totals.

## Known limitations

- Query-text advisory routing adds only enabled native advisory providers; when none is enabled the existing unavailable warning and empty vulnerability list remain. An explicit caller `providers` list stays authoritative and a plain query adds no advisory provider.
- Brief warning normalization reduces `code: message` strings to the stable code only when the code fits the limit; a code that itself exceeds the limit is cut and still sets `output_truncated: true`. Response content bytes are otherwise unchanged.
- The r5 live operator `kb_operator_default_budget` warning count varies with provider timeout; the deterministic tests pin the warning behavior and the delta/coverage agreement.
- No new fixture, schema property, warning code, or config key was added.

## Record reconciliation

M083 corrects no earlier closure record. M079, M080, M081, and M082 remain `closed` and unmodified. M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M083. All three runtime defects and both truth items are proven by pre-fix regressions, post-fix focused suites, byte-identical mutations, the canonical gate exit 0, and the fresh r4/r5 base and operator trials; the advertised surface is re-pinned at unchanged byte counts with SHA-256 `6d4d27aeffebef43a329e7f40da9706cb7ba03ab1c69622147c56036cfaa44ab`.

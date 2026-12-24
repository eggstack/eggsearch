# M082 Structured Warning Projection Entity Identity — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/082-structured-warning-projection-entity-identity.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M082

Implementation: M082 commit on `release/v0.4.5` above `3f8d1c9` (planning baseline `3f8d1c9`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Warning strings, codes, severities, recommended actions, ordering, and every wire field stay unchanged; only the internal projection identity is extended.

## Defect

M079's `collapse_warnings` keeps structured warnings separate when the sorted `provider_ids`, `result_ids`, or `source_ids` differ (`src/core/warning.rs:1206-1227`). The shared MCP projection runs a second dedupe on every projected response at `src/mcp/projection.rs:194`, and `WarningIdentity` in `src/mcp/projection/warning_views.rs` carried only code, sorted provider ids, and message. Two structured warnings differing only in `result_ids` or `source_ids` therefore merged again at the projection boundary and gained a count.

- Pre-fix regression (`m082/pre-fix-projection.log`): `structured_warning_views_keep_distinct_result_and_source_ids` failed at `tests/mcp_projection.rs:2559`; Compact returned one entry with `count: 12` instead of four entries.

## Change

1. `src/mcp/projection/warning_views.rs`: `WarningIdentity` is extended from `(String, Vec<String>, String)` to `(String, Vec<String>, Vec<String>, Vec<String>, String)`; `entity_ids` reads the plural or singular id field, filters empty strings, sorts, and deduplicates; string warnings keep empty entity vectors and the provider extraction is unchanged. The file is 147 lines / 5,634 bytes against the 1,600-line / 80 KB ceiling.
2. `tests/mcp_projection.rs`: added `structured_warning_views_keep_distinct_result_and_source_ids` covering Compact, Standard, and Brief projection plus Diagnostic passthrough for warnings differing only in `result_ids`, differing only in `source_ids`, exact duplicates, and provider-distinct entries. The suite is 51 tests.
3. `architecture/mcp.md:453`: the structured-warning sentence now states code, message, and sorted provider/result/source ids and one entry per provider or entity.
4. `docs/test-inventory.md`: `mcp_projection` is 51 tests; the measured totals are 7,288 all-features / 32 ignored and 7,234 `--features mock` / 6 ignored on 2026-12-17.

## Mutation evidence

Mutation WP4 removed the `result_ids` extraction from `entity_ids` while leaving the key otherwise intact. `cargo test --locked --all-features --test mcp_projection structured_warning_views_keep_distinct_result_and_source_ids` failed (`0 passed; 1 failed; 50 filtered out`, exit 101) at `tests/mcp_projection.rs:2559` with Compact returning three entries and `count: 9` on the merged result id (`m082/mutation.log`). Restoring the extraction and removing the `source_ids` extraction made the same test fail with three entries and source `count: 3`; the source was restored byte-identically to SHA-256 `b4991ab46f6e362c51cd76a0f51fb4911417aa18d449cd0a876b270c1161a6b0` (`m082/mutation-restored-sha.txt`; the current file hash matches).

## Live post-fix probes

The 2026-12-17 80-probe trial was run twice against `release/v0.4.5` (`3f8d1c9` and the M082 projection fix), egress class `direct`.

- `agent-trial-r2/` (before fix, `3f8d1c9`): all 80 probes completed; 12 validation probes returned their expected `is_error: true` responses; all nine canonical tools and all three compatibility aliases responded. It confirmed M079 across 41 `knowledge_brief` probes (0 anomalies), M080 (`no_cutoff_resolved`, `unknown`, `caller_declared_unknown`), and M081 (field and accepted-shape repairs). It found no other live defect; the M082 projection defect was found by code review and is proven by the pre-fix regression, not by a live tool response.
- `agent-trial-r3/` (after fix): the same 80 probes completed with 0 deterministic differences from r2 in `is_error`, `model_resolution.status`, `model_id`, `cutoff_date`, `cutoff_disposition`, `candidates`, error `field`/`accepted`, and repair fields; M079's 41 brief probes and M080/M081 probes stayed correct; the nine canonical tools and three aliases responded with their documented shapes; no new live defect was found. The 12 validation probes and the model-name matrix covered exact, monthly, secondary, snapshot, slash/free/tilde, whitespace, case-fold, dotted, alias, derived, published-only, conflict, ambiguity, collision, near-miss, space/underscore hint, empty, omitted, and caller-override spellings.
- `operator-probes/` in both runs exercised the operator record through `agent-trial/yahoo-60s.toml`: `open-weights-operator-model` resolved to `2025-06-15` from the operator record, `gpt-5.5` resolved through published data to `2025-12-01`, and `DeepSeek-V3.1-Terminus` resolved through the derived rung to `2025-09-29`. Without the config, the operator model correctly reports unknown.
- `web_search_zero_cards` returned three live cards in both runs for the nonexistent-term query; that is live query variability, not a defect; deterministic tests pin the zero-card state.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_projection` | 51 passed, 0 failed (`focused-projection.log`) |
| `cargo test --locked --all-features --lib core::warning` | 64 passed, 0 failed (`focused-tests.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 78 passed, 0 failed (`focused-tests.log`) |
| `cargo test --locked --all-features --test mcp_tools` | 82 passed, 0 failed (`focused-tests.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract full_preset_advertisement_is_byte_identical_to_the_pinned_surface` | 1 passed, 0 failed, 33 filtered (`focused-tests.log`) |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 0 failed, 1 ignored (`focused-tests.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`focused-tests.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,260 passed, 0 failed, 32 ignored (`m082/gate-impl.log`; closing re-run in `m082/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,288 tests and `-- --list --ignored` counted 32; `--features mock` counted 7,234 tests and 6 ignored (`m082/list-all-features.log`, `m082/list-all-features-ignored.log`, `m082/list-mock.log`, `m082/list-mock-ignored.log`). `docs/test-inventory.md` records those totals and the `mcp_projection` 51 count.

## Migration, security, and documentation

- Migration: response bodies can now retain two structured warnings that previously merged when they differed only in `result_ids` or `source_ids`; this is the M079 identity contract. No request, response field, schema, warning code, tool, alias, provider, config key, or fixture changes.
- Security: no new input, output, network path, trust marker, or file write; the projection identity is internal and deterministic.
- Documentation: `architecture/mcp.md:453` states the entity-aware dedupe; `docs/test-inventory.md` records the measured totals and the updated suite sentence.

## Known limitations

- The projection identity covers code, message, and sorted provider/result/source ids, matching M079's `collapse_warnings`; severity, recommended action, and producer metadata remain first-occurrence values rather than identity dimensions.
- The r3 live trial confirms the 80-probe matrix and the unchanged advertised surface; the result- and source-id merge itself is pinned by the deterministic regression and the two mutation checks, not by a live producer that emits entity-distinct structured warnings.
- No new fixture, schema property, warning code, or config key was added.

## Record reconciliation

M082 corrects no earlier closure record. M079 remains `closed` and unmodified; M008, M052, and M056 remain `closed`. The projection dedupe now preserves the entity identity M079's `collapse_warnings` already implemented.

## Recommendation

Close M082. The projection identity defect is proven by the pre-fix regression and both mutations, the entity-distinct warnings survive Compact, Standard, and Brief projection while Diagnostic stays byte-identical, the focused suites and canonical gate exit 0, and the advertised surface is unchanged at 61,361 bytes with SHA-256 `eca686137a1ffc46974e565d2d16195af740f0e2b8cecebc94f8427899a50a4f`.

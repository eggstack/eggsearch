# M072 Package Version Fields Require the Ecosystem/Package Pair in Validation and Repair Metadata — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/072-repository-search-package-field-preconditions-and-record-reconciliation.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M072

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M072.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The package-field contract is tightened to match the descriptions M066 already published: `version`, `version_requirement`, and `package_namespace` each require both `ecosystem` and `package`, reject unpaired input with `invalid_semantic_value`, and return field-scoped repair metadata. No tool, alias, argument, provider, config key, warning code, description byte, or advertised schema changes; valid paired requests and `compare_version` behavior are preserved.

## Defect

The registering loopback probes (`m072/before/`, summarized in `m072/probe-summary.json`) showed the advertised preconditions were not enforced for two of the three fields:

| Before probe | Before result |
|---|---|
| `repo_version_alone_query`, `repo_version_alone_owner_repo` | succeeded (`is_error: false`), silently ignoring `version` |
| `repo_version_requirement_alone_query`, `repo_version_requirement_alone_owner_repo` | succeeded (`is_error: false`), silently ignoring `version_requirement` |
| `repo_package_namespace_alone_query`, `repo_package_namespace_alone_owner_repo` | rejected with `invalid_semantic_value`, field `ecosystem`, accepted pair, message `package_namespace requires both 'ecosystem' and 'package' to be set` |
| `repo_version_ecosystem_only_*`, `repo_version_package_only_*` and the same combinations for `version_requirement`/`package_namespace` | rejected with the existing pair error, field `package` or `ecosystem`, accepted pair |

1. `src/core/repo_search.rs` enforced the ecosystem/package pair and `package_namespace` with ecosystem only, so `version` and `version_requirement` alone passed validation and were inert.
2. `src/mcp/tools/repo_search.rs` had no explicit field-scoped repair mapping for the package-field precondition outcome and fell through to a generic `ToolError::Validation` repair.
3. `tests/corpus/scenarios/ranking_migration.json` carried an inert `"version": "0.7"` field beside `"compare_version": "0.6"`.
4. The M066 closure record omitted the delivered `src/mcp/tools/security_search.rs` vocabulary-reuse change and stated the advertised pairing contract as already enforced.

## Change

1. `src/core/repo_search.rs` adds shared `PackageFieldPrecondition` outcomes (`MissingPartner { field }`, `RequiresPair { field }`), `RepoSearchValidationError`, `package_field_precondition`, and `validate_outcome`. The precondition checks the ecosystem/package pair first, then `version`, `version_requirement`, and `package_namespace`, preserves paired coordinate validation, and exposes the repair field and message from one place. `RepoSearchRequest::validate` still returns strings for existing callers.
2. `src/mcp/tools/repo_search.rs` maps `RepoSearchValidationError::PackageField` explicitly to `ToolErrorCode::InvalidSemanticValue`, `RepairHint::new(Some(field), &["ecosystem", "package"], None)`, and the precondition message; it no longer routes these failures through the fallback `ToolError::Validation` branch. Selector absence remains reported first with field `query` and accepted `["non-empty query","owner+repo","repo:owner/name"]`.
3. `tests/repo_workflow.rs` adds table-driven cases over `version`, `version_requirement`, and `package_namespace` crossed with selector absence, child-alone, ecosystem-only, package-only, all paired combinations, `compare_version`, and the selector-absence-first control; it asserts code, field, accepted pair, message, and success for paired controls. `tests/mcp_schema_slimming.rs` adds the description-derived guard that extracts every advertised property stating it requires `ecosystem` and `package`, asserts the set is exactly those three fields, and rejects each unpaired.
4. `tests/corpus/scenarios/ranking_migration.json` drops the inert `version` key while keeping `compare_version: "0.6"`; the changelog and migration corpus tests still pass.
5. Documentation and records: `docs/tool-matrix.md` and `architecture/mcp.md` were audited against the enforced contract; `plans/closure/mcp-tool-surface/066-status.md` gains the omitted `src/mcp/tools/security_search.rs` change item and `## Record reconciliation (M072)`, and stays `closed`; `docs/test-inventory.md` and `architecture/testing.md` update measured counts and coverage.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | For each of `version`, `version_requirement`, and `package_namespace`, a request with a non-empty query or owner/repo locator and neither `ecosystem` nor `package` fails with `invalid_semantic_value`, `repair.field: "ecosystem"`, `repair.accepted: ["ecosystem", "package"]`, and a message naming the supplied child field and both required partners; the handler does not return an empty repair | `m072/probe-summary.json` records `repo_version_alone_query`/`owner_repo` and `repo_version_requirement_alone_query`/`owner_repo` changing from `OK` before to `invalid_semantic_value`, field `ecosystem`, accepted `["ecosystem","package"]`, messages `version requires both 'ecosystem' and 'package' to be set` and `version_requirement requires both 'ecosystem' and 'package' to be set`; `package_namespace` alone was already rejected with field `ecosystem` and the same pair message and remains so. Raw probe files are in `m072/before/` and `m072/after/`. Met by `repo_search_package_enrichment_fields_enforce_the_ecosystem_package_pair` in `tests/repo_workflow.rs` and `advertised_package_pair_preconditions_reject_unpaired_fields_with_field_scoped_repairs` in `tests/mcp_schema_slimming.rs`. |
| 2 | A request with the child field and only `ecosystem` fails with `repair.field: "package"` and accepted `["ecosystem", "package"]`; a request with the child field and only `package` fails with `repair.field: "ecosystem"` and accepted `["ecosystem", "package"]`; both keep `invalid_semantic_value` | `m072/probe-summary.json` records all six ecosystem-only cases (three child fields times query and owner/repo) as `invalid_semantic_value`, field `package`, accepted `["ecosystem","package"]`, and all six package-only cases as `invalid_semantic_value`, field `ecosystem`, accepted `["ecosystem","package"]`, with message `repo_search requires ecosystem and package together; package fields are enrichment, not selectors`, before and after. Met by `repo_search_package_enrichment_fields_enforce_the_ecosystem_package_pair` in `tests/repo_workflow.rs` and `advertised_package_pair_preconditions_reject_unpaired_fields_with_field_scoped_repairs` in `tests/mcp_schema_slimming.rs`. |
| 3 | A request carrying both `ecosystem` and `package` with any combination of `version`, `version_requirement`, and `package_namespace` still succeeds, and query-only, owner+repo, symbol, and `compare_version`-only controls keep their existing behavior; selector absence still reports the selector repair first | `m072/probe-summary.json` records `repo_paired_all_query`, `repo_paired_all_owner_repo`, `repo_paired_compare_version_query`, `repo_paired_compare_version_owner_repo`, `repo_compare_version_query`, and `repo_compare_version_owner_repo` as `OK` before and after; `repo_selector_absence_version` remains `invalid_semantic_value`, field `query`, accepted `["non-empty query","owner+repo","repo:owner/name"]` before and after. The full `repo_workflow` suite (123 passed) keeps the existing symbol and selector controls passing. Met by `repo_search_package_enrichment_fields_enforce_the_ecosystem_package_pair`, `repo_search_paired_package_with_query_keeps_working`, and `repo_search_package_only_names_the_selector_requirement` in `tests/repo_workflow.rs`. |
| 4 | The description-derived guard derives exactly `version`, `version_requirement`, and `package_namespace` from the advertised `requires ecosystem and package` wording and fails if any of them is accepted unpaired; the M066 description pins still pass | `m072/probe-summary.json` records the description guard's derived fields as exactly `["package_namespace","version","version_requirement"]`, the `repo_search` full description as 285 bytes, and the unchanged `ecosystem`/`package` descriptions; `m072/description-guard.log` records 1 passed and `m072/mcp-schema-slimming.log` records 37 passed. `m072/mutation.log` records the guard failing under both production mutations. Met by `advertised_package_pair_preconditions_reject_unpaired_fields_with_field_scoped_repairs` and `repo_search_descriptions_state_package_enrichment_pairing_and_derived_vocabulary` in `tests/mcp_schema_slimming.rs`. |
| 5 | `ranking_migration.json` no longer carries the inert `version` key, `corpus_ranking_migration_prioritizes_changelog` still passes, and no other request or fixture relies on an unpaired package enrichment field except intentional rejection tests | `m072/corpus-ranking-migration.diff` removes only `"version": "0.7"` while keeping `"compare_version": "0.6"`; `m072/corpus-ranking-migration-final.log` records 1 passed and `m072/corpus-changelog-suggested.log` records 1 passed; the workspace audit found no other unpaired package-enrichment field outside the intentional rejection tests. Met by `corpus_ranking_migration_prioritizes_changelog` and `corpus_repo_search_changelog_suggested_for_migration` in `tests/corpus_runner.rs`. |
| 6 | The M066 closure record includes the `src/mcp/tools/security_search.rs` change, states the M072 enforcement follow-up, and remains `closed`; package-field docs match the enforced contract | `plans/closure/mcp-tool-surface/066-status.md` now lists change item 7 for `src/mcp/tools/security_search.rs` vocabulary reuse, carries `## Record reconciliation (M072)`, explains that M066 advertised the precondition while M072 supplies enforcement, and remains `Status: closed`. `docs/tool-matrix.md:10` states the `ecosystem`/`package` pair and that `version`, `version_requirement`, and `package_namespace` require the pair and reject unpaired with field-scoped repair; `architecture/mcp.md:136,162` states the same enforced contract. |
| 7 | The advertised surface is byte-identical, focused suites pass, and `make check` exits 0 | `m072/before/_tools_list.json` and `m072/after/_tools_list.json` are identical 61,361 bytes (SHA-256 `72d2289f1de4bbf143e0306005bdffeeb14a7728cb61e616ad4c4a924e50d835`), and the `repo_search` full description remains 285 bytes; `tests/support/advertised_surface.rs` constants remain 37,502 serialized bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed, 22,111 compact, and 15,062 search-schema ceiling. Focused logs: `m072/repo-workflow.log` 123 passed, `m072/mcp-schema-slimming.log` 37 passed, `m072/description-guard.log` 1 passed, `m072/corpus-ranking-migration-final.log` 1 passed, and `m072/corpus-changelog-suggested.log` 1 passed. Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. The canonical gate log is `~/eggsearch-evidence/2026-12-15/gate-m070-m073.log` and ends `GATE_EXIT: 0`; the log records 104 test result lines summing 7,215 passed, 0 failed, and 32 ignored (the `--all-features` lane contributes 7,211 passed and 32 ignored, matching the 7,243-test inventory total, and the feature-off parity lane adds 4 passed). |

## After-probe

After probes (`m072/after/`, summarized in `m072/probe-summary.json` and `m072/probe-summary.log`) used a local-workspace configuration (`m072/local-config.toml`) with `include_local: true` and 28 labeled requests per side:

| Case group | Before | After |
|---|---|---|
| `version` alone (query and owner/repo) | `OK` | `invalid_semantic_value`, field `ecosystem`, accepted `["ecosystem","package"]`, message `version requires both 'ecosystem' and 'package' to be set` |
| `version_requirement` alone (query and owner/repo) | `OK` | `invalid_semantic_value`, field `ecosystem`, accepted pair, message `version_requirement requires both 'ecosystem' and 'package' to be set` |
| `package_namespace` alone (query and owner/repo) | `invalid_semantic_value`, field `ecosystem`, accepted pair, message `package_namespace requires both 'ecosystem' and 'package' to be set` | unchanged |
| `ecosystem` only with any child field (query and owner/repo) | field `package`, accepted pair, pair message | unchanged |
| `package` only with any child field (query and owner/repo) | field `ecosystem`, accepted pair, pair message | unchanged |
| Paired all fields, paired with `compare_version`, and `compare_version` controls | `OK` | `OK` |
| Selector absence with `version` | `invalid_semantic_value`, field `query`, accepted `["non-empty query","owner+repo","repo:owner/name"]` | unchanged |

## Measured advertised surface

No description bytes changed. `m072/probe-summary.json` records the derived fields exactly `package_namespace`, `version`, and `version_requirement`, the full `repo_search` description at 285 bytes, and the unchanged package/ecosystem descriptions. `m072/before/_tools_list.json` and `m072/after/_tools_list.json` are identical 61,361 bytes (SHA-256 `72d2289f1de4bbf143e0306005bdffeeb14a7728cb61e616ad4c4a924e50d835`); shared surface constants remain 37,502 serialized full bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), 37,492 summed, 22,111 compact, and 15,062 search-schema ceiling (measured 15,044), with fingerprints `27712a21c74d9329` and `46ab53bf0b084b9a`.

## Mutation evidence

1. Core precondition mutation in `src/core/repo_search.rs` removed the `version` branch. Baseline and restored SHA-256 `b3bc16822f4a92ea070fd22f6685573cfc259bb34c0ccc589053bfa5c990aa70`; mutated SHA-256 `a2a56c611ffcd44492f84d3145dfba75b7ec1752bece870200da895db43a99d3`. `repo_search_package_enrichment_fields_enforce_the_ecosystem_package_pair` failed with the unpaired package field accepted (`TEST_EXIT=101`, 0 passed, 1 failed, 122 filtered), and `advertised_package_pair_preconditions_reject_unpaired_fields_with_field_scoped_repairs` failed on `version` (`TEST_EXIT=101`, 0 passed, 1 failed, 36 filtered). Restore was byte-identical (`core_byte_identical_restore: yes`).
2. Handler repair mutation in `src/mcp/tools/repo_search.rs` mapped `PackageField` to `ToolError::Validation(precondition.validate_message())` (the fallback shape). Baseline and restored SHA-256 `0eea43ad9475d63cfb4987fa3e3ee5edc45881ad38e48ee9b686093a1ed902eb`; mutated SHA-256 `7e46203fc01b709b732eeba2055b37106f2efc45e4846d37dd5b2181cd96e777`. Both focused tests failed (`TEST_EXIT=101` each; repository test reported `query/version/ecosystem`, guard reported `package_namespace`); restore was byte-identical (`handler_byte_identical_restore: yes`). Raw output: `~/eggsearch-evidence/2026-12-15/m072/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test repo_workflow` | 123 passed, 0 failed (`m072/repo-workflow.log`) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 37 passed, 0 failed (`m072/mcp-schema-slimming.log`) |
| Focused description-derived guard | 1 passed, 0 failed, 36 filtered (`m072/description-guard.log`) |
| `cargo test --locked --all-features --test corpus_runner corpus_ranking_migration_prioritizes_changelog` | 1 passed, 0 failed, 65 filtered (`m072/corpus-ranking-migration-final.log`) |
| `cargo test --locked --all-features --test corpus_runner corpus_repo_search_changelog_suggested_for_migration` | 1 passed, 0 failed, 65 filtered (`m072/corpus-changelog-suggested.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); retained at `~/eggsearch-evidence/2026-12-15/gate-m070-m073.log` (104 test result lines: 7,215 passed, 0 failed, 32 ignored) |

## Migration, security, and documentation

- Migration: `version`, `version_requirement`, and `package_namespace` without both `ecosystem` and `package` now fail with `invalid_semantic_value` and field-scoped repair instead of being silently ignored (the `package_namespace` case already failed before M072). Valid paired requests, `compare_version`, selectors, and responses are unchanged. `tests/corpus/scenarios/ranking_migration.json` drops the inert `version` key while retaining its `compare_version` and changelog expectation. No wire shape, tool, argument, description byte, or advertised schema changes.
- Security: no change to untrusted input handling, network bounds, sanitization, file writes, trust markers, or provider routing. The shared validator returns static field names and the code-owned ecosystem vocabulary only; no secret or user data enters repair metadata.
- Documentation: `docs/tool-matrix.md` and `architecture/mcp.md` match the enforced precondition; `docs/test-inventory.md` and `architecture/testing.md` update measured counts and coverage; `plans/closure/mcp-tool-surface/066-status.md` records the delivered `src/mcp/tools/security_search.rs` change and M072 reconciliation.

## Known limitations

- Validation tightening is an intentional behavior change for requests that previously carried an unpaired `version` or `version_requirement` and were silently ignored; callers now receive `invalid_semantic_value` with a field-scoped repair. The `package_namespace`-alone rejection already existed and now shares the same helper path.
- The M072 loopback probe uses the local workspace backend so validation is exercised without network variability; live remote behavior for valid paired requests is not re-measured here.
- `m072/mcp-tool-contract.log` recorded 33 passed when M072 ran before M073 added its local-only contract test; the current suite count of 34 is recorded in the M073 closure and log. M072's surface proof rests on the identical `_tools_list.json` hashes, the shared constants, and the guard tests.
- The description-derived guard keys on the advertised `requires ecosystem and package` wording; if future copy changes that phrase for one of these fields, the guard extraction must be updated with the description change.

## Record reconciliation

M072 closes the package-field enforcement and repair gap M066 advertised but did not enforce. `plans/closure/mcp-tool-surface/066-status.md` now includes the omitted change item 7 for `src/mcp/tools/security_search.rs`, marks the package-field preconditions as enforced by M072 under `## Record reconciliation (M072)`, and remains `closed` with its measured figures unchanged.

## Recommendation

Close M072. All three advertised package-enrichment fields enforce the ecosystem/package pair in one shared outcome, unpaired requests return `invalid_semantic_value` with field-scoped repairs, paired and `compare_version` controls and selector absence order are preserved, the corpus drops its inert `version` key, the description-derived guard fails under mutation, descriptions and surface bytes stay identical, and the M066 record is reconciled.

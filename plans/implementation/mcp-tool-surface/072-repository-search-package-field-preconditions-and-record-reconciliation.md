# M072 — Package Version Fields Require the Ecosystem/Package Pair in Validation and Repair Metadata

Status: closed
Date: 2026-12-15
Owner: `repo_search` package-field validation and repair metadata
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M069 changes
Predecessor (closed, not reopened): M066 (`plans/closure/mcp-tool-surface/066-status.md`), request-surface descriptions and repair metadata truth. This plan preserves M066 package-enrichment, selector, and pairing descriptions, the code-owned ecosystem vocabulary, the field-scoped `repo_map`/`web_search` repairs, and the measured advertised surface while enforcing the package-field preconditions those descriptions advertise.
Registered by: the 2026-12-15 post-closure review of M062-M069 on the working tree at `ec59899`; findings and current code evidence are recorded below.

Why ready and not proposed: the advertised descriptions and the validation predicate can be compared directly, and the package coordinate builder already defines the only meaningful paired state. Enforcing the advertised precondition closes a silent-ignore gap without a product policy choice or a surface change.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M072.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: the advertised request contract and the validator agree, and an accepted request never silently discards a supplied field.
- `plans/001-terminology-and-domain-model.md` §§1, 3: package fields are enrichment, not an independent selector, and a rejection names the field that repairs it.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. M066 described `version`, `version_requirement`, and `package_namespace` as requiring `ecosystem` and `package`, but `RepoSearchRequest::validate` enforces only the ecosystem/package pair and `package_namespace` with ecosystem, so a request carrying `version` or `version_requirement` without the pair passes and is silently ignored; the handler also lacks a field-scoped repair for those preconditions and falls through to a `ToolError::Validation` with an empty repair.

## Current implementation evidence at `ec59899` plus M062-M069

### A1 — the advertised precondition is stronger than validation

- `src/core/repo_search.rs:301-309` describes `version` and `version_requirement` as `requires ecosystem and package.` and `package_namespace` as `requires ecosystem and package.` The same wording is rendered in `src/mcp/tools/repo_search.rs:108-116` and pinned by `tests/mcp_schema_slimming.rs:427-458 repo_search_descriptions_state_package_enrichment_pairing_and_derived_vocabulary`.
- `RepoSearchRequest::validate` at `src/core/repo_search.rs:363-411` checks selector and limits, then only `ecosystem.is_some() != package.is_some()` at `:398-400` and `package_namespace.is_some() && ecosystem.is_none()` at `:401-405`. `version` and `version_requirement` alone pass validation because neither condition mentions them.
- `package_coordinate()` at `src/core/repo_search.rs:516-527` returns `None` unless both `ecosystem` and `package` are present, so an unpaired `version`, `version_requirement`, or `package_namespace` has no effect on selection or output; the request succeeds while silently ignoring a supplied enrichment field.
- `src/mcp/tools/repo_search.rs:266-337` computes `missing_package_pair` only from `ecosystem`, `package`, and `package_namespace` at `:266-274`, and its selector-absence check returns first at `:275-305`. On a non-empty selector, `:306-330` maps only the exact pair error `both 'ecosystem' and 'package' must be provided together` and messages starting `package_namespace requires`; any other validation message returns `ToolError::Validation(message)`. `validation_repair` in `src/mcp/tools/common.rs:532-580` has no matching branch and returns an empty `RepairHint`.
- `tests/corpus/scenarios/ranking_migration.json` sends `query`, `owner`, `repo`, `compare_version: "0.6"`, and `version: "0.7"` without `ecosystem` or `package`. It passes only because `version` is inert; `compare_version` independently drives the changelog subquery in `src/meta/repo_planner.rs:151-153` and `:421-445`, and `tests/corpus_runner.rs:1061 corpus_ranking_migration_prioritizes_changelog` pins the scenario. No existing test asserts rejection of unpaired `version`, `version_requirement`, or `package_namespace` with a field-scoped repair.

### A2 — M066 record and scope residuals

- M066 closure `plans/closure/mcp-tool-surface/066-status.md` says in its decision authority that the validation messages and advertised descriptions change to match the existing validation, while M066 actually advertised the stronger package-field precondition and left the `version`/`version_requirement`/`package_namespace` enforcement gap; the record should state that M072 closes it.
- The M066 closure Change list omits the delivered `src/mcp/tools/security_search.rs` change, where the local package-ecosystem list was removed and the tool now uses `PackageEcosystem::accepted_vocabulary()` at `:23` and `accepted_values()` at `:208` and `:426`. The behavior is correct and part of M066; the closure record should list it.

## Objective

1. Enforce in `RepoSearchRequest::validate` or one shared package-field precondition helper that `version`, `version_requirement`, and `package_namespace` each require both `ecosystem` and `package` to be present. A request with any of these fields and no pair is rejected instead of silently ignored.
2. Preserve the selector-absence rejection order: a request with no non-empty query and no repository locator still reports the selector repair first. Once a selector is present, any unpaired `version`, `version_requirement`, or `package_namespace` fails with code `invalid_semantic_value`.
3. Reject package-precondition failures with non-empty field-scoped repair metadata rather than an empty `ToolError::Validation` repair or the broad `query` field: when the child field is present and neither `ecosystem` nor `package` is present, report `repair.field: "ecosystem"`, `repair.accepted: ["ecosystem", "package"]`, and a message naming the supplied child field and both required partners; when exactly one partner is present, keep the existing pair rejection with `repair.field` naming the missing partner (`ecosystem` or `package`) and the same accepted pair.
4. Preserve all valid paired requests and `compare_version` behavior. `compare_version` is not a package enrichment field requiring a pair; it remains usable with `query`, owner/repo, or paired package fields as today. Keep paired `ecosystem`+`package` with optional `version`, `version_requirement`, and `package_namespace` working unchanged.
5. Remove the inert `version` field from `tests/corpus/scenarios/ranking_migration.json` while preserving `compare_version`, the changelog subquery, and the corpus expectation; audit other requests and fixtures for unpaired package enrichment fields.
6. Keep the advertised descriptions and advertised surface byte-identical (the descriptions are already truthful after M066), and add a guard deriving the three fields whose descriptions say they require `ecosystem` and `package` and proving each is rejected with field-scoped repair when sent unpaired.
7. Under the M008, M022, and M047 precedent, correct the M066 closure statements and missing change entry; the record stays `closed`.

## Non-goals

- Do not add, remove, or rename tools, aliases, arguments, presets, providers, config keys, or `WarningCode` values.
- Do not change `repo_search` selection, matching, ranking, grouping, or output for valid requests.
- Do not change the ecosystem/package pairing contract, the `package_namespace` requirement wording, or the error code `invalid_semantic_value`; do not introduce a new error code.
- Do not make `version`, `version_requirement`, or `package_namespace` package selectors or turn them into active matching filters.
- Do not change `compare_version`, changelog, migration-guide, or security-context behavior.
- Do not edit advertised descriptions or re-pin the surface; the compact ceiling has only 3 bytes of headroom and the wording is already truthful.

## Invariants that cannot regress

- A valid request with a non-empty query or owner/repo locator plus paired `ecosystem` and `package` still succeeds, with or without `version`, `version_requirement`, or `package_namespace`; selection and output are unchanged.
- The `ecosystem`-without-`package` and `package`-without-`ecosystem` rejections keep `invalid_semantic_value`, the missing-partner field, and the accepted pair.
- Selector absence with no query or locator still reports the selector repair first, including the existing missing-package-pair wording where it applies.
- Every validation rejection for an advertised package-field precondition reaches the caller as `invalid_semantic_value` with a non-empty field-scoped repair accepted list; no such rejection has an empty repair or points to `query`/`owner`/`repo` as the repair field.
- `compare_version` alone and in the ranking-migration corpus scenario still drives the changelog subquery; the scenario expectation is unchanged.
- The full and compact advertised surfaces stay byte-identical and all description pins pass.
- `version`, `version_requirement`, and `package_namespace` never succeed while being silently ignored without a paired coordinate.

## Expected production changes

- `src/core/repo_search.rs`: make the package-enrichment precondition explicit for `version`, `version_requirement`, and `package_namespace`. Use one shared validation helper that identifies the supplied child field and the missing partner so `validate` and the handler cannot drift; retain the existing pair mismatch check and `package_coordinate()` validation for paired requests.
- `src/mcp/tools/repo_search.rs`: map the new package-field validation outcome explicitly to `ToolErrorCode::InvalidSemanticValue` with the field-scoped `RepairHint::new(Some(field), &["ecosystem", "package"], None)` and a message naming the child field and required partners; keep selector absence first; do not route these outcomes through the fallback `ToolError::Validation` branch. Keep existing pair and namespace handling consistent with the shared helper.
- `tests/repo_workflow.rs`: add table-driven rejection and control cases over `version`, `version_requirement`, and `package_namespace` crossed with alone, ecosystem only, package only, and the valid pair, with both a non-empty query and an owner/repo locator; assert code, field, accepted list, message, and success for paired controls; add `compare_version`-alone and selector-absence controls.
- `tests/mcp_schema_slimming.rs` and/or `tests/repo_workflow.rs`: add the description-derived guard for properties stating they require `ecosystem` and `package`, asserting the derived set is exactly those three fields and each is rejected unpaired with the expected repair; keep the M066 description pin passing without changing bytes.
- `tests/corpus/scenarios/ranking_migration.json`: remove the inert `version` key while keeping `compare_version: "0.6"`; audit other corpus scenarios, integration requests, and test fixtures for unpaired package enrichment fields, fixing accidental inert fields and retaining only intentional rejection tests.
- Record reconciliation: correct `plans/closure/mcp-tool-surface/066-status.md` to state that M066 advertised the version/version_requirement/package_namespace pairing preconditions while M072 supplies their enforcement, and add the omitted `src/mcp/tools/security_search.rs` vocabulary reuse to the Change list; keep status `closed`.
- Docs: audit `docs/tool-matrix.md:10` and `architecture/mcp.md` package-field wording against the now-enforced contract; update `docs/test-inventory.md` and `architecture/testing.md` only when suite counts or coverage text move.

## Migration and compatibility

Validation tightens to match the advertised contract. A request carrying `version`, `version_requirement`, or `package_namespace` without both `ecosystem` and `package` was previously accepted and the field silently ignored; it is now rejected with `invalid_semantic_value` and a field-scoped repair. Requests with paired `ecosystem` and `package` are unchanged, as are `compare_version` requests and all selectors. The corpus scenario drops one inert `version` key and keeps its expectation. No wire shape, argument, default, alias, or advertised-surface change. No new warning code.

## Ordered work packages

1. **WP1 — Regress.** Add failing table tests for unpaired `version`, `version_requirement`, and `package_namespace` with a non-empty selector, asserting `invalid_semantic_value` and the field-scoped repair; confirm current code accepts or returns an empty repair before editing.
2. **WP2 — Shared precondition.** Add the shared package-field precondition helper and use it in `RepoSearchRequest::validate`; preserve the ecosystem/package pair rule and paired coordinate validation.
3. **WP3 — Handler repair.** Map the helper outcome explicitly in `run_repo_search` to `invalid_semantic_value` with the correct repair field and accepted pair; preserve selector absence first.
4. **WP4 — Controls and guard.** Add paired controls, selector-absence and `compare_version` controls, and the description-derived guard asserting all advertised `requires ecosystem and package` properties reject unpaired input.
5. **WP5 — Corpus and audit.** Remove inert `version` from `ranking_migration.json`; verify `corpus_ranking_migration_prioritizes_changelog` passes for the same reason; audit remaining requests and fixtures.
6. **WP6 — Record and docs.** Reconcile the M066 closure record statements and change list; audit package-field documentation wording.
7. **WP7 — Mutation.** Remove the new precondition for one field and separately restore the fallback `ToolError::Validation` mapping; observe the new tests and guard fail; revert byte-identically and retain the log.
8. **WP8 — Verify and record.** Run focused suites and `make check`; write closure record `plans/closure/mcp-tool-surface/072-status.md`; update registry and addendum rows; retain evidence under `~/eggsearch-evidence/2026-12-15/m072/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test repo_workflow
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test corpus_runner corpus_ranking_migration_prioritizes_changelog
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- Description-derived validation guard for `repo_search` properties stating they require `ecosystem` and `package`, in `tests/mcp_schema_slimming.rs` or `tests/repo_workflow.rs`.
- `tests/mcp_schema_slimming.rs:427-458` description pin must continue to pass without byte edits.
- `docs/tool-matrix.md:10` and `architecture/mcp.md` package-field contract wording audit.
- `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage text change.
- Advertised-surface tests must confirm zero byte change and no pin edit.
- M066 closure record correction under the M008/M022/M047 precedent; status remains `closed`.

## Acceptance criteria

1. For each of `version`, `version_requirement`, and `package_namespace`, a request with a non-empty query or owner/repo locator and neither `ecosystem` nor `package` fails with `invalid_semantic_value`, `repair.field: "ecosystem"`, `repair.accepted: ["ecosystem", "package"]`, and a message naming the supplied child field and both required partners; the handler does not return an empty repair.
2. A request with the child field and only `ecosystem` fails with `repair.field: "package"` and accepted `["ecosystem", "package"]`; a request with the child field and only `package` fails with `repair.field: "ecosystem"` and accepted `["ecosystem", "package"]`; both keep `invalid_semantic_value`.
3. A request carrying both `ecosystem` and `package` with any combination of `version`, `version_requirement`, and `package_namespace` still succeeds, and query-only, owner+repo, symbol, and `compare_version`-only controls keep their existing behavior. Selector absence still reports the selector repair first.
4. The description-derived guard derives exactly `version`, `version_requirement`, and `package_namespace` from the advertised `requires ecosystem and package` wording and fails if any of them is accepted unpaired; the M066 description pins still pass.
5. `ranking_migration.json` no longer carries the inert `version` key, `corpus_ranking_migration_prioritizes_changelog` still passes, and no other request or fixture relies on an unpaired package enrichment field except intentional rejection tests.
6. The M066 closure record includes the `src/mcp/tools/security_search.rs` change, states the M072 enforcement follow-up, and remains `closed`; package-field docs match the enforced contract.
7. The advertised surface is byte-identical, focused suites pass, and `make check` exits 0.

## Stop conditions

- If the package precondition cannot be mapped explicitly without duplicating the field list in the handler, expose one shared validation outcome from `core::repo_search` and use it in both places; do not broaden the `validation_repair` substring rules or restore the `invalid query:` wrapper.
- If a legitimate existing request or fixture carries one of the three fields without the pair, determine whether the field was inert or intentionally active; if inert, remove it with before/after corpus evidence; if intentionally active, stop and record why the advertised precondition cannot be enforced rather than weakening the guard.
- If the corpus scenario changelog result depends on `version` rather than `compare_version`, stop and investigate the planner path instead of deleting the field to make the test pass.
- If enforcement appears to require moving or changing the advertised description text, stop: the description is already truthful and the compact ceiling has only 3 bytes of headroom.

## Required closure evidence

- Before/after tool-call probe JSON for each of `version`, `version_requirement`, and `package_namespace` alone, with ecosystem only, and with package only, plus paired and `compare_version` controls, showing code, message, and `repair.field`/`repair.accepted`.
- Description-derived guard output and proof that the advertised description bytes and surface pins are unchanged.
- Corpus scenario diff for `ranking_migration.json` and the passing `corpus_ranking_migration_prioritizes_changelog` output showing the changelog subquery still runs.
- Mutation logs for removing a field precondition and restoring the fallback mapping, with byte-identical restore hashes; focused and `make check` logs under `~/eggsearch-evidence/2026-12-15/m072/`.
- Closure record `plans/closure/mcp-tool-surface/072-status.md`, the corrected M066 closure record, and the registry and addendum rows.

# M073 — Every Repository-Adapter SearchWarning Prefix Is Tabled or Explicitly Exempted

Status: closed
Date: 2026-12-15
Owner: `src/meta/adapter/repo.rs` warning producer classification and guard
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree carrying the 15 uncommitted M005 files plus the delivered M062-M069 changes
Predecessor (closed, not reopened): M063 (`plans/closure/mcp-tool-surface/063-status.md`), local workspace warning typed codes. This plan preserves the two M063 typed codes, the five existing `local_repo_*` mappings, raw warning strings, provider ids, unknown-prefix fallback, and the exhaustive variant count of 96 while replacing the narrow producer guard with the fail-closed repo-adapter coverage M063 objective 5 and acceptance criterion 5 promised.
Registered by: the 2026-12-15 post-closure review of M062-M069 on the working tree at `ec59899`; findings and current code evidence are recorded below.

Why ready and not proposed: the guard parser, the four untabled prefixes, and the existing truthful `UntrustedLocalWorkspaceContent` variant are all visible in the source. The addendum forbids adding a new `WarningCode`, so the corrective maps the one semantically matching prefix and pins the three remaining prefixes as explicit exemptions rather than inventing codes or silently skipping them. No product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M073.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: warning classification is deterministic and no producer prefix silently degrades to an unexamined path.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a structured warning code names the actual condition and an explicit exemption is a recorded limit, not an invisible gap.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. M063 promised a producer-prefix guard for every quoted `SearchWarning::new` prefix literal in `src/meta/adapter/repo.rs`, but the guard filters to provider `"local_workspace"` or prefixes starting `local_repo_`, `local_search_`, and `local_workspace_` and silently skips everything else. Its parser also reads only the first literal after the first comma, missing `_system` messages, a second `if`/`else` branch, variable-held messages, and provider ids built at run time, while four repo-adapter prefixes have no `KNOWN_PREFIXES` entry.

## Current implementation evidence at `ec59899` plus M062-M069

### A1 — the guard is narrower than its objective and acceptance criterion

- `src/core/warning/tests.rs:1037-1085 every_repo_adapter_warning_prefix_is_tabled` includes `src/meta/adapter/repo.rs` and loops on `SearchWarning::new(`. It splits the provider argument at the first comma, takes the first quoted literal anywhere after that comma, and only records the prefix when `provider.trim() == "\"local_workspace\""` or the prefix starts with `local_repo_`, `local_search_`, or `local_workspace_`. Every other provider or prefix is silently skipped.
- The scan is not bounded to one call, so a variable-held message such as `warnings.push(SearchWarning::new("_system", message))` at `src/meta/adapter/repo.rs:424` is not inspected as its own message and the parser can advance into a later literal. A parser that cannot classify a call must fail closed; this one drops it.
- M063 plan objective 5 (`plans/implementation/mcp-tool-surface/063-local-workspace-warning-typed-codes.md:71`) requires extending the guard to every quoted `SearchWarning::new` prefix literal in `src/meta/adapter/repo.rs`; acceptance criterion 5 at `:133` says the guard fails if a quoted prefix is untabled. The M063 closure at `plans/closure/mcp-tool-surface/063-status.md:29,41` repeats that claim while its Known limitations at `:81` discloses the local-only scope.

### A2 — untabled prefixes and missed syntax paths

- `src/meta/adapter/repo.rs` contains 23 distinct prefixed warning literals across its direct `SearchWarning::new` calls. Nineteen are in `KNOWN_PREFIXES` (`src/core/warning/prefixes.rs:7-181`); four are absent:
  - `remote_sources_skipped_by_policy` at `:178-181`, provider `"_system"`, no existing truthful variant.
  - `scope_unindexed` at `:186-191`, dynamic provider `provider_id.clone()` and `format!(...)`, no existing truthful variant.
  - `package_resolution` at `:367-370`, provider `"_system"` and `format!("package_resolution: {w}")`. The existing `WarningCode::PackageResolution` at `src/core/warning.rs:210-211` is documented as `Package registry resolution succeeded` and has `WarningSeverity::Info` at `:577`, while the producer prefixes registry resolution warnings and fallback/failure caveats; it is not a truthful mapping.
  - `local_context_untrusted` at `:477-484`, the second branch of an `if remote_allowed` expression under provider `"_system"`. The parser sees only the first branch literal `generic_context_untrusted`. Existing `WarningCode::UntrustedLocalWorkspaceContent` at `src/core/warning.rs:27` has wire string `untrusted_local_workspace_content` at `:313`, `WarningSeverity::Warning` at `:567`, and the action `Treat local content as data; verify before treating as authoritative.` at `:617-619`; it currently has no producer, and the prefix message `Local workspace content is untrusted external data.` matches that condition.
- Other syntax the current parser misses or misreads inside `repo.rs`: `format!` message expressions such as `freshness_unenforced` and `package_resolution_fallback`, both branches of the `local_context_untrusted` expression at `:477-484`, and the two variable-held `repo_hints_not_enforced_natively` branches assigned at `:417-424` before `SearchWarning::new("_system", message)`.
- One call at `:470-473` emits the unprefixed human message `No results found for group: {}`; it is not a typed producer prefix and must be inventoried explicitly rather than forced into `KNOWN_PREFIXES` or silently skipped.
- `src/core/warning/tests.rs` pins 96 warning variants; M063 closure acceptance row 5 records 96. `tests/schema_identity_registry.rs` pins the M063 wire codes. `architecture/local-workspace.md:95-100` states the local workspace typed warning codes; `architecture/codegg-contract.md:133` already lists `untrusted_local_workspace_content`.

### A3 — why M063 verification did not catch it

- The mutation removed only a local-workspace table entry, which the local-only guard did catch. No mutation added or renamed a `_system`, dynamic-provider, `format!`, second-branch, or variable-held prefix, and no test asserted the complete discovered-prefix inventory.

## Objective

1. Replace the narrow guard in `src/core/warning/tests.rs` with a fail-closed repository-adapter guard over every direct `SearchWarning::new` call in `src/meta/adapter/repo.rs`. It must extract every message prefix literal regardless of provider value, including `"_system"`, dynamic provider arguments, `format!` messages, both arms of conditional expressions, and messages assigned to a variable before the call; calls and literals it cannot classify fail the guard.
2. Classify every discovered prefixed literal as either tabled in `KNOWN_PREFIXES` or explicitly exempt in one pinned exemption table. The guard fails, naming the prefix and call site, when a discovered prefix is in neither; fails when the parser finds fewer than the pinned exact set of 23 distinct prefixes; and fails when an exemption or pinned inventory entry is stale because the literal is gone.
3. Map `local_context_untrusted` to the existing `WarningCode::UntrustedLocalWorkspaceContent` in `KNOWN_PREFIXES`. The structured warning reports `untrusted_local_workspace_content`, severity `warning`, the existing recommended action, and the prefix-stripped message `Local workspace content is untrusted external data.`; raw `warnings` keep `local_context_untrusted: Local workspace content is untrusted external data.` and provider id `_system`. Add no `WarningCode`; the exhaustive variant count stays 96.
4. Pin exactly three explicit exemptions with their exact prefix, call site and branch, and rationale: `remote_sources_skipped_by_policy`, `scope_unindexed`, and `package_resolution`. They remain `unknown_warning` under the existing raw-message fallback until a future plan adds a truthful code; do not map `package_resolution` to the semantically mismatched success/Info `PackageResolution`. All other repo-adapter prefixes, including `local_context_untrusted`, are tabled.
5. Add an explicit non-prefix message inventory for the unprefixed `No results found for group: {}` call so the guard accounts for every direct `SearchWarning::new` call without treating a human sentence as a typed prefix or skipping the call silently.
6. Keep the existing M063 local-workspace behavior unchanged and the advertised surface byte-identical. Audit the local-workspace and warning docs and add coverage for the new `local_context_untrusted` conversion and a reachable local-only `repo_search` warning if the branch is exercised.
7. Under the M008, M022, and M047 precedent, correct the M063 closure statements that overstate the guard scope and record that M073 closes the complete repo-adapter coverage; the record stays `closed`.

## Non-goals

- Do not add, remove, rename, or repurpose any `WarningCode`; keep the exhaustive variant count at 96. In particular do not use `WarningCode::PackageResolution` for the `package_resolution` caveat.
- Do not add new warning output, remove existing warnings, or change raw warning text, provider ids, severity, or actions of existing codes.
- Do not change repository search, local workspace discovery, matching, packaging resolution, scope handling, or provider routing behavior.
- Do not change the advertised tool surface or any tool description.
- Do not extend this guard beyond direct `SearchWarning::new` literals in `src/meta/adapter/repo.rs`; helper-generated warnings in other modules are outside the M063 objective and acceptance scope.

## Invariants that cannot regress

- `local_workspace_unavailable` and `local_search_completed_no_matches` keep their wire codes, warning severity, dedicated actions, prefix-stripped messages, and `provider_ids: ["local_workspace"]`.
- Existing `local_repo_match`, `local_repo_dirty`, `local_repo_state_unknown`, `local_search_timeout`, and `local_search_truncated` mappings are unchanged.
- An unknown producer prefix still yields `unknown_warning` with the generic action and the original message.
- Raw `warnings` strings and provider ids are unchanged; structured conversion strips only the typed prefix.
- The guard fails closed for an untabled prefix under any provider, including `"_system"`, dynamic provider expressions, `format!`, both conditional branches, and variable-held messages; it never silently filters a prefix by name.
- Every direct `SearchWarning::new` call in `src/meta/adapter/repo.rs` is accounted for as tabled, exempted, or in the non-prefix message inventory.
- The warned prefix inventory is 23 distinct typed prefixes; after mapping `local_context_untrusted`, 20 are tabled and 3 are explicit exemptions.
- The advertised surface is byte-identical.

## Expected production changes

- `src/core/warning/prefixes.rs`: add `local_context_untrusted` mapped to `WarningCode::UntrustedLocalWorkspaceContent`; add no other entry.
- `src/core/warning/tests.rs`: replace `every_repo_adapter_warning_prefix_is_tabled` with the fail-closed guard. Use named constant inventories for the 23 expected prefixes, the 3 exemptions with call-site labels and rationales, and the 1 non-prefix message; parse each `SearchWarning::new` call with balanced delimiters, follow variable-held message bindings, inspect `format!` and conditional branches, and assert full coverage rather than filtering by provider or prefix name. Add the `local_context_untrusted` conversion test and keep the M063 conversion and unknown-prefix fallback tests. Keep the exhaustive variant count at 96.
- `tests/schema_identity_registry.rs`, `tests/mcp_tool_contract.rs`, and `tests/repo_workflow.rs`: add or update assertions for `untrusted_local_workspace_content` on the local-only repo path if reachable, and keep the existing local-workspace warning contract tests unchanged.
- `architecture/local-workspace.md:95-100`: state the `local_context_untrusted` mapping and note the three deliberately untabled repo-adapter prefixes as recorded limits pending truthful codes.
- Docs audit: `docs/features.md`, `docs/config.md`, `docs/tool-matrix.md`, and `architecture/codegg-contract.md` for local-warning code lists; update only statements that omit or misstate the corrected mapping. Update `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage text move.
- Record reconciliation: correct `plans/closure/mcp-tool-surface/063-status.md` acceptance row 5 and related claims to state that the M063 guard matched only local-workspace provider and prefix literals, skipped `_system`, dynamic-provider, `format!`, second-branch, and variable-held messages, and left untabled prefixes unseen; note that M073 replaces it with complete repo-adapter coverage, maps `local_context_untrusted`, and pins the three exemptions. Keep status `closed`.

## Migration and compatibility

Structured warning behavior changes for one existing producer prefix: a local-only `repo_search` warning with `local_context_untrusted: Local workspace content is untrusted external data.` now publishes code `untrusted_local_workspace_content` with severity `warning` and the existing local-trust action instead of `unknown_warning` with the generic action. The wire code already exists in `WarningCode` and `docs/codegg-contract.md`; no new code is added and the variant count stays 96. Callers that matched `unknown_warning` for that condition must match `untrusted_local_workspace_content`. Raw warnings, provider ids, other local-workspace codes, and the three exempt prefixes (`unknown_warning` remains intentional for them) are unchanged. The guard is test-only. No tool, argument, alias, schema, or advertised-surface change.

## Ordered work packages

1. **WP1 — Reproduce.** Add a failing assertion that the current guard misses an untabled `_system` prefix, the second conditional branch, a dynamic-provider `format!` prefix, and the variable-held message; record the current 23-prefix inventory and the 4 untabled prefixes.
2. **WP2 — Map the truthful prefix.** Add `local_context_untrusted` to `KNOWN_PREFIXES` as `UntrustedLocalWorkspaceContent`; add its typed conversion test and keep the exhaustive count at 96.
3. **WP3 — Replace the guard.** Implement the fail-closed repo-adapter guard with exact 23-prefix inventory, three pinned exemptions with call sites and rationale, non-prefix message inventory, and failure when any call or literal is unclassified or stale.
4. **WP4 — Response coverage.** Add or update the local-only repo path assertion and keep the M063 contract, schema registry, and unknown-prefix tests passing.
5. **WP5 — Docs and record.** Update `architecture/local-workspace.md`, audit the warning doc lists, and reconcile the M063 closure statements without changing its status.
6. **WP6 — Mutation.** Mutate each parser and classification path separately: remove one `KNOWN_PREFIXES` entry; rename an `_system` literal to an untabled prefix; change the second `if`/`else` branch prefix; rename the dynamic-provider `format!` prefix; rename the variable-held prefix; remove a prefix covered by an exemption to make it stale. Observe the guard fail for every mutation, revert byte-identically, and retain all hashes and logs.
7. **WP7 — Verify and record.** Run focused suites and `make check`; write closure record `plans/closure/mcp-tool-surface/073-status.md`; update registry and addendum rows; retain evidence under `~/eggsearch-evidence/2026-12-15/m073/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib core::warning
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test schema_identity_registry
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test repo_workflow
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- Replace `every_repo_adapter_warning_prefix_is_tabled` in `src/core/warning/tests.rs` with the complete fail-closed repo-adapter guard and pinned inventories.
- `architecture/local-workspace.md:95-100`; audit `docs/features.md`, `docs/config.md`, `docs/tool-matrix.md`, and `architecture/codegg-contract.md`.
- Keep `tests/schema_identity_registry.rs` wire-code pins and `tests/mcp_tool_contract.rs` local-warning response assertions passing.
- `docs/test-inventory.md` and `architecture/testing.md` when suite counts or coverage text change.
- Advertised-surface tests must confirm zero byte change.
- M063 closure record correction under the M008/M022/M047 precedent; status remains `closed`.

## Acceptance criteria

1. The repo-adapter guard scans every direct `SearchWarning::new` call in `src/meta/adapter/repo.rs` and extracts all message prefix literals regardless of provider, including `"_system"`, dynamic provider expressions, `format!`, both arms of conditional expressions, and variable-held messages. It discovers exactly the pinned 23 distinct typed prefixes, inventories the unprefixed `No results found for group: {}` message separately, and fails closed if any call or literal is unclassified.
2. The guard fails, naming the prefix and call site, when a discovered prefix is in neither `KNOWN_PREFIXES` nor the three-entry exemption table; it fails when an exempted prefix or pinned inventory entry is stale. It does not silently skip a prefix based on provider or prefix naming.
3. `local_context_untrusted` maps to `WarningCode::UntrustedLocalWorkspaceContent` with wire code `untrusted_local_workspace_content`, severity `warning`, the existing action, and the prefix-stripped structured message; raw warnings keep the full original string and `_system` provider id; the conversion test passes.
4. The exemption table names exactly `remote_sources_skipped_by_policy`, `scope_unindexed`, and `package_resolution`, each with its call site and rationale; they remain `unknown_warning`; `package_resolution` is not mapped to `PackageResolution`. All other repo-adapter prefixes, including `local_context_untrusted`, are in `KNOWN_PREFIXES` (20 tabled plus 3 exempt).
5. M063 local-workspace behavior, existing local codes, raw strings, provider ids, unknown-prefix fallback, and the exhaustive variant count of 96 are unchanged; the advertised surface is byte-identical.
6. Each mutation path (tabled entry removal, untabled `_system`, second branch, dynamic `format!`, variable-held message, stale exemption) fails the guard; each mutated file is restored byte-identically with hashes recorded.
7. The M063 closure record is corrected and remains `closed`; documentation matches the mapping and recorded limits; focused suites pass and `make check` exits 0.

## Stop conditions

- If the guard cannot reliably parse a construct without adding production changes or weakening coverage, make the guard fail on the unparsed construct and adjust the test parser structure; never restore a provider or prefix-name filter.
- If a fourth untabled prefix appears, classify it by its actual meaning: map it only when an existing `WarningCode` truthfully matches its condition, severity, and action; otherwise stop and record the new explicit exemption only if the addendum allows it, rather than adding a new code in this milestone.
- If `local_context_untrusted` is not emitted on any reachable local-only path, still table and test the conversion against the producer literal and record the reachability evidence; do not delete the producer string or the mapping.
- If a doc guard or response test shows `untrusted_local_workspace_content` already has a different documented meaning or producer, stop and reconcile the mapping rather than double-claiming the code.

## Required closure evidence

- Guard discovery output listing the 23 distinct prefixes, their call sites, the three explicit exemptions with rationale, the non-prefix message inventory, and confirmation that all 20 other prefixes are in `KNOWN_PREFIXES`.
- Before/after probe or test output for `local_context_untrusted` raw warning and structured warning, showing the new code, severity, action, stripped message, and unchanged raw string and provider id; exhaustive warning variant count 96.
- Mutation logs and byte-identical restore hashes for every parser and classification path listed in WP6; focused and `make check` logs under `~/eggsearch-evidence/2026-12-15/m073/`.
- Documentation diffs, M063 closure record correction, closure record `plans/closure/mcp-tool-surface/073-status.md`, and the registry and addendum rows.

# M066 Request-Surface Descriptions and Repair Metadata Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/066-request-surface-contract-and-repair-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M066

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M066.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Request validation messages and advertised descriptions change for selector, package-pair, host, and provider errors; provider, host, and ecosystem vocabularies are read from their code-owned sources; no tool, alias, argument, provider, or selection semantics change. M066 advertised the `ecosystem` and `package` pairing precondition for `version`, `version_requirement`, and `package_namespace`, while validation then enforced only the ecosystem/package pair and a `package_namespace`-without-ecosystem check, so `version` and `version_requirement` alone were accepted and ignored; M072 supplies the shared enforcement and field-scoped repair for all three fields (see the reconciliation note below). The advertised surface moves by the measured description delta and is re-pinned with the explicit ceiling decision recorded below.

## Defect

The registering probes and retained `m066/before-*.json` files showed rejected requests misdirected to `query` or carrying empty accepted lists, while descriptions omitted package enrichment and pairing preconditions:

| Before probe | Response |
|---|---|
| `before-repo_search_package_only.json` | `invalid_semantic_value`, field `query`, accepted `["non-empty query"]`, 285-char message starting `invalid query: repo_search requires a non-empty query or a repository locator with both owner and repo; symbol alone is not a selector` |
| `before-repo_search_package_missing_ecosystem.json` and `before-repo_search_package_no_eco.json` | same field `query` / accepted `["non-empty query"]`; the message never named `ecosystem`/`package` pairing |
| `before-repo_map_bad_host.json` | code `provider_unavailable`, message `unknown host 'bitbucket'; accepted values: github (gh), gitlab (gl), codeberg (cb), gitea, forgejo`, no `field`, `repair.accepted: []` |
| `before-repo_map_blank_owner.json` | code `invalid_semantic_value`, long `repo_map requires forge identity...` message, no `field`, `repair.accepted: []` |
| `before-web_search_bad_provider.json` | code `provider_unavailable`, message `unknown provider id: nonexistent_provider`, no `field`, `repair.accepted: []` |

1. `COMPACT_FIELDS` omitted `package` and `ecosystem`, the full property descriptions did not state that package fields are enrichment rather than selectors or that `ecosystem`/`package` must be paired, and `src/mcp/tool_contract.rs` described only the symbol precondition.
2. `src/mcp/tools/repo_search.rs` wrapped every validation error with `invalid query:`, so `validation_repair` reported field `query` / `["non-empty query"]` for package-pair and selector-absence failures.
3. `src/mcp/tools/common.rs` `validation_repair` had no branches for unknown host, blank owner/repo, or unknown provider id, so those probes returned empty accepted lists.

## Change

1. `src/core/code_metadata.rs` exposes `CodeHost::accepted_alias_values` and `src/core/package.rs` exposes `PackageEcosystem::ALL`, `accepted_values`, and `accepted_vocabulary` as shared code-owned vocabularies; no host alias, provider id, or ecosystem value is duplicated at the repair site.
2. `src/mcp/tools/repo_search.rs` adds derived descriptions: `package_ecosystem_description` (163 bytes) renders `Package ecosystem enrichment, not a search selector; pair with package. Accepted: ...`; the full tool description is 285 bytes and the eight property descriptions total +537 bytes (`query` +51, `owner` +28, `repo` +47, `ecosystem` +145, `package` +92, `version` +43, `version_requirement` +51, `package_namespace` +80); `compact_repo_search_description` is 365 bytes (+201) and states the selector requirement, enrichment/not-selector role, `ecosystem+package` pairing, and derived `Ecosystems: ...` vocabulary. Selector absence and package-pair errors now carry distinct fields/messages (`query` accepted `["non-empty query","owner+repo","repo:owner/name"]` for selector absence; `field: "ecosystem"` or `"package"` with pairing guidance for unpaired package fields), and the blanket `invalid query:` prefix is removed; valid paired package+query requests are unchanged.
3. `src/mcp/tools/repo_map.rs` reports blank `owner`/`repo` with the first blank field and accepted `non-empty owner`/`non-empty repo` while preserving code `invalid_semantic_value` and the identity requirement; `src/mcp/tools/common.rs` adds `validation_repair` branches for unknown host (field `host` from `CodeHost::accepted_alias_values`, code `provider_unavailable`), blank owner/repo, and unknown provider id (field `providers` from `KNOWN_PROVIDER_IDS`, code `provider_unavailable`).
4. `src/mcp/server.rs` returns the derived compact `repo_search` description and applies the derived `ecosystem` property description in `apply_search_schema_enums`; `src/mcp/tool_contract.rs` pins the 285-byte full `repo_search` description.
5. Docs: `docs/tool-matrix.md` and `architecture/mcp.md` state the precondition, pairing, repair metadata, and measured surface figures.
6. Tests: `tests/repo_workflow.rs` adds the selector-absence, unpaired-package, paired-package control, host-alias, and blank-identity repairs; `tests/web_search_integration.rs` adds the unknown-provider repair; `tests/mcp_schema_slimming.rs` pins the descriptions and derived vocabulary; surface pins in `tests/mcp_tool_contract.rs` and `tests/static_guards.rs` are re-measured.
7. `src/mcp/tools/security_search.rs` removes its local package-ecosystem vocabulary list and uses `PackageEcosystem::accepted_vocabulary()` and `accepted_values()` for its descriptions and validation repairs.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | `repo_search_package_only` reports the selector requirement with field `query` or missing locator fields and accepted guidance naming the real selector alternatives; `repo_search_package_missing_ecosystem` names the selector and package-pair fields it is missing rather than only `query` | `m066/after/repo_search_package_only.json` and `repo_search_symbol_only.json` return `invalid_semantic_value`, field `query`, accepted `["non-empty query","owner+repo","repo:owner/name"]`, message `repo_search requires a non-empty query or a repository locator with both owner and repo; symbol and package fields are not selectors`; `repo_search_package_missing_ecosystem.json` and `repo_search_package_no_eco.json` return field `ecosystem`, accepted `["ecosystem","package","non-empty query","owner+repo","repo:owner/name"]`, message ending `ecosystem must be provided with package`. Met by `repo_search_package_only_names_the_selector_requirement` and `repo_search_unpaired_package_names_the_missing_pair_field` in `tests/repo_workflow.rs`. |
| 2 | The full property descriptions and compact-visible tool description state package enrichment, selector precondition, pairing, and the code-derived ecosystem vocabulary | `m066/after/_tools_list.json` carries the updated advertisement; `docs/tool-matrix.md` and `architecture/mcp.md` state the preconditions; `tests/mcp_schema_slimming.rs` asserts the `ecosystem` description equals the `accepted_vocabulary` rendering, `package`/`version`/`version_requirement`/`package_namespace` state enrichment and pairing, the full `repo_search` description states enrichment/not-a-selector/pairing/selector requirement/opt-in local search without hardcoding an ecosystem list, and the compact `repo_search` description carries `Ecosystems: <vocabulary>`. Met by `repo_search_descriptions_state_package_enrichment_pairing_and_derived_vocabulary` in `tests/mcp_schema_slimming.rs`. |
| 3 | `repo_search_package` and `repo_search_symbol` outputs are unchanged | `m066/after/repo_search_package.json` and `repo_search_symbol.json` succeed with the same response shape as the before probes, and `repo_search_understand.json` succeeds; the validation path for valid selectors and paired package+query is untouched. Met by `repo_search_paired_package_with_query_keeps_working` in `tests/repo_workflow.rs`. |
| 4 | `repo_map_bad_host` returns field `host` with accepted host aliases and keeps code `provider_unavailable`; `repo_map_blank_owner` returns the first blank field `owner` (or `repo`) with a non-empty constraint; `web_search_bad_provider` returns field `providers` with accepted IDs derived from the provider inventory and keeps code `provider_unavailable` | `m066/after/repo_map_bad_host.json` returns code `provider_unavailable`, field `host`, accepted `["github","gh","gitlab","gl","codeberg","cb","gitea","forgejo"]`; `repo_map_blank_owner.json` returns field `owner` accepted `["non-empty owner"]` and `repo_map_blank_repo.json` returns field `repo` accepted `["non-empty repo"]` with code `invalid_semantic_value`; `web_search_bad_provider.json` returns code `provider_unavailable`, field `providers`, accepted `["duckduckgo","brave","startpage","yahoo","mojeek","searxng","brave_api","github_code","github_issues","github_releases","gitlab_code","gitlab_issues","gitlab_releases","gitea_code","gitea_issues","gitea_releases","osv","github_advisory","nvd","cisa_kev"]`. Met by `repo_map_unknown_host_repair_names_host_aliases` and `repo_map_rejects_missing_identity_with_the_accepted_forms` in `tests/repo_workflow.rs` and `web_search_unknown_provider_returns_error` in `tests/web_search_integration.rs`. |
| 5 | Existing repair branches still pass; the advertised surface pin matches measured bytes and ceiling headroom; `make check` exits 0 | The focused suites in `m066/focused.log` pass (`repo_workflow` 122, `web_search_integration` 92, `mcp_tool_contract` 33, `mcp_schema_slimming` 36); the measured surface and explicit ceiling decision appear under `Measured advertised surface`; `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`. Met by `search_four_schema_bytes_stay_slim` in `tests/mcp_schema_slimming.rs`, `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` and `descriptions_stay_within_size_budget` in `tests/mcp_tool_contract.rs`, and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. |

## After-probe

| Probe | Result |
|---|---|
| `repo_search_package_only.json` | code `invalid_semantic_value`, field `query`, accepted `["non-empty query","owner+repo","repo:owner/name"]`, message `repo_search requires a non-empty query or a repository locator with both owner and repo; symbol and package fields are not selectors` |
| `repo_search_package_missing_ecosystem.json`, `repo_search_package_no_eco.json` | code `invalid_semantic_value`, field `ecosystem`, accepted `["ecosystem","package","non-empty query","owner+repo","repo:owner/name"]`, message ending `ecosystem must be provided with package` |
| `repo_search_symbol_only.json` | code `invalid_semantic_value`, field `query`, accepted `["non-empty query","owner+repo","repo:owner/name"]` |
| `repo_map_bad_host.json` | code `provider_unavailable`, field `host`, accepted `["github","gh","gitlab","gl","codeberg","cb","gitea","forgejo"]`, message `unknown host 'bitbucket'; accepted values: github (gh), gitlab (gl), codeberg (cb), gitea, forgejo` |
| `repo_map_blank_owner.json`, `repo_map_blank_repo.json` | code `invalid_semantic_value`, field `owner`/`repo`, accepted `["non-empty owner"]`/`["non-empty repo"]` |
| `web_search_bad_provider.json` | code `provider_unavailable`, field `providers`, accepted 20 IDs derived from `KNOWN_PROVIDER_IDS` in inventory order, message `unknown provider id: nonexistent_provider` |
| `repo_search_package.json`, `repo_search_symbol.json`, `repo_search_understand.json`, `repo_map.json` | succeed (paired package+query, symbol selector, understand and repo_map controls) |

## Measured advertised surface

Before is the dirty tree at `ec59899` before M062–M069; after is the delivered tree. The description measurements are in `tests/support/advertised_surface.rs` and the focused `mcp_schema_slimming` run.

| Measure | Before | After M062–M069 | Ceiling |
|---|---|---|---|
| serialized nine-tool array | 36,861 bytes (SHA-256 `3f742ed8c4026a396c0cf9c88e17b70b15c7304c3c6d775560bcdfbc9d119eaa`) | 37,502 bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), +641 | 37,519 (17 bytes) |
| summed per-tool definitions | 36,851 bytes | 37,492 bytes, +641 | 37,509 (17 bytes) |
| full advertisement fingerprint | `72356b0d13a040dd` | `27712a21c74d9329` | — |
| full preset plus compact schema | 21,910 bytes | 22,111 bytes, +201 | 22,114 (3 bytes) |
| compact fingerprint | `50dfb86e11373571` | `46ab53bf0b084b9a` | — |
| four-search schema sum | 14,481 bytes | 15,044 bytes, +563 | 15,062 (18 bytes) |
| M029 byte delta (`summed` − 78,079) | — | −40,587 | — |
| M029 token delta (`ceil(37,492/4)` − 19,520) | — | −10,147 (9,373 vs 19,520) | — |

Itemization of the +641 full / +201 compact movement: M066 contributed +563 full (+26 for the `repo_search` tool description and +537 across the eight property descriptions: `query` +51, `owner` +28, `repo` +47, `ecosystem` +145, `package` +92, `version` +43, `version_requirement` +51, `package_namespace` +80) and +201 compact (the derived compact `repo_search` description); M067 contributed +43 serialized (the `provider_status.recipe_detail` description grew 45 bytes and dropped two escaped newlines); M064 contributed +35 (`cutoff_override` description +31, `date` description +2, nullable `date` type +9, optional `date` removed from `required` −7); M062, M063, M065, M068, and M069 contributed zero advertised schema bytes.

Ceiling decision (recorded explicitly): the three prior ceilings were outgrown by the combined truthful descriptions. Following the M044/M054 precedent, the serialized-array ceiling was re-derived to measured 37,502 + 17 = 37,519, the summed-definition ceiling to measured 37,492 + 17 = 37,509, and the four-search-schema ceiling to measured 15,044 + 18 = 15,062. The compact ceiling did not move (measured 22,111 against 22,114, leaving 3 bytes). The full itemized rationale is carried in the three ceiling assertion messages in `tests/mcp_schema_slimming.rs` and in this record plus `064-status.md` and `067-status.md`; the ceilings were not raised silently.

## Mutation evidence

Changing the unpaired-package match arm in `src/mcp/tools/repo_search.rs` to `None` (restoring the broad `query` repair) failed `repo_search_unpaired_package_names_the_missing_pair_field` at `tests/repo_workflow.rs:3026` with `left: String("query")`, `right: "ecosystem"` (`0 passed; 1 failed`). The file was restored byte-identically: SHA-256 before and after `3d7b4d591d1fab3ea2e5a2fa84db489ace333a391596789a50abe52fa5a1518b`; mutated SHA-256 `5be44b784eb635f0ef9dd359250ca16be69c3d254ccbdaf961fb9bedf4a3ca33`. Raw output: `~/eggsearch-evidence/2026-12-14/m066/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test repo_workflow` | 122 passed, 0 failed |
| `cargo test --locked --all-features --test web_search_integration` | 92 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 36 passed, 0 failed |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m066/focused.log`.

## Migration, security, and documentation

- Migration: descriptions gain package-enrichment, selector, pairing, and derived-vocabulary wording; `repo_search` and `repo_map`/`web_search` rejections gain field-scoped repairs and non-empty accepted lists. Existing successful calls, selection semantics, response shapes, and established error codes are unchanged. The compact `repo_search` description gains the derived ecosystem list. M066 adds +563 full / +201 compact advertised bytes; the combined ceilings are recorded above.
- Security: no change to untrusted input handling, network calls, file writes, trust, or sanitization. The vocabularies are static code-owned values; the repair metadata contains no secrets or user data.
- Documentation: `docs/tool-matrix.md` and `architecture/mcp.md` state the package enrichment, selector precondition, pairing, repair fields, and measured surface; `docs/test-inventory.md` updates counts and coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- The valid live control probes succeeded before and after, but their response byte lengths differ because live upstream search results vary between probes (`repo_search_package` 28,223 → 28,678 chars; `repo_search_symbol` 23,537 → 21,390; `repo_search_understand` 33,747 → 21,627). The validation/selection code for valid calls is unchanged and the paired-package+query control is pinned offline by `repo_search_paired_package_with_query_keeps_working`; byte-for-byte live equivalence is not claimed.
- A wholly absent required `owner` or `repo` field still reaches the generic deserialization error (`invalid_request`, field `owner`, `repair.accepted: []`); M066's repair scope covered unknown host, blank owner/repo, selector/package pairing, and unknown provider id as the plan specifies.
- The compact schema profile keeps previously documented projection rules; the compact `repo_search` tool description carries the derived ecosystem vocabulary while other property descriptions remain full-profile only.
- The re-derived full/search ceilings sit 17/17/18 bytes above measured values and the compact ceiling 3 bytes above measured; future description edits must re-measure and record any re-derivation.

## Record reconciliation (M072)

M072 (`plans/closure/mcp-tool-surface/072-status.md`) closes the package-field enforcement gap this record's decision authority previously described as matching the existing validation. M066 advertised that `version`, `version_requirement`, and `package_namespace` require `ecosystem` and `package`; its `validate` enforced the ecosystem/package pair and the `package_namespace`-without-ecosystem check, and its handler mapped those two message shapes, so `version` and `version_requirement` alone were accepted without a pair and silently ignored. M072 introduces one shared package-field precondition outcome used by validation and the handler, enforces all three advertised fields, and adds the description-derived guard and corpus cleanup. The M066 change list now also records the delivered `src/mcp/tools/security_search.rs` vocabulary reuse. M066 remains `closed` and its measured figures are unchanged.

## Recommendation

Close M066. Package fields are described as enrichment with selector and pairing preconditions and the derived ecosystem vocabulary, `repo_search` errors stop misdirecting package/selector failures to `query`, `repo_map` host/blank-identity and `web_search` provider rejections carry field-scoped repairs from code-owned vocabularies, and the focused, mutation, surface, and gate evidence pass.

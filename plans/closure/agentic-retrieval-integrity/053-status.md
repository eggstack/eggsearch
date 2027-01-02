# M053 Closure — Executable Follow-Up Pointer Binding Correctives

Status: closed
Date: 2026-12-01
Candidate: commit `9e369b5` on `release/v0.4.5` — the M053 working tree (the M059–M062 closure set), landed as one closure commit
Plan: `plans/implementation/agentic-retrieval-integrity/053-executable-follow-up-pointer-binding-correctives.md` (now `closed`; this record closes it)
Baseline: commit `32621b7` (the M052 post-closure audit that registered this corrective)
Corrects: M052. M052 remains `closed`; its plan and `plans/closure/agentic-retrieval-integrity/052-status.md` were not edited.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | A package-only `security_search` request emits a callable `inspect_applicability` action that carries the package locator and no empty query or unresolved placeholder | `src/meta/recipe_catalog.rs` adds `ApplicabilityLocator { package, ecosystem, version }` and `security_search_next_actions(source_ids, applicability: Option<&ApplicabilityLocator>)` builds the action as `{"package", "ecosystem", "assess_applicability": true}`, adding `version` only when the request supplied one. The action is emitted only for a complete package-and-ecosystem locator; `src/mcp/tools/security_search.rs` adds `applicability_locator(&req)`, which requires a non-empty package and a non-empty ecosystem. The template carries no `query`. Tests in `tests/security_workflow.rs`: `package_only_security_search_binds_the_applicability_locator` asserts `package`, `ecosystem`, `assess_applicability`, the absence of `query` and of `version`, no `<` anywhere in the template, and that the template deserializes as `SecuritySearchArgs` with `query: None`; `package_only_security_search_carries_a_known_version` asserts the known version is carried and deserializes; `a_query_only_security_search_publishes_no_applicability_action` and `a_package_without_an_ecosystem_is_not_a_usable_locator` assert the action is absent without a complete locator. `tests/security_applicability_regression.rs` adds `a_package_and_ecosystem_validate_with_an_empty_query`, `a_package_without_an_ecosystem_is_rejected_at_core_validation`, and `an_empty_query_without_an_identifier_is_rejected`. | Pass |
| WP2 | A single-source `repo_search` `fetch_top_source` action binds the exact `metadata.code.path` from its referenced card; no path is fabricated, borrowed from another card, or inherited by a multi-source action | `src/core/workflow.rs` adds `NextActionBindings.path_by_source_id` and the `path_by_source_id` arm of `bind_template`; `bind_next_actions` resolves the single URL and the single path only when the action names exactly one source card. `bind_source_cards` collects both from the response cards, taking the path only from `card.metadata.code.path`. `src/mcp/tools/repo_search.rs` collects the cards and calls it. Unit tests in `src/core/workflow.rs::binding_tests`: `a_single_candidate_path_binds_from_its_own_card`, `a_path_is_never_taken_from_another_card`, `a_multi_candidate_action_keeps_its_path_placeholder`, and `a_card_without_a_path_leaves_the_placeholder`. `tests/repo_workflow.rs` adds `a_single_source_repo_action_binds_the_path_of_its_own_card`, which builds a code card with `metadata.code.path = "src/lib.rs"`, asserts the bound item's path, owner, and repo, and round-trips the item through the fetch item deserializer; and `a_source_card_without_code_metadata_contributes_no_path`, which asserts the placeholder survives. | Pass |
| WP3 | The follow-up-pointer documentation distinguishes request package/ecosystem binding from the free-text query and states the single-source path rule; one `CHANGELOG.md` entry covers both corrections | `architecture/mcp.md` § Follow-up pointers and `docs/tool-matrix.md` § Follow-up pointers now name `package`, `ecosystem`, and `version` as bound from the request's package locator rather than the query, state that `path` binds only from the structured code metadata of the single named card, and state that the applicability pointer is published only for a complete package-and-ecosystem locator. `CHANGELOG.md` carries one `Fixed` entry covering both pointers. The advertised inventory and schema fingerprint are unchanged: `tests/mcp_tool_contract.rs` and `tests/docs_tool_names.rs` pass without a re-pin. | Pass |

## Deviations

- **The applicability pointer is no longer published for a query or a CVE identifier.** The pre-fix action was emitted whenever the response carried a suggested fetch, and its template was `{"query": "<package>", "ecosystem": "<ecosystem>", "version": "<version>"}` — three unresolved placeholders, so the pointer could not be called. The plan requires the action to be omitted rather than published with an unresolved placeholder, so the emission condition is now the complete package-and-ecosystem locator. `tests/security_workflow.rs::security_search_includes_next_actions` asserted only that a CVE response published a non-empty `next_actions` list; that list was produced solely by the unusable applicability pointer, so the test was rewritten as `security_search_publishes_no_unusable_applicability_pointer`. No published pointer lost a usable value.
- **The locator is carried as a value, not as a binding.** `ApplicabilityLocator` carries the request's package, ecosystem, and optional version into the catalog, and the catalog builds the template from it. The generic `NextActionBindings` field set is unchanged for the package fields; only `path_by_source_id` was added, because a path is per source card rather than per request.
- **The plan's signature is `Option<&ApplicabilityLocator>`, not a boolean.** The previous second parameter was `has_applicability`, but its only caller passed `has_suggested_fetches`, so the flag gated an applicability pointer on an unrelated fact. A boolean cannot express "a complete package locator", so the parameter became the locator itself. Every call site was updated: `tests/recipes_next_actions.rs`, `tests/mcp_tool_contract.rs`, `tests/schema_identity_registry.rs`, `tests/batch_fetch_retrieval.rs`, and `tests/tool_surface_evaluation.rs`.
- **The repository path binds through a shared collector.** `bind_source_cards` in `src/core/workflow.rs` collects the URL and the structured code path from a card list, so the production seam and the regression test exercise the same collection code instead of a copy of it.
- **The `fetch` argument deserializer is crate-internal.** `FetchArgs` is `pub(crate)`, so the round-trip assertion uses the public `eggsearch::core::batch_fetch::BatchFetchItem`, which is the same `{"type": "repo", "owner", "repo", "path"}` item shape the `fetch` tool deserializes.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. The gate covers `fmt --check`, clippy `--all-targets --all-features -D warnings`, the no-default-features check, all-features tests, hygiene, dependency policy, and packaging checks (`planning-consistency: ok`).
- Focused suites: `core::workflow::binding_tests` 8/8; `security_workflow` 24/24; `security_applicability_regression` 27/27; `repo_workflow` 110/110; `recipes_next_actions` 17/17.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- No live probe: the milestone is deterministic and offline by construction. The plan calls a live capture supplemental, and no network observation is cited as evidence here.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, accepted argument sets, error codes, providers, default sets, and trust framing are untouched, and the schema fingerprint is not re-pinned.
- `next_actions` and `input_template` response shapes are unchanged. This work changes the values inside already-existing fields only.
- No package is inferred from prose or from untrusted advisory content: the locator comes from the request's own `package`, `ecosystem`, and `version` fields.
- A path is never borrowed from another card, and a multi-source action never inherits a single card's path.
- A card without structured code metadata contributes no path, so no pointer guesses one.
- M052 remains `closed` with its plan and closure record untouched.

## Known limitations

- A package without an ecosystem is still refused by the core request validation, so the seam's acceptance of a bare package never reaches a response. The mismatch is recorded rather than loosened.
- The applicability pointer is published only for a complete locator, so a caller who wants an applicability re-check for a free-text query or a CVE identifier has no pointer to follow. The advisory fetch pointer still covers that case.
- The bound path is the path the card's code metadata carries. A card whose URL names a directory rather than a file binds that directory, because the plan forbids URL parsing and locator heuristics here.
- The repository path binding is wired into `repo_search`. `research_search`'s `inspect_repo_source` action keeps its path placeholder, because that action is not in this milestone's scope.

## Recommendation

Closed. M053 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record. M052 remains `closed` with its plan and closure record untouched.

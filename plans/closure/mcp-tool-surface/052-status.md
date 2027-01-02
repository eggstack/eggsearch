# M052 knowledge_brief Publishes Typed Warnings Beside the Strings — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/052-knowledge-brief-structured-warnings.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M052

Implementation: `0ce6160` on `release/v0.4.5`, planning baseline `8edd2d6` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`).

Decision authority: ADR-0006 (keyless deterministic retrieval) and ADR-0022 (the MCP tool surface and its response contract) are untouched. No tool, argument, advertised property, or advertised byte changes; the milestone adds one response field, one warning-code family, and no new vocabulary beyond it.

## Defect

1. `kb_live_published.json` carried `budget_exhausted`, `coverage`, `deltas`, `model_resolution`, `next_actions`, `not_evidence_of_absence`, `retrieval_summary`, `topic`, `total_payload_chars`, `truncated`, and `warnings`, and no `structured_warnings`. Its warnings were strings, for example `startpage: [blocked] engine 'startpage' blocked: ...` and `knowledge_brief_index_disabled: ...`, so a host had to parse prose to branch on a fact. `docs/codegg-integration.md:1086` says every MCP tool response includes both `structured_warnings` and the string view, and `docs/tool-matrix.md:168` listed the object-warning tools and the `fetch` family's string-plus-typed pair; `knowledge_brief` appeared in neither sentence.
2. The typed facts already existed: `retrieval_summary.dimensions[]` carried `absence_kind`, `attempt_outcome`, `error_class`, `provider_id`, and `state`, and `coverage` carried `index_status` and `empty_state_reason`. Only the warning view was prose.

## Change

1. `src/core/warning.rs`: seventeen `WarningCode` variants join the vocabulary — the eleven empty-state reasons, which already name `no_cutoff_resolved`, `retrieval_failed`, `retrieval_deadline_exhausted`, `no_selected_sources`, `no_dated_sources`, `all_sources_at_or_before_cutoff`, `index_not_seeded`, `index_stale`, `index_disabled`, `no_matching_index_hits`, and `deltas_emitted`; plus `index_refresh_not_live`, `cutoff_derived`, `cutoff_unverifiable_no_timestamp_providers`, `document_dates_not_retained`, and `nothing_retained`; plus the one code a brief-owned string needed, `bounded_source_fetch_failed` — each with its wire string, its default severity, and its recommended action. `cutoff_derived`, `nothing_retained`, and `index_refresh_not_live` are `notice`; the other fourteen are `warning`.
2. `convert_brief_warnings` sits beside `convert_fetch_warnings`: a brief code, a shared adapter prefix, and a provider failure each map to their typed code with the prefix removed, an unmatched string stays `unknown_warning` with the whole text, and identical facts collapse into one entry that carries a count. `INDEX_REFRESH_NOT_LIVE_WARNING` names the one brief warning that carries no `: ` separator, so it maps by equality rather than by prefix.
3. `src/core/warning/prefixes.rs`: `BRIEF_WARNING_PREFIXES` names the fifteen `knowledge_brief_<reason>` producers and the one brief-owned failure producer, so a new brief warning must be added to that table and cannot be emitted as an untyped string.
4. `src/meta/knowledge_delta/execute.rs`: `structured_warnings` is built from the finish-time warning list and serialized beside `warnings`. The member is always present, as the `fetch` family's typed view is; an empty list means the run produced no warning, which is the plan's permitted alternative to omission.
5. `src/meta/knowledge_delta/execute/resolution.rs`: `execute.rs` sat at its 1,600-line ceiling, so the cutoff and model-resolution rendering moves into this 161-line slice with its module path unchanged. `architecture/maintenance.md` records the slice and the sibling test modules.
6. `tests/knowledge_delta_brief.rs` gains `the_brief_publishes_typed_warnings_beside_the_strings` and `a_live_brief_carries_the_typed_view_beside_an_unverifiable_cutoff`; `src/core/warning/tests.rs` gains the mapper tests. The m010 published-only fixture is regenerated through its own `EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE` hook, so all three pinned bodies now carry the typed view.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Every `knowledge_brief` probe carries `structured_warnings` or omits it under the shared empty rule, and each string warning has a typed counterpart | The field is always present (empty when no warning), and `the_brief_publishes_typed_warnings_beside_the_strings` asserts one typed entry per distinct string warning and that no typed message repeats a `knowledge_brief_` prefix. |
| 2 | The typed view carries the documented codes and dedupes by code and provider | `convert_brief_warnings_maps_every_brief_code_family`, `convert_brief_warnings_carries_provider_failures_with_their_id`, `convert_brief_warnings_maps_system_prefixes_through_the_shared_table`, `convert_brief_warnings_collapses_identical_facts_with_a_count`, and `convert_brief_warnings_types_a_bounded_source_fetch_failure` in `src/core/warning/tests.rs`. |
| 3 | The string view and the empty-state reason are unchanged | The milestone changes no producer string: the strings, their order, and `empty_state_reason` are asserted unchanged by the retained brief tests, and the fixture diff adds only the typed member to each body. |
| 4 | The advertised surface is byte-identical | No description, property, argument, or pin constant changes; `tests/mcp_schema_slimming.rs`, `tests/support/advertised_surface.rs`, `tests/static_guards.rs`, and `tests/tool_surface_live.rs` pass unchanged. |
| 5 | `make check` exits 0 | The closing gate log cited below carries `GATE_EXIT: 0`. |

## Probes

`~/eggsearch-evidence/2026-12-11/m052/warnings.json` retains the live brief probe whose `cutoff_override.precision` is `unknown` and whose `refresh` is `index`: `coverage.empty_state_reason` is `index_disabled`, and the response carries both the string `knowledge_brief_index_disabled: the local index is disabled; ...` and its typed counterpart `{"code": "index_disabled", "severity": "warning", "message": "the local index is disabled; ...", "recommended_action": "Set [knowledge_delta.index].enabled = true to read or retain evidence."}`. `tools-list-before.json` and `tools-list-after.json` are byte-identical, so the advertised surface did not move.

## Mutation evidence

The `structured_warnings` member was dropped from the response. `the_brief_publishes_typed_warnings_beside_the_strings` failed at `tests/knowledge_delta_brief.rs:1419` and `a_live_brief_carries_the_typed_view_beside_an_unverifiable_cutoff` failed at `:1466`, both on the `expect("typed warnings are always present")` assertion. Restoring the member made both pass. Raw output at `~/eggsearch-evidence/2026-12-11/m052/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 66 passed, 0 failed |
| `cargo test --locked --all-features --lib knowledge_delta` | 44 passed, 0 failed |
| `cargo test --locked --all-features --lib core::warning` | 54 passed, 0 failed |
| `cargo fmt --all -- --check` | clean |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0` |

The focused brief run in the worker worktree reported `63 passed; 3 failed`; those three are M055's unretargeted catalog pins, fixed in `9979327` before this merge, and the suite is green here. The handoff also left a duplicated `#[test]` attribute on `convert_brief_warnings_maps_every_brief_code_family`, which `cargo test` accepts and clippy rejects under `-D warnings`; the delivered commit drops it, so the canonical gate is green on the commit as it stands.

## Migration, security, and documentation

- Migration: additive. A caller that reads string `warnings` keeps working, and a host that reads codes gains the typed view. No string, order, empty-state reason, delta, or budget changes.
- Security: no change to the trust model, the sanitization tiers, or the outbound-request policy. The typed view carries the same sanitized message the string carries.
- Documentation: `docs/tool-matrix.md:168` now names `knowledge_brief` in the string-plus-typed sentence and lists the code families, so `docs/codegg-integration.md:1086` is true as written.

## Known limitations

- `structured_warnings` is always present and is an empty list when the run produces no warning, where the other search tools omit it. The plan permits either; always-present was chosen so a host reads one shape.
- A brief fact whose string carries no `: ` separator needs its own constant, as `index refresh did not search live` does. The table cannot guess it, and a producer that changes that string would silently fall back to `unknown_warning`, which the mapper test does not catch.
- The severity split is a judgement: `cutoff_derived`, `nothing_retained`, and `index_refresh_not_live` describe a weaker statement than the rest, so they are `notice`. Nothing enforces that classification beyond the test that pins the three.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the milestone added seventeen codes at once, so the warning vocabulary grew by more than any earlier corrective. Each is a distinct documented fact, and no code is a rename, but a future brief warning must follow the prefix-table route rather than being emitted as a plain string.

## Recommendation

Close M052. Every `knowledge_brief` fact an agent must act on is now machine-readable beside the string it already published, through the shared warning type and dedupe rule.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::warning
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

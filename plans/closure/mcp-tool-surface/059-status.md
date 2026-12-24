# M059 A Space or Underscore Model Spelling Hints Near-Miss Candidates — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/059-brief-model-id-space-underscore-candidate-hint.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M059

Implementation: `ffa3e49` on `release/v0.4.5`, registration `033e2f4`, planning baseline `3ae90db` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`).

Decision authority: ADR-0020 (cutoff-aware knowledge brief) and ADR-0029 (cutoff evidence tiers and derived upper bounds) are untouched. No normalization rule for resolution, supplied-id trimming, catalog manifest, fold index, resolution ladder, candidate cap, or candidate order changes; the milestone adds a hint-only helper, a candidate fallback, the advertised description clause, and the re-pinned surface figures.

## Defect

The plan's registering trial observed three unresolved model spellings with an empty candidate list beside a bundled row:

| Probe | `model_id` | `status` | `candidates` | Bundled row |
|---|---|---|---|---|
| `kb_near_miss_id` | `claude-sonnet-5.4` | `unknown` | `["claude-sonnet-5"]` | `claude-sonnet-5` |
| `kb_space_unresolved` | `gpt 5.5` | `unknown` | none | `gpt-5.5` |
| `kb_underscore` | `gpt_5.5` | `unknown` | none | `gpt-5.5` |
| `kb_space_candidate` | `claude sonnet 5.5` | `unknown` | none | `claude-sonnet-5-5` |

The retained closure probes are offline mock probes in `~/eggsearch-evidence/2026-12-12/m059/` (`before-probe.log`, `after-probe.log`, `kb_space_unresolved.json`, `kb_underscore.json`, `kb_space_candidate.json`, `kb_near_miss_id.json`; date 2026-12-14; version 0.4.5; `egress_class: none`).

1. The advertised `model_id` description said `Space/_ unresolved`, because `foo bar` may name a distinct model, while the same description promised `near-miss candidates`. The space and underscore spellings therefore got no actionable hint.

2. `model_id_normalization_candidates` (`src/core/knowledge_delta.rs:592`) folds case, swaps `.`↔`-`, strips `~`, `:free`, and a `/` prefix; it never touches a space or underscore. `Catalog::candidates` (`src/meta/knowledge_delta/catalog.rs:241`) compared the input's direct forms against each entry's forms, so no space or underscore form matched a bundled dash spelling.

3. Before the change every space or underscore probe returned `status: "unknown"` with `candidates: null`, `model_id: null`, `cutoff_date: null`, and `cutoff_basis: null`; the dash near miss returned `["claude-sonnet-5"]`.

## Change

1. `src/core/knowledge_delta.rs:626` adds `model_id_hint_spellings`, which trims, ASCII-casefolds, returns an empty list when the input carries neither a space nor an underscore, collapses each space or underscore run to a single `-`, and runs `model_id_normalization_candidates` over that hint-only spelling. The direct normalization function is unchanged; `hint_spellings_map_space_and_underscore_runs_to_dashes` (`:1363`) pins both the hint spellings and the unchanged direct forms (`gpt 5.5` → `["gpt 5.5", "gpt 5-5"]`, `gpt_5.5` → `["gpt_5.5", "gpt_5-5"]`).

2. `src/meta/knowledge_delta/catalog.rs:241` makes `Catalog::candidates` try the direct forms first (`:242`); when they yield a non-empty list it returns that list unchanged. Only when the direct query is empty does it call `model_id_hint_spellings` and retry the existing `candidates_for_forms` query (`:246-250`, function at `:254`), preserving deduplication, lexicographic ordering, the three-candidate cap, and the bundled-row filter. `space_and_underscore_spellings_hint_bundled_candidates` (`:900`) pins the catalog result.

3. `src/mcp/tools/knowledge_brief.rs:30` changes the advertised `model_id` description to `Trim/casefold; .↔- separators; strip ~, :free, prefix /. Space/_ unresolved; hints dash spellings; near-miss candidates.`

4. The advertised surface is re-pinned from the measured deltas in `~/eggsearch-evidence/2026-12-12/m059/surface-repin.json`: full serialized array `36,846` → `36,861` bytes (+15), summed tool definitions `36,836` → `36,851` bytes (+15), full advertisement fingerprint `8cd27cfbb1506f0a` → `6403abea5523032c`, SHA-256 `3f742ed8c4026a396c0cf9c88e17b70b15c7304c3c6d775560bcdfbc9d119eaa`; compact full-preset array stays `21,910` bytes with fingerprint `18fd8b8f9d34b50c`. The ceilings remain `36,863` for the serialized array and `36,853` for the summed definitions, leaving 2 bytes of headroom each; `tests/support/advertised_surface.rs:1-8` and `tests/static_guards.rs:3313` carry the new figures.

5. `tests/knowledge_delta_brief.rs:2524` replaces the old space no-candidate test with `space_separated_model_id_hints_candidates_without_resolving`, and `:2553` replaces the underscore no-candidate test with `underscore_separated_model_id_hints_candidates_without_resolving`; both assert `status: "unknown"`, null `model_id`/`cutoff_date`/`cutoff_basis`/`derivation`, sorted candidates of at most three, and the bundled spelling. Net test-count change for the suite is zero.

6. `docs/tool-matrix.md:13` states the hint behavior, `:178` carries the re-measured surface figures, and `:182` records the +15-byte full / 0-byte compact move. `plans/closure/mcp-tool-surface/032-status.md:18` has its two `Met by` test-name citations corrected in place to the new names with a disclosure sentence in the same cell; status, baseline, conclusions, and all other rows are untouched. The correction follows the M014/M019/M047 precedent of in-place citation correction with disclosure, and was required because `packaging/check-planning-consistency.py` (part of `make check`) verifies that cited test functions exist.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | `gpt 5.5`, `gpt_5.5`, and `claude sonnet 5.5` each report `status: unknown` with at least one candidate naming the bundled row | `~/eggsearch-evidence/2026-12-12/m059/after-probe.log` prints `gpt 5.5` and `gpt_5.5` → `["gpt-5","gpt-5.5","gpt-5.5-instant"]`, and `claude sonnet 5.5` → `["claude-sonnet-5","claude-sonnet-5-5"]`, each with `status: "unknown"`; the four JSON payloads retain before and after values. Met by `space_separated_model_id_hints_candidates_without_resolving` in `tests/knowledge_delta_brief.rs:2524` and by `underscore_separated_model_id_hints_candidates_without_resolving` in `tests/knowledge_delta_brief.rs:2553`. |
| 2 | The same responses carry no `model_id`, no `cutoff_date`, and no derived basis | After-probe reports `model_id: null`, `cutoff_date: null`, and `cutoff_basis: null` for all three spellings; both integration tests assert those nulls plus no `derivation`, and `space_and_underscore_spellings_hint_bundled_candidates` in `src/meta/knowledge_delta/catalog.rs:900` asserts `catalog.resolve(spelling).entry().is_none()`. |
| 3 | `claude-sonnet-5.4` keeps `["claude-sonnet-5"]`; a dash or dot spelling resolves exactly as today | Before-probe and after-probe `near_miss` are identical (`["claude-sonnet-5"]`, `status: "unknown"`, null model/cutoff fields), `kb_near_miss_id.json` retains both, and the direct normalization forms are pinned unchanged by `hint_spellings_map_space_and_underscore_runs_to_dashes` in `src/core/knowledge_delta.rs:1363`. The focused `knowledge_delta_brief` suite passed 67 tests including the resolution matrix. |
| 4 | The surface pin test passes with the re-measured figure | `surface-repin.json` records the before/after measurements; `mcp_schema_slimming` passed 35 tests including `full_and_compact_advertisements_are_smaller_than_the_ten_tool_baseline` in `tests/mcp_schema_slimming.rs:650`, and the closing gate passed `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs:819`. |
| 5 | `make check` exits 0 | `~/eggsearch-evidence/2026-12-12/gate-m058-m061.log` and `~/eggsearch-evidence/2026-12-12/gate-closing-m058-m061.log` both end `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored. |
| 6 | The advertised `model_id` description states that a space or underscore spelling is unresolved but still yields candidate spellings | `src/mcp/tools/knowledge_brief.rs:30` and `docs/tool-matrix.md:13` state both the refusal and the dash hint; the description is the +15-byte full-surface movement measured above. |

## After-probe

`~/eggsearch-evidence/2026-12-12/m059/after-probe.log` prints, with offline mock providers (`egress_class: none`):

```
PROBE space {"candidates":["gpt-5","gpt-5.5","gpt-5.5-instant"],"cutoff_basis":null,"cutoff_date":null,"input":"gpt 5.5","model_id":null,"status":"unknown"}
PROBE underscore {"candidates":["gpt-5","gpt-5.5","gpt-5.5-instant"],"cutoff_basis":null,"cutoff_date":null,"input":"gpt_5.5","model_id":null,"status":"unknown"}
PROBE space_candidate {"candidates":["claude-sonnet-5","claude-sonnet-5-5"],"cutoff_basis":null,"cutoff_date":null,"input":"claude sonnet 5.5","model_id":null,"status":"unknown"}
PROBE near_miss {"candidates":["claude-sonnet-5"],"cutoff_basis":null,"cutoff_date":null,"input":"claude-sonnet-5.4","model_id":null,"status":"unknown"}
```

The before-probe had `candidates: null` for the first three and `["claude-sonnet-5"]` for `near_miss`. `surface-repin.json` records `before` and `after` objects and a `delta` of `+15` full bytes, `+15` summed definition bytes, and `0` compact bytes.

## Mutation evidence

Removing the hint-spelling candidate query from `Catalog::candidates` failed `space_and_underscore_spellings_hint_bundled_candidates` at `src/meta/knowledge_delta/catalog.rs:895` with `gpt 5.5: []` (the test now starts at `:900`), and failed both integration tests at `tests/knowledge_delta_brief.rs:2537` (`gpt 5.5 suggests dash-spelled candidates`) and `:2562` (`underscore spelling suggests dash-spelled candidates`). The mutation also left the helper import unused; it was restored and all three tests passed. Raw output at `~/eggsearch-evidence/2026-12-12/m059/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta` | 46 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief` | 67 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming` | 35 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` on the closing tree | `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-12/gate-closing-m058-m061.log`) |

Focused log `~/eggsearch-evidence/2026-12-12/m059/focused.log`; implementation gate log `~/eggsearch-evidence/2026-12-12/gate-m058-m061.log`.

## Migration, security, and documentation

- Migration: additive for unresolved space or underscore spellings only; the previously empty candidate list gains sorted bundled spellings while `status`, `model_id`, `cutoff_date`, and `cutoff_basis` stay unchanged and no cutoff is derived. Dash and dot spellings keep their candidate lists. Hosts that pin the advertised surface must adopt the measured `+15` full bytes, `0` compact bytes, and new fingerprints; the ceilings and their 2-byte headroom are unchanged.
- Security: no change to inputs, network calls, file writes, or trust. The hint query reads the embedded catalog and runs only after the direct candidate query returns empty.
- Documentation: `docs/tool-matrix.md:13`, `:178`, and `:182` state the hint behavior and the measured surface move; `docs/test-inventory.md` adds the hint-spelling coverage phrase; `plans/closure/mcp-tool-surface/032-status.md:18` carries the disclosed in-place test-name citation correction.

## Known limitations

- The hint fallback runs only when the direct candidate query is empty. If a catalog row ever matched the direct space or underscore forms, its direct candidates would win and the hint spellings would not be queried, which is the plan's WP2 order.
- Hint candidates use the existing bidirectional prefix/substring candidate query, so a hint can include a shorter spelling (for example `gpt-5` beside `gpt-5.5`) and stops at the three-row lexicographic cap; a longer matching family could hide a row beyond that cap. The cap and ordering are unchanged from today's candidates.
- A hint never resolves a row, including a conflicted row; the response stays `status: unknown` with no cutoff, as the plan's stop conditions require.
- The retained closure probes are offline mock probes (`egress_class: none`); the registering live trial probes remain at `~/eggsearch-evidence/2026-12-12/trial-run/probes/` (`kb_space_unresolved.json`, `kb_underscore.json`, `kb_space_candidate.json`, `kb_near_miss_id.json`). The historical M032 probes `kb-spaces.json` and `kb-underscores.json` remain unchanged as SHA-specific records of the pre-M059 empty candidate list.
- The M032 closure record was edited in place for the two renamed test citations with an explicit disclosure; its status, baseline, and conclusion are unchanged, and no other closure record was rewritten.

## Unresolved findings by severity

- None at severity medium or above.
- Low: only a space or underscore spelling (collapsed to `-` and normalized) is hinted; other punctuation or unknown arbitrary typos still fall back to the existing direct near-miss query and may return no candidate.
- Low: the direct-form fallback order means a future catalog row carrying a literal space or underscore would suppress hint expansion for matching inputs.
- Low: the M032 citation correction is an in-place record edit; it is disclosed here and in the corrected cell, following the established precedent.

## Recommendation

Close M059. A space or underscore spelling that resolves to nothing now names bundled dash-spelled candidates while remaining `unknown` with no cutoff; the dash near miss and direct resolution are unchanged, and the surface is re-pinned with the measured +15-byte full move inside the existing ceilings.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

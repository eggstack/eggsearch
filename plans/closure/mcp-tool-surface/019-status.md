# M019 — Model-Id Case-Fold Resolution and Record Correction: Closure Record

Status: closed
Date: 2026-12-08
Baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed)
Closing change set: `81cf66f` (the M018, M019, and M020 code, tests, and documentation), `2e35754` (the closure records and the plan, registry, and addendum updates), `5cd84ab` (the line-range citations in the M018 and M020 closure records), `632c8b7` (the fetch in-module test count in the M020 closure record), and `65ca884` (the final gate-log citation in the three closure records).
Plan: `plans/implementation/mcp-tool-surface/019-model-id-case-fold-resolution-and-record-correction.md`
Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/` (baseline, commit `eedc91e`) and `~/eggsearch-evidence/2026-12-08/m019/` (closing re-trial, commit `81cf66f`).

This record captures the completed M019 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M013 and M016 remain `closed`; none of their acceptances is reopened or withdrawn. The catalog was not edited, the conflicted-status rule is unchanged, and the candidate bound is unchanged at three.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | The catalog carries a case-folded lookup index derived once from the embedded catalog at first use. Lookup order is exact id, exact alias, then the folded key only when it maps to exactly one row; a folded key naming two or more rows resolves nothing. `Catalog` became a named struct (`entries` plus a private fold index) with a `#[serde(from = "CatalogEntries")]` conversion, so the bundled JSON is unchanged. | `src/core/knowledge_delta.rs:631` (`fold_model_key`), `:641` (`FoldIndex`); `src/meta/knowledge_delta/catalog.rs:79` (`Catalog`), `:102` (`CatalogMatch`), `:152` (`embedded`), `:180` (`resolve`), `:194` (`folded_match`) |
| WP2 | The cutoff table applies the identical rule per origin: exact key first, then a folded key that maps to exactly one row for that origin. The table receives the catalog's ambiguous folded key set, so a key refused by the catalog is refused by the table as well, even where only one colliding row publishes a value. | `src/core/knowledge_delta.rs:705` and `:713` (`from_rows_with_ambiguous_keys`), `:761` (`lookup_exact`), `:771` (`lookup_folded`); `src/meta/knowledge_delta/snapshot.rs:12`; `src/meta/knowledge_delta/catalog.rs:236` (`ambiguous_folded_keys`) |
| WP3 | An unresolved id whose folded key names more than one row returns `unknown` with `candidates` naming the colliding spellings, sorted and bounded to three. No row's status is adopted, so a conflicted row is not rescued and a non-conflicted row is not shadowed. | `src/meta/knowledge_delta/catalog.rs:209` (`candidates_for`); `src/meta/knowledge_delta/execute.rs:1361` (`model_resolution`) |
| WP4 | The spelling matrix covers all 19 mixed-case ids in three spellings, the ambiguous groups are refused on both surfaces, the colliding rows keep their own cutoffs, and the bundled catalog's row count and digest are pinned. | `tests/knowledge_delta_brief.rs:2315`, `:2356`, `:2376`, `:2404`, `:2435`; `tests/knowledge_delta_catalog.rs:881`, `:921`; `src/core/knowledge_delta.rs:1310` (the in-module lookup tests) |
| WP5 | The tool matrix, the cutoffs document, and the evidence workflow state the rule: exact id or alias first, a folded match when it names one row, and `unknown` with candidates when the folded key names several. | `docs/tool-matrix.md`; `docs/knowledge-delta-cutoffs.md:100`; `architecture/evidence-workflow.md` |
| WP6 | The four M016 test-name citations were corrected in place in the M016 plan and in its closure record; status, baseline, and conclusions are untouched. | `plans/implementation/mcp-tool-surface/016-model-id-resolution-truth-and-near-miss-repair.md:183-187`; `plans/closure/mcp-tool-surface/016-status.md:18`, `:19`, `:20`, `:28`, `:29`, `:30` |
| WP7 | The canonical gate ran and the retained 14-probe matrix, the three case probes, and six new case probes were re-run live; the table is below. | `~/eggsearch-evidence/2026-12-08/m022-audit/gate-closing.log` (`GATE_EXIT:0`); `~/eggsearch-evidence/2026-12-08/m019/out/` |

### Deviation from the plan

Acceptance criterion 2 of the plan asks that the five ambiguous ids resolve only in their exact spelling and that the other two spellings return `unknown` with a two-name candidate list. In every one of the five groups the all-lower spelling is the twin row's own exact id, so "exact match wins first" — the plan's own first invariant — and "the all-lower spelling is unknown" cannot both hold. The delivered rule is: an exact id or alias always wins, so the all-lower spelling resolves to its own twin row (`qwen3-14b` resolves with `2025-04-28`, `deepseek-v3.1-terminus` resolves with `unresolved_conflict`); only the spelling that is not any stored id — the upper-cased one — returns `unknown` with the two colliding names. The plan's concrete criteria 2 and 3 are met by the spelling that is not any stored id, the upper-cased one (`QWEN3-14B` returns `unknown`, `DEEPSEEK-V3.1-TERMINUS` does not return `unresolved_conflict`), and the all-lower spelling resolves because it is the twin row's own exact id, so the criterion's "resolves to nothing" is true of the upper-cased spelling only. The ambiguity is preserved as two distinct rows rather than collapsed.

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | A mixed-case catalog id resolves from a differently-cased spelling. | `every_mixed_case_model_id_resolves_under_three_spellings` asserts field-by-field equality across the exact, all-lower, and upper-cased spellings for the 14 unambiguous ids. | Probe `audit-minimax-lower` (`minimax-m2`): before `unknown` with three candidates, after `resolved`, `2025-10-27`, `derived`, `models_dev`. Probe `audit-minimax-upper` (`MINIMAX-M2`): the same movement. |
| F2 | The two lookup surfaces agree, so a row found through the catalog keeps its published value. | `a_published_mixed_case_row_resolves_under_its_folded_spelling` asserts the published value and the identical `origin` and `provider_official` under the folded spelling; `an_ambiguous_key_is_refused_by_both_lookup_surfaces` asserts both surfaces refuse the same key. | Probe `m01-claude-canonical` is unchanged: `resolved`, `2025-08-31`, `published`, `models_dev` before and after. |
| F3 | A folded key naming several rows resolves nothing and reports the colliding spellings. | `an_ambiguous_model_id_reports_the_colliding_spellings` asserts `unknown`, no cutoff, and exactly the two sorted names for each of the five groups. | Probe `m019-qwen3-14b-upper` (`QWEN3-14B`): `unknown`, no cutoff, candidates `Qwen3-14B` and `qwen3-14b`. Probe `m019-deepseek-terminus-upper` (`DEEPSEEK-V3.1-TERMINUS`): `unknown`, candidates `DeepSeek-V3.1-Terminus` and `deepseek-v3.1-terminus`. |
| F4 | The two colliding rows keep their own cutoffs and statuses. | `the_colliding_rows_keep_their_own_cutoffs` asserts `Qwen3-14B` keeps `2025-04-30` and `qwen3-14b` keeps `2025-04-28`, that the two DeepSeek rows keep their different statuses, and that `Qwen2.5-72B-Instruct` and `Qwen3-VL-8B-Instruct` keep their own dates. | Probe `m019-qwen3-14b-lower`: `resolved`, `2025-04-28`, `derived`. Probe `m019-deepseek-terminus-lower`: `unresolved_conflict`, no cutoff. |
| F5 | The bundled catalog is byte-identical, at 700 rows. | `the_bundled_catalog_keeps_its_rows_and_digest` asserts 700 rows, 391,004 bytes, and sha256 `087ecee278f9de5b51caa041b7ada5338c64fad590f346d739be6e4a36ae3f83`. | The catalog was not touched: the file is identical before and after the change set. |
| F6 | The surface stays inside its unchanged ceiling. | The equality pins were re-measured, never raised. | Full surface 34,049 bytes against the unchanged 34,062-byte ceiling; 13 bytes of margin. |

## Focused suite results

| Suite | Result |
|---|---:|
| `tests/knowledge_delta_brief.rs` | 54 passed |
| `tests/knowledge_delta_catalog.rs` | 36 passed |
| `tests/mcp_tools.rs` | 49 passed |
| `tests/static_guards.rs` | 72 passed |
| `src/core/knowledge_delta.rs` in-module tests | 5 passed |

## Retained live probe comparison

| Probe | Before | After |
|---|---|---|
| `m01`–`m14` (the retained 14-probe matrix) | Resolved and unknown statuses as recorded at the M015–M017 closing re-trial (`9f65f8b`). | Identical for all fourteen probes, including `m05-claude-conflict` and `m14-claude-latest`, which keep `unresolved_conflict`, and `m10-unknown` and `m12-claude-date-suffix`, which keep `unknown` and their candidate lists. |
| `audit-minimax-canonical` | `resolved`, `2025-10-27`, `derived`, `models_dev`. | Identical. |
| `audit-minimax-lower` | `unknown`, no cutoff, candidates `MiniMax-M2`, `MiniMax-M2.1`, `MiniMax-M2.5`. | `resolved`, `2025-10-27`, `derived`, `models_dev`. |
| `audit-minimax-upper` | `unknown`, no cutoff, candidates `MiniMax-M2`, `MiniMax-M2.1`, `MiniMax-M2.5`. | `resolved`, `2025-10-27`, `derived`, `models_dev`. |
| `m019-qwen3-14b-upper` | Not probed at the baseline. | `unknown`, no cutoff, candidates `Qwen3-14B`, `qwen3-14b`. |
| `m019-qwen3-14b-lower` | Not probed at the baseline. | `resolved`, `2025-04-28`, `derived`, `models_dev` — the lowercase twin's own row. |
| `m019-deepseek-terminus-upper` | Not probed at the baseline. | `unknown`, no cutoff, candidates `DeepSeek-V3.1-Terminus`, `deepseek-v3.1-terminus`. |
| `m019-deepseek-terminus-lower` | Not probed at the baseline. | `unresolved_conflict`, no cutoff — the lowercase twin's own status, not the mixed-case row's. |
| `m019-minimax-m2-upper`, `m019-minimax-m2-lower` | Not probed at the baseline. | Both `resolved`, `2025-10-27`, `derived`, `models_dev`. |

The three `audit-*` probes and the six `m019-*` probes set `refresh: "index"`, so they read the bundled catalog and issue no provider request. The fourteen `m01`–`m14` probes are the retained matrix and run live.

## Measured surface

| Surface | Measured on the closing tree | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`; fingerprint `bab346d4c88b2bc2` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes; fingerprint `f32e9623e23dd93d` | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

The `model_id` description already stated that the catalog id is normalized for case, so no schema text was added and the surface did not move.

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`. The run is 105 test-binary invocations and 6,989 tests passed, 0 failed, 32 ignored. The `--all-features` lane alone is 103 invocations and 6,985 passed, of which 99 are distinct integration suites; the remaining two invocations are the feature-off parity reruns (`documents` and `mcp_schema_slimming -- build_variant`) and account for the other four passes. Log: `~/eggsearch-evidence/2026-12-08/m022-audit/gate.log`.
- `python3 packaging/check-planning-consistency.py` reported `planning-consistency: ok` inside the gate.

## Known limitations

- The ten colliding rows remain ten rows. Two of the five groups differ in release date or in status, so the folded key for those groups resolves to nothing by design. The collision is reported, not resolved by data; adding an alias or re-tiering the catalog is out of scope.
- The fold is ASCII case only, matching the ladder's existing `to_ascii_lowercase`. A non-ASCII model id keeps the previous behavior.

## Closure

M019 is closed on the verified closing tree: all seven work packages are delivered, the fourteen unambiguous mixed-case ids resolve under three spellings, each of the five ambiguous groups refuses the spelling that is not a stored id and names its two colliding spellings, while the all-lower spelling resolves to its own twin row, the two lookup surfaces agree, the bundled catalog is byte-identical at 700 rows, and the canonical gate passed.

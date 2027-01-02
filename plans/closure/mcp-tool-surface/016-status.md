# M016 — Model-Id Resolution Truth and Near-Miss Repair: Closure Record

Status: closed
Date: 2026-12-07
Baseline: `695bcf3` (`release/v0.4.5`, M014 closed)
Closing change set: `92647f9` (M015 and M016 code and tests), merged into `release/v0.4.5` as `68d2292`; the canonical gate ran on the closing tree.
Plan: `plans/implementation/mcp-tool-surface/016-model-id-resolution-truth-and-near-miss-repair.md`
Evidence: `~/eggsearch-evidence/2026-12-07/trial-r9/` (baseline, commit `695bcf3`) and `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` (closing re-trial, commit `9f65f8b`).

This record captures the completed M016 evidence and verification. The canonical gate passed on the closing tree, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M007 and M013 remain `closed`; neither acceptance is reopened or withdrawn. The bundled cutoff catalog was not edited.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | A deterministic normalization ladder resolves a model id the way a caller writes it. `model_id_normalization_candidates` builds the ordered, deduplicated candidate list: the trimmed case-folded id; the `.`↔`-` separator variants; each with a leading `~` removed; each with a trailing `:free` removed; each with the provider prefix before the first `/` removed. A recorded alias or exact id is always tried first, the operator map before the cutoff table before the catalog facts, and a conflicted row stops the ladder instead of being rescued by another spelling. | `src/core/knowledge_delta.rs:586-624`, `src/meta/knowledge_delta/catalog.rs:121-133`, `src/meta/knowledge_delta/execute.rs:1329`; `tests/knowledge_delta_brief.rs` (`model_id_spelling_matrix_preserves_published_and_derived_cutoffs` at `:1826`) |
| WP2 | A listed but conflicted model reports `status: "unresolved_conflict"` instead of `unknown`. `cutoff_disposition`, the entry note, and `source_url` stay; `origin` stays `unknown` because no origin supplied a date. | `src/meta/knowledge_delta/execute.rs:1332-1352`; `tests/knowledge_delta_brief.rs` (`conflicted_model_reports_its_conflict_without_candidates` at `:1866`) |
| WP3 | An unresolved id carries at most three deterministic candidates. `Catalog::candidates` keeps the catalog ids whose normalized forms match or share a prefix with the input forms, sorts them, and bounds them to three; the field is absent when there is no candidate. No I/O and no fuzzy score. | `src/meta/knowledge_delta/catalog.rs:128-149`; `tests/knowledge_delta_brief.rs` (`unknown_model_reports_sorted_candidates_without_resolving_snapshot_ids` at `:1880`) |
| WP4 | The advertised `model_id` description states the contract: a catalog id or alias, case/separator/provider-prefix normalization, candidate spellings for an unknown id, and `cutoff_override` as the explicit fallback. The date spellings M014 landed (`YYYY-MM-DD`, `YYYY-MM`, `YYYY`) and the `cutoff_override`, `cutoff_policy`, and `refresh` vocabularies remain in the advertised schema. | `src/mcp/tools/knowledge_brief.rs:30-46`; `docs/tool-matrix.md`; `docs/knowledge-delta-cutoffs.md`; `architecture/evidence-workflow.md` |
| WP5 | The focal suites and the canonical gate ran green, and the 14-probe matrix was re-run live against the closing binary; the before/after row for every probe is below. | `/tmp/m015-m017-check.log` (`GATE_EXIT:0`); `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/out-kb-models/` |

## Requirement-to-evidence matrix

| # | Requirement | Regression evidence | Live evidence |
|---|---|---|---|
| F1 | A separator variant of a listed model resolves to the same row and the same date. | `model_id_spelling_matrix_preserves_published_and_derived_cutoffs` (`:1826`) covers dotted, dashed, mixed case, provider-prefixed, `~`-prefixed, and `:free` spellings and pins every variant to the canonical row's date fields. | `m02-claude-dotted`: `unknown` → `resolved`, cutoff date `2025-08-31`, identical to `m01-claude-canonical`. `m07-minimax-prefixed` and `m08-gpt-dotted` keep their published or derived dates. |
| F2 | A listed conflicted model reports conflicted, not unknown. | `conflicted_model_reports_its_conflict_without_candidates` (`:1866`) asserts the status, the disposition, the note, and the source URL. | `m05-claude-conflict`: `res_status` `unknown` → `unresolved_conflict`, with `cutoff_disposition: unresolved_conflict` retained. |
| F3 | An unresolved id offers a bounded repair without resolving. | `unknown_model_reports_sorted_candidates_without_resolving_snapshot_ids` (`:1880`) asserts at most three sorted candidates and an unchanged `status: unknown`. | `m10-unknown` and `m14-claude-latest` stay `unknown`; `m12-claude-date-suffix` stays unresolved and reports the base model as a suggestion only. |
| F4 | The bundled catalog and the derived-cutoff semantics are untouched. | The catalog file is unchanged; the derivation tests keep `provider_official: false`, the derivation policy, policy version, offset, inputs, and confidence. | `m06-minimax-none` and `m07-minimax-prefixed` still resolve `MiniMax-M2` through `release_date_upper_bound` with the same confidence and offset. |

## Focused suite results

| Suite | Result |
|---|---:|
| `tests/knowledge_delta_brief.rs` | 44 passed |
| `tests/mcp_tools.rs` | 49 passed |
| `tests/evidence_contract.rs` | 14 passed |
| `tests/mcp_schema_slimming.rs` | 32 passed |
| `tests/mcp_tool_contract.rs` | 30 passed |

## Retained live model-id matrix

Every row of the retained 14-probe matrix, before and after. The closing round is under `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/out-kb-models/`.

| Probe | Model id | Before | After |
|---|---|---|---|
| `m01-claude-canonical` | `claude-sonnet-4-6` | resolved `2025-08-31` | resolved `2025-08-31` |
| `m02-claude-dotted` | `claude-sonnet-4.6` | unknown | resolved `2025-08-31` |
| `m03-claude-prefixed` | `anthropic/claude-sonnet-4-6` | resolved `2025-08-31` | resolved `2025-08-31` |
| `m04-claude-verified` | `claude-opus-5-5` | resolved `2026-06` | resolved `2026-06` |
| `m05-claude-conflict` | `claude-opus-4-1` | unknown | unresolved_conflict |
| `m06-minimax-none` | `MiniMax-M2` | derived `2025-10-27` | derived `2025-10-27` |
| `m07-minimax-prefixed` | `minimax/MiniMax-M2` | derived `2025-10-27` | derived `2025-10-27` |
| `m08-gpt-dotted` | `gpt-5.1` | resolved `2024-09-30` | resolved `2024-09-30` |
| `m09-gpt-dashed` | `gpt-5-1` | resolved `2024-09-30` | resolved `2024-09-30` |
| `m10-unknown` | `totally-unknown-model-xyz` | unknown | unknown |
| `m11-claude-future` | `claude-fable-5` | resolved | resolved |
| `m12-claude-date-suffix` | `claude-sonnet-4-6-20250929` | unknown | unknown (base model suggested only) |
| `m13-gpt5-family` | `gpt-5` | resolved | resolved |
| `m14-claude-latest` | `claude-sonnet-latest` | unknown | unknown |

The two rows that changed status are exactly the two the plan named: the dotted spelling of a listed model now resolves, and the conflicted listed model now reports its conflict. Every previously resolved row keeps its date.

## Measured surface

The M016 description change is funded inside the `knowledge_brief` tool's own schema, so the surface moved inside its unchanged ceiling.

| Surface | Measured on the closing tree | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`; fingerprint `bab346d4c88b2bc2` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes; fingerprint `f32e9623e23dd93d` | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the closing tree: `GATE_EXIT:0`, 103 suites, 6,970 tests.

## Closure

M016 is closed on the verified closing tree: all five work packages are delivered, the spelling matrix resolves through the ladder, the conflicted status is truthful, and the canonical gate passed.

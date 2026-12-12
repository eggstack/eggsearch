# M055 — Case-Folded Catalog Rows Disagree About the Same Model's Release Date

Status: proposed
Date: 2026-12-11
Owner: bundled cutoff catalog data and its validation
Subsystem: MCP tool surface (corrective addendum) / knowledge-delta catalog data
Planning baseline: `8edd2d6` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`), clean working tree
Predecessor (closed, not reopened): M009 (catalog fact coverage), M011 (validation parity), M016/M019 (case-fold resolution), M022 (ambiguity audit). This plan audits the collisions those accepted.
Registered by: the 2026-12-11 agent trial r13; evidence `~/eggsearch-evidence/2026-12-11/trial/TRIAL.md`, the 700-row catalog, and the `DEEPSEEK-V3.2-EXP` probe.

Why proposed and not ready: choosing between marking the collisions conflicted, deduplicating identical rows, and reconciling the release dates from upstream is a data decision, and the upstream truth for each pair is not established offline. The defect is registered so the measurement is not lost.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M055.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: one model name never derives two different bounds without saying why.
- `plans/001-terminology-and-domain-model.md` §1: a case-folded key names a model; two spellings of one model are one fact set or an explicit conflict.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0029 (cutoff evidence tiers and derived upper bounds).
- ADR-0020 (cutoff-aware knowledge brief).

## Primary class

Capability. The resolution ladder and the documented ambiguity are correct; the catalog data lets one displayed model name carry two release-date facts.

## Current implementation evidence at `8edd2d6`

### A1 — nine case-folded keys name two rows

The bundled catalog has 700 rows. `Catalog::ambiguous_folded_keys()` (`src/meta/knowledge_delta/catalog.rs:236`) returns nine keys that name two rows each. The trial measured these pairs:

| Folded key | Rows | Release date facts |
|---|---|---|
| `deepseek-v3.2-exp` | `DeepSeek-V3.2-Exp` / `deepseek-v3.2-exp` | 2025-10-10 / 2025-09-29 |
| `deepseek-v3-2-exp` | the same two rows | 2025-10-10 / 2025-09-29 |
| `deepseek-ai/deepseek-v3.2-exp` | the same two rows | 2025-10-10 / 2025-09-29 |
| `qwen3-14b` | `Qwen3-14B` / `qwen3-14b` | 2025-04-30 / 2025-04-28 |
| `qwen3-vl-8b-instruct` | `Qwen3-VL-8B-Instruct` / `qwen3-vl-8b-instruct` | measured pair retained in the audit |
| `qwen2.5-72b-instruct` | `Qwen2.5-72B-Instruct` / `qwen2.5-72b-instruct` | measured pair retained in the audit |
| `deepseek-v3.1-terminus` | `DeepSeek-V3.1-Terminus` / `deepseek-v3.1-terminus` | measured pair retained in the audit |

An exact id or a recorded alias resolves to its own row (`resolve`, `catalog.rs:180-192`). A non-exact case variant such as `DEEPSEEK-V3.2-EXP` resolves to neither and reports both spellings as candidates (`kb_ambiguous_case.json`), which is the documented behavior. The unaddressed part is that each row carries a *different* release date, so the derived cutoff depends on which spelling the caller used: `DeepSeek-V3.2-Exp` derives 2025-10-10 and `deepseek-v3.2-exp` derives 2025-09-29 (11 days apart); `Qwen3-14B` derives 2025-04-30 and `qwen3-14b` derives 2025-04-28 (2 days apart).

### A2 — validation accepts the divergence

`Catalog::validate()` (`catalog.rs:402`) permits a folded key to name several rows, and the enforced conflict rule counts dated `date` values, not `release_date` facts (M011). Nothing marks the pair as conflicted or warns that the two derived bounds disagree.

## Objective

1. No case-folded key yields two different derived bounds without saying so.
2. Each divergent pair is either reconciled to one release date, marked `unresolved_conflict` on both rows, or reported with an explicit `case_fold_conflict` warning that names both facts.
3. Validation fails a new collision whose rows' fact sets disagree unless the rows are marked conflicted.
4. The documented ambiguity, the exact-id/alias precedence, and the ladder are unchanged.

## Non-goals

- Do not change the resolution ladder, the derived cutoff policy, or the empty-state vocabulary.
- Do not pick a release date from a secondary source without recording it.
- Do not merge rows that are genuinely different models.

## Options considered

- **Mark divergent pairs `unresolved_conflict` (minimal, no upstream truth).** It makes both spellings refuse to resolve instead of deriving two bounds. It is honest but loses the bound for both.
- **Deduplicate identical rows and reconcile the aliases (needs upstream).** It removes the ambiguous key but requires knowing which row is the real one.
- **Audit upstream and pick one release date (best, needs evidence).** It keeps a usable bound but requires a source for each pair.

## Invariants that cannot regress

- An exact id and a recorded alias still resolve to their row.
- A conflicted row still reports `unresolved_conflict`.
- The catalog remains deterministic and byte-stable across two generator runs.
- No tool, argument, or advertised schema changes.

## Expected production changes

- `src/meta/knowledge_delta/catalog.json` (the audited pairs and their statuses/facts).
- `src/meta/knowledge_delta/catalog.rs`: the validation rule and its error.
- Tests: a validation test and a resolution test for the audited pairs.
- `docs/tool-matrix.md:13` and `docs/knowledge-delta-cutoffs.md`: the collision rule and the counts.

## Migration and compatibility

A row may move from `no_published_cutoff` to `unresolved_conflict`; that is a published-data change and is recorded with the audit. No code path changes.

## Ordered work packages

1. **WP1 — Audit.** For each of the nine keys, retain both rows, their aliases, release dates, families, statuses, and sources.
2. **WP2 — Decide.** Choose option (a), (b), or (c) for each pair from the audit; record the reason.
3. **WP3 — Apply and regenerate.** Change the catalog, run the generator twice, and confirm byte identity.
4. **WP4 — Validation rule.** Reject a collision whose rows' fact sets disagree unless each row is marked conflicted; add the test.
5. **WP5 — Docs and counts.** Update the ambiguity sentence, the row and status counts, and the validation description.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 make catalog-verify
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. The nine keys are audited and each pair has a recorded decision.
2. No case-folded key derives two different bounds without a conflict or a warning.
3. Validation fails a divergent collision unless the rows are conflicted.
4. Every row and status count in the docs matches the regenerated catalog.
5. `make check` exits 0.

## Stop conditions

- If the upstream cannot be established for a pair, choose option (a) and record the loss of the bound.
- Do not choose a release date from a single secondary source to make a pair agree.

## Required closure evidence

- The audit table with both rows' facts and the decision.
- The regenerated catalog and the row/status counts.
- The validation test and the mutation evidence.
- The focused and gate logs under `~/eggsearch-evidence/2026-12-11/m055/`.
- The closure record plus the registry and addendum rows.

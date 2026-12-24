# M019 — Model-Id Case-Fold Resolution and Record Correction

Status: closed
Date: 2026-12-08
Owner: MCP tool-surface model-id resolution (`knowledge_brief` `model_id` ladder)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed).
Predecessors (closed, not reopened): M013, M016. This plan completes M016's normalization requirement for
the ids whose stored spelling is mixed case. It withdraws no M016 acceptance criterion, does not reopen
the catalog, and does not change the conflicted-status rule.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M019. Registered by the
2026-12-08 post-closure audit of `eedc91e`. Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/`
(probes `audit-minimax-canonical`, `audit-minimax-lower`, `audit-minimax-upper`; date, version, binary
identity, and the `none` egress class are in its `manifest.json`) plus the catalog source inspection
recorded there.

## Long-term requirements

- `plans/000-long-term-specification.md`: a caller-supplied identifier is matched by the rule the tool
  documents, and an identifier the tool cannot resolve is reported with an actionable alternative.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an unresolved identifier, an ambiguous identifier,
  and a conflicted record are distinct outcomes.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.
- ADR-0029: a cutoff claim is a bound derived from recorded facts; a resolution that picks one of two rows
  silently would move that bound without evidence.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective: one incomplete M016 delivery. It is not provider-specific and needs no network.

## Objective

A model id resolves when its case differs from the stored spelling, and an id whose case-folded key
matches two different catalog rows resolves to neither — it reports `unknown` with the colliding spellings
as candidates. The advertised behavior (`normalize case`) becomes true without editing the bundled
catalog, without rescuing a conflicted row, and without changing any derived cutoff.

## Readiness

Ready. The defect reproduces from retained probes at `eedc91e`, the ladder is one pure function, both
lookup surfaces are exact-key maps, and the ambiguity is enumerable from the catalog: 19 mixed-case ids,
14 of them unambiguous.

## Current implementation evidence at the baseline

### F1 — The ladder folds the input; both lookups compare exactly

`model_id_normalization_candidates` (`src/core/knowledge_delta.rs:586-618`) trims and lowercases the input
first (`:587`) and builds every candidate from that folded string. `Catalog::entry` (`catalog.rs:120-126`)
tries `entry_exact` on the raw input and then on each candidate; `entry_exact` (`:164-173`) compares
`entry.model_id == model_id` and then the aliases, both case-sensitively. `CutoffTable::lookup`
(`knowledge_delta.rs:659-670`) resolves through a `HashMap` keyed by the stored id and alias strings.

So a folded candidate can only ever match a row whose stored spelling is already lowercase. A row stored as
`MiniMax-M2` is unreachable from any candidate, and the raw input is reachable only in its exact spelling.

### F2 — The advertised behavior is false for 19 rows

`src/mcp/tools/knowledge_brief.rs:30` advertises `Catalog ID/alias; normalize case, separators, provider
prefix.` The audit probes on the shipped binary:

| Probe | `model_id` | `status` | Cutoff | Candidates |
|---|---|---|---|---|
| `audit-minimax-canonical` | `MiniMax-M2` | `resolved` | derived `2025-10-27` | — |
| `audit-minimax-lower` | `minimax-m2` | `unknown` | none | `MiniMax-M2`, `MiniMax-M2.1`, `MiniMax-M2.5` |
| `audit-minimax-upper` | `MINIMAX-M2` | `unknown` | none | the same three |

The caller is told to normalize case and is then refused when it does. The catalog holds 700 rows and 1,669
ids plus aliases; **19 stored ids are mixed case**, and every one of them has this gap.

### F3 — Two lookups must agree, or a found row still loses its published value

Resolution reads the cutoff table before the catalog facts
(`resolve_cutoff_with_facts`, `knowledge_delta.rs:963-1030`). A case-fold fallback added only to
`Catalog::entry` would let a row be found while its published cutoff is still missed by the exact-key table
index, turning a published value into a derived one. Both surfaces carry the same ids and aliases
(`knowledge_delta.rs:626-651`), so both must apply the same rule, and the plan's acceptance test asserts
that they agree rather than trusting the reader.

### F4 — The case-folded key space is already ambiguous for ten rows

Folding 1,669 ids and aliases yields **5 collision groups covering 9 folded keys and 10 distinct rows**:

| Folded key group | Rows | Difference that a silent pick would erase |
|---|---|---|
| `qwen3-14b` | `Qwen3-14B`, `qwen3-14b` | release dates `2025-04-30` and `2025-04-28` — two different derived cutoffs |
| `deepseek-v3.1-terminus` (and its dashed twin) | `DeepSeek-V3.1-Terminus`, `deepseek-v3.1-terminus` | `no_published_cutoff` against `unresolved_conflict` |
| `deepseek-v3.2-exp` (and its dashed twin) | `DeepSeek-V3.2-Exp`, `deepseek-v3.2-exp` | two distinct rows, separate facts |
| `qwen2.5-72b-instruct` (and its dashed twin) | `Qwen2.5-72B-Instruct`, `qwen2.5-72b-instruct` | two distinct rows |
| `qwen3-vl-8b-instruct` | `Qwen3-VL-8B-Instruct`, `qwen3-vl-8b-instruct` | two distinct rows |

A case-insensitive "first match" would pick one and, in the first two groups, silently change a derived
cutoff and rescue a conflicted row. That is M016's own stop condition — "a normalization rule would resolve
two different catalog rows for one input" — which the delivered ladder never faced because it never added a
case-insensitive key. Of the 19 mixed-case ids, **14 are unambiguous and 5 are in these groups**.

### Why the original verification missed it

M016's matrix test (`tests/knowledge_delta_brief.rs:1612-1649`) covers `Claude-Sonnet-4.6` and
`GLM-5.3` for case, but both of those catalog rows are stored lowercase (`claude-sonnet-4-6`,
`glm-5.3`), so folding the input reaches them. Every other case in the matrix varies separators, the
provider prefix, `~`, or `:free` — never the case of a row whose stored spelling is mixed. The live matrix
that M016 re-ran (`m06-minimax-none`, `m07-minimax-prefixed`) writes `MiniMax-M2` in its canonical
spelling, which resolves through the exact path. No M016 acceptance criterion used a mixed-case row written
in another case, and the plan's own coverage sentence ("dotted, dashed, mixed case") was satisfied by
fixtures that could not fail.

## Invariants that must not regress

- Exact match wins first, for the id and for every alias; no folded key may override an exact one.
- A conflicted row keeps `unresolved_conflict` and is never rescued by another spelling (M016).
- `candidates` stays bounded to three, sorted, and absent when there is none.
- Derived cutoff semantics, `cutoff_disposition`, `origin`, `provider_official`, and the derivation block
  keep their meaning for every row that resolves today.
- **The bundled catalog is not edited.** `src/meta/knowledge_delta/catalog.json` keeps its 700 rows and its
  digest; the plan changes the lookup, never the data.
- Recorded aliases and the operator override map keep their precedence over the catalog.
- The advertised surface does not move: 9 tools, 34,049 bytes, sha256
  `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`, fingerprint `bab346d4c88b2bc2`.
  The `model_id` description already states case normalization, so this milestone needs no new text; if it
  adds the ambiguity rule, the bytes are re-measured and pinned in the same change inside the unchanged
  34,062-byte ceiling.
- No new MCP argument, tool, or warning code.

## In scope

- `src/core/knowledge_delta.rs`: the fold index and the `CutoffTable` lookup rule.
- `src/meta/knowledge_delta/catalog.rs`: `Catalog::entry`, `entry_exact`, and `candidates`.
- Focused tests in `tests/knowledge_delta_brief.rs`.
- The four M016 test-name corrections listed under "Record corrections".

## Out of scope

- Editing, regenerating, or re-tiering the catalog (M009/M011 own it).
- Fuzzy matching, edit distance, prefix scoring on the resolution path, or any I/O.
- The conflicted-status rule, the derivation ladder, and the candidate bound.
- Adding aliases for the ten colliding rows; the ambiguity is reported, not resolved by data.
- Any change to `cutoff_override`.

## Required production changes

### WP1 — A fold index for the catalog entry surface (invariant, M)

Build, once, a map from the case-folded form of every stored id and alias to the rows that carry it. Lookup
order becomes: exact id, exact alias (both unchanged), then the folded key **only when it maps to exactly
one row**. A folded key mapping to two or more rows resolves nothing.

The index is derived from the embedded catalog at first use, holds no new data, and allocates once. The
case-fold is `to_ascii_lowercase` on the same trimmed input the ladder already produces, so the fold agrees
with `model_id_normalization_candidates` by construction rather than by a second convention.

Acceptance: `MiniMax-M2`, `minimax-m2`, and `MINIMAX-M2` all resolve to the `MiniMax-M2` row; a key in
F4's table resolves to none of its rows.

### WP2 — The same rule on the cutoff table (invariant, M)

`CutoffTable` (`knowledge_delta.rs:626-670`) applies the identical rule per origin: exact key first, then a
folded key that maps to exactly one row for that origin. A folded key that maps to two rows resolves
nothing for that origin. The two surfaces must agree: a row reachable through `Catalog::entry` by a folded
key is reachable through `CutoffTable::lookup` by the same key, and a key refused by one is refused by the
other.

Acceptance: a mixed-case row with a published cutoff receives that published value under its folded
spelling, and `origin`/`provider_official` are identical to the exact-spelling response.

### WP3 — Report the ambiguity instead of choosing (invariant, S)

An unresolved id whose folded key matches more than one row returns `unknown` with `candidates` naming the
colliding spellings (at most three; every group holds two). No row's status is adopted, so a conflicted row
cannot be rescued and a non-conflicted row cannot be shadowed. The candidate list for an unambiguous
near miss keeps its current prefix behavior.

Acceptance: `QWEN3-14B` returns `status: unknown` with `Qwen3-14B` and `qwen3-14b` among its candidates and
no `cutoff_date`; `DEEPSEEK-V3.1-TERMINUS` does not return `unresolved_conflict`.

### WP4 — Tests and case matrix (invariant, M)

Extend the matrix so every one of the 19 mixed-case ids is requested in three spellings — the exact stored
spelling, the all-lower one, and an upper-cased one — and assert:

- the 14 unambiguous ids resolve in all three, to the same row and the same date fields (the matrix already
  compares those fields field by field);
- the 5 ambiguous ids resolve in their exact spelling and return `unknown` with a two-name candidate list
  in the other two;
- `Qwen3-14B` keeps its release date `2025-04-30` and `qwen3-14b` keeps `2025-04-28`, so the ambiguity
  is preserved as two distinct rows rather than collapsed;
- `DeepSeek-V3.1-Terminus` and `deepseek-v3.1-terminus` keep their two different statuses;
- a catalog digest and row count assertion pins the bundled data (add one if no test pins it today).

### WP5 — Documentation (S)

`docs/tool-matrix.md` (`knowledge_brief` row) and `docs/knowledge-delta-cutoffs.md` state the rule: exact
id or alias first, case-folded match when it names one row, and `unknown` with candidates when the folded
key names several. `architecture/evidence-workflow.md` names the two lookup surfaces and the shared rule.

### WP6 — Record corrections in the closed M016 plan and record (S)

`plans/implementation/mcp-tool-surface/016-model-id-resolution-truth-and-near-miss-repair.md:183-187` and
`plans/closure/mcp-tool-surface/016-status.md` (`:18`, `:19`, `:20`, `:28`, `:29`, `:30`) cite four
test names that exist in no file. Correct each citation in place, leaving status and conclusions untouched
(the M008 precedent):

| Cited name | What exists | Location |
|---|---|---|
| `model_id_spelling_matrix_resolves_to_one_row` | `model_id_spelling_matrix_preserves_published_and_derived_cutoffs` | `tests/knowledge_delta_brief.rs:1612` |
| `normalization_does_not_change_existing_resolved_dates` | no dedicated test; the same matrix asserts field equality for every variant | `:1624-1648` |
| `conflicted_model_reports_conflicted_status_and_note` | `conflicted_model_reports_its_conflict_without_candidates` | `:1652` |
| `unknown_model_reports_bounded_candidates_without_resolving` | `unknown_model_reports_sorted_candidates_without_resolving_snapshot_ids` | `:1666` |

Acceptance: every test name the M016 documents cite resolves to a real test or to a named assertion, and
the record's status, baseline, and live table are unchanged.

### WP7 — Verification and live matrix (S)

Run the canonical gate and re-run the retained 14-probe model-id matrix plus the three case probes against
the candidate binary. Record per probe `status`, `cutoff_date`, `cutoff_basis`, `origin`, and `candidates`
before and after.

## Ordering and dependencies

WP1 and WP2 are one rule on two surfaces and land together; either alone is an inconsistency the acceptance
criteria reject. WP3 depends on WP1's fold index. WP4, WP5, WP6, and WP7 follow.

## Failure, timeout, and recovery semantics

- No I/O, no network, and no timeout: resolution stays pure and deterministic.
- An ambiguous key is a normal outcome (`unknown`), not an error and not a warning code.
- The fold is ASCII case only, matching the ladder's existing `to_ascii_lowercase`; a non-ASCII id keeps
  today's behavior and is not silently widened.

## Compatibility and migration

No response-shape change. Ids that resolve today resolve to the same row and the same date; ids that
returned `unknown` may now resolve, which is the correction, and the ambiguous ones gain a candidate list
they did not have. The closure record states both movements with the probe table.

## Required tests

`tests/knowledge_delta_brief.rs`: the extended case matrix, the ambiguity refusals, the two-Qwen and
two-DeepSeek distinctions, and the catalog pin. In-module tests beside `CutoffTable`: the folded lookup
agrees with `Catalog::entry` and refuses a two-row key per origin.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Live re-trial: the retained r9 model matrix at `~/eggsearch-evidence/2026-12-07/trial-r9/`, plus the three
case probes from `~/eggsearch-evidence/2026-12-08/m015-m017-audit/`; the new round is retained under
`~/eggsearch-evidence/2026-12-08/m019/` with its own `manifest.json`.

## Documentation updates

- `docs/tool-matrix.md`: the `knowledge_brief` `model_id` row states the fold rule and the ambiguity
  outcome.
- `docs/knowledge-delta-cutoffs.md`: the same rule, beside the existing tier and ladder prose.
- `architecture/evidence-workflow.md`: the two lookup surfaces.
- `docs/test-inventory.md` and `architecture/testing.md`: the `knowledge_delta_brief` count.
- `CHANGELOG.md`: one entry under `### Fixed`.

## Record corrections

The four M016 citations in WP6 are the only closed-record edit this milestone makes, and its closure record
names them.

## Acceptance criteria

1. All 14 unambiguous mixed-case ids resolve under their exact, all-lower, and upper-cased spellings, to
   the same row and the same date fields.
2. All 5 ambiguous ids resolve only in their exact spelling; the other spellings return `unknown` with a
   candidate list naming both rows and no `cutoff_date`.
3. `Qwen3-14B` and `qwen3-14b` keep their two distinct release dates, and `deepseek-v3.1-terminus` keeps
   `unresolved_conflict`; no folded key adopts either row's status.
4. A mixed-case row with a published cutoff returns that published value under its folded spelling, so the
   catalog and cutoff-table lookups agree.
5. `src/meta/knowledge_delta/catalog.json` is byte-identical, at 700 rows, with its digest recorded in the
   closure record.
6. `tools/list` remains 34,049 bytes with the pinned sha256, or moves only by a measured description delta
   inside the unchanged 34,062-byte ceiling, re-pinned in the same change.
7. `make check` is green and `planning-consistency` passes.
8. The four M016 citations resolve, and the M016 record's status and live table are unchanged.

## Stop conditions

Stop and return a decision if:

- the fold produces a resolution that depends on iteration order or on a hash-map order rather than on a
  counted row set;
- making the two surfaces agree needs a new index built per call or a second catalog read;
- a correct fix needs a catalog edit, a new alias, or a new advertised property;
- an unambiguous mixed-case id cannot be made to resolve without also resolving one of the five ambiguous
  groups.

## Closure evidence

- The extended matrix test and the ambiguity tests, plus the in-module lookup-agreement test.
- `make check` log with `GATE_EXIT:0`, and the `planning-consistency` line.
- The catalog digest and row count, before and after.
- The per-probe before/after table for the 14-probe matrix and the three case probes, retained under
  `~/eggsearch-evidence/2026-12-08/m019/`.
- `plans/closure/mcp-tool-surface/019-status.md`, which also records the four M016 corrections.

## Handoff notes

This milestone must not "fix" the case collision by picking a row. The collision is data, not a bug: two
rows differ by more than case, and two of the five groups differ in status or in release date. Resolve the
unambiguous 14, refuse the ambiguous 5, and report the choices to the caller. Do not edit
`catalog.json`; if a row's spelling looks wrong, that is an M009/M011 question and a separate plan.

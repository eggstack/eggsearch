# M016 — Model-Id Resolution Truth and Near-Miss Repair

Status: closed
Date: 2026-12-07
Owner: knowledge-delta model resolution (`knowledge_brief.model_id`)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `695bcf3` (`release/v0.4.5`, M014 closed), the tree the 2026-12-07 agent trial r9 examined.
Predecessors (closed, not reopened): M007, M013. This plan extends M013's repair-metadata requirement to
the model-id input and corrects a resolution status that reports a listed model as unlisted.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M016. Registered by the
2026-12-07 agent trial r9: a 14-probe matrix over canonical ids, dotted spellings, provider-prefixed
aliases, verified rows, conflicted rows, and unknown ids. Evidence:
`~/eggsearch-evidence/2026-12-07/trial-r9/` (`calls-kb-models.json`, `out-kb-models/`, and `manifest.json`).

## Long-term requirements

- `plans/000-long-term-specification.md`: a resolution reports what it matched, and an unresolved value
  says whether the input is unknown or the recorded evidence is conflicted.
- `plans/001-terminology-and-domain-model.md` §§1, 3: unknown, conflicted, and derived are distinct
  states.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective: two resolution-truth defects and one missing repair path found by a live matrix on a tree
that had already passed its gate. No provider behavior is involved; the resolution is local and
deterministic.

## Objective

Resolve a model id the way a caller writes it, without inventing a match: normalize separators, case,
and a provider prefix before lookup; report a listed-but-conflicted model as conflicted rather than
unknown; and, when nothing matches, name the closest listed spellings so the caller can repair the
request. Published and derived cutoff values do not change.

## Readiness

Ready. The matrix is retained, the lookup ladder is three exact-match calls in one function, and the
catalog is a bundled snapshot that the change does not modify.

## Current implementation evidence at the baseline

### F1 — A separator variant of a listed model resolves as unknown

`resolve_cutoff` (`src/core/knowledge_delta.rs:890-935`) looks up the operator map, then
`CutoffTable::lookup` (`:619-624`), then derives from `Catalog::facts` (`:131`). All three are exact
string matches. `Catalog::entry` (`src/meta/knowledge_delta/catalog.rs:121-125`) matches only
`model_id` or a recorded alias.

Probe `m01-claude-canonical` with `model_id: "claude-sonnet-4-6"` resolves `2025-08-31`, precision `day`,
origin `models_dev`. Probe `m02-claude-dotted` with `model_id: "claude-sonnet-4.6"` reports
`status: "unknown"`, `origin: "unknown"`. Both spellings name the same catalog row.

Alias coverage is inconsistent rather than absent: `gpt-5.1` and `gpt-5-1` both resolve (`m08`, `m09`),
and `anthropic/claude-sonnet-4-6` resolves through a recorded alias (`m03`), but the `claude-*` rows record
the provider-prefixed alias and not the dotted one. The resolver therefore depends on which aliases a
catalog author happened to add.

Why the original verification missed it: the catalog and resolver tests exercise each row's recorded
aliases. No test asks for a spelling that is not recorded, so consistency between rows was never a
requirement.

### F2 — A listed model that refuses to resolve reports `status: "unknown"`

Probe `m05-claude-conflict` with `model_id: "claude-opus-4-1"` reports
`{"status": "unknown", "origin": "unknown", "cutoff_disposition": "unresolved_conflict"}`. The model is
in the catalog with status `unresolved_conflict`; the leading status says it is not.

`model_resolution` (`src/meta/knowledge_delta/execute.rs:1230-1259`) builds the unknown value first and
only then adds `cutoff_disposition` and the note for a conflicted entry. The secondary field carries the
truth while the primary field contradicts it.

Why the original verification missed it: the conflict path was tested as "does not resolve", which it
correctly does. `status` was not part of that assertion.

### F3 — An unresolved id offers no repair

Probes `m02` and `m12` both return `status: "unknown"` with no candidate list and no indication that a
listed spelling exists. The tool's own description says `Unknown model IDs map to unknown`, which is
accurate but leaves the caller to guess whether the id is misspelled, unlisted, or conflicted.

## Invariants that must not regress

- A recorded alias or exact id always wins over a normalized guess.
- Derived cutoffs keep `provider_official: false`, their `derivation.policy`, `policy_version`,
  `offset_days`, `inputs`, and `confidence`.
- `cutoff_policy: published_only` still suppresses derived values and their fields.
- The bundled catalog is not edited; normalization is code, not data.
- No new tool, argument, or preset. Any description change stays inside the full surface cap: 34,062
  bytes full, 34,052 all-definitions, compact under 22,114.

## In scope

- `src/core/knowledge_delta.rs` and `src/meta/knowledge_delta/catalog.rs`: a normalization ladder and a
  near-miss lookup.
- `src/meta/knowledge_delta/execute.rs`: the `model_resolution` status and candidate list.
- Tests, the `model_id` description, and the operator documentation.

## Out of scope

- Editing `catalog.json` to add aliases for each spelling; the fix must not depend on data completeness.
- Fuzzy or edit-distance matching; only deterministic separator, case, prefix, and `~`/`:free` handling.
- Automatically mapping a dated id such as `claude-sonnet-4-6-20250929` to its base row; a date suffix may
  name a different snapshot, so it may appear only as a suggested candidate, never as a resolution.
- Provider-specific id rules.

## Required production changes

### WP1 — Normalization ladder before lookup (invariant, M)

Add a deterministic candidate ladder applied only when the raw id misses:

1. the trimmed id, case-folded;
2. the case-folded id with `.` replaced by `-`, and with `-` replaced by `.`;
3. each of the above with a leading `~` removed;
4. each with a trailing `:free` removed;
5. each with the substring before the first `/` removed (provider prefix).

Each candidate is tried against the operator map, then the cutoff table, then catalog facts. The first
hit wins and is recorded. The ladder is ordered and deduplicated so the result is stable across runs.

Acceptance: `claude-sonnet-4.6`, `Claude-Sonnet-4.6`, `anthropic/claude-sonnet-4.6`, and
`~anthropic/claude-sonnet-4-6` all resolve to the same row and the same cutoff as `claude-sonnet-4-6`.

### WP2 — Report a conflicted model as conflicted (invariant, S)

`model_resolution.status` gains the value `unresolved_conflict` for a catalog entry with that status. The
`cutoff_disposition` field and its note stay for compatibility. `origin` stays `unknown` because no origin
supplied a date.

Acceptance: `claude-opus-4-1` reports `status: "unresolved_conflict"`, `cutoff_disposition:
"unresolved_conflict"`, and the entry's note and `source_url`.

### WP3 — Near-miss candidates (polish, M)

When nothing resolves, `model_resolution.candidates` lists at most three catalog ids, sorted, that share
the normalized form or a normalized prefix with the input. The field is absent, not empty, when there is
no candidate. `knowledge_brief` keeps returning a normal envelope; this is not an error.

Acceptance: `claude-sonnet-4.6` is unknown at the baseline and, after normalization, resolves; a
genuinely unlisted id such as `totally-unknown-model-xyz` returns `candidates: []` or no field and still
`status: "unknown"`.

### WP4 — Description and documentation (S)

The `model_id` property description states: a catalog model id or alias, separators/case/provider prefix
normalized, unknown ids report candidates, and `cutoff_override` is the explicit fallback. Update
`docs/tool-matrix.md`, `docs/knowledge-delta-cutoffs.md`, and `architecture/evidence-workflow.md`.

### WP5 — Verification and live re-trial (S)

Run the focal suites, the canonical gate, and the 14-probe matrix; record the before/after status and date
for every probe in the closure record.

## Ordering and dependencies

WP1 and WP2 are independent. WP3 depends on WP1's normalization helper. WP4 follows both. WP5 last. The
regression that every currently-resolved matrix row returns the same date must land with WP1, before any
description change.

## Failure, timeout, and recovery semantics

- Normalization is local and cannot fail; an unusable input yields the same unknown envelope as today.
- A conflict never falls through to normalization: if the matched row is `unresolved_conflict`, the
  resolution reports conflicted rather than trying another spelling.
- Candidate generation is bounded to three and never performs I/O.

## Compatibility and migration

Additive response fields (`candidates`) and one new `status` value. The previous `unknown` value keeps its
meaning for genuinely unlisted ids. No schema, storage, or migration change.

## Required tests

- `knowledge_delta_brief`: a table-driven `model_id_spelling_matrix_preserves_published_and_derived_cutoffs` covering dotted,
  dashed, mixed case, provider-prefixed, `~`-prefixed, and `:free` ids.
- `knowledge_delta_brief`: `conflicted_model_reports_its_conflict_without_candidates`.
- `knowledge_delta_brief`: `unknown_model_reports_sorted_candidates_without_resolving_snapshot_ids`.
- `knowledge_delta_brief`: the per-variant field-equality assertions inside `model_id_spelling_matrix_preserves_published_and_derived_cutoffs` over the matrix rows.
- Negative control: a dated snapshot id is suggested but never auto-resolved.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Live re-trial: `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/` with the same 14-probe matrix.

## Documentation updates

- `docs/tool-matrix.md`: the `knowledge_brief` row states the resolution ladder, the conflicted status,
  and the candidate list.
- `docs/knowledge-delta-cutoffs.md`: how a caller's spelling reaches a row.
- `architecture/evidence-workflow.md`: the resolution ladder and its ordering.
- `CHANGELOG.md`: one entry under `### Changed`.

## Acceptance criteria

1. The spelling matrix resolves every variant of a listed model to the row's published or derived date,
   and the resolved date is identical to the canonical spelling's.
2. A conflicted model reports `status: "unresolved_conflict"`; a genuinely unlisted model keeps
   `status: "unknown"`.
3. An unresolved id carries at most three deterministic candidates, with no I/O and no fuzzy score.
4. No derived-cutoff field changes, and `provider_official` stays `false` for every derived resolution.
5. The advertised surface stays within 34,062 bytes full, 34,052 all-definitions, and under 22,114
   compact; any equality pin is re-measured, never raised as a ceiling.
6. `make check` is green and `planning-consistency` passes.

## Stop conditions

Stop and return a decision if:

- a normalization rule would resolve two different catalog rows for one input;
- the conflict status change would break a documented consumer of `status: "unknown"`;
- the description change cannot fit the surface cap without removing an existing required statement;
- the candidate list cannot be made deterministic from the bundled catalog alone.

## Closure evidence

- The five focused tests plus the existing knowledge-delta suites.
- `make check` with `GATE_EXIT:0`.
- The 14-row before/after matrix in the closure record.
- `plans/closure/mcp-tool-surface/016-status.md`.

## Handoff notes

Normalization is a fallback, never an override: recorded aliases and exact ids are checked first, and a
conflicted row must not be rescued by a different spelling. Do not add aliases to `catalog.json` to make
the matrix pass; the point is that the resolver does not depend on per-row alias completeness.

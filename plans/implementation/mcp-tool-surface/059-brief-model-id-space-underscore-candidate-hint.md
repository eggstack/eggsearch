# M059 — A Space or Underscore Model Spelling Gets No Near-Miss Candidate

Status: closed
Date: 2026-12-12
Owner: `knowledge_brief` model-id candidate hints
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `3ae90db` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`), clean working tree
Predecessor (closed, not reopened): M016 (near-miss repair), M019 (case-fold resolution). This plan extends the candidate list to the spellings resolution deliberately refuses.
Registered by: the 2026-12-12 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-12/trial-run/TRIAL.md` and probes `kb_space_unresolved`, `kb_underscore`, `kb_space_candidate`, `kb_near_miss_id`.

Why ready and not proposed: resolution already distinguishes a hint from a decision, and the candidate list is a hint. No normalization, precedence, or catalog row changes.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M059.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: a repair hint names a value the caller can act on.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a resolution outcome and a candidate spelling are different facts.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective. The advertised `model_id` description promises near-miss candidates, and the candidate list is the only repair a caller gets for an unresolved id; three spellings of two bundled models get none.

## Current implementation evidence at `3ae90db`

### A1 — the probes

| Probe | `model_id` | `status` | `candidates` | Bundled row |
|---|---|---|---|---|
| `kb_near_miss_id` | `claude-sonnet-5.4` | `unknown` | `["claude-sonnet-5"]` | `claude-sonnet-5` (`secondary_published`) |
| `kb_space_unresolved` | `gpt 5.5` | `unknown` | none | `gpt-5.5` (`verified`) |
| `kb_underscore` | `gpt_5.5` | `unknown` | none | `gpt-5.5` (`verified`) |
| `kb_space_candidate` | `claude sonnet 5.5` | `unknown` | none | `claude-sonnet-5-5` (`verified`) |

The three space/underscore probes are unresolved by design: the description says `Space/_ unresolved`, because `foo bar` may name a distinct model. The candidate list is not the resolution decision, and it is empty for exactly the spellings a model or a human writes most often.

### A2 — the code path

`model_id_normalization_candidates` (`src/core/knowledge_delta.rs:592`) folds case, swaps `.`↔`-`, strips `~`, `:free`, and a `/` prefix; it never touches a space or underscore. `Catalog::candidates` (`src/meta/knowledge_delta/catalog.rs:241-252`) offers a bundled `model_id` when its own candidate forms equal the input's forms or start with them, so a space or underscore form matches nothing.

### A3 — what a caller can do with the answer today

Nothing: the response carries the supplied spelling, `status: unknown`, and the empty-state reason. An agent must guess that `gpt 5.5` means `gpt-5.5`, and the guess is unverifiable from the response.

## Objective

1. When resolution stays unresolved and the supplied id contains a space or underscore run, the candidate list is computed over a hint-only spelling that maps each run to `-`, and over the `.`↔`-` forms of that spelling.
2. Hinting never resolves: `model_resolution.status` stays `unknown`, `model_id` and the cutoff fields stay empty for such an id, and no cutoff is derived.
3. A candidate is a bundled row's `model_id`, offered only when that row resolves, capped at three and ordered as today.
4. The near-miss list for a dash or dot spelling is unchanged.
5. The advertised `model_id` description states that a space or underscore spelling is unresolved but still yields candidate spellings.

## Non-goals

- Do not normalize a space or underscore for resolution, supplied-id trimming, or catalog lookup.
- Do not change the catalog manifest, the fold index, or the resolution ladder.
- Do not change the candidate order or cap for today's spellings.
- Do not add a new response field.

## Options considered

- **Hint over a dash-form spelling (chosen).** The candidate list is a hint; resolution keeps refusing the spelling, and the response keeps saying `unknown`.
- **Resolve a space-form spelling (rejected).** `foo bar` can name a distinct model, and M016/M019 settled that only separators and case fold.
- **Return the nearest row regardless of spelling (rejected).** A wrong row is worse than no hint, and the ladder would derive a cutoff from it.

## Invariants that cannot regress

- `status` stays `unknown` for a space or underscore spelling.
- No cutoff is resolved or derived from a hint.
- The existing candidate list for `claude-sonnet-5.4` keeps its value.
- The advertised surface is re-pinned with the measured delta, never silently moved.

## Expected production changes

- `src/core/knowledge_delta.rs`: the hint-only spelling helper beside `model_id_normalization_candidates`.
- `src/meta/knowledge_delta/catalog.rs`: the candidate query over the hint spellings.
- `src/mcp/tools/knowledge_brief.rs`: the advertised `model_id` description.
- Tests: unit tests for the hint spellings and the candidate list; one end-to-end probe in `tests/knowledge_delta_brief.rs`.
- Docs: `docs/tool-matrix.md:13`, and the M054 surface pin in `tests/support/advertised_surface.rs` plus `tests/mcp_schema_slimming.rs:650`.

## Migration and compatibility

Additive: a previously empty candidate list gains rows; no field changes type and no resolved value changes.

## Ordered work packages

1. **WP1 — Hint spelling.** Derive the hint spellings from the supplied id (each space or underscore run becomes `-`, then the `.`↔`-` forms), leaving resolution untouched.
2. **WP2 — Candidate query.** Run the existing candidate query over the hint spellings when the direct query yields none, keeping the cap and order.
3. **WP3 — Tests.** A space spelling and an underscore spelling each name the bundled row; the resolved `status` stays `unknown`; the dash near miss is unchanged.
4. **WP4 — Description and surface.** State the hint behaviour in the `model_id` description and re-pin the advertised surface with the measured delta.
5. **WP5 — Mutation.** Remove the hint spellings; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Static guards and docs to update

- `tests/support/advertised_surface.rs` and `tests/mcp_schema_slimming.rs`: the re-measured surface bytes and SHA-256.
- `docs/tool-matrix.md:13`; `docs/test-inventory.md` when the test counts change.

## Acceptance criteria

1. `gpt 5.5`, `gpt_5.5`, and `claude sonnet 5.5` each report `status: unknown` with at least one candidate naming the bundled row.
2. The same responses carry no `model_id`, no `cutoff_date`, and no derived basis.
3. `claude-sonnet-5.4` keeps `["claude-sonnet-5"]`; a dash or dot spelling resolves exactly as today.
4. The surface pin test passes with the re-measured figure.
5. `make check` exits 0.

## Stop conditions

- If the hint spelling also matches an ambiguous folded key, offer the colliding spellings as the candidate list already does and record the case; do not pick one.
- If a hint candidate would resolve to a conflicted row, keep offering it as a spelling only; the row's own status stays the caller's to discover.

## Required closure evidence

- The four probe payloads and the re-measured surface figures.
- The mutation failure and reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-12/m059/`.
- The closure record plus the registry and addendum rows.
# M011 — Catalog Validation Parity and Documentation Guard

Status: closed
Date: 2026-12-02
Subsystem: knowledge-delta research
Milestone class: polish (validation parity, guard coverage, build wiring)
Baseline: commit `42b3bfb` on `release/v0.4.5`
Corrects: M009 (closed on `a7cc189`), closure `plans/closure/knowledge-delta/009-status.md`.
M009 is not reopened and none of its acceptance criteria is withdrawn. Its closure record is
annotated in place under WP1.
Closure: `plans/closure/knowledge-delta/011-status.md`

Decision authority: accepted ADR-0029 Decision 2 (build-time refresh permitted; runtime metadata
fetching stays out of scope), ADR-0020 as amended, ADR-0021, and `plans/003-planning-process.md` §7.
References: `plans/implementation/knowledge-delta/009-catalog-fact-coverage-and-build-time-sync.md`;
`plans/closure/knowledge-delta/009-status.md`;
`src/meta/knowledge_delta/catalog.rs`; `src/meta/knowledge_delta/catalog.json`;
`tests/knowledge_delta_catalog.rs`; `packaging/sync-knowledge-cutoffs.py`;
`packaging/check-contract.sh`; `Makefile`.

## Objective

Make the catalog's conflict rule, its documentation guard, and its build wiring say what they do.

M009's catalog is sound: the shipped manifest is valid, the tier counts are measured and recorded,
the generator is reproducible, and the freshness gate works. Three things around it are weaker than
they read — a rule that is narrower than the plan's wording and only partly disclosed, a guard that
does not assert two of the table's seven columns, and a build wiring that duplicates a command
instead of invoking the target that owns it.

## Current implementation evidence

Measured 2026-12-02 against the working tree at `42b3bfb`.

### F1 (medium) — the conflict rule the code enforces is narrower than the plan's wording, and only
one row's narrowing is disclosed

M009's plan P1 said an `unresolved_conflict` note must record both competing values *and* both
URLs. The code enforces `dated_value_count(&entry.note) < 2`
(`src/meta/knowledge_delta/catalog.rs:393-396`), where `dated_value_count`
(`src/meta/knowledge_delta/catalog.rs:644-658`) counts dated windows in the note. It does not count
URLs at all.

The narrowing is safe to record and unsafe to enforce. Measured over the shipped manifest: all 72
`unresolved_conflict` rows carry exactly one URL, because both competing values come from provider
namespaces inside a single models.dev document — M009's own Deviation 1. A rule requiring two URLs
would reject every shipped conflict row and the shipped manifest would fail its own validator. The
dated-value rule the code does enforce is satisfied by all 72 rows: 59 carry two dated values, 11
carry three, and 2 carry four.

`009-status.md` § Deviations 1 discloses the one-URL case for `deepseek-v4-pro`. That the URL
count was never enforced at all — so the plan's rule and the enforced rule differ — is not recorded
anywhere, and a reader of the record would take the plan's wording for the enforced one.

### F2 (medium) — the documentation guard does not assert two of the table's seven columns

`tests/knowledge_delta_catalog.rs:676-762`, in
`the_generated_documentation_matches_the_bundled_table`, parses the generated coverage block and
asserts `cells[0]` (model id), `cells[1]` (cutoff), `cells[2]` (precision), `cells[3]` (cutoff
origin) and `cells[6]` (status), plus the published-row count and the row and tier counts in the
block header. It does not assert `cells[4]` (corroboration) or `cells[5]` (release date).

The corroboration column is the tier label — `official_confirmed`, `secondary_agreement`,
`secondary_single` — and it is the column that separates a corroborated secondary row from a
single-source one. A renderer that dropped the label, or that rendered `secondary_agreement` as
`secondary_single`, would pass the guard, and the row's corroboration would then differ between
the documentation and the manifest with nothing failing.

### F3 (low) — the build wiring duplicates the command instead of invoking the target that owns it

`Makefile:41-42` defines `catalog-verify` as `python3 packaging/sync-knowledge-cutoffs.py --check`,
and its comment says "Runs inside `packaging-check` too".
`packaging/check-contract.sh:23` runs `python3 "$root/packaging/sync-knowledge-cutoffs.py" --check`
directly. The comment is accurate today, but only because the command was written twice:
`check-contract.sh` does not invoke the `catalog-verify` target, so the two can drift and a change
to the target's command would not reach the gate.

### Why the original verification missed each finding

F1 was verified in the direction that mattered for the acceptance target. The criterion the conflict
rule exists to protect is that neither competing value is chosen and both are visible, and that
property was verified end to end. The rule's *wording* was compared with the plan only where the
two had to agree for the manifest to be valid, so a rule that was narrower than the plan's wording
did not read as a failure. The one-URL disclosure was written about a single row, which is a
different statement from "the URL count is not part of the enforced rule".

F2's guard was written to compare the columns that decide resolution — the model id, the date, the
precision, the origin, the status. Those are the columns a caller uses to decide whether a model
resolves. The two label columns carry provenance rather than resolution, so they were never in
scope for the guard, and the fact that the table renders them at all made that look complete.

F3 is an ordering artifact. The packaging check was written before the Make target existed, so when
the target was added it was placed next to the call rather than in place of it. Nothing compared
the two, and the Makefile comment was written to describe the intent rather than the mechanism.

## Contract and invariants

- The shipped manifest stays valid. No row is added, removed, or re-graded. The tier counts — 11
  `verified`, 118 `secondary_published`, 72 `unresolved_conflict`, 499 `no_published_cutoff` —
  and the 129 rows that resolve from a published value do not change.
- The conflict rule stays a dated-value rule. Two URLs are not required, and the validator is not
  changed to require them.
- No published cutoff value changes and no `verified` row is re-graded.
- The generator stays offline in every gate. `catalog-sync` remains a maintainer action outside
  `check`.
- The generated documentation block and the bundled table keep agreeing.
- The validation rule, the documentation guard, and the build wiring are one story: each says what
  the other two do.

## Work packages

### WP1 — Record the conflict rule as it is enforced (P1, M)

- Annotate `plans/closure/knowledge-delta/009-status.md` § Deviations with a second deviation
  stating that the enforced conflict rule is "the note records at least two dated values", not "the
  note records both URLs", with the citations to `src/meta/knowledge_delta/catalog.rs:393-396` and
  `dated_value_count` at `:644-658`.
- Record the measurement: all 72 shipped `unresolved_conflict` rows carry exactly one URL, so
  enforcing a two-URL rule would reject the shipped manifest, and the dated-value rule is satisfied
  by all 72.
- Annotate rather than rewrite: M009's acceptance matrix, its candidate, and its recommendation are
  untouched, and the correction is listed in M011's closure record under § Deviations. This is the
  same in-place record correction M069 applied to M064's record and M070 applied to M063's and
  M066's records.
- The validator's rule is not changed.

Acceptance: the closure record states the enforced rule, the plan's wording, and why the plan's
wording is not the enforced rule; the validator is byte-identical.

### WP2 — Extend the documentation guard to the label columns and the tier counts (P1, M)

`tests/knowledge_delta_catalog.rs::the_generated_documentation_matches_the_bundled_table` must
assert, for every documented row:

- `cells[4]`, the corroboration label, against the manifest's `corroboration` value, with the
  same rendering the generator uses for a row that has none.
- `cells[5]`, the release date, against the manifest's `release_date`, with the same rendering for
  an absent value.
- The per-tier counts in the block header — `verified`, `secondary_published`,
  `unresolved_conflict`, `no_published_cutoff` — against the manifest, not only the total row
  count and the verified count.

The guard must not re-use the generator's formatting helper to build its expectation, or it becomes
the tautology M009's Deviation 8 warns about: two independently written renderers have to agree. The
expectation is built from the manifest, and the renderer is the Python one.

Acceptance: a renderer that drops the corroboration label, that renders `secondary_agreement` as
`secondary_single`, that omits a release date, or that miscounts a tier fails the guard.

### WP3 — Invoke the target that owns the command from the packaging check (P2, S)

`packaging/check-contract.sh:23` runs the `--check` command directly. Replace it with an
invocation of the `catalog-verify` target, and correct the `Makefile:41-42` comment to say that
the packaging check runs the target rather than that the target also runs in the packaging check.

- The target must remain runnable from the repository root, must keep the same offline behavior, and
  must keep the same failure output, so an operator who runs `make catalog-verify` sees what the
  gate saw.
- `check-contract.sh` is invoked from `Makefile:32` and from
  `.github/workflows/release-drift.yml:43`, so the invocation must not assume the caller's working
  directory: it must name the repository root explicitly.
- No new file is added under `packaging/`, so `packaging/release-inputs.txt` and the packaging
  guards do not change.

Acceptance: the packaging check fails when the manifest or the coverage table is stale, and the
failing output names the same thing it names today; changing the `catalog-verify` target's command
changes what the gate runs.

## Ordering and dependencies

WP1, WP2 and WP3 are independent of each other.

Dependencies: hard — none. Interface — M009 (closed), M008 (closed), ADR-0029 (accepted).

## Verification

```bash
cargo test --locked --all-features --test knowledge_delta_catalog
cargo test --locked --all-features --test knowledge_delta_brief
python3 packaging/sync-knowledge-cutoffs.py --check
python3 packaging/check-planning-consistency.py
python3 packaging/check-catalog-freshness.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- The closure record states the enforced conflict rule, the plan's wording, the measurement that
  made the two differ, and the fact that enforcing the plan's wording would reject the shipped
  manifest.
- The documentation guard asserts the corroboration column, the release-date column, and the
  per-tier counts, and fails when the renderer and the manifest disagree on any of them.
- The packaging check runs the `catalog-verify` target, and the Makefile comment says so.
- The shipped manifest's tier counts and published values are unchanged, and
  `python3 packaging/sync-knowledge-cutoffs.py --check` still exits 0.
- No runtime network, no new tool, argument, preset, provider, or default change.
- `make check` passes on the candidate.

## Stop conditions and non-goals

Stop and register a decision if extending the guard would require the expectation and the renderer to
share a helper, if the packaging check cannot invoke the target without a new dependency in the
release workflow, or if correcting the record would require changing a measured number rather than
stating it.

This milestone does not change the validator's rule, does not require two URLs in a conflict note,
does not re-grade a row, does not change a published value, does not add a file under `packaging/`,
and does not touch the generator's network path.

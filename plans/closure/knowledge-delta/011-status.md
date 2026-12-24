# M011 — Catalog Validation Parity and Documentation Guard — Closure Evidence

Status: closed

## Source plan and roadmap

Source plan: `plans/implementation/knowledge-delta/011-catalog-validation-parity-and-documentation-guard.md`

Roadmap: `plans/subsystems/knowledge-delta-roadmap.md` M011

## Repository baseline reviewed

Repository baseline reviewed: `f8be9e1` on `release/v0.4.5`; the worktree was clean at task start. The source plan records its earlier measured baseline as `42b3bfb`.

## Implementation commits

Implementation commit: `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01` — the merged candidate that carries M011's implementation. This worker was instructed not to commit or push; the integrating parent committed the tree.

## Executive finding

M011 is complete. The M009 closure now states the validator's actual dated-value rule and the shipped-manifest measurement, without changing validator behavior. The documentation parity guard independently checks both label columns and all four tier counts from the manifest. Packaging now invokes the owning Make target with an explicit repository root, so the caller's working directory is irrelevant.

## Requirement-to-evidence matrix

| Finding / work package | Evidence | Result |
|---|---|---|
| F1 / WP1 — document validator rule and measurement | `plans/closure/knowledge-delta/009-status.md:208-216`; read-only validator references `src/meta/knowledge_delta/catalog.rs:393-396,644-658` | The added second conflict-note deviation says the enforced rule is at least two dated values, not two URLs. All 72 shipped `unresolved_conflict` rows have exactly one URL; all 72 pass the dated-value rule (59 with two dates, 11 with three, 2 with four). The validator remains byte-identical. |
| F2 / WP2 — close documentation parity gaps | `tests/knowledge_delta_catalog.rs:689`; shipped manifest `src/meta/knowledge_delta/catalog.json`; renderer behavior `packaging/sync-knowledge-cutoffs.py:380-405` | The guard compares `cells[4]` and `cells[5]` for each manifest row. Missing corroboration and release dates expect `-`, matching the renderer. Header expectations for `verified`, `secondary_published`, `unresolved_conflict`, and `no_published_cutoff` are derived from `Catalog::embedded()`, not the Python formatting helper. |
| F3 / WP3 — invoke the command-owning target | `packaging/check-contract.sh:23`; `Makefile:40-42` | The packaging script calls `make -C "$root" catalog-verify`; the Makefile comment identifies the packaging check as the caller. No packaging file was added. Running the target from `/tmp` passed. |

## Production implementation evidence

Only packaging wiring changed: `packaging/check-contract.sh` now invokes `catalog-verify` with `-C` set to the script-computed root. The Makefile remains the owner of the offline Python command. `src/meta/knowledge_delta/catalog.rs` was not edited and `git diff --quiet -- src/meta/knowledge_delta/catalog.rs` exited 0. No manifest, cutoff value, validation behavior, runtime network path, or public contract changed.

## Verification executed

Commands were run from the assigned worktree root unless a different working directory is shown.

| Exact command | Result |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all` | Passed; exit 0. |
| `git diff --check` | Passed; exit 0. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_catalog` | Passed; 34 passed, 0 failed, 0 ignored. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_brief` | Passed; 25 passed, 0 failed, 0 ignored. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test property_knowledge_delta` | Passed; 11 passed, 0 failed, 0 ignored. |
| `python3 packaging/sync-knowledge-cutoffs.py --check` | Passed; manifest and generated coverage table are current. |
| `cd /tmp && make -C /Users/davidbowman/projects/eggsearch/.worktrees/feat-auto-20261126-82ca75e6 catalog-verify` | Passed from outside the repository; target reports manifest and coverage table current. |
| `git diff --quiet -- src/meta/knowledge_delta/catalog.rs` | Exit 0; validator file is unchanged. |

Full `make check` gate on the merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`: run by the integrating parent on the merged tree of all five correctives. PASS — exit 0; 105 test binaries reported `test result: ok` and 0 reported `test result: FAILED`; 6811 tests passed and 32 were ignored across the aggregate run; `repo-hygiene: ok`; `planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`. The gate ran with `RUSTUP_TOOLCHAIN=1.89.0`. This line was written after that gate; the closure commit re-gates the final tree and records that result in its commit message.

## Invariant review

All 72 conflict rows remain explicit non-resolving dispositions. The validator still enforces the shipped dated-value condition and does not require two URLs. The generated documentation remains offline and its expected values come from the manifest. Packaging target invocation is rooted independently of the caller's current directory.

## Failure and recovery review

All final focused tests, generator verification, and the out-of-directory Make target passed. No M011 validation failure remains. The full aggregate gate was not run by this worker, per assignment.

## Migration and compatibility review

No row, tier, cutoff value, validator rule, tool, argument, default, or runtime response changed. The test and packaging edits are compatible with the shipped manifest and release gate.

## Security review

The generator remains in offline `--check` mode. The packaging script invokes the existing Make target only; no network operation, new dependency, secret access, or expanded privilege was introduced.

## Documentation and operations

M011's implementation plan is marked closed. M009's closed record is annotated in place with the measured rule discrepancy. Operators can run `make catalog-verify` from any caller directory through the packaging script's explicit `-C` root. No file was added under `packaging/`.

## Deviations

M009's closed record was annotated in place under WP1: a second deviation in
`plans/closure/knowledge-delta/009-status.md` § Deviations states that the enforced conflict rule
is "the note records at least two dated values", not "the note records both URLs", and records the
measurement that made the two differ. This textual annotation does not reopen M009; its acceptance
matrix, candidate, and recommendation were left unchanged. The validator was not changed to
require two URLs, and no measured number was revised.

## Known limitations

The original M009 wording about two URLs remains in its source plan, but the closed record now
explicitly documents the enforced dated-value rule and why it is safe not to enforce two URLs: all
72 shipped `unresolved_conflict` rows carry exactly one URL and all 72 satisfy the dated-value rule.
No validator change is warranted by this corrective. The documentation guard compares against the
shipped manifest, so a deliberate catalog refresh requires an explicit guard update, which is the
point.

## Unresolved findings by severity

- Critical: none.
- High: none.
- Medium: none.
- Low: the original M009 wording about two URLs remains in its source plan, but the closed record now explicitly documents the enforced rule and why it is safe not to enforce two URLs. No validator change is warranted by this corrective.

## Roadmap disposition

M011's corrective work is complete. The roadmap status promotion landed with M073's registry promotion in the closure commit: the knowledge-delta roadmap row reads `closed` and links `plans/closure/knowledge-delta/011-status.md`.

## Registry updates

The M011 roadmap and registry promotions landed with M073's registry promotion; the registry milestone row links this record at `plans/closure/knowledge-delta/011-status.md`.

## Recommendation

Accept M011 as closed on merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`, with the
merged-candidate aggregate gate recorded above. The enforced conflict rule, the documentation guard
coverage, and the build wiring now say what they do, and the two-URL narrowing is recorded rather
than enforced because all 72 shipped conflict rows carry exactly one URL.

# M016 — Packaging and release-tooling comment sweep

Status: closed
Date: 2026-12-22
Owner: the packaging and release-tooling comment layer
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `a75aae72696a5b29203e0bbb5ce724e84d0d2e01` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (closed, not reopened): M015 (no-mock build parity and curated-minimal inline comments). This milestone adds no dependency, workflow, or guard-scope change; it does not reopen M001–M015.
Registered by: the 2026-12-22 maintainer request to sweep the comments in the packaging and release-tooling scripts as well, after M015 reduced the Rust tree.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M016, in the roadmap's `§3 Polish / maintenance` band.

## Long-term requirements

- `plans/000-long-term-specification.md` `9`: the repository's own gates are part of the specification.
- `plans/002-long-term-roadmap.md`: repository quality gates must be reproducible on a clean checkout.
- `plans/003-planning-process.md` `§2.5, §7`: corrective work is a new plan; retained observations are cited.

## Applicable ADRs

None. This milestone touches no dependency, browser, artifact, tool-surface, or transport decision, and it edits no producer-owned file. ADR-0006 and ADR-0031 are unaffected: no engine, parser, provider, or harness adapter changes.

## Primary class

Polish on the maintainability boundary. No capability, no invariant change, no new user-visible behaviour, and no change to any check's verdict.

## Objective

Reduce the inline comment layer of the packaging and release tooling to a minimal set, under the M015 policy: every surviving comment must carry information the code itself does not.

## Explicit non-goals

- No change to any check's logic, assertion, threshold, error message, or exit code. The sweep touches comments only.
- No removal or rewrite of a shebang. `#!/usr/bin/env bash` is a kernel interpreter directive, not a comment, and every one of the eight is preserved byte-identically.
- No edit to `release/eggpack/`, which is the producer authority, or to `.github/workflows/release-eggpack.yml`, which Eggpack generates. The generated workflow holds no inline comment.
- No edit to the archived evidence fixtures under `plans/closure/**/evidence/`, which are retained historical artifacts.
- No removal of a comment that states an invariant, a bound, a rationale, a security or trust property, an ordering constraint, an external specification, a producer-provenance fact, or a fact the reader cannot derive from the code.
- No edit to user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`).
- No edit to a closed M001–M015 plan or closure record.
- No new dependency, no new build script, no new guard, no new test harness.

## Scope

The maintainer request named the packaging shell and PowerShell scripts. The same comment layer in the packaging Python tools and in the hand-maintained release-provenance workflow is the same class of code and is swept with it, so the packaging and release-tooling family is covered in one pass rather than leaving 44 of its 74 comment lines behind. This is disclosed here and in the closure record because it is a deliberate widening of the named scope.

In scope: the prose comment lines of `packaging/*.sh`, `packaging/*.py`, and `.github/workflows/release-provenance.yml`.

Out of scope: the Rust tree (M015), the producer-owned `release/eggpack/` tree, the generated `.github/workflows/release-eggpack.yml`, the archived evidence fixtures under `plans/closure/**/evidence/`, and every file that holds no prose comment.

## Current implementation evidence at `a75aae7`

### A1 — the census

A whole-family census of prose comment lines, excluding shebangs, counted 74 lines across 8 files:

| File | Prose comment lines | Blocks |
|---|---|---|
| `packaging/check-contract.sh` | 25 | 6 |
| `packaging/release-validate.sh` | 5 | 1 |
| `packaging/expected_release_assets.py` | 1 | 1 |
| `packaging/sync-knowledge-cutoffs.py` | 9 | 3 |
| `packaging/verify-staged-release.py` | 5 | 4 |
| `packaging/gen-release-workflow-shape.py` | 2 | 1 |
| `packaging/validate-armv7-candidate.py` | 11 | 5 |
| `.github/workflows/release-provenance.yml` | 16 | 2 |
| **Total** | **74** | **23** |

Eight further matches are shebangs, one per shell script, and are not comments. The three PowerShell scripts, the other nine packaging Python tools, `scripts/*.py`, and `bindings/python/**` hold no prose comment at all, so the family is fully covered by the eight files above.

This set is denser in load-bearing rationale than the Rust tree M015 swept: the release path's security rationale, its producer-provenance notes, and its policy invariants are stated in prose because the code cannot. The expected reduction is therefore materially smaller than M015's, and a comment is kept whenever it carries one of those facts.

### A2 — the safety facts that bound the sweep

- No packaging check hashes, digests, or pins any file in the sweep set. `check-workflow-pins.py` pins third-party action digests, not file contents.
- `packaging/check-contract.sh` strips comment lines from `release-provenance.yml` before its structural assertions, by the design its own comment records, so removing a comment from that workflow can neither satisfy nor trip an assertion.
- The one write permission in the release path, `contents: write` in the provenance workflow's `attest` job, is justified in prose that the code cannot carry. That justification is kept, and so is the matching invariant on the checking side in `check-contract.sh`.
- The producer authority is untouched: `release/eggpack/` and the generated `.github/workflows/release-eggpack.yml` are not in the sweep set, and both are byte-identical to the baseline extract.
- Every changed line is a comment or a blank line. No executable line changes in any file.

## Invariants that cannot regress

- Every check keeps its verdict, its error message, and its exit code.
- All eight shebangs survive byte-identically.
- The `contents: write` justification in the provenance workflow survives, and so does the matching behavioural invariant in `check-contract.sh`.
- The producer authority and the generated workflow are untouched, byte-identical to the baseline extract.
- `release/eggpack/` and `plans/closure/**/evidence/` are untouched.
- The MCP surface stays at nine advertised tools plus three compatibility aliases; no provider, engine, parser, capability flag, or adapter ID changes.
- No new dependency; `deny.toml` and the lockfile are untouched.
- Every comment that states an invariant, bound, rationale, security property, ordering constraint, producer provenance, or external reference survives.

## Expected changes

- **Curated comment sweep.** Every prose comment line in the sweep set is judged against the M015 policy. Comments that only label a block, enumerate values the repository already states, or restate the assertions below them are deleted. Comments that carry a rationale, an invariant, a policy, a security property, a precedence rule, or a provenance fact are kept, and are compressed to their informative core where they also carry a restatement.
- **No behaviour change.** No executable line changes in any file. The diff contains comment lines and blank lines only.

## Migration and compatibility effects

None. Comment text carries no behaviour in shell, Python, or YAML, and no check reads the text of a comment it governs.

## Ordered work packages

1. **Sweep the shell scripts.** `packaging/check-contract.sh` and `packaging/release-validate.sh`, preserving the shebangs.
2. **Sweep the packaging Python tools.** `packaging/expected_release_assets.py`, `packaging/sync-knowledge-cutoffs.py`, `packaging/verify-staged-release.py`, `packaging/gen-release-workflow-shape.py`, and `packaging/validate-armv7-candidate.py`.
3. **Sweep the provenance workflow.** `.github/workflows/release-provenance.yml`, keeping the `contents: write` justification.
4. **Verification.** A shell and Python syntax check, the shebang census, the comment recount, the packaging contract check, and the canonical gate.
5. **Closure.** The closure record, and the registry, roadmap, and overview rows.

## Verification commands

```bash
grep -cE '^#!' packaging/*.sh
bash -n packaging/*.sh
python3 -m py_compile packaging/*.py
python3 -c "import yaml,sys; yaml.safe_load(open('.github/workflows/release-provenance.yml'))"
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
./packaging/check-contract.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and documentation updates

- No guard is added or removed. `tests/static_guards.rs` keeps its guard set.
- `plans/registry.md`, `plans/subsystems/repository-hardening-roadmap.md`, and `plans/implementation/repository-hardening/000-overview-and-sequencing.md` are updated for the new milestone.
- No user-facing documentation changes: the README, `docs/`, and the Python README mirror are untouched.

## Acceptance and stop conditions

Accepted when, on one candidate tree:

1. `make check` exits 0.
2. `bash -n packaging/*.sh` and `python3 -m py_compile packaging/*.py` succeed, and the provenance workflow still parses as YAML.
3. All eight shebangs survive byte-identically.
4. The prose comment count falls, and every surviving comment carries information the code does not.
5. The diff contains no changed executable line in any file.
6. The producer tree and the generated workflow are byte-identical to the baseline extract.

Stop conditions: any failure of the gate, any change in a check's verdict, or any evidence that a deleted comment carried a bound, an invariant, a rationale, a security property, or a producer-provenance fact.

## Required closure evidence

The canonical gate log, the packaging contract check log, the before and after comment census, and the retained census script, all under `~/eggsearch-evidence/2026-12-22/code-quality/packaging-comments/`.

## Deferred work

- **Rustdoc and module docs.** 8,480 rustdoc lines and 945 module-doc lines are API documentation rather than inline comments. M015 deferred them and this milestone does not reopen that decision.
- **Producer-owned trees.** `release/eggpack/` and the generated workflow are the producer authority and are not swept; the generated workflow holds no inline comment.
- **Archived evidence fixtures.** The Python files under `plans/closure/**/evidence/` are retained historical artifacts and are not swept.
- **YAML comments in the remaining workflows.** The other eight workflows under `.github/workflows/` hold no comment at all.

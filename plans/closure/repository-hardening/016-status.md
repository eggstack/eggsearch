# M016 Packaging and Release-tooling Comment Sweep — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/016-packaging-and-release-tooling-comment-sweep.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M016, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M016

Implementation: `4ff4bd3` (M016). The commit carries this milestone alone on base `a75aae72696a5b29203e0bbb5ce724e84d0d2e01` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR governs comment hygiene in the packaging tooling, so the rule is recorded in the plan and the owning roadmap. ADR-0006 and ADR-0031 are unaffected: no engine, parser, provider, browser, artifact, tool-surface, or harness adapter changes, and the producer-owned release tree is untouched.

## What changed

Eight files: `packaging/check-contract.sh`, `packaging/release-validate.sh`, `packaging/expected_release_assets.py`, `packaging/sync-knowledge-cutoffs.py`, `packaging/verify-staged-release.py`, `packaging/gen-release-workflow-shape.py`, `packaging/validate-armv7-candidate.py`, and `.github/workflows/release-provenance.yml`. The prose comment count falls from 74 to 55, a net −19, and the block count from 23 to 18. Every changed line is a comment or a blank line. No executable line changes in any file.

### Scope

The maintainer request named the packaging shell and PowerShell scripts. The sweep was widened to the packaging Python tools and to the hand-maintained release-provenance workflow, so the packaging family is covered in one pass rather than leaving 44 of its 74 comment lines behind. The widening is disclosed in the plan's Scope section, in the registry milestone row, and here.

The three PowerShell scripts the request named hold no prose comment at all, so there was nothing to sweep in them. `packaging/install.ps1`, `packaging/release-smoke.ps1`, and `packaging/test-install.ps1` contain zero whole-line comments and no `<# #>` block comments; the only `#` in any of them is the `'#!/bin/sh'` string literal written into a generated wrapper at `packaging/test-install.ps1:110`, which is data rather than a comment. The named scope is therefore fully covered rather than partly skipped. The same holds for the six shell scripts outside the sweep set, the nine packaging Python tools outside the sweep set, `scripts/*.py`, and `bindings/python/**`.

The producer-owned trees are untouched: `release/eggpack/` and the generated `.github/workflows/release-eggpack.yml` are not in the sweep set, and the generated workflow holds no inline comment. The archived evidence fixtures under `plans/closure/**/evidence/` are not swept.

### What was deleted

Five blocks were deleted outright because they only labelled the assertions below them or restated values the repository already states.

- `packaging/check-contract.sh` — the three-line header over the generated-workflow assertions. It labelled the group, and it claimed the check asserts "every public asset name", which the code does not do: the block that follows records that public asset names resolve at run time, so the label overstated the check.
- `packaging/verify-staged-release.py` — three labels, over the digest-and-size loop, the checksum-pair loop, and the wrapper-bytes loop. Each restated the assertion its own loop makes.
- `packaging/validate-armv7-candidate.py` — the two-line label over `ARM_LOADER` and `ARM_LIBRARY_PATH`. The constant names and their values already say what they are.

### What was compressed

Four blocks were compressed to their informative core.

- `packaging/release-validate.sh` — the rationale for deriving the inventory from the distribution contract rather than the frozen consumer mirror is kept; the three-line enumeration of the post-cutover 19-file inventory that followed it is not, because the count and the composition live in `packaging/expected_release_assets.py` as `EXPECTED_COUNT` and the three constant tuples, so the enumeration was a snapshot of another file that could go stale.
- `packaging/verify-staged-release.py` — "The manifest is Eggpack's final-bytes evidence" is kept; the three requirements it listed are the checks immediately below it.
- `.github/workflows/release-provenance.yml` — both blocks are kept and compressed. The header keeps what the workflow's steps cannot say: that it never mutates release state, that publication stays a separate human action, and why it is a separate workflow from the Eggpack-generated writer. The `contents: write` justification keeps the GitHub 404 behaviour for draft releases, its consequence for a read-scoped token, and the fact that the write scope is consumed solely by token read-access level, never by mutation.

### What was kept

Eighteen blocks survive: fourteen unchanged and four compressed. All eighteen carry information the code does not: the producer-authority rationale in `check-contract.sh`, the reason triple coverage is the meaningful assertion, the dispatch-only trigger rule and the tag-push race it prevents, the provenance workflow's behavioural invariant and the job-scoped write-scope rule, the reason the structural assertions strip comment lines first, the producer-evidence provenance in `expected_release_assets.py`, the three cutoff-retention rationales in `sync-knowledge-cutoffs.py`, the deliberate non-sorted selection order in `gen-release-workflow-shape.py`, the digest-pinning policy, the glibc hard floor, and the ELF machine-number mapping in `validate-armv7-candidate.py`.

Eight shebangs are not comments: `#!/usr/bin/env bash` is a kernel interpreter directive. All eight survive byte-identically.

Two trailing annotations are not prose and survive: the `# noqa: E402` directive in `packaging/verify-staged-release.py`, and the `# v4.2.2` version tags beside the pinned action digests in the provenance workflow. The pin checker strips a trailing comment before it reads a `uses:` value, so those tags are a provenance annotation rather than a requirement, and they name the version that a bare digest does not carry.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| The packaging family's prose comments are reduced to their informative core | 74 to 55 prose comment lines across eight files; the retained census is `census-before.txt` and `census-after.txt` |
| No executable line changes | The diff over the sweep set contains zero changed lines that are not a comment or a blank |
| Every shebang survives | All eight are byte-identical to the baseline extract |
| The producer authority is untouched | `release/eggpack/` and `.github/workflows/release-eggpack.yml` are not in the diff and are byte-identical to the baseline extract |
| The release path keeps its publishing boundary | The provenance workflow's `contents: write` justification is kept, and the packaging contract check still passes |
| The generated workflow still ships the default feature set | The guard that reads the generated release workflow still passes |
| The PowerShell scope the request named is covered, not skipped | The three `packaging/*.ps1` scripts hold zero prose comment lines and no block comments |

Met by `fn default_features_ship_pdf_and_browser` in `tests/static_guards.rs` for the guard that reads the generated release workflow and asserts that release builds ship the default feature set.

Met by `fn macos_arm64_workflows_use_supported_runner_label` in `tests/egress_qualify_contract.rs` for the guard that reads the release-path workflows and asserts their runner labels.

## Tests and verification

| Check | Result |
|---|---|
| `grep -cE '^#!' packaging/*.sh` | 8 shebangs, byte-identical to the baseline |
| `bash -n packaging/*.sh` | ok |
| `python3 -m py_compile packaging/*.py` | ok |
| YAML parse of `.github/workflows/release-provenance.yml` | ok |
| `python3 packaging/check-workflow-pins.py` | ok (9 workflow files) |
| `python3 packaging/check-planning-consistency.py` | ok |
| `./packaging/check-repo-hygiene.sh` | ok |
| `./packaging/check-contract.sh` | ok |
| Prose-comment census of `packaging/*.ps1` | 0 prose comment lines across 3 scripts; no block comments |
| `make check` | GATE_EXIT: 0 (105 test targets; 7,327 passed, 0 failed, 32 ignored), run on the implementation tree, on the pushed tip `d4d46f8`, on the closing tip, and on the tree carrying the producer-drift correction; logs `gate-m016-final.log`, `gate-m016-pushed.log`, `gate-m016-closing.log`, and `gate-m016-correction-final.log` |
| `make producer-drift` | passes with the pinned Eggpack CLI: `ci check: match (75695 bytes)`, `git diff --exit-code` over the producer tree and the generated workflow is clean, and both regenerated files are byte-identical to the committed files by SHA-256; logs `producer-drift.log` and `producer-drift-rerun.log` |

The canonical gate was run four times on this milestone. The first run covered the implementation tree after the record corrections, the second the pushed implementation tip `d4d46f8`, the third this milestone's closing tip, and the fourth the tree carrying the producer-drift correction recorded below. Each run reports the same totals, because the commits after the implementation commit change prose in the planning records only and no executable line.

## Retained evidence

Under `~/eggsearch-evidence/2026-12-22/code-quality/packaging-comments/`:

- `verify-m016.log` — the verification battery and the first canonical gate, with an `EXIT_` marker per step.
- `gate-m016-final.log` — the canonical gate on the implementation tree, after the record corrections.
- `gate-m016-pushed.log` — the canonical gate on the pushed implementation tip `d4d46f8`.
- `gate-m016-closing.log` — the canonical gate on this milestone's closing tip.
- `census.py` — the prose-comment counter.
- `census-before.txt` and `census-after.txt` — the per-file counts.
- `sweep-manifest.txt` — every changed comment line with its operation.
- `manifest.py` — the manifest generator.

The baseline is a `git archive` extract of `a75aae7` at `/tmp/m016-baseline`.

Under `~/eggsearch-evidence/2026-12-22/code-quality/eggpack-pinned-revision/`:

- `install-pinned.log` — the `cargo install` of the pinned Eggpack revision, with the replaced package line.
- `producer-drift.log` — the `make producer-drift` run with the pinned CLI, with the pre-run and post-run SHA-256 of both generated files.
- `gate-m016-correction-final.log` — the canonical gate on the tree carrying the producer-drift correction.
- `producer-drift-rerun.log` — the same target re-run on the corrected tree.
- `old-cli-drift-evidence.log` — the pre-alignment CLI identified by SHA-256, its generated output, its `ci check` verdict against the committed workflow, and the diff statistics behind the figures quoted above.
- `old-cli-generated-workflow.yml` — the workflow the pre-alignment CLI renders, 104,375 bytes against the committed 75,695.

## Measurements

| Measure | Before | After |
|---|---|---|
| Prose comment lines in the sweep set | 74 | 55 |
| Comment blocks | 23 | 18 |
| Files holding prose comments | 8 | 8 |
| Shebangs | 8 | 8 |
| Changed executable lines | 0 | 0 |

The count is a whole-line count of lines whose first non-blank characters are `#` and are not a shebang (`#!`), produced by `census.py`.

## Known limitations

- The sweep is a prose-comment sweep. The `# v4.2.2` version annotations and the `# noqa: E402` directive survive because they are annotations and directives rather than prose, so 74 prose comment lines is not the whole comment population of the sweep set.
- The count is a whole-line count, so a prose comment sharing a line with code would not be counted. The sweep set holds two such annotations and neither is prose.
- The scope was widened past the shell and PowerShell scripts the request named. The named PowerShell scripts held no prose comment to sweep, so the widening reached the packaging Python tools and the provenance workflow, which are separable from the shell scripts if the widening is not wanted.
- `make producer-drift` could not be run faithfully when this milestone closed. The target is deliberately outside `make check` because it needs the pinned Eggpack CLI, and the locally installed `eggpack 0.1.0` was built from the git revision `a0fec987f2d13ed182ab4973cda363ff12b73870`, not the revision `6656752a141cde155a43f7d416f086431a0e40a4` that `release/eggpack/github-policy.json` pins and that CI installs. That CLI renders a workflow 28,680 bytes larger than the committed one, with 376 added lines including 183 release-source resolution steps the committed file does not have, and `eggpack ci check` reports drift against the committed file. The same drift reproduces on the pristine baseline extract with no sweep applied, so it was a local toolchain-version condition and not a consequence of this milestone. The producer tree and the generated workflow were left byte-identical to the baseline, and the target was run and its output reverted.
- That limitation is discharged. The local install was rebuilt from the pinned revision with the command CI runs, `cargo install --git https://github.com/eggstack/eggpack --rev 6656752a141cde155a43f7d416f086431a0e40a4 --locked eggpack-cli`, and `make producer-drift` now passes. The committed producer tree is confirmed to be exactly what the pinned CLI generates. The toolchain behind the action the release-drift workflow pins was checked as well: the pinned `dtolnay/rust-toolchain` revision is the commit `toolchain: stable` of 2026-09-03, so that action installs whichever stable is current at run time rather than a fixed version, and the local stable is what a CI run today installs.

## Deferred work

- **Rustdoc and module docs.** 8,480 rustdoc lines and 945 module-doc lines are API documentation rather than inline comments. M015 deferred them, and this milestone does not reopen that decision.
- **Docstrings.** The packaging Python tools carry module and function docstrings. A docstring is API documentation rather than an inline comment, and none was touched.
- **The producer-owned trees.** `release/eggpack/` and the generated workflow are the producer authority and are not swept.
- **The archived evidence fixtures.** The Python files under `plans/closure/**/evidence/` are retained historical artifacts and are not swept.

## Deviations

The scope is wider than the request named. The request named the packaging shell and PowerShell scripts; the sweep covered the packaging Python tools and the hand-maintained release-provenance workflow as well, so the packaging family is covered in one pass. The widening is stated in the plan's Scope section, in the registry milestone row, and in the What changed section above.

Three blocks were compressed rather than only deleted. The M015 policy keeps a comment that states something the adjacent code does not; where such a comment also restated the assertions below it, the informative part was kept and the restatement dropped, rather than the whole block going.

The first draft of the plan and of the registry milestone row counted 75 prose comment lines and mis-tallied three files. The census was re-derived from the baseline extract, which reports 74, and the plan and the registry row were corrected before the milestone closed.

The first draft of this record described the census as counting lines whose first non-blank characters are `##`. The counter in `census.py` matches a single `#` and excludes a shebang, so the description was wrong and is corrected. The record also did not state what the sweep found in the PowerShell scripts the request named. The census shows they hold no prose comment and no block comment, so there was nothing to sweep in them, and that evidence now appears in the Scope section, in the requirement matrix, and in the verification table. The closing gate log is cited by name so the figures in the `make check` row can be checked against a retained file.

The producer-drift limitation recorded above was discharged after this milestone closed, by aligning the local Eggpack install with the pinned CI revision and re-running the check. The record is corrected in place rather than left describing a state that no longer holds: the limitation is restated in the past tense as it stood at closure, and the discharge is recorded beside it. This is the same correction pattern the M015 closure record used for its canonical-gate figures. No implementation, plan, registry, schema, or configuration change accompanies it.

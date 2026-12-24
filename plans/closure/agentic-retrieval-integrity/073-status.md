# M073 — Planning-Status Reconciliation Remainder — Closure Evidence

Status: closed
Date: 2026-12-02

## Source plan and roadmap

Source plan: `plans/implementation/agentic-retrieval-integrity/073-planning-status-reconciliation-remainder.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md`

## Repository baseline reviewed

Reviewed baseline: commit `f8be9e1b925e12785fd2fee2a6e4d476b8d8651e` on branch `release/v0.4.5`. At that baseline the working tree already carried the sibling correctives M071, M072, M010, and M011 as uncommitted changes, covering source, tests, fixtures, documentation, and their closure records. Those sibling changes landed together with M073 in `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01` and are not attributed to M073; this task changed only its owned planning records and the planning-consistency Python guard.

## Implementation commits

`dcb0bf9941f71a7c8d93e4a4cb45a38894352d01` — the merged candidate that carries M073's planning-record
changes and the planning-consistency guard. This worker was instructed not to commit or push; the
integrating parent committed the tree.

## Executive finding

M073 closes the remaining planning-status reconciliation. The stale M055 dependency label is retired; the M070 revision-8 findings are now explicitly historical; the ARI roadmap defines and applies one milestone-set status rule; both ARI and knowledge-delta are promoted with their closed milestone sets; and the packaging planning guard detects mismatched leading status words only for a plan and record paired by subsystem directory and milestone number.

## Requirement-to-evidence matrix

| Finding / work package | Evidence | Result |
|---|---|---|
| F1 / WP1 — stale dependency line | `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md:80` now says M055 `closed`; the scoped grep below has no matches. M073 retains its quoted defect evidence and excludes its own file from the sweep. | Delivered |
| F2 / WP2 — present-tense M070 finding | `plans/registry.md:64` and `plans/subsystems/agentic-retrieval-integrity-roadmap.md:240` say the revision-8 audit found the headers then conditional and state that they now read `Status: closed`. Historical vocabulary remains intact. | Delivered |
| F3 / WP3 — workstream status rule | `plans/subsystems/agentic-retrieval-integrity-roadmap.md:3-4` states the common rule; registry rows and roadmap status lines apply it. ARI is closed with M001–M073 closed; knowledge-delta is closed with M001–M011 closed; repository-hardening remains active because M006 is superseded by ADR-0014. Audit revision 11 records the result. | Delivered |
| F4 / WP4 — plan/record status guard | `packaging/check-planning-consistency.py` compares the lowercase leading status token for same-subsystem, same-number plan/record pairs, ignores unpaired plans or records, and scans only `plans/implementation/` (not the archive). The temporary mismatch proof below fails and names both paths. | Delivered |
| WP1 — M064 label retirement and scoped acceptance | `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md:80`; `plans/implementation/agentic-retrieval-integrity/073-planning-status-reconciliation-remainder.md:112-114,179-181`. | Delivered |
| WP2 — M070 row rephrasing | `plans/registry.md:64` and `plans/subsystems/agentic-retrieval-integrity-roadmap.md:240` preserve the revision-8 finding in past tense and describe current headers accurately. | Delivered |
| WP3 — status promotions | ARI: `plans/registry.md:30,64-66` and `plans/subsystems/agentic-retrieval-integrity-roadmap.md:3,241-243,475-478`. Knowledge-delta: `plans/registry.md:33,70-71`, `plans/subsystems/knowledge-delta-roadmap.md:3,115-116`, and `plans/subsystems/knowledge-delta-corrective-addendum.md:3,46-47`. | Delivered |
| WP4 — guard behavior | `packaging/check-planning-consistency.py` and the recorded divergence proof. `conditionally closed` is not searched or banned. | Delivered |

## Production implementation evidence

M073 changes planning text and one Python consistency check only. No production source, test, fixture, tool, argument, provider, preset, or default changed in M073. The sibling corrective implementation changes already present in the worktree are outside M073 attribution.

## Verification executed

- `python3 packaging/check-planning-consistency.py` — PASS; exit 0, output `planning-consistency: ok`.
- Divergence proof: temporarily changed M073's plan header from `closed` to `active`, then ran `python3 packaging/check-planning-consistency.py` — expected FAIL, exit 1; exact diagnostic: `planning-consistency: status mismatch: plans/implementation/agentic-retrieval-integrity/073-planning-status-reconciliation-remainder.md (active) and plans/closure/agentic-retrieval-integrity/073-status.md (closed)`. The plan header was restored to `closed`; a subsequent normal run passed.
- `grep -rn '(conditionally closed)' plans/implementation/agentic-retrieval-integrity/ --exclude=073-planning-status-reconciliation-remainder.md` — PASS; zero matches, no output (grep exit 1 means no matches).
- `git diff --check` — PASS; exit 0, no output.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards` — PASS; 69 passed, 0 failed, 0 ignored.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_links` — PASS; 7 passed, 0 failed, 0 ignored.
- `RUSTUP_TOOLCHAIN=1.89.0 make check` — not run by the worker; run by the integrating parent on merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`, with the result recorded below.

Full `make check` gate on the merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`: run by the integrating parent on the merged tree of all five correctives. PASS — exit 0; 105 test binaries reported `test result: ok` and 0 reported `test result: FAILED`; 6811 tests passed and 32 were ignored across the aggregate run; `repo-hygiene: ok`; `planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`. The gate ran with `RUSTUP_TOOLCHAIN=1.89.0`. This line was written after that gate; the closure commit re-gates the final tree and records that result in its commit message.

## Invariant review

The registry remains the control surface and links to milestone plans and closure records without restating the roadmap's status rule. The rule derives all three workstream status surfaces from one registered milestone set: closed only when every registered milestone is closed, active otherwise. It yields ARI closed, knowledge-delta closed, and repository-hardening active because its M006 is superseded. No archived plan, locked status vocabulary, historical finding, milestone decision, or out-of-scope source/test/fixture was changed.

## Failure and recovery review

The guard is pairwise and deterministic; a mismatch is reported with both relative paths and both leading status words. A plan without a record and a record without a plan are skipped. The divergence proof uses a temporary M073 status edit and restores it before final verification. No runtime or external state is involved.

## Migration and compatibility review

No runtime or serialized contract migration is introduced. `conditionally closed` remains legitimate vocabulary and is not banned: a plan and its record with matching leading words pass. Only a stale present-tense dependency and two stale M070 finding descriptions were corrected.

## Security review

The guard reads local UTF-8 planning files only, performs no network access, invokes no subprocess, accesses no credentials, and does not change runtime policy. Pairing uses the subsystem directory as well as milestone number to avoid cross-workstream false matches.

## Documentation and operations

The check lives in `packaging/check-planning-consistency.py`, which is already invoked by packaging-check and therefore the canonical gate. No new packaging file was added and no release-input inventory or contract script was changed. The ARI and knowledge-delta roadmaps and registry links now record closed milestone sets.

## Deviations

M073 corrected records in place and did not rewrite history. The stale dependency label was
retired in `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md`
by changing `M055 (conditionally closed)` to `M055 (closed)`. The two M070 control-surface rows in
`plans/registry.md` and `plans/subsystems/agentic-retrieval-integrity-roadmap.md` were rephrased
from the present tense to the past tense while keeping the revision-8 finding legible. M073's own
plan quotes the retired label four times as its defect evidence and is therefore excluded from its
own acceptance sweep; those quotations stay. No archived plan, closure record, historical
sentence, milestone decision, or measurement was changed.

## Known limitations

The status rule is applied by hand to the current milestone sets; the guard checks plan headers
against their own closure records, not the derived workstream status word. A future milestone that
opens without a closure record therefore passes the guard by design, and a workstream status line
is still written by the closing milestone. The guard does not and must not ban
`conditionally closed`, which remains legitimate vocabulary.

## Unresolved findings by severity

- Critical: none.
- High: none.
- Medium: none.
- Low: the merged-candidate aggregate `make check` was run by the integrating parent on merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`; the result is recorded below.

## Roadmap disposition

ARI is `closed` with M001–M073 closed and no non-closed milestones. Knowledge-delta is `closed` with M001–M011 closed. Repository-hardening remains `active` because M006 is `superseded` by ADR-0014, proving the rule is not copied from another workstream's precedent. Audit revision 11 names no non-closed ARI milestones.

## Registry updates

The ARI subsystem row in `plans/registry.md:30` now reads closed; M001–M073 closed. Its M071, M072, and M073 rows are closed and link respectively to `plans/closure/agentic-retrieval-integrity/071-status.md`, `plans/closure/agentic-retrieval-integrity/072-status.md`, and `plans/closure/agentic-retrieval-integrity/073-status.md`. The ARI roadmap status line and M071–M073 milestone rows name the same closed state and records.

The knowledge-delta subsystem row in `plans/registry.md:33` now reads closed; M001–M011 closed. Its M010 and M011 rows are closed and link to `plans/closure/knowledge-delta/010-status.md` and `plans/closure/knowledge-delta/011-status.md`. The knowledge-delta roadmap and corrective addendum lines promote M010/M011 with their closure records. The repository-hardening row and roadmap are unchanged; the rule reproduces their existing active status.

## Recommendation

Accept M073 as closed on merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`, with the
merged-candidate aggregate gate recorded above. The workstream status word now follows a written
rule rather than a precedent, and the plan-header-versus-closure-record guard runs in every gate
lane. Do not treat the guard as banning `conditionally closed`, which remains legitimate
vocabulary.

# M030 — M023–M026 Record, Registry, and Residual-Claim Truth

Status: closed
Date: 2026-12-08
Owner: the M023–M026 closure records, the MCP tool-surface registry rows, and the M023
KEV skip message
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` plus the uncommitted M023–M026 change set that this review
examined; the review gate on that tree exited 0, and the four records' cited gate figures
were independently reproduced.
Predecessor (closed, not reopened): M023, M024, M025, and M026
(`plans/closure/mcp-tool-surface/023-status.md` through `026-status.md`). The
record-correction method follows M022 (`plans/closure/mcp-tool-surface/022-status.md`)
and the M008 precedent it cites.
Registered by the 2026-12-08 post-closure review
(`~/eggsearch-evidence/2026-12-08/review/findings.md` §F8–F11).

Why `ready`: every correction is a comparison between a record sentence and either a
reproduced gate figure, a retained artifact, or a code path; the registry defect is
mechanical; the one production change removes unreachable code and keeps the emitted
string identical. No product or measurement decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M030.
Review evidence: `~/eggsearch-evidence/2026-12-08/review/` (`findings.md` §F8–F11,
`gate-review.log`, `surface-pin.txt`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a closure record is evidence, and a
  sentence the tree contradicts is a truth defect even when no behavior is wrong.
- `plans/001-terminology-and-domain-model.md` §§1, 3: "not yet verified", "pending", and
  "closed" are different states and must not coexist in one record.
- `plans/003-planning-process.md` §§2.5, 7, 9: closure evidence is retained and cited; a
  corrective pass corrects the record rather than reopening the milestone; the registry is
  the control surface.

## Applicable ADRs

- ADR-0022 (nine advertised tools). No surface decision changes.

## Primary class

Invariant. Record and registry truth, plus one no-behavior-change code deletion.

## Current implementation evidence at the reviewed tree

### F9 — the four closure records contradict their own closed status

Each record's leading status is `closed`, each carries a `GATE_EXIT: 0` line, and each
also states that the gate was not run or that a criterion is unverified:

| Record | Contradicting statement |
|---|---|
| `023-status.md` | Matrix row 5 "This criterion is not yet verified."; Gate result "make check was not run by this worker … the closing-tree gate remains outstanding."; Remaining risks "Do not mark M023 closed until …". |
| `024-status.md` | Matrix row 5 "criterion is not yet verified."; Focused validation "The canonical make check was intentionally not run here". |
| `025-status.md` | Matrix row 6 "Pending; reserved for the integrating session."; WP4 "The tool-matrix row and static guard were not edited". |
| `026-status.md` | WP5 "make check was not run … gate remains pending"; the 34,049-byte pin paragraph; deviations "docs/agent-workflows.md … was not edited" and "no out-of-scope files or pin were changed". |

The re-run gate (`GATE_EXIT=0`, 105 invocations, 7,004 passed, 0 failed, 32 ignored;
`~/eggsearch-evidence/2026-12-08/review/gate-review.log`) is identical to the cited
`gate-5.log` figures, the surface re-measures 34,050 / `b564b005…`
(`surface-pin.txt`), and the M023/M025 retained probes were inspected and show the
claims the records make.

### F10 — the registry rows still say `ready`

`plans/registry.md:55-58` say `ready` for M023–M026; the plans, closure records, the
addendum §4 rows, and the registry's own status cell (`:27`) say `closed`.
`packaging/check-planning-consistency.py` compares each plan with its closure record only
(`check_plan_status_records`), so the gate cannot catch a stale registry or roadmap row.

### F8 — the M023 split skip message has an unreachable arm

`cve_ids_for_kev` starts from `resolved_ids.cve_ids`
(`src/meta/security_search.rs:36`), so a non-empty resolved set can never produce an empty
union. `kev_lookup_skipped_message` (`:48-54`) therefore only ever emits the
"no CVE identifier was supplied or found" sentence; the "not echoed by any selected
advisory" arm is unreachable, and `:1752-1768` tests it only as a helper. The closure
record's WP3 row presents the split as delivered behavior.

### F11 — stale citations

`025-status.md:36` cites `tests/static_guards.rs:2901` for the reason pair; the pair is
at `:2911`. `024-status.md` WP1 cites `tests/knowledge_delta_brief.rs:925` for the
zero-card deadline assertion; it is at `:946-949`.

## Why the earlier verification missed it

Each worker closed its record before the integrating session ran the canonical gate; the
integrator appended the gate line to each record without reconciling the body sentences
that described the pre-integration state. The M026 record's schema paragraph was written
while M024's registered description edit was in flight. The registry row statuses were
never touched at integration, and the planning checker has no registry comparison, so the
gate reported `planning-consistency: ok` over four contradictory records.

## Invariants

- No correction changes an acceptance outcome, a measured figure, a retained observation,
  or a probe path. Where a figure moved, the record keeps the measured value and the
  ownership that moved it.
- The only production change is the removal of unreachable code in
  `kev_lookup_skipped_message`; the emitted string for every live path is unchanged.
- No advertised surface, tool, argument, warning code, or behavior changes; the surface
  stays 34,050 / `b564b005…`.
- Closed plans are not rewritten; only their closure records are corrected, with the
  review citation that authorizes the correction.

## Expected production changes

### 1. Registry

`plans/registry.md:55-58`: status cell `ready` → `closed` for M023, M024, M025, and
M026. No description change. The status cell on `:27` is already correct.

### 2. Planning check

`packaging/check-planning-consistency.py` gains two checks:

- `check_registry_plan_statuses`: for every line in `plans/registry.md` and
  `plans/subsystems/mcp-tool-surface-corrective-addendum.md` that contains a backticked
  `plans/implementation/*/*.md` path, compare the table cell immediately before the path
  with that plan's leading status. Fail on mismatch or a missing plan file. This is the
  structural rule in both tables (registry: `| subsystem | milestone | status | path | …`;
  addendum: `| milestone | class | status | path | …`).
- `check_closed_record_gate_claims`: for every closure record whose leading status is
  `closed` and which contains a `GATE_EXIT: 0` claim, fail when the same record contains
  `make check was not run`, `canonical make check was intentionally not run`,
  `criterion is not yet verified`, `gate remains pending`, or
  `reserved for the integrating session`. A record cannot both claim and deny its gate.

### 3. Closure-record corrections (in place; M022/M008 precedent)

```
023-status.md
  Delivered-work WP5 row        "make check was not run by this worker as instructed; see
                                Gate result ... This criterion is not yet verified."
                            ->  "The integrated gate passed on the closing tree; see Gate
                                result." with the gate figure and log path.
  Focused validation            the three-paragraph account of two schema failures
                            ->  one paragraph: the failures were M024's registered model_id
                                description edit and the surface re-pin; the integrated tree
                                passes 33/33 at 34,050.
  Measured surface              "The one-byte drift is not accepted as a passing schema pin."
                            ->  the accepted re-pin: 34,050 / b564b005... / fingerprint
                                340dde5144f22b34 / 12-byte margin.
  Deviation: tool matrix        the "neither row was applied" section and the duplicated
                                proposed row
                            ->  "Applied at integration: docs/tool-matrix.md:12 carries the
                                union and tri-state sentence; the integrator added the
                                (SitemapFormatUnsupported, ...) and (IndexDisabled, ...)
                                guard pairs."
  Gate result                   the outstanding paragraph
                            ->  GATE_EXIT: 0 on the closed tree, with the reproduced review
                                log and the identical totals.
  Remaining risks               "Do not mark M023 closed until ..."
                            ->  removed; the shared-tree note becomes a past-tense
                                integration note.

024-status.md
  Matrix row 5                  "make check was not run by this worker per assignment;
                                criterion is not yet verified."
                            ->  met, with the gate figure and log path.
  Focused validation            "The canonical make check was intentionally not run here;"
                            ->  the integrated gate sentence.
  WP1 citation                  tests/knowledge_delta_brief.rs:925
                            ->  tests/knowledge_delta_brief.rs:946-949.

025-status.md
  Matrix row 6                  "Pending; reserved for the integrating session."
                            ->  met, with the gate figure and log path.
  WP4 row                       "The tool-matrix row and static guard were not edited ..."
                            ->  applied at integration, naming the row and the guard pair.
  Guard citation                tests/static_guards.rs:2901
                            ->  tests/static_guards.rs:2911.

026-status.md
  WP5 row                       "make check was not run; it is assigned to the integrating
                                session. ... gate remains pending"
                            ->  the integrated gate sentence.
  Focused verification para     the 34,049 / f0530... pin requirement and "rerun the pin
                                after concurrent edits settle"
                            ->  the 34,050 / b564b005... re-pin, attributed to M024's
                                registered description edit, and the passing pin.
  Deviations bullet 1           "docs/agent-workflows.md ... was not edited."
                            ->  the integrator corrected :12 and extended the static guard;
                                record that the plan's "already states the correct rule"
                                premise was false.
  Deviations bullet 2           "The latest current-tree schema pin is 34,050 ... not the
                                pinned 34,049 ... no out-of-scope files or pin were changed."
                            ->  the re-pin account, with the branch and M024 attribution.
  Deviations bullet 3           "make check was not run per the session instruction ..."
                            ->  removed; the Gate section carries the result.
```

Each record also gains one review line under its header:
`Reviewed 2026-12-08: ~/eggsearch-evidence/2026-12-08/review/findings.md; gate re-run
~/eggsearch-evidence/2026-12-08/review/gate-review.log (GATE_EXIT: 0; 7,004 passed, 0
failed, 32 ignored).`

### 4. M023 skip message

`src/meta/security_search.rs:48-54`: replace the two-arm function with the one reachable
sentence, `"kev_lookup_skipped: no CVE identifier was supplied or found in selected
advisories"`, keeping the stable `kev_lookup_skipped:` prefix. Delete the unreachable
second assertion in `:1752-1768` and keep the prefix and single-message assertions.
`architecture/security.md` does not claim a split and needs no change. The record's WP3
row is corrected by section 3 to say one message names both causes because the union always
looks up a supplied CVE.

## Migration and compatibility

No response change: the only emitted skip string is unchanged. Record and registry edits
are documentation. The planning check becomes stricter; any future plan registered without
a matching registry/roadmap status now fails `make packaging-check`.

## Work packages

1. **WP1 — Registry rows.** Apply the four status corrections.
2. **WP2 — Planning check.** Add the two checks; run `python3
   packaging/check-planning-consistency.py`.
3. **WP3 — Record corrections.** Apply the section 3 table, one record at a time, keeping
   every retained path and figure.
4. **WP4 — M023 dead branch.** Remove the unreachable arm and its test case; run the
   focused security suites.
5. **WP5 — Mutation proof and closure.** Temporarily set one registry row and one closed
   record back to a contradicting state, confirm each check fails, revert, then run
   `make check` and write `plans/closure/mcp-tool-surface/030-status.md`.

## Verification commands

```bash
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib security_search
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the mutation transcripts and the replay of both checks under
`~/eggsearch-evidence/<date>/m030/`.

## Static guards and docs to update

- `packaging/check-planning-consistency.py` (WP2).
- `plans/registry.md:55-58`.
- The four closure records, per section 3.
- No `architecture/` change; `architecture/security.md:168-172` already describes the
  union and the tri-state without claiming a split message.

## Acceptance criteria

1. `plans/registry.md` rows for M023–M026 say `closed` and agree with their plans; the
   new registry check fails when any registry or addendum row disagrees with its plan.
2. No `closed` closure record that claims `GATE_EXIT: 0` also says the gate was not run,
   is pending, or is unverified; the new record check fails when one is reinstated.
3. Each of the four records states one gate result, with the log path and the totals
   (7,004 passed / 0 failed / 32 ignored / 105 invocations), and no criterion reads
   unverified.
4. `kev_lookup_skipped` keeps its prefix and its emitted sentence; the unreachable arm and
   its helper assertion are gone; the focused security suites pass.
5. `make check` exits 0; `planning-consistency: ok`; the surface stays 34,050 /
   `b564b005…`.

## Stop conditions

Stop if a correction would change a retained observation or a measured figure; record the
conflict instead and register the behavior change as its own plan. Stop if the record check
would need to flag historical records outside this subsystem; keep the rule logical (claim
plus denial in one closed record) rather than a phrase blacklist.

## Closure evidence

`plans/closure/mcp-tool-surface/030-status.md` with the corrected-record diff summary, the
two mutation transcripts, the replayed checks, `GATE_EXIT`, and the measured surface.
Evidence root: `~/eggsearch-evidence/<date>/m030/`.

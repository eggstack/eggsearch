# M070 Planning-Status and Live-Record Reconciliation — Closure Evidence

Status: closed

Source plan: `plans/implementation/agentic-retrieval-integrity/070-planning-status-and-record-reconciliation.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M070

Registered by: `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md` revision 8.

Decision authority: `plans/003-planning-process.md` §7 and the planning skill's status vocabulary.
Planning text only: no source, test, evidence, tool, argument, provider, or default change.

## Scope

The workstream's control surface contradicted itself in four places. This milestone reconciles it
without re-litigating any decision the records already made:

1. **Stale labels retired.** `054-agent-facing-payload-economy-correctives.md:3`,
   `063-agent-facing-payload-economy-remainder.md:3`, and
   `065-agent-facing-payload-economy-remainder-second-pass.md:3` each read
   `Status: conditionally closed` while their closure records, the registry, and the roadmap all say
   `closed`. All three now read `Status: closed`. `conditionally closed` names one outstanding
   condition and their conditions were met by M063, M065, and M067 on 2026-12-01.
2. **Present-tense dependency lines fixed.** The dependency lines in the same three plans and in
   M067's closure that described delivered work in the present tense now name the delivering
   milestone in the past tense. A historical statement — `the label was lifted from conditionally
   closed to closed on 2026-12-01` — stays historical and was not rewritten.
3. **The count corrected.** `063-status.md` reported 105 test binaries in one sentence and 104 in
   another. Both now read 105, and the record states the counting rule: the figure is the number of
   `test result: ok` lines the gate prints, which is what makes it checkable.
4. **The reproduction made honest.** `066-status.md` recorded three `bot-challenge-sweep` runs as a
   single command with a brace-expanded `REPORT=...{1,2,3}.json`. `REPORT` is one make variable, so
   a brace expansion sets it three times and make keeps the last assignment: that invocation writes
   one file. The line is now `for n in 1 2 3; do make bot-challenge-sweep REPORT=...sweep-$n.json
   ...; done`, with a sentence saying why one invocation cannot produce three files and that a
   re-run must name fresh paths.

## Exact code candidate

Commit `a7cc189dcdb6198e82560cbb82186b58cce4bdfc` on `release/v0.4.5` — the last commit that changes
code or tests, at which the canonical gate is green end to end. The work of this plan is planning
documents only, and it lands after that commit.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | No plan whose closure record says `closed` still carries `Status: conditionally closed` | All three headers now read `Status: closed`. The remaining occurrences of the phrase anywhere in `plans/` are historical statements — M064's header explains the transition, M066's preamble describes how its subjects closed, and M070's own plan quotes the defect it fixed. |
| 2 | No present-tense line describes delivered work as outstanding | The dependency lines in 054/063/065 and M067's closure name the delivering milestone and the date. |
| 3 | The record's own count is internally consistent and states its rule | `063-status.md` reads 105 in both places and states that 105 is the number of `test result: ok` lines the gate prints. |
| 4 | A recorded reproduction command actually produces the artifacts it names | `066-status.md` carries the `for n in 1 2 3` loop plus the explanation of why the brace expansion could not. |
| 5 | Planning text only | `git diff` over this milestone's scope touches `plans/` only. No source, test, fixture, or evidence file changed. |

## Verification

Using pinned Rust 1.89 on the candidate above:

- `python3 packaging/check-planning-consistency.py`: exit 0.
- `make check`: exit 0 — planning consistency runs inside `packaging-check`, which is inside `check`.
- `git diff --check`: clean.

## Deviations

None. Every package was executed as written.

## Known limitations

1. The correction is textual. Nothing mechanically prevents a future plan from writing
   `conditionally closed` and then closing it without updating the header, because
   `check-planning-consistency.py` does not cross-check plan headers against closure records. This
   milestone fixes the instances the audit found; a guard would be new scope.
2. `063-status.md`'s 105 cannot be re-derived from the record itself — it is a count of what one
   gate run printed on one candidate. The counting rule the record now states is what makes it
   checkable, not reproducible in isolation.

## Compatibility and migration

None. No code, schema, configuration, tool, argument, provider, or default changed.

## Recommendation

Accept M070. The control surface now agrees with itself, and the two things it still cannot do —
prevent the same divergence recurring, and reproduce a historical count from text alone — are named
above.

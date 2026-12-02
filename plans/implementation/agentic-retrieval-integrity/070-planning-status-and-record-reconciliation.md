# M070 — Planning-Status and Live-Record Reconciliation

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: polish (planning records; no production change)
Baseline: commit `aef3e19` on `release/v0.4.5`
Corrects: the status vocabulary and live-record statements left by the 2026-12-01 promotions (M054, M063,
M065) and by M066's retention record. No milestone decision is re-litigated and no evidence is withdrawn.
Closure: `plans/closure/agentic-retrieval-integrity/070-status.md`

Decision authority: `plans/003-planning-process.md` §2.5 and §2.6; `skills/eggsearch-planning/SKILL.md`
(status vocabulary and the durable-evidence rule); the workstream audit of 2026-12-01 revision 8.
References: `plans/implementation/agentic-retrieval-integrity/054-agent-facing-payload-economy-correctives.md`;
`.../063-agent-facing-payload-economy-remainder.md`; `.../065-agent-facing-payload-economy-remainder-second-pass.md`;
`plans/closure/agentic-retrieval-integrity/063-status.md`; `plans/closure/agentic-retrieval-integrity/066-status.md`;
`plans/registry.md`; `plans/subsystems/agentic-retrieval-integrity-roadmap.md`.

## Objective

Bring the planning records back into agreement with the state the registry, roadmap, closure records, and
gate already describe, so a reader is not told that an outstanding condition exists where none does and is
not given a reproduction command that cannot produce the artifact it names.

## Current implementation evidence

Measured 2026-12-01 against the working tree at `aef3e19`.

1. **Three closed plans still advertise a conditional label.** `054-agent-facing-payload-economy-correctives.md:3`,
   `063-agent-facing-payload-economy-remainder.md:3`, and
   `065-agent-facing-payload-economy-remainder-second-pass.md:3` each read `Status: conditionally closed`,
   while their closure records, `plans/registry.md`, the roadmap, and the audit's revision 7 record them as
   `closed`. The planning skill states that `conditionally closed` names one outstanding condition and "is not
   a softer `closed`"; the conditions those labels named were delivered by M063, M065, and M067 and lifted on
   2026-12-01. Present-tense dependency lines carry the same stale label: `063-...md:113`, `065-...md:93`,
   and `067-caller-character-budget-enforcement.md:110`.
2. **One closure record states two different gate counts.** `063-status.md` records "105 test-binary results"
   and, two sentences later, "All 104 test binaries reported `ok`". The gate at `aef3e19` reports 105
   `test result: ok` lines and 0 failures.
3. **One verification command cannot produce the files it names.** `066-status.md`'s verification run records
   `make bot-challenge-sweep REPORT=~/eggsearch-evidence/2026-12-01/m060/sweep-{1,2,3}.json EGRESS_CLASS=unclassified`.
   The shell brace-expands that argument into three `REPORT=` assignments; make keeps the last, so one
   invocation can write only `sweep-3.json`. Three files exist with distinct names, so the producing
   invocation differed from the recorded one and cannot be re-run from the record.

## Contract and invariants

- No production source, test, or fixture changes. This plan's diff is planning text only.
- No milestone decision is re-litigated, no closed scope is reopened, and no evidence is withdrawn or deleted.
- A historical statement stays historical. "The label was lifted from `conditionally closed` to `closed` on
  2026-12-01" remains correct and is not rewritten; only present-tense claims about the current status change.
- The registry stays the single control surface: a status statement lives in the registry, the roadmap, and
  the plan, and all three agree when this plan closes.
- A recorded observation keeps the path it names; a corrected command is recorded beside the original run
  description rather than replacing the artifacts' identifiers.

## Work packages

### WP1 — Retire the stale conditional labels (P2, S)

Set the three plan headers to `Status: closed`, and correct the present-tense dependency references in
`063`, `065`, and `067` to read `(closed)`. Keep every historical sentence that describes the promotion as
a transition. Acceptance: `grep -rn 'Status: conditionally closed'` over
`plans/implementation/agentic-retrieval-integrity/` returns nothing for a milestone whose closure record says
`closed`, and no file claims an outstanding condition that its record reports discharged.

### WP2 — Correct the gate count (P3, S)

Replace the `104` figure in `063-status.md` with the measured 105 and state that the count is the number of
`test result: ok` lines the gate prints, so the two numbers cannot drift again. Acceptance: the record states
one count, and it equals the gate's output on the candidate it names.

### WP3 — Make the sweep reproduction honest (P3, S)

Replace the brace-expanded `REPORT` line in `066-status.md` with the invocations that produce the three
files — three separate runs, or a short loop that names each path — and say that one run writes one file,
so a re-run must not reuse a path. Acceptance: a reader can re-run the recorded command and obtain the three
named files without overwriting one.

### WP4 — Record the reconciliation (P2, S)

Append the audit revision that follows revision 8 to
`plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md`, listing these corrections and
stating that the workstream's milestone set now includes M068–M070. Update `plans/registry.md` and
`plans/subsystems/agentic-retrieval-integrity-roadmap.md` in the same commit, and write
`plans/closure/agentic-retrieval-integrity/070-status.md`.

## Ordering and dependencies

WP1, WP2, and WP3 are independent. WP4 last, because it records their outcome. Dependencies: hard — none.
Interface — M054 (closed), M063 (closed), M065 (closed), M066 (closed), M067 (closed).

## Verification

```bash
python3 packaging/check-planning-consistency.py
grep -rn 'Status: conditionally closed' plans/implementation/agentic-retrieval-integrity/ || true
grep -rn 'All 104 test binaries' plans/ || true
git diff --check
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- No plan whose closure record says `closed` still carries `Status: conditionally closed`, and no present-tense
  dependency line does either.
- Historical promotion narrative is preserved.
- `063-status.md` states one gate count, and it matches the gate's output on the candidate it names.
- `066-status.md` records a command that produces the three files it names.
- The audit, registry, and roadmap agree with the plan set after this milestone.
- `make check` and the planning consistency check pass on the candidate.

## Stop conditions and non-goals

Stop and register a decision if a status correction would contradict a closure record, if a promotion turns
out to be recorded in only one of the registry, roadmap, or record, or if correcting a record would require
changing a measurement rather than a label.

This plan does not change code, does not re-open any milestone, does not revise a measured number other than
the gate count that contradicts itself, and does not move or delete an evidence artifact.

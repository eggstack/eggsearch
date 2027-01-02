# M073 — Planning-Status Reconciliation Remainder

Status: closed
Date: 2026-12-02
Subsystem: agentic retrieval integrity
Milestone class: polish (planning records; no production change)
Baseline: commit `42b3bfb` on `release/v0.4.5`
Corrects: M070 (closed on `a7cc189`), closure `plans/closure/agentic-retrieval-integrity/070-status.md`.
M070 is not reopened and none of its acceptance criteria is withdrawn.
Closure: `plans/closure/agentic-retrieval-integrity/073-status.md`

Decision authority: `plans/003-planning-process.md` §2.5, §7 and §9; `skills/eggsearch-planning/SKILL.md`
(status vocabulary and the durable-evidence rule); M070's own constraint set (planning text only).
References: `plans/implementation/agentic-retrieval-integrity/070-planning-status-and-record-reconciliation.md`;
`plans/closure/agentic-retrieval-integrity/070-status.md`;
`plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md`;
`plans/registry.md`; `plans/subsystems/agentic-retrieval-integrity-roadmap.md`;
`plans/closure/README.md`.

## Objective

Finish the reconciliation M070 started: retire the last stale dependency line, replace the
workstream's status word with a rule instead of a precedent, and make the control surface unable to
repeat the divergence it just fixed.

M070 corrected the plans the revision-8 audit named and did not sweep the rest. It also left the
correction textual, and said so. This milestone covers the remainder and closes the gap it named.

## Current implementation evidence

Measured 2026-12-02 against the working tree at `42b3bfb`.

### F1 (medium) — one dependency line still carries a stale label

`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md:80` reads
"Interface — M055 (conditionally closed), M059 (closed), ADR-0006 (accepted)."
`plans/closure/agentic-retrieval-integrity/055-status.md:15` records that the label was lifted to
`closed` on 2026-12-01, and M064's own closure record says the same. M070's acceptance criterion 2
covers present-tense dependency lines; 063, 065 and 067 were corrected and 064 was not, because M070
audited the plans the revision-8 audit named rather than sweeping the workstream.

### F2 (low) — two control-surface rows describe their own finding in the present tense

`plans/registry.md:64` and `plans/subsystems/agentic-retrieval-integrity-roadmap.md:239` are the
M070 rows, and their text reads "the M054, M063, and M065 plan headers still say
`Status: conditionally closed` while their records and the registry say `closed`". Each row is a
correct description of what the revision-8 audit found and a wrong description of the current state.

The correction is to rephrase the two rows into the past tense. It is **not** to remove the phrase
`conditionally closed` from the repository. The phrase is legitimate vocabulary: `plans/closure/README.md`
and `plans/registry.md` both list it, and the historical sentences in `064`, `066`, `070` and the
archived plans — `plans/archive/implementation/agentic-retrieval-integrity/014-pass-cookie-lifetime-and-egress-binding.md:3`
and `plans/archive/implementation/codegg-legacy-search-parity/003-codegg-retirement-handoff-and-qualification.md:3`
still read `Status: conditionally closed` — are correct and stay.

### F3 (medium) — the workstream's status word has no rule behind it

Audit revision 9 ends "At revision 9 the workstream is **closed** again: all seventy registered
milestones are `closed`, nothing carries a conditional label, and nothing is `ready`." The registry
heads the subsystem `active; M001–M070 closed` (`plans/registry.md:30`) and the roadmap heads it
`Status: active (M001–M070 closed; ADR-0028 accepted)`
(`plans/subsystems/agentic-retrieval-integrity-roadmap.md:3`). Each revision sets the word by hand,
and no document says which document decides it, so the next revision copies a precedent rather than
applies a rule.

### F4 (medium) — nothing prevents recurrence

`070-status.md` § Known limitations 1 states the correction is textual and that "nothing mechanically
prevents a future plan from writing `conditionally closed` and then closing it without updating the
header, because `check-planning-consistency.py` does not cross-check plan headers against closure
records." M070 named a guard as new scope. This milestone delivers it.

### Why the original verification missed each finding

M070's audit listed the plans to check, and the list came from the revision-8 audit's own findings.
F1 is outside that list, and no sweep of the workstream's dependency lines was run.

F2 is a consequence of how the rows were written: they were authored to describe a finding, and
nobody re-read them as a description of the present after the fix. The description of a defect and a
description of the current state are the same sentence until one of them is re-read.

F3 has no mechanism behind it by construction. `check-planning-consistency.py` does not read the
workstream status word, and the audit revisions, the registry row, and the roadmap status line are
written by hand in three places.

F4 was explicitly deferred and recorded as such. It is not a miss; it is the scope boundary M070 drew,
and this milestone crosses it.

## Contract and invariants

- Planning text only. No production source, test, fixture, evidence artifact, tool, argument,
  provider, preset, or default changes.
- No milestone decision is re-litigated, no closed scope is reopened, and no evidence is withdrawn or
  deleted.
- A historical statement stays historical. "The label was lifted from `conditionally closed` to
  `closed` on 2026-12-01" remains correct and is not rewritten; only present-tense claims about the
  current status change.
- `conditionally closed` is legitimate vocabulary and is not banned. A guard compares a plan's status
  against its own closure record; it does not search for a phrase.
- The registry stays the single control surface: a status statement lives in the registry, the
  roadmap, the audit, and the plan, and all of them agree when this milestone closes.
- Archived plans are not checked and are not changed.

## Work packages

### WP1 — Retire the last stale dependency line (P1, S)

`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md:80`:
change `M055 (conditionally closed)` to `M055 (closed)`. The historical sentences elsewhere in that
plan stay as they are.

Acceptance: `grep -rn '(conditionally closed)' plans/implementation/agentic-retrieval-integrity/ --exclude=073-planning-status-reconciliation-remainder.md`
returns nothing, and no plan in that directory names a closed milestone as outstanding. M073's own file quotes the retired label as the evidence of the defect, so it is excluded from its own sweep.

### WP2 — Rephrase the two rows that describe a finding in the present tense (P2, S)

Rewrite the M070 row in `plans/registry.md` and the M070 row in
`plans/subsystems/agentic-retrieval-integrity-roadmap.md` so that the revision-8 finding is
described in the past tense and the current state is described accurately.

The change is scoped to those two rows. It does not remove `conditionally closed` from any other
sentence, and it does not touch the historical statements in `064`, `066`, `070`, the closure
records, or the archive.

Acceptance: a reader of either row cannot conclude that a plan header currently reads
`Status: conditionally closed`, and the phase wording still makes the audit's finding legible.

### WP3 — Replace the workstream's status word with a rule (P1, M)

State the rule that decides the workstream's status, in the roadmap, so the next revision applies a
rule rather than copying a precedent. The rule the roadmap states must decide all three of the
audit's revision-9 sentence, the registry's subsystem row, and the roadmap's own status line from
the same facts, and it must be a rule that gives the same answer for both workstreams.

Apply the rule to the current state: with M071, M072 and M073 registered and `ready`, the
workstream is `active`, and the audit's next revision says so.

Acceptance: the audit's latest revision, the registry's subsystem row, and the roadmap's status line
name the same status and name the milestones that are not closed; the rule is written down in the
roadmap, and applying it to the repository-hardening and knowledge-delta subsystems yields the
status those subsystems already carry.

### WP4 — Add a status-header-versus-closure-record guard (P1, M)

Add a check that, for every plan under `plans/implementation/` that has a closure record under
`plans/closure/`, the plan's `Status:` header and its closure record's `Status:` line agree.
All 185 closure records carry a `Status:` line, so the check has a value to compare on every one.

- The check compares two documents. It does not ban `conditionally closed`: a plan and its record
  that agree on `conditionally closed` pass, and that is the correct state for a milestone with one
  named outstanding condition.
- A plan with no closure record is not yet closed and must not fail the check; a record with no plan
  must not fail the check either.
- Archived plans are out of scope, and a plan that has been superseded into `plans/archive/` is not
  checked.
- The check must fail loudly and name the plan and the record when they disagree, so a divergence is
  diagnosable from the message.
- Where the check lives is part of this package. `packaging/check-planning-consistency.py` already
  runs inside `packaging-check`, which runs inside `make check`, and `tests/static_guards.rs`
  already holds the repository-hardening status guard. Prefer the packaging script so the check runs
  in every gate lane, including the feature-off and no-default lanes, and state the choice in M073's
  closure record. If the check is placed in `tests/static_guards.rs` instead, it must not
  constrain the M001–M007 repository-hardening rows that the existing guard already owns.

Acceptance: a plan header that says `closed` while its record says `conditionally closed` fails the
gate; a plan and its record that agree on `conditionally closed` pass; a plan with no record passes;
an archived plan is not checked.

## Ordering and dependencies

WP1, WP2 and WP4 are independent. WP3 lands with the implementation because the rule it states is
what the other packages' corrections are checked against. WP3 does not depend on WP1 or WP2.

Dependencies: hard — none. Interface — M070 (closed), M064 (closed), M055 (closed).

## Verification

```bash
grep -rn '(conditionally closed)' plans/implementation/agentic-retrieval-integrity/ --exclude=073-planning-status-reconciliation-remainder.md
python3 packaging/check-planning-consistency.py
cargo test --locked --all-features --test static_guards
cargo test --locked --all-features --test docs_links
git diff --check
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- No plan in `plans/implementation/agentic-retrieval-integrity/` carries a label that names an
  outstanding condition its closure record reports discharged.
- The two M070 control-surface rows describe their finding in the past tense and the current state
  accurately.
- The workstream's status word is decided by a written rule, and the audit's latest revision, the
  registry row, and the roadmap status line agree under it.
- A plan whose status header disagrees with its closure record fails the gate, and a plan and
  record that agree on `conditionally closed` pass.
- No archived plan, closure record, or historical sentence is rewritten.
- `make check` and the planning consistency check pass on the candidate.

## Stop conditions and non-goals

Stop and register a decision if the status rule cannot be written so that both workstreams' existing
statuses fall out of it, if the guard cannot distinguish a missing closure record from a disagreeing
one, or if correcting a record would require changing a measurement rather than a label.

This milestone does not change code, does not re-open any milestone, does not revise a measured
number, does not move or delete an evidence artifact, does not ban the phrase `conditionally closed`,
and does not extend the repository-hardening status guard's existing scope.

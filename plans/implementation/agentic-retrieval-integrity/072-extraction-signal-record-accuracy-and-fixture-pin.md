# M072 — Extraction-Signal Record Accuracy and Fixture Pin

Status: closed
Date: 2026-12-02
Subsystem: agentic retrieval integrity
Milestone class: polish (record accuracy and test pinning; the signal's rule is invariant and does
not change)
Baseline: commit `42b3bfb` on `release/v0.4.5`
Corrects: M069 (closed on `a7cc189`), closure `plans/closure/agentic-retrieval-integrity/069-status.md`.
M069 is not reopened and none of its acceptance criteria is withdrawn. Its closure record is
corrected in place under WP3.
Closure: `plans/closure/agentic-retrieval-integrity/072-status.md`

Decision authority: M069's own constraint set — no second parse, no escalation, no domain rule, no
tool, argument, provider, preset, or default change, and no advertised-schema change — and
`plans/003-planning-process.md` §7.
References: `plans/implementation/agentic-retrieval-integrity/069-extraction-signal-trigger-and-evidence-metric.md`;
`plans/closure/agentic-retrieval-integrity/069-status.md`; `src/fetch/classify.rs`;
`architecture/fetch.md`; `tests/fixtures/m069/`.

## Objective

Make the extraction signal's own description true of its code, and pin the two fixtures the signal is
measured on so the measurement cannot move under a green test suite.

## Current implementation evidence

Measured 2026-12-02 against the working tree at `42b3bfb`.

### F1 (medium) — the trigger's doc comment states an input the function does not read

`src/fetch/classify.rs:100-104` says the predicate "reads the extracted text length, the raw body
length, and the script tag count, all of which the render path has already computed". The script
count is not read from the render path: the predicate computes it itself, at
`src/fetch/classify.rs:110`, with `body.to_ascii_lowercase().matches("<script").count()`. The body
length it compares against is the length of the body the predicate is handed, not a value the render
path computed and passed in. `architecture/fetch.md:1063-1065` repeats the same claim, and adds
"so it adds no parse, no scan beyond an existing bound, no dependency".

This is an inaccuracy, not a regression. The pre-M069 predicate `carries_script_markers`
(`git show a7cc189^:src/fetch/classify.rs:92-100`) decoded the same body with a heavier
`to_lowercase()` plus a second `<` scan, so the work M069 added is not new work. M069's plan
excluded the cost because it was not greater than what it replaced; the closure record states it as
"no additional decode, no extra allocation", which is not what the code does.

### F2 (medium) — nothing pins the fixture bytes

`tests/fixtures/m069/script-mounted.html` and `tests/fixtures/m069/complete-article.html` are the
pair the signal is measured on. Measured on the tree at `42b3bfb`: the first is 5,642 bytes with 2
case-insensitive `<script` markers, the second is 6,129 bytes with 0. M069's closure record makes
them load-bearing — "deliberately of comparable size, so a test that only measured size would pass
both" (`069-status.md` § Scope 4).

Nothing asserts those numbers. A fixture edit that shortened the script-mounted body, added a third
script tag, or rewrote the script block would change what the trigger is measured against, and the
tests would still pass, because the assertions are about the predicate's behaviour and not about the
input's bytes.

### F3 (low) — the closure record's cost statement is not exact

`069-status.md` § Requirement-to-evidence mapping, criterion 1 reads "No second parse, no additional
decode, no extra allocation". The predicate allocates one lowercased copy of the body per call
(`src/fetch/classify.rs:110`). The claim is not a regression claim and is not wrong about the
milestone's decision, but it is not true of the code.

### Why the original verification missed each finding

M069's verification measured the trigger's outcome — the retained shape fires, a comparable page does
not — and reviewed the pre-M069 predicate for behavioural difference. Comparing outcomes is what the
milestone was for, and the outcome was correct. It did not re-read the predicate's own doc comment,
which is prose about the design rather than an assertion about the behaviour, and the closure record
repeated the design prose instead of the measured cost.

The fixtures were treated as test data rather than as part of the contract. The milestone made their
relationship load-bearing — comparable size, one script-mounted and one not — and nothing recorded
that relationship in a form a test could check.

## Contract and invariants

- The trigger's rule does not change: `text_len < SCRIPT_GATED_TEXT_FLOOR` (200), `script_count >=
  2`, and `body.len() >= SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR` (32) times `text_len`
  (`src/fetch/classify.rs:106-115`). No domain rule, no escalation, no second parse.
- The fixtures' bytes do not change except under WP2, where a change is a deliberate act with a
  recorded reason and a re-taken measurement.
- The documentation states what the code does, including what it allocates.
- M069's closure record is corrected in place under WP3 and the correction is listed in M072's own
  closure record. M069's acceptance matrix, candidate, and recommendation are untouched.

## Work packages

### WP1 — Correct the trigger's doc comment and the architecture note (P1, S)

- `src/fetch/classify.rs:100-104` must say that the predicate reads the extracted text length it is
  given and computes the script-tag count from the body it is given. It must not claim the render
  path already computed either value.
- `architecture/fetch.md:1063-1065` carries the same correction, including the "no scan beyond an
  existing bound" claim.
- The comment must state the cost honestly: one lowercased copy of the body per call, against the
  pre-M069 predicate's lowercased copy plus a second `<` scan. The point is that the work is not
  new, not that there is none.
- No code change. The comment describes the function that is already there.

Acceptance: neither file claims a value the function does not read; the comment names the allocation;
the trigger's code is byte-identical.

### WP2 — Pin the fixture bytes (P1, M)

Add a test that asserts, for each of the two M069 fixtures, the exact byte length, the exact
case-insensitive `<script` marker count, and a SHA-256 digest of the file. The digest uses the
repository's existing `sha2` dependency (`Cargo.toml:92`), so the pin is a real content digest
and not a length.

- The test must name the fixture and the value that changed, so an accidental edit is diagnosable
  from the failure message.
- An edit that changes any of the three values must fail the test. Changing a fixture therefore
  requires changing the pins in the same change, with the reason recorded.
- A third fixture is not added unless a case needs one, and any new fixture gets its own pins.

Acceptance: editing either fixture's bytes fails the suite; the failure names the fixture and the
value; both fixtures' pins match the tree at `42b3bfb` — 5,642 bytes and 2 markers for
`script-mounted.html`, 6,129 bytes and 0 markers for `complete-article.html`.

### WP3 — Correct M069's closure record (P2, S)

- `plans/closure/agentic-retrieval-integrity/069-status.md` § Requirement-to-evidence mapping,
  criterion 1: replace "no additional decode, no extra allocation" with the measured statement, and
  record that the pre-M069 predicate performed the same decode with a heavier comparison plus a
  second scan, so this is a documentation correction and not a cost change.
- Annotate rather than rewrite: the acceptance matrix, the candidate, and the recommendation are
  untouched, and the correction is listed in M072's closure record under § Deviations.

Acceptance: the record's cost statement is true of the code at `a7cc189`.

### WP4 — Record the measurement (P3, S)

Record in M072's closure record the measured byte length and script-marker count of both fixtures,
the allocation the predicate performs, and the comparison against the pre-M069 predicate's cost.

The retained evidence under `~/eggsearch-evidence/2026-12-01/m069/` was not opened during this
review, so any claim resting on it is recorded as unverified. The twelve probes and
`six-page-record.json` named by M069's closure record remain a dated observation.

## Ordering and dependencies

WP1, WP2, and WP3 are independent of each other. WP4 lands last, because it records the outcome
of the other three.

Dependencies: hard — none. Interface — M069 (closed), M064 (closed).

## Verification

```bash
cargo test --locked --all-features --test web_fetch_integration
cargo test --locked --all-features --test evidence_contract
cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Acceptance criteria

- The doc comment and `architecture/fetch.md` describe the predicate's inputs and its allocation
  accurately, and no longer claim the render path computed the script count.
- Both M069 fixtures are pinned by byte length, script-marker count, and content digest, and an edit
  to either fails the suite with a diagnostic that names the fixture and the value.
- The trigger's rule, its constants, and its thresholds are unchanged, and the escalation policy is
  unchanged.
- `069-status.md` states the cost accurately and no longer claims an allocation that does not
  happen.
- `make check` passes on the candidate.

## Stop conditions and non-goals

Stop and register a decision if pinning a fixture would require changing its bytes. The fixtures are
the measurement; changing them invalidates M069's recorded result, which is a new milestone's work
and not a correction.

This milestone does not change the trigger, the constants, the thresholds, the escalation policy, or
the fixtures' content; does not re-take the six-page live record; and does not change the recorded
ratios in M064's corrected table.

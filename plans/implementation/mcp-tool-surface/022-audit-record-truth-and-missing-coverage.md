# M022 — Audit Record Truth and Missing Coverage

Status: closed
Date: 2026-12-08
Owner: MCP tool-surface planning records and the coverage M018, M019, and M020 required
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `65ca884` (`release/v0.4.5`, M018, M019, and M020 closed).
Predecessor (closed, not reopened): M018, M019, and M020. This plan corrects statements they make about
their own retained evidence and restores two tests their plans required. It does not reopen an acceptance
criterion, change a production behavior, or edit a closed plan.

Why `ready`: every finding below has a retained artifact or a code anchor behind it, the corrections are
citation-level or prose-level in closed records (the M008 precedent), and the two missing tests are
specified by a closed plan's own "Required tests" section. No decision is outstanding, so this can be
handed off as written.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M022. Registered by the
2026-12-08 post-closure audit of `65ca884`. Evidence: `~/eggsearch-evidence/2026-12-08/m022-audit/`
(`gate.log`, `m018-mutation.log`, `m018-restored.log`, `m020-mutation.log`, `m020-restored.log`,
`manifest.json`, `findings.json`). The audit read the closing records, the retained closing re-trials at
`~/eggsearch-evidence/2026-12-08/m018/`, `~/eggsearch-evidence/2026-12-08/m019/`, and
`~/eggsearch-evidence/2026-12-08/m020/`, and the code at `65ca884`. It wrote no code and changed no
planning document.

## Long-term requirements

- `plans/000-long-term-specification.md`: a recorded conclusion is a claim about evidence, and a claim that
  its own retained payload contradicts is a defect in the record even when the delivery is sound.
- `plans/001-terminology-and-domain-model.md` §§1, 3: an interruption, a provider-raised timeout, a
  structural block, and a completed zero-result attempt are four outcomes; a record that collapses them
  back into one number reintroduces the confusion M018 removed from the code.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9: an observation without a retained artifact is
  recorded as unverified, and a plan's own "Required tests" section is part of its acceptance.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0020 (cutoff-aware knowledge brief).
- ADR-0029 (cutoff evidence tiers and derived upper bounds).

## Primary class

Corrective of records and coverage, not of behavior. `make check` is green on the baseline
(`GATE_EXIT:0` in `~/eggsearch-evidence/2026-12-08/m022-audit/gate.log`: 6,989 passed, 0 failed, 32
ignored across 105 test-binary invocations; the `--all-features` lane alone is 6,985 across 103, of which
99 are distinct integration suites; the two feature-off parity reruns account for the other four passes;
`planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`). The audit's own
mutation checks confirm the delivered rules are load-bearing: reverting M018's per-provider cut set fails
exactly `a_per_attempt_timeout_preserves_fast_provider_results_and_names_the_split`,
`a_provider_raised_timeout_stays_a_provider_failure`, `all_providers_cut…`, and `a_completed_no_card…`,
and reverting M020's `web_fetch` clause fails the exemption guard naming both sides. Nothing in M018,
M019, or M020 is rolled back, and no delivered number moves.

## Readiness

Handoff-ready. WP1 and WP2 are citation-level corrections to two closed records; WP3 is arithmetic and
metadata; WP4 restores two tests a closed plan already specified; WP5 adds one test that pins two existing
ladders against each other without changing either; WP6 is the gate and the closure record. No provider
dependency, no schema change, and no decision.

## Objective

Make the M018, M019, and M020 records say what their retained evidence says, restore the two tests M018's
plan required and did not get, and pin the two model-id lookup ladders' agreement so the latent divergence
this audit found cannot become a live one silently.

## Current evidence at the baseline

### F1 — `018-status.md` misstates the `t12` yahoo rows

`plans/closure/mcp-tool-surface/018-status.md:33` records: "Probe `t12-kb-model-canonical`: `yahoo` is
recorded `timed_out` while `brave` and `duckduckgo` are recorded `interrupted_by_deadline` with
`error_class: timeout`." Line 58 repeats it: "in `t12` the `yahoo` rows are `timed_out` while the cut
`brave` and `duckduckgo` rows are `interrupted_by_deadline`."

The retained payload disagrees. In `~/eggsearch-evidence/2026-12-08/m018/out/t12-kb-model-canonical.json`
the four `yahoo` rows are **two `timed_out` and two `interrupted_by_deadline`**, and `brave` and
`duckduckgo` are four and four `interrupted_by_deadline`. That split is the finding, not a detail: the
delivered rule classifies per attempt, so one provider can contribute to both counters in one run, which is
precisely the distinction M018 exists to draw. Written as the record has it, the sentence implies the rule
is per provider.

### F2 — M018 criterion 2's count is not reproduced and was never reconciled

M018's plan states (`plans/implementation/mcp-tool-surface/018-knowledge-brief-deadline-classification-truth.md:316`):
"A run shaped like `t12` reports 13 interruptions for its 13 cut attempts and keeps `no_dated_sources`,
because four providers completed without a dated card."

The retained closing run reports `deadline_interrupted_count: 10` and `timed_out_count: 2` against a
pre-change `timed_out_count` of 13. The ledger decomposes as `yahoo` 2 `timed_out` + 2
`interrupted_by_deadline`, `brave` 4 and `duckduckgo` 4 `interrupted_by_deadline`, `startpage` 4 `failed`
(blocked), and `osv` 4 `success_zero_results` — 20 attempts. The criterion's number was written from the
pre-change ledger, which counted every cut row and every provider-raised timeout under one name; the
thirteenth row is `startpage`, whose shape changed between runs to a blocked page and is recorded as
`failed` in `018-status.md:35`'s own matrix row.

The criterion's substance holds: every cut attempt is counted as an interruption, a provider-raised timeout
is not, and the empty state stays `no_dated_sources`. What is missing is the reconciliation — the record
reports the new numbers without saying that the plan's 13 does not survive the change, so a reader
comparing criterion to record sees a silent shortfall. The audit's live re-trials confirm the split is
stable in shape: `x10` 12/0, `t12` 10/2, `m06` 11/1.

### F3 — `019-status.md` claims more than its own deviation permits

`019-status.md:28` says "The plan's concrete criteria 2 and 3 are met by this rule", and `:89` says "the
five ambiguous groups resolve to nothing and name their two colliding spellings". The same record's
deviation section (`:26-28`) states that in every one of the five groups the all-lower spelling **is** the
twin row's own exact id, so `qwen3-14b` resolves with `2025-04-28` and `deepseek-v3.1-terminus` resolves
with `unresolved_conflict`; only the upper-cased spelling returns `unknown`.

So every one of the five groups has a spelling that resolves — the all-lower one, which is a stored id —
and the closure paragraph's "resolve to nothing" is true of the upper-cased spelling only. The delivered
rule is correct and defensible: exact wins, the ambiguity is preserved as two rows, and a caller that
spells the id in the row's own case still gets an answer. But the record states the outcome twice in a form
its own deviation denies. This is the M020 pattern repeating one milestone later — the deviation is honest
and the summary beside it is not.

### F4 — The two lookup ladders disagree about ambiguity (latent)

`Catalog::resolve` (`src/meta/knowledge_delta/catalog.rs:180`) stops at an ambiguous folded key and returns
no match, while `resolve_cutoff_with_facts` (`src/core/knowledge_delta.rs:1067`) continues past the
ambiguity and can return a rung. No shipped catalog key currently reaches the difference — the audit
checked every ambiguous folded key (9 keys, 10 rows) and no ambiguous key has a unique separator twin — so
this is latent, not live.

It is still the kind of divergence that turns into a wrong cutoff the first time a catalog refresh lands a
key that is ambiguous under folding and unambiguous after separator treatment. M019's own invariant is that
the two lookup surfaces agree; nothing pins that agreement today, which is why it is WP5 and not a code
change.

### F5 — Two tests M018's plan required were never written

M018's plan "Required tests" (`:277-280`) requires, in addition to the brief-suite tests, that
"`src/meta/adapter/tests.rs` or `src/meta/adapter/web.rs` in-module tests: the cut-provider signal is
published for an aborted provider and not for a provider-raised timeout." No such test exists:
`src/meta/adapter/tests.rs` has no cut-signal assertion, and the adapter's cut rows are exercised only
indirectly through the brief suite.

The same plan's fallback disclosure (`:188-190`) says the warning-prefix inference
"is retained only as a fallback for an adapter that publishes no better signal — and that fallback is
disclosed in the code path's own test". That test does not exist either: the fallback is reached by no
test, so its classification is unpinned and its retention is undisclosed in the sense the plan meant.

M018's citation has also drifted, which is worth recording while the paragraph is being written: the plan
points at `:269-272`, and after M018's own edit those lines are `record_deadline_interrupted_subquery`.
The warning-prefix inference now sits at `execute.rs:275-278` (`attempt_deadline_interrupted`, derived from
`request_deadline_exceeded:`), and its result is passed to `record_attempts` as
`deadline_interrupted_by_call` (`:864`), which is consumed as the `None` arm at `:876` — exactly the
fallback role the plan described, one location later.

Both are plan-promised coverage rather than new requirements, which is why they belong here and not in a
M018 amendment.

### F6 — The all-cut aggregate message (disclosed, out of scope)

The audit re-confirmed that an all-cut retrieval with zero completed providers reports "every selected
provider failed" in its aggregate message while reporting `retrieval_deadline_exhausted`. The closing
record discloses this at `018-status.md:77`: `retrieval_failure_message` was left unchanged and out of
scope, so the all-cut brief emits both sentences, and the record says which one names the budget. It is
therefore a known and recorded limitation, not a misstatement: the response does carry the deadline
reason, which is what the milestone delivered, and the aggregate sentence rides beside it with its
retention recorded. Recorded here so the next audit does not rediscover it as new, and
deliberately left out of scope: changing the sentence is a payload change with its own blast radius, and no
criterion in M018 or M022 depends on it.

## Invariants that must not regress

- M018's per-attempt classification: a cut attempt is `interrupted_by_deadline` with `error_class: timeout`
  retained; a provider-raised timeout stays `timed_out`; an all-cut retrieval reports
  `retrieval_deadline_exhausted`; `not_evidence_of_absence: true`.
- M019's resolution order: exact id or alias wins, then the folded key, and a folded key naming two rows
  resolves to neither and reports both candidates.
- `src/meta/knowledge_delta/catalog.json` stays byte-identical: 391,004 bytes, sha256
  `087ecee278f9de5b51caa041b7ada5338c64fad590f346d739be6e4a36ae3f83`, 700 rows.
- The advertised surface does not move: 9 tools, 34,049 bytes, sha256
  `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`, fingerprint `bab346d4c88b2bc2`,
  compact 21,734, all definitions 34,039, ceiling 34,062.
- No production behavior changes. WP4 and WP5 add tests; WP1, WP2, WP3, and WP6 are prose.
- M015's reserve, split warning, and fetch reachability are untouched.

## In scope

- `plans/closure/mcp-tool-surface/018-status.md`: the `t12` rows at `:33` and `:58`, and a reconciliation
  paragraph for criterion 2.
- `plans/closure/mcp-tool-surface/019-status.md`: `:28` and `:89`.
- The three closing records' metadata and gate bullets (`:6` and the gate section of each), plus
  `020-status.md`'s WP2 "moved" wording at `:19`.
- `src/meta/knowledge_delta/execute.rs` in-module tests: the fallback-classification test (WP4) and the
  ladder-agreement pin (WP5).
- `src/meta/adapter/tests.rs`: the cut-row signal test (WP4).
- `plans/implementation/mcp-tool-surface/018-knowledge-brief-deadline-classification-truth.md`: the one
  fallback citation at `:189`, corrected to the location the code stands at (WP4b).

## Out of scope

- The all-cut aggregate message (F6).
- Changing whether `resolve_cutoff_with_facts` stops or continues at an ambiguous key: WP5 pins the current
  agreement; if the pin cannot be written because the two ladders genuinely differ, that is a stop
  condition and a new plan, not a silent behavior change here.
- Reopening M018, M019, or M020 acceptance criteria, or editing their plans beyond the one
  citation-level correction WP4b makes (the precedent M018 set on M015's plan: correct the citation in
  place, leave status and conclusions untouched).
- The bundled catalog, the advertised surface, and M021's attempt divisor.
- Any other milestone's record, and any record's status, baseline, or conclusions.

## Options considered

**A — Correct the records and add the coverage (chosen).** The closed records get citation-level
corrections in place, which is the M008 precedent for a record that misstates evidence; the two missing
tests are added where their own plan named them; the latent divergence is pinned by a test rather than by a
behavior change.

**B — Report the findings in the audit and change nothing.** The audit is already delivered, so the
findings are not lost. Rejected: two of the three records contradict the retained payload they cite, the
third contradicts its own deviation section, and that class of error is what the process treats as
correct-in-place; a plan-promised test that was never written is acceptance that did not happen.

**C — Reopen M018 and M019 and amend their criteria.** Rejected: reopening a closed milestone for a count
and two sentences would invalidate its closure evidence and its gate citation for no gain in delivered
behavior. Corrective work gets a new plan.

**D — Change `resolve_cutoff_with_facts` to stop at an ambiguous key, matching `Catalog::resolve`.**
Rejected as the first move: no current data diverges, so the change would alter a rung-selection path with
no failing case to justify it. WP5's pin is the cheap instrument: it fails the day a catalog refresh makes
the divergence real, and the fix can be chosen then with a case in hand.

## Required production changes

### WP1 — Correct the M018 record's `t12` attribution and reconcile criterion 2 (record, S)

Rewrite `018-status.md:33` so the F1 row states the per-attempt split it actually measured: the four `yahoo`
rows are two `timed_out` and two `interrupted_by_deadline`, and `brave` and `duckduckgo` are four and four
`interrupted_by_deadline`. Rewrite `:58` to the same shape. Leave the row's requirement, its regression
evidence, and every other cell untouched.

Add one reconciliation paragraph in the live-evidence section, immediately after `:58`, recording that the
plan's criterion 2 anticipated 13 interruptions against a pre-change `timed_out_count` of 13; that the
delivered run reports 10 interruptions and 2 provider-raised timeouts; that the difference is the
pre-change ledger's collapse of cut rows and provider-raised timeouts under one name plus `startpage`'s
change to a blocked page (4 `failed`); and that the criterion's substance — every cut attempt counted, no
provider-raised timeout counted, `no_dated_sources` kept — holds on the retained payload. The paragraph
cites `~/eggsearch-evidence/2026-12-08/m018/out/t12-kb-model-canonical.json`.

Acceptance: neither `:33` nor `:58` claims that all `yahoo` rows are `timed_out`; the reconciliation
states the plan's number, the delivered number, and the reason they differ; the record's status, baseline,
and conclusions are unchanged; no other milestone's record is edited.

### WP2 — Scope the M019 record's claim to what its deviation permits (record, S)

At `019-status.md:28`, replace "The plan's concrete criteria 2 and 3 are met by this rule" with a sentence
that states which spelling meets them: the upper-cased spelling of each group returns `unknown` with a
two-name candidate list, while the all-lower spelling is a stored id and resolves, so the criterion's
"resolves to nothing" is true of the spelling that is not any stored id. At `:89`, replace "the five
ambiguous groups resolve to nothing" with the same distinction, keeping the sentence's other claims
(the two lookup surfaces agree, the catalog is byte-identical at 700 rows, the gate passed).

Acceptance: no sentence in the record claims that all five groups resolve to nothing; the deviation
section is unchanged; the record's status, baseline, and conclusions are unchanged.

### WP3 — Correct the closing records' metadata and gate arithmetic (record, S)

Three corrections, applied to `018-status.md`, `019-status.md`, and `020-status.md` alike where the text
applies:

1. **Closing change set.** `:6` of each record names `81cf66f` and says the closure records are in
   `2e35754` and `5cd84ab` (`018-status.md`); the actual closing set is five commits — `81cf66f`
   (code, tests, docs), `2e35754` (closure records, registry, addendum), `5cd84ab` (line-range
   citations), `632c8b7` (the fetch in-module test count), and `65ca884` (the final gate-log citation).
   Name all five, with the one-clause subject of each.
2. **Gate decomposition.** The gate bullets (`018-status.md:72`, `019-status.md:79`, `020-status.md:71`)
   say "101 integration suites plus the library unit-test targets and doc-tests, 6,989 tests passed".
   Replace with the measured decomposition: the whole run is 105 test-binary invocations and 6,989 passed,
   0 failed, 32 ignored; the `--all-features` lane alone is 103 invocations and 6,985 passed, of which 99
   are distinct integration suites; the remaining two invocations are the feature-off parity reruns
   (`documents` and `mcp_schema_slimming -- build_variant`) and account for the other four passes. Cite
   `~/eggsearch-evidence/2026-12-08/m022-audit/gate.log` by path, not `/tmp`.
3. **`020-status.md`'s "moved".** `:19` says the document character-clause assertion "moved to the fetch
   tool's own test module". It was added there and the `tests/mcp_tools.rs` assertion kept, so say
   "added", which is what the same row's evidence column already shows.

Acceptance: every one of the three records names the five closing commits; the gate bullet's suite count
agrees with `gate.log`'s lane structure; no record cites a path under `/tmp`; the `020` sentence says
"added".

### WP4 — Restore the two tests M018's plan required (test-only, M)

**WP4a — the adapter-side cut-row signal.** In `src/meta/adapter/tests.rs` (the module that already builds
a `MockEngine` and calls `from_engines`), add a test that drives one aborted provider and one
provider-raised-timeout provider through the fan-out under one deadline, and asserts that the aborted
provider's row carries the cut signal and the provider-raised timeout's row does not. This is the test
M018's `:278-280` names.

**WP4b — the fallback classification.** In `src/meta/knowledge_delta/execute.rs`'s in-module tests, add a
test that exercises the warning-prefix fallback at `:275-278` feeding `deadline_interrupted_by_call`
(`:864`, `None` arm at `:876`): an adapter attempt set with no cut-provider signal, whose failure message
carries the `request_deadline_exceeded:` prefix, classifies the row as `InterruptedByDeadline`; the same
message without the prefix stays `TimedOut`. This is the disclosure M018's `:188-190` promised. While here,
correct M018's stale `:269-272` citation to the current location, recording that the shift is M018's own
edit and not a drift in the described behavior.

Both tests must fail for the named reason when the rule is reverted — the mutation the audit already
performed for the brief suite, run again against these two.

Acceptance: both tests exist at the paths M018's plan named, both fail under the corresponding revert, and
neither changes a production line.

### WP5 — Pin the two lookup ladders' agreement (test-only, S)

Add an in-module test over `resolve_cutoff_with_facts` and `Catalog::resolve` that asserts they agree on
every row of the embedded catalog for an exact spelling, a folded spelling, and the upper-cased spelling,
and that an ambiguous folded key is refused by `Catalog::resolve` while the cutoff ladder's outcome for the
same key is recorded as the value the test pins today. The test's name states that it is a latent-divergence
pin, so the day a catalog refresh makes the two disagree it fails rather than silently changing a rung.

Acceptance: the test passes on the current catalog, its assertion set is enumerable from the catalog rather
than hard-coded to specific ids where that is practical, and no production line changes.

### WP6 — Gate and closure (S)

Run the canonical gate, verify the catalog digest and the advertised surface are unchanged, write
`plans/closure/mcp-tool-surface/022-status.md`, update this plan's status, the addendum (status line,
date line, milestone table, section 4 tail, and the registered-milestone count), and
`plans/registry.md` (status cell, control-point sentence, plan-table row).

Acceptance: `GATE_EXIT:0`; `planning-consistency: ok`; `catalog-verify` unchanged; `tools/list` byte-identical
at the pinned sha; the closure record's change set names every commit in the closing set.

## Ordering and dependencies

WP1, WP2, and WP3 are independent of each other and of the tests; do them first because they are the
findings a reader would hit. WP4a and WP4b are independent of each other. WP5 is independent of WP4 but
shares `execute.rs`'s test module with WP4b, so land them in one pass to avoid rebasing a 1,588-line file.
WP6 closes. Nothing here depends on M021, and M021 does not depend on this plan.

## Failure, timeout, and recovery semantics

No runtime path changes, so no new failure mode is introduced. The one risk is a test that encodes a
transient shape: WP5 reads the embedded catalog rather than a live payload, and WP4a drives a mock engine,
so neither depends on provider health.

## Compatibility and migration

None. Closing records are documentation; in-module tests are not part of the shipped surface. The recorded
gate count rises by the two new tests (and by WP5's), which is a `docs/test-inventory.md` note and not a
contract change.

## Required tests

1. `src/meta/adapter/tests.rs`: the cut signal is published for an aborted provider and not for a
   provider-raised timeout (WP4a).
2. `src/meta/knowledge_delta/execute.rs` in-module: the deadline warning prefix classifies a row with no
   cut signal as `InterruptedByDeadline`, and the same message without the prefix stays `TimedOut` (WP4b).
3. `src/meta/knowledge_delta/execute.rs` in-module: the two lookup ladders agree across the catalog's
   exact, folded, and upper-cased spellings, and the ambiguous-key divergence is pinned (WP5).

Each fails for the named reason if its subject is reverted or changed.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_catalog
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib adapter::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib knowledge_delta::execute
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

The gate log is retained at `~/eggsearch-evidence/2026-12-08/m022/gate.log` with a `manifest.json` beside
it; no citation points at `/tmp`.

## Documentation updates

- The three closing records, per WP1, WP2, and WP3.
- `docs/test-inventory.md` and `architecture/testing.md`: the in-module test counts, if the suites'
  published counts move.
- `CHANGELOG.md`: one entry under `### Fixed` for the record corrections, if the project's convention covers
  planning records; otherwise no entry.

## Acceptance criteria

1. `018-status.md:33` and `:58` state the per-attempt split (two `timed_out`, two
   `interrupted_by_deadline` for `yahoo`) and no longer imply the classification is per provider.
2. `018-status.md` reconciles criterion 2: the plan's 13, the delivered 10 + 2, and the reason for the
   difference (pre-change ledger collapse plus `startpage`'s blocked shape) all appear in one paragraph
   citing the retained payload.
3. `019-status.md:28` and `:89` state which spelling meets criteria 2 and 3, and no sentence claims all
   five ambiguous groups resolve to nothing.
4. All three closing records name the five commits `81cf66f`, `2e35754`, `5cd84ab`, `632c8b7`, and
   `65ca884`, and their gate bullets agree with the measured decomposition (6,989 whole / 6,985
   all-features / 99 distinct integration suites / 105 and 103 invocations).
5. No closing record cites a `/tmp` path; the durable log is cited by its
   `~/eggsearch-evidence/2026-12-08/m022-audit/` path.
6. `020-status.md:19` says the assertion was added to the fetch tool's test module, not moved.
7. The adapter cut-row signal test and the fallback-classification test exist at the paths M018's plan
   named, and each fails under the corresponding revert; M018's `:269-272` citation points at the fallback
   as it stands at the closing tree, with the shift attributed to M018's own edit.
8. The ladder-agreement pin exists and passes on the embedded catalog, and no production line changed.
9. `make check` is green, `planning-consistency` passes, the catalog digest is unchanged, and `tools/list`
   is byte-identical at the pinned sha256.

## Stop conditions

Stop and return a decision if:

- the retained `t12` payload does not support the 10 + 2 reading on a fresh inspection — then the
  reconciliation's number is wrong and must be measured again before it is written;
- pinning the ladders' agreement (WP5) requires changing a rung selection, which would move a delivered
  cutoff and belongs in its own plan;
- restoring either missing test needs a production seam that does not exist (for example, an adapter input
  set that cannot be constructed without a new constructor);
- a correction would change a closed record's status, baseline, or conclusion rather than its description
  of evidence.

## Closure evidence

- The three corrected records, with their diffs quoted in the closure record.
- The two restored tests and the ladder pin, with the revert evidence for each.
- `make check` log with `GATE_EXIT:0` and the `planning-consistency` line, retained under
  `~/eggsearch-evidence/2026-12-08/m022/` with its `manifest.json`.
- The catalog digest and the `tools/list` byte count and sha256, re-measured on the closing tree.
- `plans/closure/mcp-tool-surface/022-status.md`.

## Handoff notes

Keep the record corrections to description. The one thing that must not happen is a "while I was there"
rewrite of an M018 or M019 conclusion: their rules are correct and their closure evidence stands, and the
only defect is that three sentences describe the retained payload imprecisely and one criterion's count
was never reconciled. Write the reconciliation as the measurement it is, with the payload path, and leave
the conclusions alone.

For WP4, read M018's `:277-280` and `:188-190` before writing either test: the plan named the file and the
assertion, so the test's location is not a choice. For WP5, the pin's value is in its failure message —
make it name the key and both ladders' outcomes so the future reader knows which one to trust.

# Agentic Retrieval Integrity and Context Economy — Workstream Audit

Audit date: 2026-12-01 (revision 6; revision 1 at `f283f90` was withdrawn because its verification
claims did not match the gate log and its evidence citations did not match the filesystem; revision 2
described a workstream in which M065 and M066 had not run; revision 3 recorded the post-M065/M066
state and left M064 conditional, which the registry owner lifted to `closed` on the same day; revision 4
recorded that promotion and left M055 conditional, which the owner lifted on the same day;
revision 5 recorded that lifting and left M067 as the one `ready` milestone, which revision 6 closes)
Candidate: commit `3f6b29f` on `release/v0.4.5` — the last commit that changes code or tests, at
which the canonical gate is green end to end; the M067 closure record and this revision land after it
and change no code
Scope: every milestone registered under `plans/implementation/agentic-retrieval-integrity/` and
every archived milestone under `plans/archive/implementation/agentic-retrieval-integrity/`, against
the closure records under `plans/closure/agentic-retrieval-integrity/`.
Authority: `plans/003-planning-process.md`; `skills/eggsearch-planning/SKILL.md`.
Method: every plan and closure record was read; every cited artifact path was checked on the
filesystem; the canonical gate was re-run on the candidate; every cited test was confirmed to exist
and to be a behavioural suite rather than a phase name; every live observation this revision cites was
opened at the path it names.

## Milestone disposition

| Milestones | Count | Status | Closure records |
|---|---|---|---|
| M001–M048 | 48 | closed | 48, one per milestone |
| M049–M053 | 5 | closed | 5, one per milestone |
| M054 | 1 | conditionally closed | 1 |
| M055–M062 | 8 | closed | 8, one per milestone |
| M063 | 1 | conditionally closed | 1 |
| M064 | 1 | closed | 1 |
| M065 | 1 | conditionally closed | 1 |
| M066 | 1 | closed | 1 |
| M067 | 1 | closed | 1 |

Sixty-four of the sixty-seven registered milestones are closed and three are conditionally closed; no
milestone is `ready`. Every milestone from M001 to M067 carries a closure record — sixty-seven records
— and no record names a milestone that does not exist. The sixty-seven plans are accounted for: forty-eight
archived under `plans/archive/implementation/agentic-retrieval-integrity/` and nineteen under
`plans/implementation/agentic-retrieval-integrity/`.

**No implementation work is open in the workstream.** M067 landed on `3f6b29f` and is closed: the
caller character budget now binds returned readable text on every representation the surface advertises
and at every detail level, with the pagination window it had to preserve intact. What remains is
registry bookkeeping rather than engineering — three labels, M065's and then M063's and M054's, whose
conditions are chains to work that has landed. Lifting a `conditionally closed` label is a registry
status decision, so this revision records their promotability and does not perform the transitions.

## Open scope

Three milestones carry one named condition each, and each is carried by a registered plan rather than
left as a status note. M055's and M064's conditions were discharged and their labels lifted on
2026-12-01, so their rows below carry no outstanding condition and are kept as the records of those
promotions.

| Milestone | Outstanding condition | Carried by | State |
|---|---|---|---|
| M054 | the payload-economy packages it did not deliver: the canonical fetch representation, the default-detail move, the advertised-schema cost, the uniform argument-error envelope, the `repo_map` local selector, one identifier per card with warning discipline, and the caller character budgets on the PDF and container paths | M063, then M065 for the packages M063 did not deliver, then M067 for the budget | every package has landed on `3f6b29f`, the caller character budget included; the label is promotable once M065's is lifted |
| M055 | the extraction-signal packages it did not deliver: the duplicate-emission property, the `render_suspected` signal for the `auto` policy, the browser-versus-HTTP `404` parity test, and the five-page live record | M064, then M066 WP3 for the live record | resolved — every package landed, the live record is retained at `~/eggsearch-evidence/2026-12-01/m064/`, and the registry owner lifted the label to `closed` on 2026-12-01 |
| M063 | the packages it did not deliver: the advertised-schema size targets with the build-variant assertion and the advertised-versus-emitted key test, the uniform argument-error envelope across the nine tools, the `repo_map` local selector, the suggested-fetch and next-action caps with an explicit omitted count, and the caller character budget on the container path | M065, then M067 for the budget | every package has landed on `3f6b29f`, the caller character budget included; the label is promotable once M065's is lifted |
| M064 | WP4's six-page live record: written and then lost, so recorded as unverified | M066 WP3 | resolved — the record is retained at `~/eggsearch-evidence/2026-12-01/m064/`, the condition is met, and the registry owner lifted the label to `closed` on 2026-12-01 |
| M065 | WP8's tail: the caller character budget, which measuring showed to be a defect rather than a missing bound | M067 | delivered on `3f6b29f`; see `067-status.md`; the label is promotable |

Nothing in the workstream is blocked on an external party. M062's WP3 remains blocked on a named
upstream `eggfetch-core` profile API and is recorded as not started; that is a declined package
inside a `closed` milestone, not an open condition.

## Audit findings

1. **The live evidence was never durable, and three records cited it as if it were — now repaired.**
   M060, M062, and M064 each wrote their live observations to `/tmp/eggsearch-m0{60,62,64}/`. Those
   directories do not exist. `plans/003-planning-process.md` §2.5 is explicit: an observation that was
   not retained is written as unverified, never cited. Revision 2 applied that rule, and M066 has now
   re-taken all three into `~/eggsearch-evidence/2026-12-01/`. This revision verified the tree on the
   filesystem: nineteen files, three sweep reports, one ClientHello capture, twelve extraction probes
   plus their consolidated record and their raw-body measurements. The original artifacts remain
   unverified and are still described as such; the retained re-take is what the records now cite.
2. **The re-take moved a number, and the record reports it as moved.** The M060 sweep scored 7/9 in
   three runs on the baseline; the re-take scored **6/9** in three runs, with an identical
   `config_digest` (`fnv1a64:2b495a69576e5ed7`), so the difference is not a configuration change. One
   entry — `https://www.accuweather.com/` — moved from pass to fail. The baseline 7/9 stays in M060's
   record and the registry row as the historical baseline; nothing was retuned to recover the point.
3. **The default-detail move cost 66 test assertions.** Moving the full-profile default from
   `diagnostic` to `compact` means the shipped default no longer carries `telemetry`,
   `error_context`, `routing_decision`, `workflow_coverage`, `document.blocks`,
   `document.chunks`, `lines`, or `code_context`. Sixty-six assertions in five suites read one of
   those fields from a default call; each now requests `response_detail: "diagnostic"` explicitly. The
   pins are pins, not workarounds: no production behaviour was bent to keep a test green.
4. **The module ceiling caught the payload work.** M063's additions took
   `src/mcp/tools/web_fetch.rs` to 1,619 lines, past the 1,600-line ordinary ceiling that
   `tests/static_guards.rs` enforces. The warning-assembly and PDF-pagination publication moved into
   `src/core/warning.rs`, which restores the file under the ceiling without a ratchet entry and
   without a behavioural change. This revision re-checked the ceiling on the candidate.
5. **The advertised-versus-emitted test found a real contract hole.** Four keys `fetch` published —
   `response_detail`, `total_chars_returned`, `total_payload_chars`, `truncated` — were named by no
   output property. The schema was extended; the test was not narrowed. This is the second time in the
   workstream that a test written against the contract rather than the implementation found a defect
   the implementation had been hiding, and it is the reason M065 WP3 was worth running even though its
   literal size targets were not reached. The same class of pin caught the audit itself: the first
   gate run for this revision failed `tool_surface_live_report_contract`, because the compaction moved
   the M029 baseline reduction from 43,863 to 45,427 bytes and from 10,966 to 11,357 tokens and that
   pin had not moved with it. The pin was re-pinned, the gate was re-run from the top, and the record
   now states both the re-pin and the earlier failure. A gate result read through a pipe is not a gate
   result; the second run captured the exit status directly.
6. **M065's WP8 tail was a defect, not a tail, and M067 repaired it.** `max_chars`
   bounds what extraction keeps addressable; `limit` bounds the rendered text. A 183-character
   `max_chars_per_item` returned 695 characters of readable HTML at brief, compact, standard, and
   diagnostic detail, and a direct `web_fetch` with `max_chars: 50, 100, 183, 500, 1000` returned 695
   every time. Delivering "the container path bounded exactly as HTML" would have propagated the
   defect to PDF and container documents. M067 therefore decided the owner argument first — `max_chars`,
   which the surface already used as the page default — and made it bind: the page capacity yields a
   supplied `limit` to an explicit `max_chars`, the clip is marked in `document.text_truncated`, and
   container accounting measures the text it returns rather than its trust framing. It reproduced the
   defect independently at 591 characters on its own 1,052-character fixture, closed on `3f6b29f`, and
   both of its defect tests fail on the commit before it.
7. **Two labels were stale in the promotable direction, and both are now promoted.** M064's condition
   was discharged outright and M055's followed it — every package M055 names has landed and its live
   record is retained — so the registry owner lifted both to `closed` on 2026-12-01, which this revision
   records. M054, M063, and M065 now name conditions whose every package has landed on `3f6b29f`.
   Promoting a milestone from `conditionally closed` to `closed` is a registry status decision rather
   than evidence work, and M066's contract is "evidence and record corrections only", so the remaining
   transitions are recorded here and not performed. That deferral is the one place where the
   workstream's control surface is knowingly behind its evidence, and it is now three labels wide.

## Invariants held across the workstream

- The advertised surface is unchanged apart from the single fingerprint re-pin M065's WP3 authorised:
  nine advertised tools, twelve callable names, and the accepted aliases.
- The provider set, the default provider set, the trust framing, and the error codes are unchanged.
  `documents_not_compiled_in` names a condition that already existed and previously surfaced as an
  internal failure.
- Stable FNV-1a identifiers, RRF tie ordering, the sanitization tiers, and the per-provider attempt
  ledger are unchanged. The identifier M065's WP6 tail removes from a card is the duplicate of the
  stable one, never the stable one.
- No inference, no vector index, no crawler, and no billing path was added.
- Every milestone's closure record names its candidate, its requirement-to-evidence mapping, its
  deviations, and its residual limitations.
- No live re-take was added to `make check` or to CI. The sweep and the capture remain diagnostics.

## Verification evidence

- `make check` (Rust 1.89, canonical gate) on the candidate `3f6b29f`: exit 0, with 105 test-binary
  results reporting `ok` and none reporting `FAILED`, plus the fmt check, clippy under `-D warnings`,
  the no-default-features check, the documents feature-off parity check, the hygiene guard, the
  dependency policy, and the packaging contract. The exit status was captured directly rather than
  through a pipe, because the earlier run in this revision read a pipe's status and wrongly reported a
  green gate. This is the gate the closure records cite.
- `python3 packaging/check-planning-consistency.py`: exit 0, run after every record edit in this
  revision, including the last one.
- `git diff --check`: clean.
- Retained live evidence, opened at the path each record names:
  `~/eggsearch-evidence/2026-12-01/m060/sweep-{1,2,3}.json` (6/9 each, digest
  `fnv1a64:2b495a69576e5ed7`, nine per-URL outcomes each);
  `~/eggsearch-evidence/2026-12-01/m062/clienthello-baseline.json`
  (`alpn=["http/1.1"] groups=[29, 23, 24] ciphers=10 grease=false post_quantum=false`, version 0.4.5,
  egress class `loopback`);
  `~/eggsearch-evidence/2026-12-01/m064/` (twelve `<page>-<policy>.json` probes, `six-page-record.json`,
  `raw-bodies.json`, `summary.json`).
- Unretained observations, still labelled: the M060 twelve-entry preliminary probe (9/12), the M062 h2
  capture, and the M062 h2 lockfile delta. None is cited as evidence anywhere in the workstream.

## Disposition

The workstream is **active**, not closed, and no implementation work stands between it and closure.
Sixty-four of the sixty-seven registered milestones are closed; the other three are conditionally
closed with every package their conditions name delivered on `3f6b29f`. The remaining work is three
registry status decisions — M065, then M063, then M054, in that order — and each is a label on
delivered, pinned work rather than an open engineering question.

No claim in this revision rests on an artifact that cannot be opened.

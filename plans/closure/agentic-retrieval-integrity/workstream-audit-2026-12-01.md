# Agentic Retrieval Integrity and Context Economy — Workstream Audit

Audit date: 2026-12-01 (revision 11; revision 1 at `f283f90` was withdrawn because its verification
claims did not match the gate log and its evidence citations did not match the filesystem; revision 2
described a workstream in which M065 and M066 had not run; revision 3 recorded the post-M065/M066
state and left M064 conditional, which the registry owner lifted to `closed` on the same day; revision 4
recorded that promotion and left M055 conditional, which the owner lifted on the same day;
revision 5 recorded that lifting and left M067 as the one `ready` milestone, which revision 6 closed;
revision 6 left three `conditionally closed` labels whose conditions were already delivered, and the
registry owner lifted all three on the same day, which revision 7 recorded; revision 8 re-audited M060–M067 after closure and registered M068–M070 as `ready`; revision 9 closes the corrective pass that
delivered them; revision 10 re-reviewed M068–M070 after closure and registered M071–M073 as `ready`;
revision 11 records the corrective-pass closure of M071–M073 and of the knowledge-delta M010–M011 pass)
Candidate: commit `3f6b29f` on `release/v0.4.5` — the last commit that changes code or tests, at
which the canonical gate is green end to end; the M054, M063, M065, and M067 promotion records and this
revision land after it and change no code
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
| M054 | 1 | closed | 1 |
| M055–M062 | 8 | closed | 8, one per milestone |
| M063 | 1 | closed | 1 |
| M064 | 1 | closed | 1 |
| M065 | 1 | closed | 1 |
| M066 | 1 | closed | 1 |
| M067 | 1 | closed | 1 |

All sixty-seven registered milestones are closed; none is conditionally closed and none is `ready`. Every milestone from M001 to M067 carries a closure record — sixty-seven records
— and no record names a milestone that does not exist. The sixty-seven plans are accounted for: forty-eight
archived under `plans/archive/implementation/agentic-retrieval-integrity/` and nineteen under
`plans/implementation/agentic-retrieval-integrity/`.

**The workstream is complete.** M067 landed on `3f6b29f` and closed with it: the caller character budget
now binds returned readable text on every representation the surface advertises and at every detail
level, with the pagination window it had to preserve intact. That removed the last open scope, and the
registry owner then lifted the three labels whose conditions were chains to delivered work — M065, then
M063, then M054, in that order — on 2026-12-01. No implementation work, no conditional label, and no
`ready` milestone remain.

## Open scope

None. Every condition the workstream recorded has been discharged and every label lifted; the table is
kept as the record of what each condition was, who carried it, and when it was resolved.

| Milestone | Outstanding condition | Carried by | State |
|---|---|---|---|
| M054 | the payload-economy packages it did not deliver: the canonical fetch representation, the default-detail move, the advertised-schema cost, the uniform argument-error envelope, the `repo_map` local selector, one identifier per card with warning discipline, and the caller character budgets on the PDF and container paths | M063, then M065 for the packages M063 did not deliver, then M067 for the budget | every package landed on `3f6b29f`, the caller character budget included, and the registry owner lifted the label to `closed` on 2026-12-01 |
| M055 | the extraction-signal packages it did not deliver: the duplicate-emission property, the `render_suspected` signal for the `auto` policy, the browser-versus-HTTP `404` parity test, and the five-page live record | M064, then M066 WP3 for the live record | resolved — every package landed, the live record is retained at `~/eggsearch-evidence/2026-12-01/m064/`, and the registry owner lifted the label to `closed` on 2026-12-01 |
| M063 | the packages it did not deliver: the advertised-schema size targets with the build-variant assertion and the advertised-versus-emitted key test, the uniform argument-error envelope across the nine tools, the `repo_map` local selector, the suggested-fetch and next-action caps with an explicit omitted count, and the caller character budget on the container path | M065, then M067 for the budget | every package landed on `3f6b29f`, the caller character budget included, and the registry owner lifted the label to `closed` on 2026-12-01 |
| M064 | WP4's six-page live record: written and then lost, so recorded as unverified | M066 WP3 | resolved — the record is retained at `~/eggsearch-evidence/2026-12-01/m064/`, the condition is met, and the registry owner lifted the label to `closed` on 2026-12-01 |
| M065 | WP8's tail: the caller character budget, which measuring showed to be a defect rather than a missing bound | M067 | resolved — M067 delivered the bound on `3f6b29f` (`067-status.md`) and the registry owner lifted the label to `closed` on 2026-12-01 |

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
7. **Five labels lagged their evidence, and all five have now been lifted.** M064's condition was
   discharged outright and M055's followed it, both lifted on 2026-12-01. The other three — M054, M063,
   and M065 — named conditions whose every package had landed once M067 delivered the caller character
   budget on `3f6b29f`, so the registry owner lifted them in chain order on the same day: M065 for the
   delivered scope plus M067's bound, then M063 for the packages M065 carried, then M054 for the chain.
   Promoting a milestone from `conditionally closed` to `closed` is a registry status decision rather
   than evidence work, and M066's contract is "evidence and record corrections only", so revision 6
   recorded the promotability and this revision records the promotions once they were made. No label is
   deferred now.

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

At revision 7 the workstream was **closed**. All sixty-seven registered milestones were `closed`, none
carried a conditional label, and nothing was `ready`. Revision 8 registered M068–M070 `ready` after the
post-closure audit of M060–M067, so the workstream was `active` again; revision 9 closes all three and
the workstream is **closed** at seventy milestones. The scope was delivered on `3f6b29f`, where the canonical gate
is green end to end, and the promotion records for M054, M063, M065, and M067 land after it and change no
code. M062's WP3 remains a package that was never started inside a closed milestone, blocked on a named
upstream `eggfetch` profile API; it is recorded as not started rather than as an open condition.

No claim in this revision rests on an artifact that cannot be opened.

## Revision 8 — post-closure audit of M060–M067

Scope: the eight milestones M060–M067, their implementation plans, their closure records, the artifacts
retained under `~/eggsearch-evidence/2026-12-01/`, and the code paths those records cite. Method: every
closure matrix was read; every retained artifact was opened and its numbers compared with the record; the
cited source paths, tests, and guards were read; and the canonical gate was re-run at `aef3e19` — 105
`test result: ok` lines, 0 failures, exit 0, clean working tree.

| Finding | Evidence | Disposition |
|---|---|---|
| The fetch warning table and its producers have drifted: the trust advisory every fetch carries and the block-boundary truncation fact reach the caller as `fetch_warning` while `untrusted_external_content` and `fetch_content_truncated` exist, and four entries can never match an emitted string | `src/core/warning.rs:896` and `:943`; `src/core/warning/prefixes.rs:174`; `src/fetch/render/blocks.rs:115`, `:187`; `src/mcp/tools/repo_fetch.rs:858`; all twelve retained probes | M068 `ready` |
| `render_suspected` does not fire on the script-mounted page that motivated it: 23 extracted characters from a 5,808-byte body carrying 2 scripts of 68 tags, under the default (auto) policy | `src/fetch/classify.rs:92`, `:105`; `p2-quotes-js-default.json`; `raw-bodies.json` | M069 `ready` |
| M064's live record reports framed payload length as the extracted character count — 104 against 23 on the thin page, and 78–84 characters of framing on every page — and computes its extracted-to-raw ratios from it | the six default probes' `document.text_chars_returned` against `064-status.md` WP4 | M069 `ready` |
| Three closed plans still carry `Status: conditionally closed`; one record states two gate counts; one recorded command cannot produce the files it names | `054`, `063`, `065` plan headers; `063-status.md`; `066-status.md`; brace expansion of its `REPORT` argument | M070 `ready` |
| M060, M061, M062, M066, and M067 were re-checked and no further defect was found: the sweep re-take scores 6/9 with the recorded digest, the ClientHello capture reproduces the recorded observation exactly, M061's move count is pinned by its unit tests, M066's retained tree matches its records, and M067's bound matrix and pagination pins pass | retained tree; `tests/bot_challenge_sweep.rs`; `src/fetch/render/streaming.rs` tests; `tests/web_fetch_integration.rs`; `tests/batch_fetch_retrieval.rs` | no action |

Nothing closed was reopened. Each finding extends a requirement a closed milestone recorded as delivered, so
each is registered as a new plan under `plans/003-planning-process.md` §7. No production source, test, or
fixture changed in this revision, and no retained artifact was moved or rewritten. The workstream is
`active` again with M068–M070 `ready`.

## Revision 9 — corrective pass closure, M068–M070

Scope: M068, M069, and M070, their implementation plans, their closure records, the code and fixtures
they add, and the artifacts retained under `~/eggsearch-evidence/2026-12-01/m068/`,
`~/eggsearch-evidence/2026-12-01/m069/`, and `~/eggsearch-evidence/2026-12-02/m009/`. Method: every
closure matrix was read against the code path it cites; every retained artifact was opened and its
codes, severities, and character counts compared with the record; the cited tests were run; and the
canonical gate was re-run on the candidate — 6,808 passed, 0 failed, 32 ignored, exit 0.

| Finding | Evidence | Disposition |
|---|---|---|
| The trust advisory now names its fact and keeps its severity | `p1-trust-advisory.json` reports `codes: ["untrusted_external_content"]`, `severities: ["warning"]` over a live HTTP 200; `prefixes::tests::the_trust_advisory_is_typed_and_keeps_its_warning_severity` | delivered |
| The matcher reaches every producer, and the table holds nothing unreachable | Twelve table entries keyed off producer constants in `src/core/warning/prefixes.rs`; `every_producer_warning_maps_to_its_intended_code` and `every_fetch_warning_table_entry_is_reachable` | delivered |
| One fact still has no code | `table has irregular row lengths; rendering may be incomplete` at `src/fetch/render/blocks.rs:597` still publishes `fetch_warning`; M068 forbids a new variant and no existing code names the fact | recorded as a known limitation in `068-status.md`, not a defect |
| `render_suspected` fires for the shape that motivated it | `tests/fixtures/m069/script-mounted.html` (5,642 bytes, 2 scripts) fires; `complete-article.html` (6,129 bytes, 0 scripts) does not; one unit and two integration tests; `p2-quotes-js-auto.json` retained | delivered |
| M064's record measures the quantity it names | `064-status.md` § Record corrections carries the extracted/framed/raw table and recomputes the six ratios from `raw_chars` | delivered |
| The planning control surface agrees with itself | `054`/`063`/`065` headers read `Status: closed`; `063-status.md` reads 105 in both places and states its counting rule; `066-status.md` records a `for n in 1 2 3` loop and why a brace expansion writes one file | delivered |
| M068, M069, and M070 were re-checked for further defects and none was found | the suites that pin them — `web_fetch_integration` 149, `evidence_contract` 14, `static_guards` 69, `docs_links` 7 — all pass on the candidate | no action |

Nothing closed was reopened. The two deviations the records name are accepted rather than corrected:
M069's trigger measures the raw body against extracted text length instead of DOM text (a DOM measure
would need a second pass the plan forbids), and M068's `selector_no_match` maps onto the existing
`SelectorNoBlocks` (a new variant is forbidden and the message distinguishes the outcomes). M070's
own limitation stands: nothing mechanically prevents the divergence it fixed from recurring.

At revision 9 the workstream is **closed** again: all seventy registered milestones are `closed`,
nothing carries a conditional label, and nothing is `ready`. The canonical gate is green on commit
`a7cc189` on `release/v0.4.5`, which carries M068, M069, M008, and M009 together; this revision and
the records it closes land after that commit and change no code.

## Revision 10 — post-closure review of M068, M069, and M070

Scope: the closure records of M068, M069, and M070, the code, tests, fixtures, and planning records
they name, and the control surface they left behind. Method: every closure claim was read against the
code path it cites; the retained artifacts under `~/eggsearch-evidence/2026-12-01/m068/`,
`~/eggsearch-evidence/2026-12-01/m069/`, and `~/eggsearch-evidence/2026-12-02/m009/` were **not**
opened, so every claim resting on them stays unverified; and the canonical gate was re-run on the
candidate — 6,808 passed, 0 failed, 32 ignored, exit 0.

Thirteen defects were found. Every one of them extends a requirement a closed milestone recorded as
delivered, so none reopens a closed milestone: each is registered as a new plan under
`plans/003-planning-process.md` §7.

| # | Finding | Evidence | Corrective plan |
|---|---|---|---|
| 1 | The injection-marker fact carries no typed code on the HTTP path, and the HTTP and browser paths emit it under two different strings | `src/fetch/client.rs:2281-2283` and `src/fetch/browser/navigate.rs:491-495` emit strings no table key matches; `src/fetch/client.rs:1811` publishes no structured warning for the fact; `src/fetch/browser/navigate.rs:674-685` publishes a structured one beside a generic twin | M071 `ready` |
| 2 | The compatibility statement is false for the short `warnings` list | `plans/closure/agentic-retrieval-integrity/068-status.md` § Compatibility and migration against `src/core/warning.rs:966-973` and `git show a7cc189^:src/core/warning.rs:896` | M071 `ready` |
| 3 | Two table keys duplicate producer-built prefixes as hand-maintained literals | `src/core/warning/prefixes.rs:190-191` against `src/fetch/render/blocks.rs:36-38` and `:42-45` | M071 `ready` |
| 4 | The published code list omits two of the seven fetch codes | `docs/tool-matrix.md:152` against `architecture/mcp.md:153` | M071 `ready` |
| 5 | The evidence-contract test asserts literals instead of the producer constants | `tests/evidence_contract.rs:951-963` | M071 `ready` |
| 6 | Three producers publish facts no existing code names, and only one of the four is disclosed | `src/fetch/client.rs:1768`, `src/fetch/pdf.rs:884-886`, `src/fetch/browser/navigate.rs:506` against `068-status.md` § Known limitations 1 | M071 `ready` |
| 7 | The trigger's doc comment claims a script count the render path already computed | `src/fetch/classify.rs:100-104` against `:110`; `architecture/fetch.md:1062-1065` | M072 `ready` |
| 8 | The closure record's cost statement is not what the code does | `069-status.md` § Requirement-to-evidence mapping, criterion 1 against `src/fetch/classify.rs:110` | M072 `ready` |
| 9 | Nothing pins the bytes of the two fixtures the signal is measured on | `tests/fixtures/m069/script-mounted.html` (5,642 bytes, 2 script markers) and `complete-article.html` (6,129 bytes, 0) | M072 `ready` |
| 10 | One dependency line still carries a stale label | `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md:80` against `plans/closure/agentic-retrieval-integrity/055-status.md:15` | M073 `ready` |
| 11 | Two control-surface rows describe their own finding in the present tense | `plans/registry.md:64` and `plans/subsystems/agentic-retrieval-integrity-roadmap.md:239` | M073 `ready` |
| 12 | The workstream's status word has no rule behind it | audit revision 9's closing sentence against `plans/registry.md:30` and `roadmap.md:3` | M073 `ready` |
| 13 | Nothing prevents the divergence M070 fixed | `070-status.md` § Known limitations 1 | M073 `ready` |

Verified as sound, needing no corrective: the matcher compares exactly, so `selector_no_match` does
not collide with `selector_no_blocks`; the retired `fetch_content_truncated` and
`fetch_links_truncated` keys are gone; both guard tests fail on a deleted table entry; M069's rule
is `text_len < 200`, a script count of at least 2, and `body.len()` at least 32 times `text_len`,
with no domain rule and no escalation; the six corrected ratios in M064's record recompute to
0.1546, 0.0040, 0.2523, 0.0725, 0.0194, and 0.0115; M008's rung order and constants (1, 45, 30,
183) match its plan; `core` does not import `meta`; a recorded conflict never resolves; and the
eleven published rows keep their dates.

Nothing closed was reopened. The three registered plans are M071
(`plans/implementation/agentic-retrieval-integrity/071-fetch-warning-producer-coverage-and-record-correction.md`),
M072
(`plans/implementation/agentic-retrieval-integrity/072-extraction-signal-record-accuracy-and-fixture-pin.md`),
and M073
(`plans/implementation/agentic-retrieval-integrity/073-planning-status-reconciliation-remainder.md`).
The knowledge-delta subsystem carries its own post-closure review of M008 and M009, registered as
M010 and M011 under `plans/implementation/knowledge-delta/`.

At revision 10 the workstream is **active** again: seventy registered milestones are `closed` and
M071–M073 are `ready`. The canonical gate is green on commit `a7cc189`, which carries M068, M069,
M008, and M009 together; this revision and the plans it registers land after that commit and change
no code.

## Revision 11 — corrective-pass closure and status reconciliation, M071–M073 and M010–M011

Scope: M071, M072, and M073 in agentic retrieval integrity, and M010 and M011 in knowledge-delta; their implementation plans, closure records, and synchronized roadmaps and registry rows. Method: all five closure records and their current control-surface entries were checked; the planning-consistency guard passed on the final matching plan/record pairs; a temporary M073 status mismatch made that guard fail with both paths named and was restored; the targeted dependency-label sweep returned no matches; the Rust static-guard suite passed 69/69 and the documentation-link suite passed 7/7. The merged-candidate canonical gate was run by the integrating parent on `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`: exit 0, with 105 test binaries reporting `test result: ok` and none reporting `test result: FAILED`, 6811 tests passed and 32 were ignored across the aggregate run, `repo-hygiene: ok`, `planning-consistency: ok`, and `catalog-verify: manifest and coverage table are current`. The gate ran with `RUSTUP_TOOLCHAIN=1.89.0`.

| Corrective | Closed scope | Closure record |
|---|---|---|
| M071 | Fetch warning producer coverage and record correction | `plans/closure/agentic-retrieval-integrity/071-status.md` |
| M072 | Extraction-signal record accuracy and fixture pin | `plans/closure/agentic-retrieval-integrity/072-status.md` |
| M073 | Planning-status reconciliation remainder; planning text and one Python status check | `plans/closure/agentic-retrieval-integrity/073-status.md` |
| M010 | Derived cutoff ladder completeness and the `published_only` guard | `plans/closure/knowledge-delta/010-status.md` |
| M011 | Catalog validation parity and documentation guard | `plans/closure/knowledge-delta/011-status.md` |

No closed milestone was reopened. The roadmap rule derives the status word from the registered milestone set, never from a precedent: a workstream is `closed` only when every registered milestone is `closed`, and is `active` otherwise. The same result is used by the audit's latest revision, the registry subsystem row, and the roadmap status line. It yields agentic retrieval integrity `closed` with M001–M073 closed, and knowledge-delta `closed` with M001–M011 closed. Repository-hardening remains `active` because M006 is `superseded` by ADR-0014.

At revision 11 the agentic retrieval integrity workstream is `closed`: all seventy-three registered milestones M001–M073 are `closed`; nothing is `ready`. Milestones not closed: none. The knowledge-delta workstream is also `closed` under the same rule. The merged-candidate `make check` on `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01` is green as recorded above; the closure commit re-gates the final tree and records that result in its commit message.

# M022 — Audit Record Truth and Missing Coverage: Closure Record

Status: closed
Date: 2026-12-08
Baseline: `65ca884` (`release/v0.4.5`, M018, M019, and M020 closed)
Closing change set: `eb8394d` (`test(knowledge-delta): restore the cut-signal and fallback coverage and pin the lookup ladders` — the two restored tests, the ladder-agreement lookups, the two ratchets, and the re-measured test inventory) and the closing commit that carries this record, the M022 plan, the three corrected closing records, the M018 plan citation, the addendum, and the registry. The closing commit is identified by the command that resolves it, `git log -1 --format=%H -- plans/closure/mcp-tool-surface/022-status.md`, because a record cannot carry the hash of the commit whose content it is; `git log --oneline 65ca884..HEAD` lists those two commits and nothing else.
Plan: `plans/implementation/mcp-tool-surface/022-audit-record-truth-and-missing-coverage.md`
Evidence: `~/eggsearch-evidence/2026-12-08/m022-audit/` (the audit that registered this milestone) and `~/eggsearch-evidence/2026-12-08/m022/` (the gate, the three revert logs, and the restored run).

This record captures the completed M022 evidence and verification. The canonical gate passed on the tree carrying every code, test, and documentation change in this milestone, and the implementation plan, closure record, registry, and addendum are synchronized to `closed`.

M018, M019, and M020 remain `closed`; none of their acceptance criteria, baselines, or delivered rules is reopened or withdrawn. This milestone corrects three sentences in those records that misdescribe their own retained payloads, records the one criterion count that was never reconciled, restores the two tests M018's plan required, and pins the two model-id lookup ladders against each other. `src/meta/knowledge_delta/catalog.json`, the advertised surface, and M021's attempt divisor are untouched.

## Delivered work

| WP | Change | Evidence |
|---|---|---|
| WP1 | The M018 record states the `t12` split its own payload measures. `:33` now reads: the four `yahoo` rows are two `timed_out` and two `interrupted_by_deadline`, while `brave` and `duckduckgo` are four and four `interrupted_by_deadline`; the classification is per attempt, so one provider contributes to both counters in one run. `:58` carries the same shape, and a reconciliation paragraph at `:60` records the plan's 13 against the delivered 10 + 2, decomposes all 20 attempts, and explains the difference: the pre-change 13 was 10 cut rows, 2 provider-raised `yahoo` timeouts, and 1 `startpage` row that is a blocked page in the closing run, so the count was never 13 cut attempts. | `plans/closure/mcp-tool-surface/018-status.md:33`, `:58`, `:60`; baseline payload `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/out-trial/t12-kb-model-canonical.json`; closing payload `~/eggsearch-evidence/2026-12-08/m018/out/t12-kb-model-canonical.json` |
| WP2 | The M019 record's claims are scoped to the spelling its own deviation permits. `:28` now says criteria 2 and 3 are met by the spelling that is not any stored id, the upper-cased one, and that the all-lower spelling resolves because it is the twin row's own exact id, so the criterion's `resolves to nothing` is true of the upper-cased spelling only. `:89` says each of the five ambiguous groups refuses the spelling that is not a stored id and names its two colliding spellings, while the all-lower spelling resolves to its own twin row. The deviation section's own reasoning is unchanged. | `plans/closure/mcp-tool-surface/019-status.md:28`, `:89` |
| WP3 | The three closing records name the five-commit closing set with one clause per commit (`81cf66f` code, tests, and documentation; `2e35754` closure records and the plan, registry, and addendum; `5cd84ab` line-range citations; `632c8b7` the fetch in-module test count; `65ca884` the final gate-log citation). Their gate bullets carry the measured decomposition: 105 test-binary invocations and 6,989 passed, 0 failed, 32 ignored; the `--all-features` lane alone is 103 invocations and 6,985 passed, of which 99 are distinct integration suites; the remaining two invocations are the `documents` and `mcp_schema_slimming -- build_variant` feature-off parity reruns, which account for the other four passes. No record cites a `/tmp` path; each cites the durable closing log. `020-status.md:19` says the document character-clause assertion is added in the fetch tool's test module, not moved. | `plans/closure/mcp-tool-surface/018-status.md:6`, `:23`, `:74`; `019-status.md:6`, `:24`, `:79`; `020-status.md:6`, `:19`, `:22`, `:71` |
| WP4a | The adapter cut-row signal test M018's `:278-280` required now exists. It drives one aborted provider and one provider-raised `EngineError::Timeout` through one fan-out under a shared deadline and asserts the published `attempt_outcome` is `InterruptedByDeadline` for the aborted provider and `TimedOut` for the provider-raised timeout. | `src/meta/adapter/tests.rs:2686` (`the_cut_signal_is_published_for_an_aborted_provider_and_not_for_a_provider_timeout`), with the test-only `TimeoutMockEngine` above it |
| WP4b | The warning-prefix fallback M018's `:188-190` promised is disclosed in the code path's own test. It builds a response with no attempt ledger, asserts `cut_provider_ids` publishes no cut set, and asserts `record_attempts` classifies a `timeout` failure as `InterruptedByDeadline` when the warnings carry the `request_deadline_exceeded:` prefix and as `TimedOut` when they do not. M018's post-change citation was corrected from `:269-272` to `:275-278`, recording that the shift is M018's own edit. | `src/meta/knowledge_delta/execute.rs:1528` (`fallback_classification_tests`), test at `:1579`; `plans/implementation/mcp-tool-surface/018-knowledge-brief-deadline-classification-truth.md:189` |
| WP5 | The two model-id lookup ladders are pinned against each other. One test enumerates every catalog row in its exact, all-lower, and upper-cased spellings and asserts that a spelling the catalog resolves yields that row's own cutoff through `resolve_cutoff_with_facts` while a spelling the catalog refuses yields none. The other pins each ambiguous folded key: the catalog refuses the upper-cased spelling and the ladder returns no cutoff, so a future catalog refresh that makes the divergence real fails the pin instead of silently moving a rung. | `src/meta/knowledge_delta/execute.rs:1656` (`ladder_agreement_tests`), tests at `:1691` and `:1730` |
| WP6 | The canonical gate ran; the catalog digest, the advertised surface, and the two files' size ratchets were re-measured; the test inventory was refreshed; and this record, the plan status, the addendum, and the registry moved together. | `~/eggsearch-evidence/2026-12-08/m022/gate.log` (`GATE_EXIT:0`); `make catalog-verify` reported `catalog-verify: manifest and coverage table are current` |

### Deviation from the plan

Four things are recorded rather than silently absorbed.

1. **The fallback is not reachable end-to-end.** `MetadataSearchAdapter` always publishes an attempt ledger, so `cut_provider_ids` never returns `None` for the shipped adapter, and the fallback exists for an adapter that publishes no ledger. The plan asked for a test that exercises the fallback at `:275-278` feeding `deadline_interrupted_by_call` at `:864` and the `None` arm at `:876`; with no production seam to inject a response, the test pins the three units the fallback is composed of — the ledger-less condition, the prefix predicate, and the `None` arm — and the producer-side literal is pinned independently by the adapter's own `request_deadline_exceeded:` assertions. No production line changed.
2. **Two size ratchets moved.** `src/meta/adapter/tests.rs` grew from 2,668 to 2,729 lines, so its ceiling moved from 2,700 to 2,760. `src/meta/knowledge_delta/execute.rs` grew from 1,588 to 1,754 lines, over the ordinary 1,600-line ceiling, so it gained an explicit 1,760-line ratchet with a next-slice note in `architecture/maintenance.md` and the matching entry in `tests/static_guards.rs`; the note names moving the four in-module test modules into `execute/tests.rs` as the next slice. No production behavior changed.
3. **The test inventory snapshot was re-measured.** The counts table is documented as a snapshot to re-measure at each closure, and this closure re-measured it: `--all-features` 7,020 listed with 32 ignored, `--features mock` 6,966 listed with 6 ignored, dated 2026-12-08. The per-suite prose counts did not move.
4. **The closing commit is identified rather than cited by hash.** A record cannot contain the hash of the commit that contains it, so the change-set line cites `eb8394d` and resolves the record-bearing commit with `git log -1 --format=%H -- plans/closure/mcp-tool-surface/022-status.md`. M018, M019, and M020 name all five of their closing commits only because this milestone wrote those citations afterwards; adding a third M022 commit to cite the second would leave the record one commit behind again and change nothing a reader can act on.

## Requirement-to-evidence matrix

| # | Requirement | Evidence |
|---|---|---|
| F1 | The M018 record states the per-attempt `t12` split and no longer implies the classification is per provider. | `018-status.md:33` and `:58` name two `timed_out` and two `interrupted_by_deadline` `yahoo` rows; the payload's decomposition is quoted in the record. |
| F2 | M018 criterion 2 is reconciled rather than silently short. | `018-status.md:60` states the plan's 13, the delivered 10 + 2, and the reason for the difference, citing both payloads. |
| F3 | The M019 record claims only what its deviation permits. | `019-status.md:28` and `:89` scope `resolves to nothing` to the upper-cased spelling; no sentence claims all five groups resolve to nothing. |
| F4 | The two lookup ladders' agreement is pinned without a behavior change. | The three-spelling test and the ambiguous-key pin pass on the embedded catalog; the WP5 mutation log shows both fail when `facts_folded` is made to resolve an ambiguous key. |
| F5 | The two tests M018's plan required exist and fail for the named reason when their rule is reverted. | `src/meta/adapter/tests.rs:2686`; `execute.rs:1579`; the WP4a and WP4b mutation logs each fail the named test for the named reason. |
| F6 | The all-cut aggregate message stays a disclosed, out-of-scope limitation. | `018-status.md:79` keeps the disclosure; this milestone changed no message. |

## Acceptance criteria

| # | Criterion | Evidence |
|---|---|---|
| 1 | `018-status.md:33` and `:58` state the per-attempt split. | Verified in the file; the claims are quoted in WP1 above. |
| 2 | The criterion 2 reconciliation names the plan's 13, the delivered 10 + 2, the reason, and the payload. | `018-status.md:60`. |
| 3 | `019-status.md:28` and `:89` state which spelling meets criteria 2 and 3. | Verified in the file; no sentence claims all five groups resolve to nothing. |
| 4 | All three records name the five commits and their gate bullets agree with the measured decomposition. | `grep -n` over the three records finds `81cf66f`, `2e35754`, `5cd84ab`, `632c8b7`, and `65ca884` in each, and 105 / 103 / 99 / 6,989 / 6,985 in each gate bullet. |
| 5 | No closing record cites a `/tmp` path. | `grep -n /tmp` over the three records returns nothing. |
| 6 | `020-status.md:19` says added, not moved. | Verified in the file. |
| 7 | The adapter cut-row test and the fallback test exist at the paths M018's plan named, and each fails under the corresponding revert. | WP4a and WP4b revert logs; M018's fallback citation now points at `:275-278`. |
| 8 | The ladder pin exists, passes on the embedded catalog, and changes no production line. | WP5 revert log; `git diff` for `src/meta/knowledge_delta/catalog.rs` and `src/meta/adapter/web.rs` is empty. |
| 9 | `make check` is green, `planning-consistency` passes, the catalog digest is unchanged, and `tools/list` is byte-identical at the pinned sha256. | Gate result below; `make catalog-verify` current; the pinned 34,049 bytes and `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067` assertion passed inside the gate. |

## Focused suite results

| Suite | Result |
|---|---:|
| `tests/knowledge_delta_brief.rs` | 54 passed |
| `tests/knowledge_delta_catalog.rs` | 36 passed |
| `src/meta/adapter/tests.rs` in-module tests | 115 passed |
| `src/meta/knowledge_delta/execute.rs` in-module tests | 8 passed |
| `tests/static_guards.rs` | 72 passed |

## Revert evidence

| Rule reverted | Test that failed | Log |
|---|---|---|
| The adapter's cut row for an unaccounted provider recorded `TimedOut` instead of `InterruptedByDeadline` | `the_cut_signal_is_published_for_an_aborted_provider_and_not_for_a_provider_timeout` (`aborted did not publish InterruptedByDeadline: [Some(TimedOut)]`) | `~/eggsearch-evidence/2026-12-08/m022/wp4a-mutation.log` |
| `record_attempts`'s `None` arm returned `false` instead of `deadline_interrupted_by_call` | `the_deadline_warning_prefix_classifies_a_ledger_less_cut_as_an_interruption` (`left: TimedOut`, `right: InterruptedByDeadline`) | `~/eggsearch-evidence/2026-12-08/m022/wp4b-mutation.log` |
| `Catalog::facts_folded` resolved an ambiguous key to its first row | Both ladder tests, naming the key, both surfaces' outcomes, and the date the ladder would have returned | `~/eggsearch-evidence/2026-12-08/m022/wp5-mutation.log` |

Every revert was restored; `~/eggsearch-evidence/2026-12-08/m022/restored.log` records the four tests passing again (1 + 1 + 2), and the gate below ran after the restores.

## Measured surface

| Surface | Measured | Unchanged ceiling | Margin |
|---|---:|---:|---:|
| Full `tools/list` | 34,049 bytes; SHA-256 `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067` | ≤ 34,062 bytes | 13 bytes |
| Compact `tools/list` | 21,734 bytes | < 22,114 bytes | 380 bytes |
| All tool definitions | 34,039 bytes | ≤ 34,052 bytes | 13 bytes |

The pins live at `tests/mcp_schema_slimming.rs:642-696` and passed inside the gate. The suite printed `m011-tools-list bytes=34049 sha256=f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067 compact_bytes=21734` and `all-tool-definitions bytes=34039` (log: `~/eggsearch-evidence/2026-12-08/m022/surface.log`); no schema text, argument, warning code, or advertised property was added, so the surface did not move.

The bundled catalog is unchanged: 391,004 bytes, sha256 `087ecee278f9de5b51caa041b7ada5338c64fad590f346d739be6e4a36ae3f83`, 700 rows, and `make catalog-verify` reports the manifest and coverage table current.

## Gate result

- `RUSTUP_TOOLCHAIN=1.89.0 make check` passed on the tree carrying every code, test, and documentation change in this milestone: `GATE_EXIT:0`. The run is 105 test-binary invocations and 6,993 tests passed, 0 failed, 32 ignored. The `--all-features` lane alone is 103 invocations and 6,989 passed, of which 99 are distinct integration suites; the remaining two invocations are the `documents` and `mcp_schema_slimming -- build_variant` feature-off parity reruns. The four added tests account for the difference from the 6,989 the M018, M019, and M020 records cite. Log: `~/eggsearch-evidence/2026-12-08/m022/gate.log`.
- The same gate re-ran on the closed tree, after this record and the plan, addendum, and registry status flips were written and before this record's own citation fixes: `GATE_EXIT:0`, 105 test-binary invocations, 6,993 passed, `planning-consistency: ok`, and `catalog-verify: manifest and coverage table are current`. Log: `~/eggsearch-evidence/2026-12-08/m022/gate-closing.log`.
- `python3 packaging/check-planning-consistency.py` reported `planning-consistency: ok` inside both gate runs and again on the final tree after those citation fixes.

## Known limitations

- The warning-prefix fallback cannot be exercised through the shipped adapter, because `MetadataSearchAdapter` always publishes an attempt-derived ledger and the fallback only fires without one. Its classification is pinned at its three units, and the producer-side literal is pinned by the adapter's own deadline-warning assertions.
- M018's plan carries three further stale internal citations outside this milestone's single in-scope correction: `record_attempts` at `:825-876`, the flag hand-off at `:287-302`, and the `TimedOut` arm at `:839-850` now stand at `:857-912`, `:294-302`, and `:881-882`. They describe behavior that did not change and are left for a future record pass rather than widened into this milestone.
- The all-cut aggregate message stays as M018 disclosed it: an all-cut brief still emits both the aggregate `every selected provider failed; …` sentence and the `knowledge_brief_retrieval_deadline_exhausted: …` sentence. It is out of scope here, as it was there.

## Closure

M022 is closed on the verified tree: the three records say what their retained evidence says, M018 criterion 2 is reconciled, the five-commit closing set and the measured gate decomposition are recorded, the adapter cut-row signal test and the warning-prefix fallback test M018's plan required are restored, the two model-id lookup ladders are pinned against each other, the catalog digest and the advertised surface are unchanged, and the canonical gate passed.

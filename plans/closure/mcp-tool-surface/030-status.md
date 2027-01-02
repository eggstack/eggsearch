# M030 — M023–M026 Record, Registry, and Residual-Claim Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: 4ec0d48 (release/v0.4.5) plus the uncommitted M023–M026 change set
Plan: plans/implementation/mcp-tool-surface/030-m023-m026-record-registry-and-residual-claim-truth.md
Evidence: ~/eggsearch-evidence/2026-12-09/m030/ (mutation transcripts and check replays)
Registered by: the 2026-12-08 post-closure review of the M023–M026 tree
  (~/eggsearch-evidence/2026-12-08/review/findings.md §F8–F11).

The four M023–M026 closure records now agree with their own closed status, the registry rows say
`closed`, and two new planning checks make both drifts fail closed. The M023 skip message lost its
unreachable arm; the emitted string for every live path is unchanged.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Registry rows | The milestone-table rows for M023, M024, M025, and M026 changed status `ready` → `closed`. The subsystem status cell on line 27 was already correct and is unchanged. | plans/registry.md:55-58 |
| WP2 — Planning check | `check_registry_plan_statuses` compares a milestone-table row's status cell against the plan's leading status for the `mcp-tool-surface` plan paths in the registry and the addendum's section 4; `check_closed_record_gate_claims` fails when a closed record that claims `GATE_EXIT: 0` also denies its gate. | packaging/check-planning-consistency.py:31-139, :200-201 |
| WP3 — Record corrections | Each of the four records was corrected in place, keeping every retained path and every measured figure, and gained one review line. | plans/closure/mcp-tool-surface/023-status.md through 026-status.md |
| WP4 — M023 dead branch | `kev_lookup_skipped_message` lost its unreachable second arm and its helper assertion; the emitted sentence and the stable prefix are unchanged. | src/meta/security_search.rs:48-50, :1747-1756 |
| WP5 — Mutation proof and closure | Both checks were made to fail by contradicting the tree, then reverted, and the replayed checks are retained. | ~/eggsearch-evidence/2026-12-09/m030/ |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | The registry rows for M023–M026 say `closed` and agree with their plans, and the new registry check fails when a row disagrees. | Met: plans/registry.md:55-58 read `closed`, and the mutation transcript `registry-mismatch-recheck.log` records the failure "registry mismatch: M023 security search KEV enrichment identifier truth row status 'ready' != plans/implementation/mcp-tool-surface/023-security-search-kev-enrichment-identifier-truth.md leading status 'closed'". The addendum transcript `addendum-mismatch-recheck.log` records the same failure for the addendum's section 4 row. |
| 2 | No closed record that claims `GATE_EXIT: 0` also denies its gate, and the new check fails when one is reinstated. | Met: the mutation transcript `closed-record-denial-recheck.log` records the failure "closed record gate contradiction: plans/closure/mcp-tool-surface/026-status.md claims GATE_EXIT: 0 and contains a denial of the same gate". The four corrected records now state one gate result each. |
| 3 | Each of the four records states one gate result, with the log path and the totals, and no criterion reads unverified. | Met: each record carries the review line naming ~/eggsearch-evidence/2026-12-08/review/gate-review.log with GATE_EXIT: 0; 7,004 passed, 0 failed, 32 ignored, and the requirement-to-evidence matrices report the criterion as met. |
| 4 | `kev_lookup_skipped` keeps its prefix and its emitted sentence, and the unreachable arm and its helper assertion are gone. | Met: src/meta/security_search.rs:48-50 returns the single sentence "kev_lookup_skipped: no CVE identifier was supplied or found in selected advisories", and the test at :1747-1756 asserts the stable prefix, the exact sentence, and the absence of the removed wording. The file is 2,265 lines, down from 2,272, inside the 2,300-line ratchet. |
| 5 | The canonical gate passes, `planning-consistency: ok`, and the surface stays pinned. | Met; see Gate result and Measured surface. |

## Focused validation

```
python3 packaging/check-planning-consistency.py                      planning-consistency: ok
cargo test --locked --all-features --lib                            4072 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test mcp_tools                    50 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test repo_workflow               113 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test static_guards                74 passed; 0 failed; 0 ignored
```

## Mutation proof

Three contradictions were introduced, each reverted immediately, with the transcripts retained under
~/eggsearch-evidence/2026-12-09/m030/:

| Transcript | Contradiction | Observed failure |
|---|---|---|
| registry-mismatch-recheck.log | M023's registry status cell set back to `ready` | `planning-consistency: registry mismatch: M023 … row status 'ready' != … leading status 'closed'` |
| addendum-mismatch-recheck.log | M023's addendum section 4 status cell set back to `ready` | `planning-consistency: addendum mismatch: M023 — Security search KEV enrichment identifier truth row status 'ready' != … leading status 'closed'` |
| closed-record-denial-recheck.log | a gate-denial phrase reinstated in 026-status.md | `planning-consistency: closed record gate contradiction: plans/closure/mcp-tool-surface/026-status.md claims GATE_EXIT: 0 and contains a denial of the same gate` |

The first addendum attempt exposed a false negative in the new check: the addendum's section 4 table
is split by a blank line before M023, so the parser stopped at the first non-table line and excluded
M023–M030. The parser was corrected to continue across a blank line only when the next line is still
a table row, and the addendum mutation then failed as intended. The final replay with everything
reverted is retained as `final-planning-consistency-recheck.log` and prints `planning-consistency: ok`.

## Measured surface

| File | Baseline 4ec0d48 lines | Closing lines | Note |
|---|---:|---:|---|
| src/meta/security_search.rs | 2,170 | 2,265 | The unreachable arm and its assertion removed; the 2,300-line ratchet in architecture/maintenance.md is unchanged. |
| packaging/check-planning-consistency.py | 160 | 272 | Two new checks. |

The closing tree also carries the M023–M026 change set, so the column delta is not attributable to
this milestone alone.

The advertised surface is unchanged: full `tools/list` 34,050 bytes, SHA-256
b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, fingerprint 340dde5144f22b34;
compact `tools/list` 21,734 bytes; all tool definitions 34,040 bytes; 12 bytes below the
34,062-byte ceiling.

The M023 closure record's own measured surface table still reports `src/meta/security_search.rs` at
2,272 lines and 87,905 bytes, which is the value measured when M023 closed. M030 owns the move to
2,265 lines and the record keeps its own measured figure, per the plan's rule that a correction never
rewrites a measured figure.

## Gate result

The canonical gate passed on the tree that carries this change: **GATE_EXIT: 0**; 105
test-binary invocations; 7,015 passed, 0 failed, 32 ignored. Logs:
`~/eggsearch-evidence/2026-12-09/gate-impl.log` (the implementation tree) and
`~/eggsearch-evidence/2026-12-09/gate-closing.log` (the closing tree with this record in place);
both runs carry the same totals.
The planning check prints `planning-consistency: ok`.

## Residuals

Two pre-existing registry drifts in other subsystems are outside this milestone's scope and are
recorded here rather than edited:

- plans/registry.md:99 — the retrieval-quality-evidence-extension row for
  `plans/implementation/retrieval-quality-evidence-extension/001-expanded-live-and-consumer-acceptance.md`
  reads `active` while that plan's leading status is `closing`.
- plans/registry.md:106 — the pdf-ingestion-fidelity row for
  `plans/implementation/pdf-ingestion-fidelity/006-artifact-availability.md` reads `closing` while
  that plan's leading status is `ready`.

The new registry check is scoped to the milestone-table rows whose path cell is exactly a backticked
`plans/implementation/mcp-tool-surface/*.md` path, plus the addendum's section 4 rows. The broader
reading the plan's prose admits scans prose cells and the other subsystems' rows, which yields 49
false positives on this tree and would fail the gate on the two unrelated drifts above. Correcting
those two rows belongs to the subsystems that own them.

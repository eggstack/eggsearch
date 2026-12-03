# M075 — Audit Revision-Header Accuracy and Cutoff-Recovery Discoverability — Closure Evidence

Status: closed
Date: 2026-12-03

## Source plan and roadmap

Source plan: `plans/implementation/agentic-retrieval-integrity/075-audit-revision-header-accuracy-and-cutoff-recovery-discoverability.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M075

Registered by: `plans/registry.md` revision 14 for the stale audit revision header and the
cutoff-recovery discoverability gap. Closed by revision 21.

Decision authority: `plans/003-planning-process.md` §7, under the constraint set inherited from
M068 and M074 plus the plan's own: no new `WarningCode`, tool, preset, provider, default,
advertised-schema change, or hidden argument.

## Repository baseline reviewed

Plan baseline: `8fb8087` on `release/v0.4.5`. The implementation landed on `79fb380`, which is
also `origin/release/v0.4.5` at the time of writing; that commit carries the M076 closure record
and the reconciliation of its status.

## Executive finding

M075 is closed, and with it the agentic retrieval integrity workstream: M001–M077 are all
`closed` and nothing is `ready`.

Two bounded defects are fixed. The workstream audit's header claimed `revision 9` while the
document carried `## Revision 10` and `## Revision 11`; the header now claims revision 11 and
enumerates every revision through 11, with the withdrawal history intact. `packaging/check-planning-consistency.py`
now fails closed when any `plans/**/workstream-audit-*.md` header's revision claim differs from the
document's highest `## Revision N` section, naming both numbers.

The second defect was that `knowledge_brief` named the state `no_cutoff_resolved` but never the
argument that resolves it. The warning now reads:

```
knowledge_brief_no_cutoff_resolved: no model or caller cutoff resolved; dated sources cannot be
compared; pass cutoff_override with date, precision, source, and reason to state the cutoff yourself
```

The reason code and the prefix are unchanged, `next_actions` still names only `fetch` and
`research_search`, and no response key was added. The hidden manual-cutoff alias the request asked
for is declined on the plan's recorded evidence: `cutoff_override` already exists on the advertised
surface with four required subfields, and a bare date would carry `unknown` precision, force
`indeterminate` comparisons, and bypass the near-miss repair that already routes `cutoff`,
`knowledge_cutoff`, and `cutoff_date` to it.

## Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| WP1 — the audit header's claim equals the highest revision section, through 11 | `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md` header: `revision 11`, with revisions 10 and 11 enumerated and revisions 1–9 preserved | pass |
| WP2 — the guard passes on the corrected tree | `python3 packaging/check-planning-consistency.py` → `planning-consistency: ok` | pass |
| WP2 — the guard fails naming both numbers when the header is seeded stale | Seeded `revision 9`: `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md header claims revision 9 but the highest ## Revision section is revision 11`; restored → `ok` | pass |
| WP2 — existing repository-hardening assertions still pass | `check-planning-consistency.py` `main()` runs the audit check after `check_plan_status_records` and the hardening assertions; the suite reports `ok` | pass |
| WP3 — no cutoff and no override still succeeds and names the argument with all four subfields | `the_no_cutoff_warning_names_the_recovery_argument`; negative control below | pass |
| WP3 — the reason code and prefix are unchanged | Assertion on the `knowledge_brief_no_cutoff_resolved:` prefix in the same test; emitted text above | pass |
| WP3 — a manual cutoff emits a delta for a card after it | `after_cutoff_publication_is_emitted_and_labeled` (pre-existing, still green) | pass |
| WP3 — the M010 re-pin differs only in the warning string | Regenerated through `EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE`; `git diff --stat` = 2 insertions, 2 deletions, and the word diff contains only `compared` → `compared; pass cutoff_override … yourself` | pass |
| WP4 — `cutoff_override` is the single manual-cutoff path, a manual cutoff creates no dated evidence, and a bare date is refused | `docs/knowledge-delta-cutoffs.md` § Manual cutoffs and their limits; `docs/agent-workflows.md` next-action paragraph | pass |
| WP5 — the WP3 test fails when the warning loses the argument name | Reverted literal → `FAILED`: `warning names the argument: knowledge_brief_no_cutoff_resolved: no model or caller cutoff resolved; dated sources cannot be compared`; restored → passes | pass |
| No new tool, argument, preset, provider, default, `WarningCode`, or advertised-schema key | `mcp_tool_contract` 26 passed and `tool_inventory_parity` 5 passed with the existing pins, no re-pin | pass |

## Production implementation evidence

- `packaging/check-planning-consistency.py`: new `check_audit_revision_headers` scans
  `plans/**/workstream-audit-*.md`. It reads the first `revision <n>` mention in the header block
  (everything before the first `## ` heading) as the claim and the highest `^## Revision (d+)`
  heading as the section state, and reports a mismatch naming both numbers. It is called from
  `main()` after `check_plan_status_records`, so `make check` and the standalone script both
  enforce it.
- `src/meta/knowledge_delta/execute.rs` (`empty_state_warning`): the `NoCutoffResolved` arm now
  concatenates the existing sentence with the recovery clause, so the prefix and reason code are
  untouched.
- `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md`: the header claims
  revision 11 and adds the revision 10 and 11 outcome clauses.
- `tests/fixtures/m010/published-only-responses.json`: the two responses that resolve no cutoff
  were re-pinned through the sanctioned regeneration flag.
- `tests/knowledge_delta_brief.rs`: one regression test added.
- `docs/knowledge-delta-cutoffs.md`, `docs/agent-workflows.md`: the operator-facing and
  agent-facing statements of the single manual-cutoff path and its limits.

## Verification executed

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief     # 32 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_quality   # 5 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract         # 26 passed
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity     # 5 passed
python3 packaging/check-planning-consistency.py                                            # ok
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --check                                                  # clean
```

The `knowledge_delta_brief` count rose from 31 to 32 with the new test; every other suite is
unchanged and green.

`make check` on the closing tree exits 0: `fmt`, `clippy --all-targets --all-features -- -D
warnings`, the no-default-features check, the documents feature-off parity lane, `cargo test
--all-features`, `hygiene`, `dependency-policy` (`advisories ok, bans ok, licenses ok, sources ok`),
and `packaging-check` (`workflow-pin-check: ok`, `packaged-assets: ok`, `planning-consistency: ok`
— now including the audit-header guard — and `catalog-verify: manifest and coverage table are
current`).

## Invariant review

- No tool, argument, preset, provider, default, configuration key, or `WarningCode` was added, and
  no hidden argument was introduced.
- `cutoff_override` keeps all four required subfields and its validation unchanged.
- An absent cutoff is still not an error: the call succeeds with `no_cutoff_resolved`,
  `no_temporal_claim: true`, and the warning.
- `next_actions` still names only `fetch` and `research_search`.
- The advertised schema and both pinned fingerprints are unchanged; `mcp_tool_contract` and
  `tool_inventory_parity` pass without a re-pin.
- The audit keeps every recorded revision; only the header's claim and enumeration moved.

## Migration and compatibility review

- The `no_cutoff_resolved` warning text lengthens; its code and prefix do not change, so a caller
  matching on either is unaffected. Nothing parses the sentence.
- The M010 fixture changes only in that warning string, and the pinned-body test still compares the
  serialized responses byte for byte.
- `check-planning-consistency.py` gains a check that fails closed. A tree that satisfies it today
  is unaffected; a stale audit header now fails the gate instead of passing silently.

## Deviations

1. **A capability clause in the plan and two planning rows was corrected, not implemented.** The
   plan's acceptance text said a brief "reports `no_dated_sources` rather than an absence claim
   when no selected provider advertises a timestamp", and the M075 registry and roadmap rows said a
   manual cutoff converts `no_cutoff_resolved` into deltas "when a timestamp-capable provider is
   selected". A probe disproved the causal claim: a brief with a manual cutoff, the `duckduckgo`
   engine, and one card carrying a declared timestamp returned `deltas_emitted` with `dated: 1`,
   one delta, `timestamp_capable_providers: []`, and
   `knowledge_brief_cutoff_unverifiable_no_timestamp_providers`. Advertising `result_timestamps`
   governs the verification label, not whether a declared date is compared. `no_dated_sources` is
   emitted when no selected card carries a declared timestamp, which
   `undated_default_provider_reports_date_reason_and_capability` already pins. WP3 is warning text
   only, so dating was not changed; the plan paragraph, both planning rows, and the two documents
   were corrected to state the measured behaviour. The probe was a temporary test and was removed.
2. **The WP2 and WP1 regression evidence is a negative control, not a new suite.** The repository
   has no Python test harness for `packaging/*.py`, and adding one would be new infrastructure
   beyond the plan's scope. The guard's failure mode was demonstrated by seeding the header to
   `revision 9` and restoring it, and its positive case is enforced by `make check` on every run.
3. **Acceptance 4 is covered by pre-existing tests rather than duplicated.** A manual cutoff with a
   dated card after it is `after_cutoff_publication_is_emitted_and_labeled`; the `no_dated_sources`
   empty state is `undated_default_provider_reports_date_reason_and_capability`. Both were already
   green and are asserted there.

## Known limitations

1. **The guard reads the first revision mention in the header block.** A future header that opens
   with a history clause before the claim would be read as claiming that history revision. The
   corrected header puts the claim first, which the guard's failure message makes obvious.
2. **The warning is still one sentence in a list.** An agent that ignores `warnings` learns
   nothing new; `next_actions` remains closed to `knowledge_brief` by ADR-0020, so the warning is
   the only surface available.
3. **A manual cutoff still does not create dated evidence.** It resolves the comparison date. Under
   the shipped keyless defaults the selected cards generally carry no declared timestamp, so
   `no_dated_sources` remains the common empty state.

## Unresolved findings by severity

- **High:** none.
- **Medium:** M074 F4 (no timestamp-capable provider under the shipped defaults) remains disclosed;
  M075 makes the recovery legible but does not change the provider set or its capabilities.
- **Low:** the guard's header parse rule is positional, as recorded above.

## Roadmap disposition

M075 is closed. Every registered milestone in this workstream, M001–M077, is `closed` and nothing
is `ready`, so under the written status rule the workstream is `closed`.

## Registry updates

- `plans/registry.md`: the subsystem row reads `closed; M001–M077 closed`; revision 21 records this
  closure; the M075 milestone row is `closed` with a closure pointer, and its description now
  states the measured capability behaviour.
- `plans/subsystems/agentic-retrieval-integrity-roadmap.md`: the status line reads
  `closed (M001–M077 closed; ADR-0028 accepted)`; the dependency edge, the milestone row, and § 9
  read `closed`, and the milestone row states the measured capability behaviour.
- The source plan's `Status:` header is `closed`, and its investigation paragraph now states the
  measured behaviour.

## Recommendation

Keep the guard and the wider warning. The workstream has no registered open work; the next
change to this surface needs a new registered plan. If the remaining F4 gap matters, the decision
is a timestamp-capable default or a provider-selection argument, and both are contract changes that
deserve their own milestone rather than an amendment to a closed one.

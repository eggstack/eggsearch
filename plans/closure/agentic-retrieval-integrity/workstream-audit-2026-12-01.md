# Agentic Retrieval Integrity and Context Economy — Workstream Audit

Audit date: 2026-12-01 (revision 2; revision 1 at `f283f90` was withdrawn because its verification
claims did not match the gate log and its evidence citations did not match the filesystem)
Candidate: commit `966a3bd` on `release/v0.4.5` — the last commit that changes code, at which the
canonical gate is green
Scope: every milestone registered under `plans/implementation/agentic-retrieval-integrity/` and
every archived milestone under `plans/archive/implementation/agentic-retrieval-integrity/`, against
the closure records under `plans/closure/agentic-retrieval-integrity/`.
Authority: `plans/003-planning-process.md`; `skills/eggsearch-planning/SKILL.md`.
Method: every plan and closure record was read; every cited artifact path was checked on the
filesystem; the canonical gate was re-run on the candidate; every cited test was confirmed to exist
and to be a behavioural suite rather than a phase name.

## Milestone disposition

| Milestones | Count | Status | Closure records |
|---|---|---|---|
| M001–M048 | 48 | closed | 48, one per milestone |
| M049–M053 | 5 | closed | 5, one per milestone |
| M054–M055 | 2 | conditionally closed | 2, one per milestone |
| M056–M062 | 7 | closed | 7, one per milestone |
| M063 | 1 | conditionally closed | 1 |
| M064 | 1 | conditionally closed | 1 |
| M065 | 1 | ready | none — the plan has not run |
| M066 | 1 | ready | none — the plan has not run |

Sixty of the sixty-six registered milestones are closed, four are conditionally closed, and two are
ready. Every milestone from M001 to M064 carries a closure record — sixty-four records — and no
record names a milestone that does not exist. The sixty-six plans are accounted for: forty-eight
archived under `plans/archive/implementation/agentic-retrieval-integrity/` and eighteen under
`plans/implementation/agentic-retrieval-integrity/`.

## Open scope

Four milestones carry one named condition each, and each condition is carried by a registered
follow-up plan rather than left as a status note.

| Milestone | Outstanding condition | Carried by |
|---|---|---|
| M054 | the payload-economy packages it did not deliver: the canonical fetch representation, the default-detail move, the advertised-schema cost, the uniform argument-error envelope, the `repo_map` local selector, one identifier per card with warning discipline, and the caller character budgets on the PDF and container paths | M063, then M065 for the packages M063 did not deliver |
| M055 | the extraction-signal packages it did not deliver: the duplicate-emission property, the `render_suspected` signal for the `auto` policy, the browser-versus-HTTP `404` parity test, and the five-page live record | M064 |
| M063 | the packages it did not deliver: the advertised-schema size targets with the build-variant assertion and the advertised-versus-emitted key test, the uniform argument-error envelope across the nine tools, the `repo_map` local selector, the suggested-fetch and next-action caps with an explicit omitted count, and the caller character budget on the container path | M065 |
| M064 | WP4's six-page live record: written and then lost (finding 1), so recorded as unverified | M066 WP3 |

M065 and M066 are `ready` and dependency-ready. Nothing in the workstream is blocked.

## Audit findings

1. **The live evidence was never durable, and three records cited it as if it were.** M060, M062,
   and M064 each wrote their live observations to `/tmp/eggsearch-m0{60,62,64}/`. Those directories
   do not exist on audit, so the cited artifacts cannot be opened. `plans/003-planning-process.md`
   §2.5 is explicit: an observation that was not retained is written as unverified, never cited as
   evidence. Consequences, all applied in this revision: M064 is `conditionally closed` rather than
   `closed`, because its WP4 requirement *is* the live record; M060 and M062 stay `closed` on their
   committed records and re-runnable suites, with their live observations labelled unverified; the
   M060 plan's evidence note and the M060/M062/M064 registry rows say the same; and M066 is
   registered to re-take all three into a durable directory under the operator's home. No milestone
   decision was reversed: M062's WP2 stays declined, and the 2026-12-01 numbers stay in the records
   as the historical statement.
2. **The default-detail move is a real surface change, and it cost 66 test assertions.** Moving the
   full-profile default from `diagnostic` to `compact` means the shipped default no longer carries
   `telemetry`, `error_context`, `routing_decision`, `workflow_coverage`, `document.blocks`,
   `document.chunks`, `lines`, or `code_context`. Sixty-six assertions in five suites read one of
   those fields from a default call; each now requests `response_detail: "diagnostic"` explicitly.
   The pins are pins, not workarounds: no production behaviour was bent to keep a test green. The one
   case where the surface and a test disagreed — a card's stable identifier — was resolved by
   reverting the production change and moving the package to M065. The default representation is
   covered by `tests/batch_fetch_retrieval.rs::a_web_item_payload_stays_within_the_canonical_representation_ratio`
   and by the projection fixtures in `tests/mcp_projection.rs`.
3. **The module ceiling caught the payload work.** M063's additions took
   `src/mcp/tools/web_fetch.rs` to 1,619 lines, past the 1,600-line ordinary ceiling that
   `tests/static_guards.rs` enforces. The warning-assembly and PDF-pagination publication moved into
   `src/core/warning.rs` as one public helper each, which restores the file under the ceiling without
   a ratchet entry and without a behavioural change.
4. **M063's closure is honestly partial.** Four packages, two recorded tails, and half of WP6 were
   not delivered. They are named in `063-status.md`, carried by M065, and listed in the registry. The
   milestone is `conditionally closed` because the advertised-schema size target is definitively
   unmet: M054's record shows the target required deleting an `outputSchema` contract, that change
   was reverted, and the guard was raised instead.
5. **M064 delivers three of four packages.** The duplicate-emission property, the
   `render_suspected` signal for the `auto` policy, and the browser-versus-HTTP `404` parity test are
   on the candidate. WP4 is unverified for the reason in finding 1.

## Invariants held across the workstream

- The advertised surface is unchanged apart from the single fingerprint re-pin M054 authorised:
  nine advertised tools, twelve callable names, and the accepted aliases.
- The provider set, the default provider set, the trust framing, and the error codes are unchanged.
- Stable FNV-1a identifiers, RRF tie ordering, the sanitization tiers, and the per-provider attempt
  ledger are unchanged.
- No inference, no vector index, no crawler, and no billing path was added.
- Every milestone's closure record names its candidate, its requirement-to-evidence mapping, its
  deviations, and its residual limitations.

## Verification evidence

- `make check` (Rust 1.89, canonical gate) on the candidate: exit 0, with the fmt check, clippy under
  `-D warnings`, the no-default-features check, the all-features test suite, the hygiene guard, the
  dependency policy, and the packaging contract. This is the gate the closure records cite.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live evidence: **none retained**. Under §2.5, this revision cites no live observation as evidence,
  and the three records that did now say so. M066 re-takes them into a durable directory.

## Disposition

The workstream is **active**, not closed. Sixty of the sixty-six registered milestones are closed,
four are conditionally closed with their outstanding scope carried by a registered plan, and two are
ready. The roadmap status line and the registry rows reflect that state. The residual scope is
bounded and planned; the evidence defect that this revision found is the reason M064 is not closed.

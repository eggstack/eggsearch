# M020 — Request-Surface Window Wording and Exemption Documentation

Status: closed
Date: 2026-12-08
Owner: MCP tool-surface response accuracy (`web_fetch` window message, description exemptions)
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `eedc91e` (`release/v0.4.5`, M015, M016, and M017 closed).
Predecessors (closed, not reopened): M011, M013, M017. This plan restores one explanation M017 changed and
corrects one documentation sentence M017 invalidated. It withdraws no M017 acceptance criterion and moves
no behavior.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M020. Registered by the
2026-12-08 post-closure audit of `eedc91e`. Evidence: `~/eggsearch-evidence/2026-12-08/m015-m017-audit/`
(`manifest.json` records the date, the binary identity, and the `none` egress class) and the retained
M017 row of `~/eggsearch-evidence/2026-12-07/trial-r9/fixed/out-extra/` (probe `x06-fetch-zero-cap`).

## Long-term requirements

- `plans/000-long-term-specification.md`: an error names what to change and what it accepts, and the words
  used to explain a unit are the unit the tool actually uses.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a character window and an item window are different
  concepts and must not be described with one another's vocabulary.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (progressive tool discovery and advertisement).
- ADR-0022 (agent-facing payload economy).

## Primary class

Corrective: two prose defects introduced by a milestone whose acceptance criteria did not read the prose.
This is the smallest class in this corrective series — one error string, one test expectation, one
documentation sentence, and one record claim — and it is registered separately so the wording cannot be
bundled into a behavioral change and lost.

## Objective

The `web_fetch` `limit` rejection describes a character window again, the `fetch`/`batch_fetch`
collection rejection keeps describing an item window, and `docs/tool-matrix.md` lists exactly the
advertised request properties the schema guard exempts. A guard keeps both from drifting again.

## Readiness

Ready. The three sites are enumerated, the correct vocabulary already exists in the same module, and the
guard list is a compile-time constant.

## Current implementation evidence at the baseline

### F1 — `web_fetch.limit` is described as an item window

`src/mcp/tools/web_fetch.rs:254-260` rejects a zero limit with
`limit must be > 0; an addressed window is a half-open item range`. That tool's window is characters:
`offset` is documented as `Zero-based character offset into the addressable document text` (`:96-97`) and
`limit` as "Max characters from `offset`; clamped to the server maximum" (`:100-101`).

The sentence came from the collection tool. `src/mcp/tools/batch_fetch.rs:221-227` rejects its collection
window with the item-range sentence, which is correct there, and `batch_fetch.rs:313-325` already rejects a
web item's inner limit with `web item limit must be > 0; a document window is a half-open character range`.
The vocabulary this milestone restores is therefore not new; it is the neighbour two lines away in the same
module, and one call site was pointed at the wrong one.

### F2 — A test pins the wrong sentence for the wrong tool

`tests/mcp_tools.rs:1279-1282` runs `run_web_fetch` with `limit: 0` and asserts the item-range message.
`tests/mcp_tools.rs:274-277` asserts the same sentence for `run_batch_fetch`, where it is right. So the
incorrect wording is not just unasserted — it is locked, and a correct fix fails the test. That is why the
regression survived a green gate.

### F3 — The M017 record claims the explanations were preserved

`plans/closure/mcp-tool-surface/017-status.md:18` states that "the explanations a caller already had
(`limit must be > 0; an addressed window is a half-open item range`) are preserved." For `batch_fetch` that
is true. For `web_fetch` it is false: the pre-M017 sentence named a half-open character range, and the
milestone replaced it. The record's status and its delivered-work conclusions about the field and the
repair hint are correct and stay.

### F4 — The documented exemption list names two properties the guard no longer exempts

`docs/tool-matrix.md:176` says the only advertised request-level properties without descriptions are the
explicit exemptions `build_evidence_bundle.fetches`, `build_evidence_bundle.sources`,
`provider_status.response_detail`, `repo_search.goal`, `research_search.goal`,
`research_search.research_domain`, `security_search.goal`, `web_search.freshness`, `web_search.intent`,
and `web_search.safe_search` — ten names.

The guard it describes, `every_advertised_request_property_is_described_or_explicitly_exempt`
(`tests/mcp_schema_slimming.rs:421-462`), holds eight names (`:422-431`) and neither bundle array: M017's
projection gave both arrays their descriptions again (`src/mcp/server.rs:528-580`). The document therefore
contradicts both the guard and the payload it documents, and it is the only place the exemption list is
stated in prose.

### Why the original verification missed it

M017's acceptance asserted the presence of `field` and a non-empty `repair.accepted` on a rejected numeric
knob (`017-status.md` F1), and the payload probe `x06-fetch-zero-cap` shows it succeeding. Nothing asserted
the explanatory clause's content, and the clause is a free-text message, so no schema check could see it.
The documentation sentence is prose about a test constant: the guard checks the schema, not the paragraph
that describes its exemptions, and no test reads `docs/tool-matrix.md`. Both defects share one cause — a
sentence that describes code was written by hand and verified by nobody.

## Invariants that must not regress

- The three window vocabularies keep their meanings: a collection window is items, `web_fetch`'s addressed
  window is characters, and a web item's inner document window is characters.
- Every rejection keeps `invalid_semantic_value`, `field`, `repair.field`, and a non-empty
  `repair.accepted` (M017).
- The eight guard exemptions are unchanged. This milestone re-describes them; it does not widen or narrow
  the exemption set.
- No behavior, budget, bound, default, or ordering changes.
- The advertised surface does not move: 9 tools, 34,049 bytes, sha256
  `f053072e34740ed5aca20a08f936f4d2fb309f2760c96e7e2355edf7b6fd2067`, fingerprint `bab346d4c88b2bc2`.
  A rejection message is not schema text.
- No new tool, argument, warning code, or error code.

## In scope

- `src/mcp/tools/web_fetch.rs`: the `limit` rejection clause.
- `tests/mcp_tools.rs`: the `web_fetch` assertion.
- `docs/tool-matrix.md`: the exemption sentence.
- `tests/mcp_schema_slimming.rs`: the guard that keeps that sentence equal to the constant.
- `plans/closure/mcp-tool-surface/017-status.md`: one descriptive clause.

## Out of scope

- Changing any exemption: if a property should leave the list, that is a description-budget change with its
  own measurement, not this plan.
- Rewording `batch_fetch`'s two messages, which are correct.
- The repair-envelope shape, the `range_rejection` reader, or `zero_budget_rejection` (M017's delivery).
- Any other documentation sentence; M020 corrects the one the audit found stale.

## Required production changes

### WP1 — Restore the character-window clause (invariant, S)

`web_fetch.rs:257` returns `limit must be > 0; an addressed window is a half-open character range`.
`batch_fetch.rs:224` and `batch_fetch.rs:320` are unchanged.

Acceptance: `run_web_fetch` with `limit: 0` returns the character clause; `run_batch_fetch` with
`limit: 0` returns the item clause; a web item with `limit: 0` returns the document clause.

### WP2 — Assert all three window kinds (invariant, S)

`tests/mcp_tools.rs:1279-1282` asserts the character clause for `web_fetch`. The `batch_fetch` collection
assertion at `:274-277` keeps the item clause. If the inner document clause at `batch_fetch.rs:320` has no
assertion, add one, so the three-way distinction is pinned in one place and a future refactor cannot
collapse it silently.

### WP3 — Make the documentation sentence guard-checked (invariant, M)

Correct `docs/tool-matrix.md:176` to the eight names the guard holds, and add a test that reads the
sentence, extracts the backticked names, and compares them as a sorted set against `EXEMPT`. The test fails
naming both sides when either moves, so the next exemption change must update the prose and the constant
together. Preferred form: derive the comparison from `EXEMPT` itself so the guard has one authority; if
parsing prose is too brittle, the set comparison is the fallback and it is still a hard failure, never a
warning.

Acceptance: the sentence lists the eight names; adding a ninth entry to one side alone fails a test that
names both sides; removing the `build_evidence_bundle` names from the sentence is what makes the current
tree pass.

### WP4 — Correct the M017 record's preserved-explanation claim (S)

In `plans/closure/mcp-tool-surface/017-status.md:18`, replace the preserved-explanation clause with what
happened: the `batch_fetch` item-window explanation was preserved, the `web_fetch` character-window clause
was changed, and M020 restores it. The record keeps `Status: closed`, its baseline, its probe table, and
every delivered-work conclusion (the M008 precedent). M020's closure record names this edit.

### WP5 — Verification (S)

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Then re-run probe `x06-fetch-zero-cap` and record its payload before and after; the `code`, `field`,
`repair.accepted`, and the message are all part of the evidence.

## Ordering and dependencies

WP1 and WP2 are one change (the restored clause and the assertion that requires it). WP3 is independent.
WP4 follows WP1, because the correction states what the restored text is. WP5 closes.

## Failure, timeout, and recovery semantics

No runtime, timeout, or failure-path change: the corrected string is returned on the same branch with the
same code and the same repair fields. No new warning or error code.

## Compatibility and migration

A host that matched the `web_fetch` rejection message byte for byte sees the previous clause again; the
M017 clause was the anomaly. A host that matched `field` and `repair.accepted` is unaffected. The
documentation sentence names two fewer properties, which matches the payload it documents.

## Required tests

- `tests/mcp_tools.rs`: three window clauses, one per window kind.
- `tests/mcp_schema_slimming.rs`: the documentation-sentence guard beside
  `every_advertised_request_property_is_described_or_explicitly_exempt`.

## Verification

The five commands in WP5, plus:
```bash
grep -rn "half-open" src/mcp/tools/ tests/mcp_tools.rs   # three code sites, three assertions
grep -n "explicit exemptions" docs/tool-matrix.md        # one sentence, eight names
```

## Documentation updates

- `docs/tool-matrix.md`: the exemption sentence (WP3).
- `plans/closure/mcp-tool-surface/017-status.md`: the preserved-explanation clause (WP4).
- `docs/test-inventory.md` and `architecture/testing.md`: counts if the guard adds a test to
  `mcp_schema_slimming`.
- `CHANGELOG.md`: one entry under `### Fixed`, naming the restored clause.

## Record corrections

WP4 is the only closed-record edit, and its scope is one clause of one row.

## Acceptance criteria

1. `web_fetch` with `limit: 0` returns `limit must be > 0; an addressed window is a half-open character
   range`, with `field: limit` and `repair.accepted: ["an integer greater than 0"]`.
2. `batch_fetch` with a zero collection `limit` returns the item-range clause, and a web item with a zero
   inner `limit` returns the document character-range clause.
3. `docs/tool-matrix.md` names exactly the eight exemptions the guard holds, and a test fails naming both
   sides if either list changes alone.
4. `017-status.md` states what was preserved and what was changed, with its status and probe table
   unchanged.
5. No behavior, bound, default, or ordering change; `tools/list` remains 34,049 bytes with the pinned
   sha256.
6. `make check` is green and `planning-consistency` passes.

## Stop conditions

Stop and return a decision if:

- the restored clause needs a second message branch or a different error code;
- the documentation guard cannot be written without reading files outside the test harness;
- the exemption constant and the prose cannot be brought into agreement without changing the exemption set,
  which would be an M011/M017 description-budget question and a separate plan.

## Closure evidence

- The three window assertions and the documentation-sentence guard.
- `make check` log with `GATE_EXIT:0`, and the `planning-consistency` line.
- Probe `x06-fetch-zero-cap` before and after, retained under
  `~/eggsearch-evidence/2026-12-08/m020/` with its `manifest.json`.
- `plans/closure/mcp-tool-surface/020-status.md`, which names the `017-status.md` edit.

## Handoff notes

This milestone changes no logic. Its value is that the three window vocabularies are now asserted together
and the exemption prose is guarded, so the class of defect M017 shipped — a hand-written sentence about code
that no test read — cannot recur silently in the one place it survived. Do not expand it into a description
budget pass.

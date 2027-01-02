# M045 — The Description Guard Cannot See the Property Descriptions It Protects

Status: closed
Date: 2026-12-10
Owner: the advertised descriptions and the guard that protects them
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `0852e6e41e715acf110b5e230e46cbff5f56fceb` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`), clean working tree
Predecessor (closed, not reopened): M011 (the description budget and the request-surface wording), M033 (the envelope and goal-vocabulary descriptions), M041 (the request-knob descriptions and the description-guard coverage precedent), M044 (the corrected descriptions and the guard they added). This plan corrects the gap those milestones left; it does not reopen them.
Registered by: the 2026-12-10 post-closure audit of `0852e6e` (M043, M044, and KD-M013); evidence `~/eggsearch-evidence/2026-12-10/audit/post-closure-audit-m043-m044-m013.md`, finding 2.

Why `ready`: the guard reads one place in the schema while the contract it protects is spread across two, the fix is one more extraction site over data the guard already collects, and the vocabulary it must check is already derived from one list in the code. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M045.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised contract is the product interface, so a caller must be able to act on it without a failed call.
- `plans/001-terminology-and-domain-model.md` §1, §3: one contract, one source of truth.
- `plans/003-planning-process.md` §2.5, §7: corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool count and names are fixed; this plan adds no tool and moves no advertised byte.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface, so their advertised descriptions are the interface's documentation.

## Primary class

Polish. The advertised contract is truthful as shipped; what is missing is the guard that keeps it truthful, and a description guard that cannot see half the descriptions is not the contract's protection.

## Current implementation evidence at `0852e6e`

### A1 — the guard reads one place in the schema

`described_identifiers` (`src/mcp/server/tests.rs:454-467`) splits a description on backticks and returns the identifiers inside the odd segments. `advertised_descriptions_name_only_callable_arguments` (`src/mcp/server/tests.rs:506-555`) walks `definition.description` — the tool description — for every advertised tool in both schema profiles, and asserts that every identifier it finds is a canonical tool name, an argument the tool accepts at the request boundary, or a documented schema value.

`input_schema.properties.*.description` is never read. A property description is outside the guard entirely, and a property description is where a caller reads the argument's own contract.

### A2 — the guard passes the defect it was written for

The pre-M044 `provider_status` description was "Report routable providers by default; request diagnostic detail for the full capability matrix. Use only when availability is in question; it is not a normal first research step." It carries no backticks, so `described_identifiers` returns an empty list and the guard asserts nothing about it. The M044 A3 defect — a description promising a diagnostic detail no argument carries — was invisible to the guard M044 added for it.

### A3 — three of M044's six fixes are property descriptions

`security_search.ecosystem`, `knowledge_brief.cutoff_override`, and `knowledge_brief.model_id` are property descriptions. The `cutoff_override` and `model_id` descriptions are asserted by `cutoff_override_and_character_budget_constraints_are_advertised` (`tests/mcp_schema_slimming.rs:500`). The `ecosystem` vocabulary has no assertion at all: `ecosystem_description` (`src/mcp/tools/security_search.rs:38`) is referenced only by `src/mcp/server.rs:482`, where the advertised property description is set, and by no test.

### A4 — the vocabulary is already derived from one list

`PACKAGE_ECOSYSTEMS` (`src/mcp/tools/security_search.rs:24`) is the list the repair envelope uses (`src/mcp/tools/security_search.rs:224`), and `ecosystem_description` renders the advertised text from it. The description cannot drift from the list by construction. What is missing is the assertion that the advertised text still equals the rendered text, and that a value list in a property description names only values the code accepts.

### A5 — the closure cites the guard for a criterion it cannot establish

`plans/closure/mcp-tool-surface/044-status.md` § Requirement-to-evidence mapping, row 2, cites `advertised_descriptions_name_only_callable_arguments` as the evidence that "The `ecosystem` description names the ten accepted ecosystems, and the `cutoff_override` description names the three near-miss keys". The guard reads neither description. The criterion is met in fact — the live capture `~/eggsearch-evidence/2026-12-10/m044/live_retrial.json` shows both — but the cited evidence does not establish it.

## Objective

1. The description guard reads every advertised description: the tool description and every request property description, in both schema profiles.
2. A property description that names an argument names one the tool accepts at the request boundary, and the advertised `ecosystem` description is asserted equal to the rendered `ecosystem_description()`.
3. The M044 closure record's evidence citation for criterion 2 names evidence that establishes it.

## Non-goals

- Do not change any advertised description, property, tool, argument, alias, or default.
- Do not add a schema enum for `ecosystem`; M044 rejected an enum as the fix, and this plan does not reopen that decision.
- Do not change the advertised bytes: the pinned surface does not move.
- Do not reopen M011, M033, M041, or M044.

## Options considered

- **Extend the existing guard to property descriptions (chosen).** One extraction site already exists; a second call over each advertised property description reuses the accepted-set and documented-value machinery the guard already builds, and one contract stays under one guard.
- **Add a separate property-description guard (rejected).** Two guards over one contract drift apart, and the M044 blind spot came from splitting the contract in the first place.
- **Assert the ecosystem vocabulary alone (rejected).** It closes this milestone's named defect and leaves every other property description unguarded, which is the defect's shape rather than its instance.

## Invariants that cannot regress

- The advertised surface stays byte-identical to `0852e6e`: the same serialized bytes, SHA-256, both fingerprints, the compact bytes, and the search-schema sum.
- `advertised_descriptions_name_only_callable_arguments` keeps passing over the tool descriptions in both schema profiles.
- `cutoff_override_and_character_budget_constraints_are_advertised` keeps passing unchanged.
- A description that names an argument the code refuses still fails the guard.

## Expected production changes

- `src/mcp/server/tests.rs`: the description guard walks the description of every advertised request property as well as the tool description, in both schema profiles, reusing the same accepted-argument set and documented-value set.
- `src/mcp/server/tests.rs` or `src/mcp/tools/security_search.rs`: an assertion that the advertised `ecosystem` property description equals `ecosystem_description()` and that the values it names are a subset of `PACKAGE_ECOSYSTEMS`.
- `plans/closure/mcp-tool-surface/044-status.md`: the criterion-2 evidence citation is corrected in place under the M022 precedent, with the amendment recorded here and in this milestone's closure record.
- `docs/test-inventory.md` and `architecture/testing.md`: the guard's coverage is described where the suite is described.

## Migration and compatibility

No wire change and no advertised change. A guard is a test; the shipped surface, the fingerprints, and every call behaviour stay exactly as they are.

## Ordered work packages

1. **WP1 — Extend the guard.** Read every advertised request property's description in both schema profiles and apply the same identifier rule. A property description naming an argument the tool does not accept must fail, and the failure message must name the tool, the property, and the identifier.
2. **WP2 — Pin the vocabulary.** Assert that the advertised `ecosystem` property description is exactly `ecosystem_description()`, and that the values it names are a subset of `PACKAGE_ECOSYSTEMS`.
3. **WP3 — Mutation evidence.** Break the guard deliberately — admit one non-callable identifier in a property description — observe the failure, and revert.
4. **WP4 — Correct the citation.** Amend `plans/closure/mcp-tool-surface/044-status.md` row 2 so the cited evidence establishes the criterion, and record the amendment in this milestone's closure record.
5. **WP5 — Verification and record.** Run the focused suites and the canonical gate, write `plans/closure/mcp-tool-surface/045-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::server::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `src/mcp/server/tests.rs` owns the description guard.
- `src/mcp/tools/security_search.rs` owns the ecosystem vocabulary and its rendered description.
- `tests/mcp_schema_slimming.rs` owns the property-description assertions that already exist and must keep passing.
- `docs/test-inventory.md` and `architecture/testing.md` own the suite description.

## Acceptance criteria

1. The description guard fails when an advertised property description names an argument the tool does not accept, and the mutation is performed, observed, and reverted.
2. The advertised `ecosystem` property description is asserted equal to the rendered `ecosystem_description()`, and its named values are a subset of `PACKAGE_ECOSYSTEMS`.
3. The M044 closure record's criterion-2 evidence citation names evidence that establishes it, and the amendment is recorded.
4. The advertised surface is byte-identical to `0852e6e`.
5. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If extending the guard would require changing an advertised description, stop and record it. The guard is wrong, not the sentence.
- If the guard cannot distinguish a documented value from an undocumented one without a schema enum, stop and record it; M044 rejected enums as the fix.
- Do not move the advertised bytes to satisfy the guard.

## Required closure evidence

- The guard failure message under the deliberate mutation, and the reverted state.
- The measured advertised-surface figures, showing no movement from `0852e6e`.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m045/`.
- `plans/closure/mcp-tool-surface/045-status.md`, plus the registry and addendum updates.
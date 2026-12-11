# M049 — The Property Rule Skips a Name That Is No Argument, and the Accepted-Set Analysis Counts One Caller Too Few

Status: ready
Date: 2026-12-11
Owner: the description guard@@s property half and the M046 analysis of the inventory callers
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `28d57441e3327e2b8e18acfd82a9f503dc12f309` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-133-g28d5744`), clean working tree
Predecessor (closed, not reopened): M043 (the accepted-argument set), M045 (the property-description coverage), M046 (the per-tool lookup and its guard). This plan corrects the coverage M045 and M046 claim; it does not reopen them.
Registered by: the 2026-12-11 post-closure review of `e21b61f` and `28d5744` (M045, M046, M047, KD-M014); evidence `~/eggsearch-evidence/2026-12-11/review/post-closure-review-m045-m046-m047-m014.md`, findings 6 and 7.

Why `ready`: both defects are bounded to one rule and one site list, the widened rule passes on the delivered tree without touching an advertised description, and the call-site guard replaces an assertion that already exists in spirit. No advertised byte and no product decision are outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M049.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised contract is the product interface, so a description that names a name a caller cannot send is a contract defect rather than a wording preference.
- `plans/001-terminology-and-domain-model.md` §1, §3: one contract, one source of truth; a guard and the sentence it protects are one rule.
- `plans/003-planning-process.md` §2.5, §7: a claim in a closure record must name evidence that establishes it, and corrective work is a new plan.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool set and the advertised surface are fixed; this plan adds no tool and moves no advertised byte.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface, so their property descriptions are the interface@@s documentation.

## Primary class

Invariant. The delivered contract is correct; what is wrong is that one half of the guard enforcing it is narrower than the record claims, and that the analysis of the inventory callers omits a site.

## Current implementation evidence at `28d5744`

### A1 — the property half skips every name that is no argument

`advertised_descriptions_name_only_callable_arguments` (`src/mcp/server/tests.rs:581`) applies two different rules.

The tool-description half (`:609-627`) requires each backticked identifier to be a canonical tool, an argument the tool accepts at the request boundary, or a documented enum value, and fails otherwise (`:620-627`, message at `:626`).

The property-description half (`:640-661`) first skips a span that names a configuration path (`described_argument_identifiers`), then skips every identifier that is not an argument name somewhere in the crate (`if !known.contains(&identifier) { continue; }`, `:652`), and only then asserts that the mentioning tool accepts it at the boundary or that its own schema declares it as a nested request field (`:654-658`).

A property description that names an identifier no argument struct carries therefore passes. That is the shape M044 recorded as A3, a description promising a detail no argument carries, and M045@@s closure record states that "a property description that names an argument the tool does not accept fails the guard" — true only for an identifier that is an argument somewhere else. The record@@s Known limitations cover prose misstatements and do not name this case.

Measured coverage now: the only advertised property description that names a backticked identifier is `src/mcp/tools/fetch.rs:499` ("Item object or non-empty array; item types `web`, `repo`, `site`."). `repo` is a declared argument elsewhere and a nested field of the fetch item, so it is asserted; `web` and `site` name no argument and are skipped. Every other advertised property description carries no backticked identifier: `src/mcp/server.rs:478` and `:486` (`response_detail`, `ecosystem`), `:509` (`goal`), `:599` and `:620` (the bundle arrays), and the doc-comment descriptions in `src/mcp/tools/knowledge_brief.rs`. The property half therefore asserts one identifier, and the retained mutation `~/eggsearch-evidence/2026-12-10/m045/guard-mutation.txt` is what proves the mechanism fires.

### A2 — the accepted-set analysis counts one inventory caller too few

`plans/implementation/mcp-tool-surface/046-accepted-set-lookup-clones-the-tool-inventory.md:53` states that `routed_tool_names` (`src/mcp/server.rs:205`) is "the only other `list_all` caller in `src/`", and concludes that no production path outside `argument_properties` enumerates the inventory.

`EggsearchServer::new` also calls it: `src/mcp/server.rs:153-154` builds `canonical_tools` from `tool_router.list_all()`. That was true at the baseline too (`git show 0852e6e:src/mcp/server.rs`), so the omission is not drift. The second sentence holds for the request path, which is what the milestone fixed; the first sentence is false as written.

The consequence for the fix is nil: construction enumerates once per process to build the advertised copy and is not a request path. The risk is that the analysis@@s site list is what a reader consults when asking where the inventory is enumerated, and it omits one site. M046@@s closure record does not repeat the claim, so the correction belongs there as a disclosure.

## Objective

1. Both halves of the guard apply one rule: an advertised description may name a canonical tool, an argument the tool accepts at the request boundary, a nested request field of that tool@@s own schema, or a documented value, and nothing else.
2. The `list_all` call sites in `src/` are pinned: construction enumerates once, `routed_tool_names` serves the tests, and no third site exists.
3. The M046 closure record discloses the construction enumeration and qualifies the A4 caller claim.

## Non-goals

- Do not change any advertised description, property, argument, alias, default, or advertised byte.
- Do not change the accepted set, the unknown-field boundary, or the per-tool lookup.
- Do not add an allow-list that silently exempts an identifier from the property rule; the stop conditions cover the legitimate-documented-value case.
- Do not rewrite the M046 plan@@s registered analysis; the disclosure belongs in the record.
- Do not reopen M043, M045, or M046.

## Options considered

- **Widen the property rule to the tool-description rule set plus nested request fields (chosen).** One contract, one rule; the delivered tree passes; and the shape M044 recorded at property level now fails.
- **Require every backticked property identifier to be a known argument (rejected).** It would flag documented values and item types the schema already enumerates, which is a false positive rather than a stricter contract.
- **Leave the rule and disclose it (rejected).** The guard would keep passing the defect shape it was extended to catch, and the record would need to state a coverage it does not have.

## Invariants that cannot regress

- Every advertised tool description still passes the tool-description rule, in both schema profiles.
- The advertised `ecosystem` description still equals the rendered `ecosystem_description()`, and the rendered description still names exactly `PACKAGE_ECOSYSTEMS`.
- The accepted set still equals the router@@s own schema for every routed tool, in both schema profiles and under all four presets.
- The request path still resolves through the router@@s per-tool lookup and does not enumerate the inventory.
- The advertised surface stays byte-identical to `28d5744`, and the `rmcp` floor stays `3.2.0`.
- `make check` stays green.

## Expected production changes

- `src/mcp/server/tests.rs`: the property half applies the tool-description rule set plus the nested request fields, and the `known` filter@@s skip is removed.
- `tests/static_guards.rs`: a guard that pins the `list_all` call sites in `src/` to construction and `routed_tool_names`.
- `plans/closure/mcp-tool-surface/046-status.md`: the disclosure that names the construction enumeration and qualifies A4.
- `docs/test-inventory.md` and `architecture/testing.md`: the guard counts and the coverage wording.
- `plans/closure/mcp-tool-surface/049-status.md`: this milestone@@s closure record.

## Migration and compatibility

No wire change, no advertised change, and no behaviour change. A guard@@s rule becomes stricter, and a document gains a disclosure; the accepted set, the repair envelope, and every response stay as they are.

## Ordered work packages

1. **WP1 — Widen the property rule.** Apply the tool-description rule set to property descriptions, plus the tool@@s own nested request fields, and keep the configuration-path span exemption. Verify that no advertised property description in either profile is flagged.
2. **WP2 — Pin the call sites.** Add the guard that the `list_all` call sites in `src/` are exactly `EggsearchServer::new` (construction, once) and `routed_tool_names` (test-only callers), and that no third site calls it.
3. **WP3 — Mutation evidence.** Append an identifier that no argument carries to an advertised property description and observe the widened rule fail, noting that the old rule skipped it; add a `list_all` call to a fifth function and observe the site guard fail; revert both and retain the raw output.
4. **WP4 — Disclose in the record.** Add the M046 closure-record disclosure naming the construction enumeration and qualifying A4@@s caller claim.
5. **WP5 — Verify and record.** Re-measure the suite counts, run the focused suites and the canonical gate, write `plans/closure/mcp-tool-surface/049-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::server::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `src/mcp/server/tests.rs` owns the description guard and its two halves.
- `tests/static_guards.rs` owns the call-site guard.
- `src/mcp/tools/fetch.rs` and `src/mcp/server.rs` own the property descriptions the rule reads.
- `plans/closure/mcp-tool-surface/046-status.md` owns the disclosure.
- `docs/test-inventory.md` and `architecture/testing.md` own the coverage description.

## Acceptance criteria

1. The property half fails on a property description that names an identifier which is neither a canonical tool, an accepted argument, a nested request field, nor a documented value; the mutation is performed, observed, and reverted, and the current tree flags nothing.
2. The `list_all` call sites in `src/` are exactly construction and `routed_tool_names`, and a third site fails the guard; the mutation is performed, observed, and reverted.
3. The advertised surface is byte-identical to `28d5744`, and the ecosystem and accepted-set guards pass unchanged in both profiles and under all four presets.
4. The M046 closure record names the construction enumeration and qualifies A4@@s caller claim.
5. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the widened rule flags a property description that names something a caller cannot send but that is legitimately documented, such as a response field or a warning code, stop and record it; the rule then needs an explicit documented-value set rather than an assertion.
- If pinning construction would require changing how the advertised copy is built, stop and record it.
- Do not change an advertised description to satisfy the guard.

## Required closure evidence

- The two guard failure messages under the deliberate mutations, and the reverted state.
- The measured property-description coverage: which identifiers the rule checks and which property descriptions carry them.
- The measured surface figures, showing no movement from `28d5744`.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-11/m049/`.
- `plans/closure/mcp-tool-surface/049-status.md`, plus the registry and addendum updates.
# M046 — The Accepted-Argument Set Is Resolved by Enumerating the Whole Tool Inventory

Status: closed
Date: 2026-12-10
Owner: the unknown-field boundary and the request hot path it runs on
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `0852e6e41e715acf110b5e230e46cbff5f56fceb` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`), clean working tree
Predecessor (closed, not reopened): M011 (the unknown-field boundary and its `_` exemption), M042 (the advertised-surface pin sites), M043 (the accepted-argument set and its guard). This plan removes the cost M043's fix introduced; it does not reopen them.
Registered by: the 2026-12-10 post-closure audit of `0852e6e` (M043, M044, and KD-M013); evidence `~/eggsearch-evidence/2026-12-10/audit/post-closure-audit-m043-m044-m013.md`, finding 4.

Why `ready`: the cost is one call to a library method with a cheaper sibling that the locked dependency already provides, the semantics of the accepted set do not change, and the regression is pinned by a guard. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M046.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: the advertised contract is the product interface; the boundary that enforces it sits on the request path and must not tax every call.
- `plans/003-planning-process.md` §2.5, §7: corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the tool set is fixed; this plan changes no name and no advertised byte.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the request knobs are the retrieval interface, and the boundary that admits them runs before every dispatch.

## Primary class

Polish. The accepted-argument set is correct; the way it is resolved pays an avoidable cost on every request.

## Current implementation evidence at `0852e6e`

### A1 — every call enumerates the whole inventory

`argument_properties` (`src/mcp/server.rs:318-338`) resolves the accepted-argument set by calling `self.tool_router.list_all()`, searching the result for the named tool. In rmcp 3.9.0 `ToolRouter::list_all` collects every registered tool, clones each `Tool` attribute, and sorts the collection by name (`rmcp-3.9.0/src/handler/server/router/tool.rs:581-590`). The router registers twelve tools (`src/mcp/server.rs:694-961`).

The call is on the request path: `call_tool` (`src/mcp/server.rs:988`) calls `argument_rejection` for every request, which calls `argument_failure` (`src/mcp/server.rs:260-265`), which calls `argument_properties` before any argument is examined — including for a call whose arguments are entirely valid.

### A2 — the pre-M043 path paid for one tool, not twelve

M043's verification asked which arguments are accepted, not how the set is resolved, so the cost of the resolution was never observed and the M043 guards pass with either lookup.

Before M043, `argument_properties` searched `self.advertised_tools`, an `Arc<Vec<Tool>>`, and cloned only the matching tool. The M043 fix had to read the router's unprojected schema instead of the advertised one, and it did so by enumerating the router. The enumeration is the cost; the router lookup is the requirement.

### A3 — the locked dependency already provides the cheaper lookup

rmcp 3.9.0 exposes `ToolRouter::get(&str) -> Option<&Tool>` (`rmcp-3.9.0/src/handler/server/router/tool.rs:596-601`): a hash lookup that returns a borrow, clones nothing, and applies the same `disabled` filter `list_all` applies. For a lookup by name the two agree on which tool is found and on the case where a tool is disabled, so the substitution does not change the accepted set.

`Cargo.toml` declares `rmcp = { version = "3.2.0", ... }` while `Cargo.lock` pins 3.9.0. Whether `get` exists in the declared floor is not established by the locked tree, and the floor is a published interface.

### A4 — the rest of the codebase does not enumerate the router on a request path

`routed_tool_names` (`src/mcp/server.rs:205`) is the only other `list_all` caller in `src/`, and its two callers are tests (`tests/tool_inventory_parity.rs:255`, `tests/mcp_tool_contract.rs:795`). No production path outside `argument_properties` enumerates the inventory.

## Objective

1. The accepted-argument set is resolved from the router's per-tool definition without enumerating or cloning the whole inventory.
2. The accepted set is byte-for-byte the set M043 delivered: every declared argument is still accepted, and an undeclared argument is still refused, in every profile and under every preset.
3. A guard keeps the request path from enumerating the inventory again.

## Non-goals

- Do not change the accepted-argument set, the repair envelope, the unknown-field rejection, or any tool's arguments.
- Do not change the advertised bytes, the tool set, or the presets.
- Do not reopen M011, M042, or M043.
- Do not add a cached inventory of the router's schemas as a substitute for a per-tool lookup; the lookup is already O(1).

## Options considered

- **Resolve the tool definition by name through the router's own lookup (chosen).** One call site changes, the semantics do not, and the accepted set keeps coming from the router's unprojected schema.
- **Cache the enumerated inventory on the server (rejected).** It reintroduces a second copy of the schema beside the advertised one, which is the duplication M043 removed.
- **Keep the enumeration and accept the cost (rejected).** The boundary runs before every dispatch; a per-call clone of twelve tool definitions is avoidable work on the request path, and AGENTS.md asks hot paths to share one immutable inventory and select from it once.

## Invariants that cannot regress

- Every declared argument of every tool is still accepted in every schema profile and under every tool preset.
- An argument that no argument struct declares is still refused as an unknown field in every schema profile and under every tool preset.
- The repair envelope's `accepted` list still names every argument the tool accepts.
- The advertised surface is byte-identical to `0852e6e`.

## Expected production changes

- `src/mcp/server.rs`: `argument_properties` resolves the named tool's definition through the router's per-tool lookup, keeps the advertised copy as the fallback, and reads the same unprojected `inputSchema` properties as before.
- `src/mcp/server/tests.rs`: a guard that the accepted set equals the router's per-tool schema properties for every routed tool, so the substitution cannot silently change the set.
- `tests/static_guards.rs`: a source-level guard that the request path does not enumerate the whole inventory to resolve one tool.
- `architecture/mcp.md`: the accepted-argument set section records how the set is resolved, so the next profile inherits the rule and its cost.

## Migration and compatibility

No wire change, no advertised change, and no behavioural change: the accepted set is the same set. The only difference is that the request path stops cloning twelve tool definitions per call.

## Ordered work packages

1. **WP1 — Replace the enumeration.** Resolve the named tool's definition through the router's per-tool lookup; keep the advertised fallback and the same property extraction.
2. **WP2 — Pin the set.** Assert that the accepted set equals the router's per-tool schema properties for every routed tool, and that the M043 guards still pass unchanged.
3. **WP3 — Guard the hot path.** Add the source-level guard that fails when the request path enumerates the inventory again.
4. **WP4 — Settle the dependency floor.** Check whether the router's per-tool lookup exists in the declared `rmcp` floor; if it does not, raise the floor to the locked version and record the change, because a published interface cannot depend on an API its floor does not have.
5. **WP5 — Verify and record.** Run the focused suites and the canonical gate, write `plans/closure/mcp-tool-surface/046-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::server::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

## Static guards and docs to update

- `src/mcp/server.rs` owns the boundary and its lookup.
- `src/mcp/server/tests.rs` owns the accepted-set guard and the M043 guards.
- `tests/static_guards.rs` owns the repository-wide guard inventory.
- `architecture/mcp.md` owns the accepted-argument set rule.

## Acceptance criteria

1. The request path resolves the accepted set without enumerating the router's inventory, and the source-level guard fails when it does.
2. The accepted set equals the set M043 delivered: the M043 guards pass unchanged, and the per-tool equality guard passes for every routed tool.
3. The advertised surface is byte-identical to `0852e6e`.
4. The `rmcp` version floor is settled: either the per-tool lookup exists in it, or the floor is raised and the change recorded.
5. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the per-tool lookup cannot resolve a tool that the enumeration resolved, stop and record it; the accepted set is the contract.
- If settling the dependency floor would require a major `rmcp` upgrade, stop and record it as a separate decision.
- Do not change the accepted set to make a call succeed.

## Required closure evidence

- The source-level guard's failure message under a deliberate re-introduction of the enumeration, and the reverted state.
- The measured advertised-surface figures, showing no movement from `0852e6e`.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m046/`.
- `plans/closure/mcp-tool-surface/046-status.md`, plus the registry and addendum updates.
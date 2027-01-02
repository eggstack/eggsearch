# M046 The Accepted-Argument Set Cloned the Whole Tool Inventory on Every Request — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/046-accepted-set-lookup-clones-the-tool-inventory.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M046

Implementation: `e21b61f` on `release/v0.4.5`, base `0852e6e41e715acf110b5e230e46cbff5f56fceb` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`). The same commit carries M045, M047, and KD-M014; none of them reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0022 (the nine-tool surface) and ADR-0016 (alias compatibility) are untouched. No tool, property, argument, alias, default, warning code, or advertised byte changes, and no accepted argument changes.

## Defect

M043 fixed the unknown-field boundary by reading the tool's own argument schema instead of the projected advertised copy, and the same record left the source of that schema on the hot path. `EggsearchServer::argument_properties` resolved it by enumerating the router's whole inventory: `ToolRouter::list_all()` clones every registered tool, sorts them, and the boundary then picked one out of the clone. The request path paid that cost on every call, before every dispatch, to answer a question about one tool.

The accepted set itself was correct. The defect was how it was resolved, and that a later change to the request path could reintroduce the enumeration without any guard noticing.

## Change

1. `src/mcp/server.rs`: `argument_properties` resolves the named tool through the router's per-tool lookup, `ToolRouter::get`, and keeps the advertised copy as the fallback for a tool the router does not know. The per-tool lookup applies the same `disabled` filter that the enumeration applies, so the accepted set is unchanged: the same arguments are accepted for the same tool as M043 delivered, in both schema profiles and under all four presets.
2. `src/mcp/server/tests.rs`: a unit guard asserts that the accepted set the boundary derives equals the router's own schema for every routed tool, so the substitution cannot silently change what a tool accepts.
3. `tests/static_guards.rs`: a source-level guard fails when the request path enumerates the tool inventory again. It reads the source of `call_tool`, `argument_rejection`, `argument_failure`, and `argument_properties` and refuses a `list_all` call in any of them, and it requires `argument_properties` to resolve the named tool through the router's per-tool lookup.
4. `architecture/mcp.md`: the accepted-argument-set section records the per-tool lookup, why the boundary must not clone the inventory, and the two guards.
5. The declared `rmcp` floor stays `3.2.0`. The per-tool lookup is present in that release, so no dependency change is needed and the lock file is untouched.

## Disclosure

The A4 analysis in the plan says `routed_tool_names` is "the only other `list_all` caller in `src/`" (`plans/implementation/mcp-tool-surface/046-accepted-set-lookup-clones-the-tool-inventory.md:53`). `EggsearchServer::new` also enumerates the inventory, once per process, at `src/mcp/server.rs:153-154`, to build the advertised copy; that was true at the baseline too, so it is not drift. The sentence holds for the request path, which is the path this milestone fixed: construction is not a request path, and `routed_tool_names` is the test-facing getter. The unit-test module calls the router's inventory directly in one place (`src/mcp/server/tests.rs:679`), which is test code, not a production enumeration. The construction enumeration is now pinned by `the_production_tool_inventory_is_enumerated_only_at_construction`, and the per-request defect and the fix are unaffected. The disclosure is recorded in `plans/closure/mcp-tool-surface/049-status.md`.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The request path resolves the accepted set without cloning the whole tool inventory | Met by `the_accepted_set_is_the_routers_own_schema_for_every_routed_tool` in src/mcp/server/tests.rs, which compares the accepted set with the router's own schema for every routed tool, and by `the_request_path_does_not_enumerate_the_tool_inventory` in tests/static_guards.rs, which fails when the request path enumerates the inventory. The mutation is recorded below. |
| 2 | The accepted set is exactly the set M043 delivered | Met by `every_declared_argument_is_accepted_in_every_profile_and_preset` in src/mcp/server/tests.rs and by `an_undeclared_argument_is_rejected_in_every_profile_and_preset` in src/mcp/server/tests.rs, which probe the boundary in both schema profiles and all four presets. |
| 3 | The declared `rmcp` floor provides the per-tool lookup, and no dependency change is needed | The per-tool lookup exists in the declared floor, so `Cargo.toml` and `Cargo.lock` are unchanged by this milestone. |
| 4 | No behavioural and no advertised change | The advertised bytes, the advertised properties, the tool set, the accepted arguments, and every response shape are unchanged; the only difference is where the accepted set is read from. |
| 5 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in the closing commit. |

## Mutation evidence

The request path was deliberately broken, the failure observed, and the change reverted.

- Mutation: `argument_properties` was reverted to resolve the tool by enumerating the router's inventory, the M043 path.
- Observation: `the_request_path_does_not_enumerate_the_tool_inventory` failed with the message that `argument_properties` must resolve one tool through the router's per-tool lookup, not by enumerating the whole inventory.
- Reverted: the per-tool lookup was restored, and the suite is green.

The raw cargo output is retained at `~/eggsearch-evidence/2026-12-10/m046/guard-mutation.txt`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 83 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate log for the implementation candidate is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check-closing.log`.

## Migration, security, and documentation

- Migration: none. The accepted set, the advertised surface, and every call behaviour are unchanged; the request path reads the same schema from a cheaper source.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the outbound-request policy. The unknown-field boundary accepts exactly the arguments it accepted before.
- Documentation: `architecture/mcp.md` records the per-tool lookup, the reason the boundary must not clone the inventory, and the two guards.

## Known limitations

- The source-level guard reads the request path's source text, so a request-path helper outside the four functions it inspects could still enumerate the inventory without the guard seeing it. The unit guard on the accepted set covers the behaviour that matters.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the per-tool lookup returns a borrow of the router's entry, so the schema is still cloned per call. The clone is one tool's schema rather than the inventory, and the advertised copy remains the fallback for a tool the router does not know.

## Recommendation

Close M046. The request path no longer clones the whole inventory to answer a question about one tool, the accepted set is exactly M043's, and a guard fails if the enumeration returns.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::server::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

# M049 The Property Rule Applies One Rule, and Every Inventory Enumeration Is Pinned — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/049-property-rule-skip-and-inventory-caller-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M049

Implementation: `6e9380f` on `release/v0.4.5`, base `28d57441e3327e2b8e18acfd82a9f503dc12f309` (`eggsearch 0.4.5`, `v0.4.5-133-g28d5744`). The same commit carries M048 and KD-M015; none of them reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0022 (the nine-tool surface) and ADR-0006 (keyless metasearch) are untouched. No advertised description, property, argument, alias, default, or byte changes. One half of a test guard is widened, one source-level guard is added, and one closure record gains a disclosure.

## Defect

1. The description guard applied two rules. The tool-description half required every backticked identifier to be a canonical tool, a boundary argument, or a documented value. The property half first skipped a span that names a configuration path, then skipped every identifier that was not an argument name somewhere in the crate, and only then asserted the weaker condition. A property description that named a name no argument struct carries therefore passed — the shape M044 recorded as A3, a description promising a detail no argument carries. The M045 closure record states that a property description naming an argument the tool does not accept fails the guard; that held only for an identifier that is an argument somewhere else.
   The measured coverage at the baseline was one identifier set: `src/mcp/tools/fetch.rs:499` names `web`, `repo`, and `site`. `repo` was asserted because it is a declared argument elsewhere and a nested field of the fetch item; `web` and `site` were skipped. Every other advertised property description carried no backticked identifier, so the retained M045 mutation was the only proof that the property half fired at all.
2. `plans/implementation/mcp-tool-surface/046-accepted-set-lookup-clones-the-tool-inventory.md:53` called `routed_tool_names` "the only other `list_all` caller in `src/`". `EggsearchServer::new` also enumerates the inventory, once per process, at `src/mcp/server.rs:153-154`, and the unit-test module calls it directly at `src/mcp/server/tests.rs:752`. The sentence held for the request path, which is what M046 fixed; the site list a reader consults when asking where the inventory is enumerated omitted construction.

## Change

1. `src/mcp/server/tests.rs`: both halves apply one rule. An advertised description may name a canonical tool, an argument the tool accepts at the request boundary, a nested request field of that tool's own schema, or a documented value, and nothing else. The `known_argument_names()` skip and the function behind it are removed, so no identifier is exempted because it is an argument somewhere else.
   Documented values are the schema `enum` and `const` strings (`schema_documented_values`), the values the tool's own `invalid_semantic_value(...)` repair envelope accepts (`repair_accepted_values`), and one declared response field listed in `DOCUMENTED_RESPONSE_NAMES` as `("provider_status", "skip_code")`, which the guard source-checks before admitting. Literal tokens — `true`, `false`, `null`, and numbers — are skipped in both halves by `is_literal`, because a literal is not a name a caller sends.
2. `tests/static_guards.rs`: `the_production_tool_inventory_is_enumerated_only_at_construction` records every `list_all(` site in the production files together with the function that encloses it. It resolves each `#[cfg(test)] mod <name>;` declaration to the files that declaration compiles and excludes them, strips test-only code through the existing cleaner, and requires the site list to be exactly (`src/mcp/server.rs`, `new`) and (`src/mcp/server.rs`, `routed_tool_names`).
3. `plans/closure/mcp-tool-surface/046-status.md`: a `## Disclosure` section names the construction enumeration at `src/mcp/server.rs:153-154`, the test-module call at `src/mcp/server/tests.rs:752`, and qualifies the A4 caller claim to the request path. The record keeps its `closed` status and its implementation commit.
4. `docs/test-inventory.md` and `architecture/testing.md`: the `static_guards` suite count moves to 86 and the coverage wording names the new guard.
5. The plan's A1 measurement was incomplete, and its stop condition was reached. The plan states that `src/mcp/tools/fetch.rs:499` is the only advertised property description that names a backticked identifier. The tree also names identifiers in `knowledge_brief.refresh` (`live`, `prefer_live`, `index`) and `knowledge_brief.cutoff_policy` (`upper_bound`, `published_only`), both at `src/mcp/tools/knowledge_brief.rs`, and in `provider_status.probe` (`skip_code`, `false`) and `provider_status.recipe_detail` (`none`, `summary`, `full`) at `src/mcp/tools/provider_status.rs`. Those are neither arguments of the mentioning tool nor nested fields: they are documented values and one documented response field. The stop condition directs that this be recorded rather than exempted, so the rule carries an explicit documented-value set and no blanket allow-list. `web` and `site` are admitted by the schema's `const` tags, `skip_code` by the one source-checked response name, and the literal `false` by the literal rule.
6. Both plan files in this series carried a typographical corruption at registration: the two-character sequence `@@` stood where an apostrophe belongs, 28 times across this plan (16) and `048-document-headroom-and-record-description-counts.md` (12). The closing commit repairs those characters and changes no other character in either file. The repair is disclosed here and in `plans/closure/mcp-tool-surface/048-status.md` rather than made silently: a comparison of the pre-repair text with `@@` read as an apostrophe and the one status word changed against the repaired file is empty, and `git diff` on the two files shows only the substitutions. No claim, figure, order, or scope changed.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The property half fails on a property description naming an identifier that is neither a canonical tool, an accepted argument, a nested request field, nor a documented value; the mutation is performed, observed, and reverted, and the current tree flags nothing | Met by `advertised_descriptions_name_only_callable_arguments` in src/mcp/server/tests.rs, which walks every advertised property description in both schema profiles and applies the tool-description rule set plus the tool's own nested request fields. The current tree flags nothing; the mutation is recorded below. |
| 2 | The `list_all` call sites in `src/` are exactly construction and `routed_tool_names`, and a third site fails the guard; the mutation is performed, observed, and reverted | Met by `the_production_tool_inventory_is_enumerated_only_at_construction` in tests/static_guards.rs, which compares the recorded sites with the two expected ones. The third-site mutation is recorded below. |
| 3 | The advertised surface is byte-identical to the baseline, and the ecosystem and accepted-set guards pass unchanged in both profiles and under all four presets | No advertised byte moved: the milestone edits no description, property, schema, or pin constant, and the accepted-set and ecosystem guards run unchanged under `make check` in both profiles and all four presets. |
| 4 | The M046 closure record names the construction enumeration and qualifies A4's caller claim | `plans/closure/mcp-tool-surface/046-status.md` carries the `## Disclosure` section described in Change item 3. |
| 5 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The closing gate log cited below carries `GATE_EXIT: 0`; the three statuses are flipped in the closing commit. |

## Mutation evidence

Two mutations were performed on the delivered tree, observed, and reverted.

- `phantom_knob` was appended to the advertised `knowledge_brief.max_items` property description. The widened property rule failed at `src/mcp/server/tests.rs:725` with "the knowledge_brief max_items property description names `phantom_knob`, which is neither a canonical tool, an argument knowledge_brief accepts at the request boundary, a nested request field of its own schema, nor a documented value". The pre-widening rule skipped the name, because no argument struct carries it. The description was restored and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m049/guard-mutation-property-rule.txt`.
- A third `list_all` call was added to `tool_fingerprint`. The site guard failed with the two site lists it compares: left `[("src/mcp/server.rs", "new"), ("src/mcp/server.rs", "routed_tool_names"), ("src/mcp/server.rs", "tool_fingerprint")]` against right `[("src/mcp/server.rs", "new"), ("src/mcp/server.rs", "routed_tool_names")]`. The call was removed and the suite is green. The raw output is retained at `~/eggsearch-evidence/2026-12-11/m049/guard-mutation-enumeration-site.txt`.

## Measured coverage

Every advertised property description that carries a backticked identifier, and how the one rule admits each identifier:

| Site | Identifiers | Admitted as |
|---|---|---|
| `fetch` item description, `src/mcp/tools/fetch.rs:499` | `web`, `site` | schema `const` tags of the fetch item |
| same site | `repo` | canonical tool, declared argument, and nested request field |
| `knowledge_brief.refresh`, `src/mcp/tools/knowledge_brief.rs:42` | `live`, `prefer_live`, `index` | values the `refresh` repair envelope accepts |
| `knowledge_brief.cutoff_policy`, `src/mcp/tools/knowledge_brief.rs:54` | `upper_bound`, `published_only` | values the `cutoff_policy` repair envelope accepts |
| `provider_status.probe`, `src/mcp/tools/provider_status.rs` | `skip_code` | declared response field, source-checked |
| same site | `false` | literal, skipped by the literal rule |
| `provider_status.recipe_detail`, `src/mcp/tools/provider_status.rs` | `none`, `summary`, `full` | schema `enum` values of the field's type |

The configuration paths the property descriptions also carry, such as `[search].timeout_ms`, stay exempt through the configuration-path span rule that M045 added; the exemption is unchanged and covers no bare identifier.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 86 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 33 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate on the implementation tree is retained at `~/eggsearch-evidence/2026-12-11/gate/make-check-implementation.log`: 104 test-binary invocations reported `test result: ok`, none reported `FAILED`, and the log carries no `GATE_EXIT:` line because `make check` prints none. The gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-11/gate/make-check-closing.log` and carries `GATE_EXIT: 0`.

## Migration, security, and documentation

- Migration: none. A guard's rule becomes stricter and a document gains a disclosure; the accepted set, the repair envelope, the advertised surface, and every response are unchanged.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the outbound-request policy. The new guard reads production source and the tree.
- Documentation: the M046 record discloses the construction enumeration, and the suite documentation names the new guard.

## Known limitations

- The enumeration guard reads source text after the production-code cleaner, so a `list_all` reached through a macro expansion or an included generated file is not a site it records. The unit guard on the accepted set covers the behaviour that matters.
- The documented-value set is explicit. A future description that names a new documented value fails until the set names it, which is the intended cost of removing the skip; the failure message names the identifier and the describing tool.
- The one documented response name is source-checked against the tool's own source, so the entry cannot name a field the tool does not declare. A second response field would need a second entry and its own check.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the property rule admits `repo` through three paths at once (canonical tool, declared argument, nested field). The guard does not say which one admitted it, and it does not need to: all three are things a caller can send.

## Recommendation

Close M049. Both halves of the description guard apply one rule, a property description that names something no caller can send now fails, and the inventory's enumeration sites are pinned to construction and the test-facing getter.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::server::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

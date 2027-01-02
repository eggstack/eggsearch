# M045 The Description Guard Could Not See the Property Descriptions It Protects — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/045-description-guard-covers-property-descriptions.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M045

Implementation: `e21b61f` on `release/v0.4.5`, base `0852e6e41e715acf110b5e230e46cbff5f56fceb` (`eggsearch 0.4.5`, `v0.4.5-130-g0852e6e`). The same commit carries M046, M047, and KD-M014; none of them reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0022 (the nine-tool surface) and ADR-0006 (keyless metasearch) are untouched. No tool, property, argument, alias, default, or advertised byte changes, and no schema enum is added.

## Defect

The description guard M044 added read one place in the schema: the tool description. An advertised request property's description was never read, and a property description is where a caller reads the argument's own contract. The extraction also took only the identifiers inside backticks, so a sentence that names an argument in prose passed the guard: the pre-M044 `provider_status` description carried no backticks, and the M044 A3 defect — a description promising a diagnostic detail that no argument carries — was invisible to the guard written for it.

Three of M044's six fixes are property descriptions: `security_search.ecosystem`, `knowledge_brief.cutoff_override`, and `knowledge_brief.model_id`. The ecosystem vocabulary had no assertion at all, and M044's closure cited the description guard as the evidence for its criterion 2 even though the guard reads neither description.

## Change

1. `src/mcp/server/tests.rs`: the description guard walks the description of every advertised request property as well as the tool description, in both schema profiles, reusing the same accepted-argument set and the same documented-value set. A property description that names an argument the tool does not accept fails the guard, and the failure message names the tool, the property, and the identifier.
2. The rule is scoped to identifiers that name a known argument. An identifier that names an argument anywhere in the crate must be accepted at the request boundary by the tool that mentions it, or be a nested request field of that tool's own schema. Configuration paths, feature names, response fields, literal values, and value vocabularies are therefore not false positives, and the fetch item that names a repository target stays legal because the fetch item's own schema carries that field.
3. `src/mcp/tools/security_search.rs`: a unit guard asserts that the rendered ecosystem description names exactly the ecosystem vocabulary the repair envelope already uses, so the advertised text cannot drift from the accepted values.
4. `src/mcp/server/tests.rs`: a guard asserts that the advertised `ecosystem` property description is exactly the rendered `ecosystem_description()`.
5. `plans/closure/mcp-tool-surface/044-status.md`: the criterion-2 evidence citation is corrected in place under the M022 precedent.
6. `docs/test-inventory.md` and `architecture/testing.md`: the guard's coverage is described where the suite is described.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The description guard fails when an advertised property description names an argument the tool does not accept, and the mutation is performed, observed, and reverted | Met by `advertised_descriptions_name_only_callable_arguments` in src/mcp/server/tests.rs, which now walks every advertised request property's description in both schema profiles. The mutation is recorded below. |
| 2 | The advertised `ecosystem` property description is asserted equal to the rendered `ecosystem_description()`, and its named values are a subset of the accepted vocabulary | Met by `the_advertised_ecosystem_description_is_the_rendered_vocabulary` in src/mcp/server/tests.rs and by `the_rendered_description_names_every_accepted_ecosystem` in src/mcp/tools/security_search.rs. |
| 3 | The M044 closure record's criterion-2 evidence citation names evidence that establishes it, and the amendment is recorded | The criterion-2 row of `plans/closure/mcp-tool-surface/044-status.md` now cites the two guards above and the property-description assertion that already existed, and this record carries the amendment. |
| 4 | The advertised surface is byte-identical to `0852e6e` | Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in tests/mcp_tool_contract.rs. The pinned figures the test compares against are unchanged since `0852e6e`: the serialized array stays 36,498 bytes, the summed definitions 36,488, the compact array 21,771, and both fingerprints stay as pinned. |
| 5 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in the closing commit. |

## Mutation evidence

The guard was deliberately broken, the failure observed, and the change reverted.

- Mutation: the advertised description of the `provider_status` probe property was given the identifier `model_id`, an argument `provider_status` does not accept at the request boundary.
- Observation: `advertised_descriptions_name_only_callable_arguments` failed with the message naming the tool, the property, and the identifier.
- Reverted: the property description was restored, and the suite is green.

The raw cargo output is retained at `~/eggsearch-evidence/2026-12-10/m045/guard-mutation.txt`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 83 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate log for the implementation candidate is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check-closing.log`.

## Migration, security, and documentation

- Migration: none. The shipped surface, the fingerprints, and every call behaviour are unchanged; a test is a test.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the outbound-request policy. The guard widens the coverage of the advertised contract and changes no behaviour.
- Documentation: `docs/test-inventory.md` and `architecture/testing.md` describe the guard's coverage, and the M044 closure record carries the corrected citation.

## Known limitations

- The guard checks the identifiers a description names, not the truth of the sentence around them. A description that names only callable arguments can still misstate a requirement, which the live re-trial and the code review cover.
- The property rule is scoped to known argument names, so a description that misstates a requirement in prose without naming an argument is still outside the guard.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the compact schema profile drops every property description, so the full profile's property text is the only place a property-level contract is published. The property guard therefore has less to check under the compact profile, which it reports as coverage rather than as a failure.

## Recommendation

Close M045. The guard now reads the whole advertised contract, the ecosystem vocabulary is pinned to the list the repair envelope uses, and the M044 record cites evidence that establishes its criterion.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::server::tests
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

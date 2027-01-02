# M043 The Compact Schema Profile Rejects Arguments the Advertisement Names — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/043-compact-profile-rejects-projected-arguments.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M043

Implementation: `5c96229` on `release/v0.4.5`, base `083e88d0799d20fad44e2506ee245c1d3aaa3e1b` (`eggsearch 0.4.5`, `v0.4.5-127-g083e88d`). The same commit carries M044 and KD-M013; neither reopens this milestone, and this milestone reopens none.

Decision authority: ADR-0022 (the nine-tool surface) and ADR-0016 (alias compatibility) are untouched. The advertisement is a presentation of the request contract, so the contract is now read from its source and the presentation can no longer narrow it.

## Defect

Under `[mcp].schema_profile = "compact"`, `apply_compact_profile` rewrites each advertised `inputSchema` to the tool's compact allow-list plus its required arguments. The unknown-field boundary, `EggsearchServer::argument_properties`, read that projected copy first and fell back to the router definition only when the tool was not advertised. For every advertised tool the accepted-field set was therefore the projected one, and a projected-away argument was refused as an unknown field before dispatch.

Measured live against `083e88d` on `127.0.0.1:11324` (compact profile, full preset, nine tools advertised), every one of the fourteen A1 calls was refused:

| Tool | Arguments the projection removed | Baseline result |
|---|---|---|
| `knowledge_brief` | `model_id`, `max_items`, `cutoff_override` | `invalid_request`, unknown field |
| `security_search` | `cve_id`, `ghsa_id`, `osv_id`, `rustsec_id`, `severity_min` | `invalid_request`, unknown field |
| `repo_search` | `symbol`, `path`, `max_results` | `invalid_request`, unknown field |
| `repo_map` | `max_entries`, `include_ci` | `invalid_request`, unknown field |
| `research_search` | `max_results` | `invalid_request`, unknown field |

Five of the nine advertised tools refused an argument their own advertised description names. The same calls against the full profile on `127.0.0.1:11320` all succeeded, which is why the defect only ever appeared under the compact profile.

## Change

1. `src/mcp/server.rs`: `argument_properties` reads the router's unprojected `inputSchema` first and falls back to the advertised copy. The accepted set is that schema's properties unioned with `HIDDEN_ARGUMENT_KEYS`, so the two admission paths — an advertised tool and a routed-only tool — accept the same arguments for the same tool.
2. The repair envelope's accepted list is derived from the same set, so it keeps naming every field the tool accepts.
3. `src/mcp/server/tests.rs`: the unit test module moves out of `src/mcp/server.rs`, which reached 1,622 lines after the change and passed the 1,600-line ordinary-module ceiling. The precedent is `src/meta/adapter/tests.rs`. The figures are the delivered tree’s, restated by the M047 correction: `src/mcp/server.rs` is 1,133 lines and `src/mcp/server/tests.rs` is 747 lines. The M049 milestone grew the test module by 73 lines when it widened the property rule and added the documented-value helpers, so the figure is restated here; the change is recorded in `plans/closure/mcp-tool-surface/049-status.md`. The M062–M069 corrective set changed the server argument boundary and tool descriptions, so the server module figure is restated again. The M017 comment sweep reduced the comment layer of both modules, so the figures are restated again; the change is recorded in `plans/closure/repository-hardening/017-status.md`.
4. Two new unit guards. `every_declared_argument_is_accepted_in_every_profile_and_preset` probes every declared argument — including the flattened `RepoTarget` expansion and the hidden argument keys — through the boundary in both schema profiles and all four tool presets. `an_undeclared_argument_is_rejected_in_every_profile_and_preset` proves the rejection still holds everywhere.
5. `tests/mcp_tool_contract.rs`: `every_projected_argument_stays_callable_in_every_schema_profile` calls the fourteen A1 arguments in both profiles.
6. `architecture/mcp.md`: the section "The Unknown-Field Boundary and the Accepted-Argument Set" records the rule, the two admission paths, and the difference between acceptance at the boundary and honouring an argument.

No tool, property, argument, alias, default, or warning code is added, removed, or renamed. The advertised properties, the advertised tool set, and the compact allow-lists are unchanged.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Every call in the A1 table succeeds under the compact profile with the same outcome as under the full profile | Met by `every_declared_argument_is_accepted_in_every_profile_and_preset` in src/mcp/server/tests.rs, which probes every declared argument through the boundary in both schema profiles and all four tool presets, and by `every_projected_argument_stays_callable_in_every_schema_profile` in tests/mcp_tool_contract.rs, which calls the fourteen A1 arguments in both profiles. Live on the candidate: all fourteen probes return the same outcome under both profiles, and none is refused as an unknown field. Retained at `~/eggsearch-evidence/2026-12-10/m043/compact_profile_probes.json`. |
| 2 | The advertised surface is byte-identical to `083e88d` | Met for this milestone's own diff, not for the delivered tree. M043 moves no advertised byte of its own: it adds no tool, property, argument, alias, or default, and it changes no advertised description. The delivered tree differs from `083e88d` because the sibling milestone M044 corrects five advertised descriptions in the same commit, and that measured movement (+204 bytes, with the before and after byte counts and SHA-256 values) is recorded in `plans/closure/mcp-tool-surface/044-status.md`. `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs` pins the re-measured surface, so it is the pin that holds the tree still and is not the evidence of identity with `083e88d`; no test on the delivered tree can establish that identity, because the tree moved after the baseline. This row is corrected by the M047 milestone, and the correction is recorded in `plans/closure/mcp-tool-surface/047-status.md`. |
| 3 | An argument that no argument struct declares is still rejected as an unknown field in every profile and under every preset | Met by `an_undeclared_argument_is_rejected_in_every_profile_and_preset` in src/mcp/server/tests.rs, and observed live under both profiles: an undeclared argument is refused with the unknown-field envelope and the accepted-field list. |
| 4 | A guard fails when a projection or a preset makes a declared argument uncallable, and the mutation is performed, observed, and reverted | Observed and reverted; see the mutation evidence below. |
| 5 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in the closing commit. |

## Mutation evidence

The admission path was deliberately broken, the failure observed, and the change reverted.

- Mutation: `argument_properties` was reverted to read the advertised (projected) schema first, the pre-M043 path.
- Observation: `every_declared_argument_is_accepted_in_every_profile_and_preset` failed with
  `knowledge_brief must accept its declared argument \`cutoff_override\` under the compact profile and the full preset`,
  and the module reported 8 passed, 1 failed. Every other test in the module stayed green, so the new guard is the one that observes the regression.
- Reverted: the accepted set comes from the tool's own argument schema again, and the suite is green.

The original observation is retained at `~/eggsearch-evidence/2026-12-10/m043/guard-mutation.txt`. It is a hand-written summary rather than a transcript: it quotes a panic in `src/mcp/server.rs` at line 1500, and that line no longer exists because the unit-test module moved to `src/mcp/server/tests.rs` in the same commit. The mutation was re-performed on the delivered tree by the M047 milestone, and the machine-produced raw cargo output is retained at `~/eggsearch-evidence/2026-12-10/m047/m043-mutation.txt`. The original summary stays as the record of the first observation; the re-performed output is the artifact that can be re-verified against the tree it describes. The correction is recorded in `plans/closure/mcp-tool-surface/047-status.md`.

## Live re-trial on the candidate

All fourteen A1 calls were re-run against the compact profile on `127.0.0.1:11324` and the full profile on `127.0.0.1:11320`, with the same arguments, on the closing tree.

| Probe set | Compact | Full | Compact-only refusals |
|---|---|---|---|
| 14 A1/A2 arguments across five tools | all 14 accepted | all 14 accepted | 0 of 14 |

The control case — an argument no argument struct declares — was refused under both profiles with the unknown-field envelope and the accepted-field list. The captures are retained at `~/eggsearch-evidence/2026-12-10/m043/compact_profile_probes.json` and `~/eggsearch-evidence/2026-12-10/m043/live_retrial.json`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib` | 4,095 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |

The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-10/gate/make-check.log` (104 suites, 7,087 passed, 0 failed, 32 ignored); the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-10/gate/make-check-closing.log`.

## Migration, security, and documentation

- Migration: none. The advertised bytes, the advertised properties, and the tool set are unchanged by this milestone, and a call that was refused under the compact profile now reaches the handler, where the tool's own argument semantics apply.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the outbound-request policy. The unknown-field rejection is narrower by exactly the arguments the tool declares, and the guard proves an undeclared argument is still refused.
- Documentation: `architecture/mcp.md` gained the section "The Unknown-Field Boundary and the Accepted-Argument Set".

## Known limitations

- The accepted set is derived from the generated schema of the tool's own argument struct. A field that is neither declared nor listed in `HIDDEN_ARGUMENT_KEYS` is still an unknown field, which is the contract.
- Acceptance at the boundary is not honouring the argument. The three near-miss cutoff keys are accepted at the boundary so that the tool can answer them with a precise repair, and the advertised description says they are rejected.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the guard enumerates the declared arguments by parsing the argument structs' source text, so a field introduced through a macro the parser does not recognise would not be probed. The live probe set covers the fields a caller actually sends.

## Recommendation

Close M043. A presentation profile no longer narrows what the interface accepts, the advertisement stays a display concern, and a guard fails when a projection or a preset makes a declared argument uncallable.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

# M054 Advertised Preconditions and the Prior-Output Mapping — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/054-advertised-index-preconditions-and-prior-output-mapping.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M054

Implementation: `75623d2` on `release/v0.4.5`, planning baseline `8edd2d6` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`). Cherry-picked from `e60e7b4`, so its parent in the delivered history is the registration commit `7431a7e`.

Decision authority: ADR-0016 (MCP request and response contract) and ADR-0022 (nine-tool surface and aliases) are untouched. No tool, argument, default, or response field changes; the advertised surface moves only by the measured description delta and is re-pinned at every site.

## Defect

1. `tools-list.json` advertised `retain` as `Write selected public evidence to local index.`, `refresh` as `Refresh: live (default), prefer_live, or index; no writes.`, and `related_topics` as `Also read matching indexed topics; the selected refresh mode controls live retrieval.` None of them named the precondition. `src/core/knowledge_delta.rs:386-388` defaults `KnowledgeIndexConfig.enabled` to `false`, and `src/mcp/tools/knowledge_brief.rs:259-264` rejected `retain: true` with `retain requires [knowledge_delta.index].enabled; a live call does not open the index` and `repair.accepted: ["false"]`. An agent that followed the advertisement and called `retain: true` could not make the call succeed from the request.
2. `tools-list.json` advertised `build_evidence_bundle` as `pass prior output in sources or fetches (at least one required)`, with `sources` described as `Source cards from a search response to include` and `fetches` as `Fetched items from a fetch response to include`. `web_search` publishes its cards under `results` and `fetch` publishes its items under `results`; neither publishes `sources` or `fetches`, so the advertisement named a field that no prior response carries. `bundle_verbatim_results_as_sources.json` proves the search `results` array must be renamed to `sources`, and the fetch `results` array to `fetches`, for the bundle to accept them.

## Change

1. The three `knowledge_brief` property descriptions state the precondition: `retain` reads "Write selected public evidence to local index; requires `[knowledge_delta.index].enabled = true`; the default `live` refresh writes nothing.", `refresh` names the three values and adds "requires `[knowledge_delta.index].enabled = true`; no mode writes" for the `index` value, and `related_topics` adds "requires `[knowledge_delta.index].enabled = true`; the selected refresh mode controls live retrieval."
2. The retain error names the section and the restart step: `retain requires [knowledge_delta.index].enabled = true; set it and restart the server, then retry`, with `repair.accepted: ["false"]` unchanged as the only request-level alternative.
3. The bundle tool description reads "Package selected evidence for handoff; pass prior output in `sources` or `fetches` (at least one required): a search response's results array as `sources`, and a fetch response's results array as `fetches`, verbatim. Does not search, fetch, or summarize.", and both property descriptions name the prior array in the same words. `results` is not backticked, because the M049 description guard admits only arguments, nested request fields, and documented values, and neither `results` is an argument or a documented response field of `build_evidence_bundle`.
4. `src/mcp/server.rs`, `src/mcp/tool_contract.rs`, `src/mcp/tools/evidence_bundle.rs`, and `src/mcp/tools/knowledge_brief.rs` carry the text; `docs/config.md` states the advertised precondition beside the disabled default and the enable-and-restart step; `docs/tool-matrix.md:178` carries the re-derived measurements and headroom sentence.
5. `tests/mcp_schema_slimming.rs` gains the precondition and array assertions and the re-pinned constants; `tests/mcp_tools.rs` asserts the retain error names the section; `tests/support/advertised_surface.rs`, `tests/static_guards.rs`, and `tests/tool_surface_live.rs` carry the re-pinned bytes.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The three `knowledge_brief` property descriptions state the `[knowledge_delta.index].enabled = true` precondition | Met by the three descriptions above and by `advertised_descriptions_state_the_index_precondition_and_the_prior_result_arrays` in `tests/mcp_schema_slimming.rs`. |
| 2 | The retain error names that section and no longer says `a live call does not open the index` | The error text is the one quoted in Change item 2, and `tests/mcp_tools.rs` asserts it names `[knowledge_delta.index].enabled`; the index-disabled probe still reports `coverage.index_status: "disabled"` and `empty_state_reason: "index_disabled"`. |
| 3 | The bundle tool and both property descriptions name `results` as the prior array on each side | Met by the three descriptions above; the guard asserts both array names on the tool and both properties. |
| 4 | The advertised surface is re-pinned at every site with the measured delta, and the headroom sentence matches the constants | The measured figures below are the ones in `tests/support/advertised_surface.rs`, `tests/static_guards.rs`, `tests/mcp_schema_slimming.rs`, `tests/tool_surface_live.rs`, and `docs/tool-matrix.md:178`. |
| 5 | `make check` exits 0 | The closing gate log cited below carries `GATE_EXIT: 0`. |

## Measured advertised surface

`~/eggsearch-evidence/2026-12-11/m054/descriptions-before.json` and `descriptions-after.json` retain the descriptions; `surface.log` retains the measurement run.

| Measure | Before | After | Ceiling |
|---|---|---|---|
| serialized nine-tool array | 36,498 bytes | 36,846 bytes (+348) | 36,863 |
| summed per-tool definitions | 36,488 bytes | 36,836 bytes | 36,853 |
| full advertisement fingerprint | `d52b171772b5ba5c` | `8cd27cfbb1506f0a` | — |
| array SHA-256 | `48f1f360...` | `b5e0b066c919406306f0cacb344d01b3407b00a4897f9b64f8cdd7c12ac2d32e` | — |
| full preset plus compact schema | 21,771 bytes | 21,910 bytes (+139) | 22,114 |
| compact fingerprint | `2e2a026208fd6913` | `18fd8b8f9d34b50c` | — |
| search-schema sum | 14,481 bytes | 14,481 bytes | 14,499 |

The two full-profile ceilings were re-derived to the measured value plus 17 bytes, which is the re-pin rule the MCP contract states. The search-schema ceiling did not move because the change adds no search-tool byte, and the compact ceiling keeps 204 bytes of headroom.

## Mutation evidence

The `retain` description was reverted to `Write selected public evidence to local index.`. `advertised_descriptions_state_the_index_precondition_and_the_prior_result_arrays` failed at `tests/mcp_schema_slimming.rs:765` with `knowledge_brief.retain must state the index precondition: Write selected public evidence to local index.` The description was restored and the suite reported `35 passed; 0 failed`. Raw output at `~/eggsearch-evidence/2026-12-11/m054/mutation.log`.

## Handoff correction

Two workers were assigned this milestone. The first was canceled before it wrote anything. The second reached the working tree but failed with `database is locked` while it was writing; the parent finished the work packages from its in-progress tree, re-measured the surface, and applied the pins. The delivery is thus parent-authored after two failed handoffs, and the description text above is the measured tree, not a reconstruction.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_schema_slimming` | 35 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tools` | 59 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 86 passed, 0 failed |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 0 failed, 1 ignored (opt-in live surface) |
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `cargo fmt --all -- --check` | clean |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0` |

## Migration, security, and documentation

- Migration: none. No wire behaviour, default, or response shape changes; an adapter that keys on a description string is not part of the contract, and the advertised schema still names nine canonical tools and eighteen properties with the three aliases unadvertised.
- Security: no change. Enabling the index is still a local-state decision the operator makes in configuration; the milestone only states it where an agent reads it, and the retain error names the section rather than the caller's credentials or paths.
- Documentation: `docs/config.md` states the advertised precondition beside the disabled default and the enable-and-restart step, and `docs/tool-matrix.md:178` carries the re-derived measurements.

## Known limitations

- The precondition cannot be satisfied from the request: enabling the index needs a configuration edit and a restart, and a request-level flag to enable it was deliberately rejected. An agent that cannot restart the server still cannot retain.
- `results` is described without backticks because the description guard admits only callable arguments and documented values. A reader sees the word, and the guard cannot verify that it names a field of another tool's response.
- The descriptions carry the precondition three times, once per property, because a caller may read only the property it intends to set. A single sentence on the tool description was rejected: the property sites are what an agent reads when it fills the argument.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the surface grew by 348 bytes, so every future description must be re-measured against a ceiling that now sits 17 bytes above the measured value. That headroom is intentionally the re-pin rule, and a second re-pin in one milestone would need its own measurement.

## Recommendation

Close M054. The advertised contract states the index precondition and the prior-output mapping an agent needs to make either call succeed.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

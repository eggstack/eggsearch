# M088 Response-Detail Description Accuracy — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/088-response-detail-description-accuracy.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M088

Implementation: M088 implementation commit `66adf68` on `release/v0.4.5` above `aad035c` (M087 implementation; registration `c1ba0a8`, planning baseline `b67c590`, `eggsearch 0.4.5`). The implementation commit was amended twice after clippy failures in the canonical gate; both failed attempts are retained (`gate-impl-attempt1-clippy.log` and `gate-impl-attempt2-clippy.log`).

Decision authority: ADR-0016 and ADR-0022 (the MCP tool surface, request contract, and advertised descriptions) are untouched. M088 changes only five advertised property descriptions and re-pins the advertised surface; no runtime behavior, schema shape, property, default, enum, exemption, tool, provider, warning code, or config key changed.

## Defect

The 2026-12-18 agent trial r9 audit of `b67c590` (`~/eggsearch-evidence/2026-12-18/agent-trial-r9/`, audit summary `~/eggsearch-evidence/2026-12-18/agent-trial-r9/audit-r9.txt`) found five advertised `response_detail` descriptions made false claims about links:

- `fetch` advertised `Response projection (default compact); use standard for links.` (`src/mcp/tools/fetch.rs:531`). Probe `scenario-base/fetch_links_include_brief.json` (brief plus `include_links: true`) returned 37 `links`; brief's allowlist keeps `links` and compact honors explicit `include_links`, so standard is not required for links.
- `web_search` (`src/mcp/tools/web_search.rs:64`), `repo_search` (`repo_search.rs:141`), `research_search` (`research_search.rs:91`), and `security_search` (`security_search.rs:97`) each advertised `Response detail defaults to compact; standard includes links.` Live standard responses from all four search tools contain no `links` field anywhere, so standard does not include links; standard differs from compact by keeping full retrieval, conflict, coverage, and telemetry summaries.
- No test pinned these exact description strings; the advertised byte pins had to be re-measured.

## Change

1. Description in `src/mcp/tools/fetch.rs`: `Response projection (default compact); compact and brief keep requested links.` (+16 bytes).
2. Descriptions in `src/mcp/tools/web_search.rs`, `repo_search.rs`, `research_search.rs`, and `security_search.rs`: `Response detail defaults to compact; standard keeps full retrieval detail.` (+13 bytes each; +52 total).
3. Regression in `tests/mcp_schema_slimming.rs`: `response_detail_descriptions_state_actual_link_behavior` asserts the five descriptions (no `standard` link requirement; `fetch` names requested links surviving compact and brief; the four search tools state standard full retrieval detail), and the exemption list stays empty. The existing `fetch_and_response_detail_properties_have_nonempty_descriptions` loop was narrowed to compact presence; no behavior assertion was weakened.
4. Advertised surface re-pinned in `tests/support/advertised_surface.rs`, `tests/static_guards.rs`, and the ceiling messages in `tests/mcp_schema_slimming.rs`: serialized full array 37,570 bytes (was 37,502; +68), summed definitions 37,560 bytes, search-schema sum 15,096 bytes, SHA-256 `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716`, full+fingerprint `cfa91044d170ebf7`; compact full-preset array 22,111 bytes and full/compact fingerprint `1e3afd9a8970f6e2` unchanged; ceilings `FULL_ARRAY_MAX_BYTES` 37,587 (measured + 17), `SUMMED_DEFINITION_MAX_BYTES` 37,577 (+17), `SEARCH_SCHEMA_SUM_MAX_BYTES` 15,114 (+18), compact ceiling `COMPACT_ARRAY_MAX_BYTES` 22,114 unchanged.
5. Documentation: `architecture/mcp.md` and `docs/tool-matrix.md` record the new advertised figures, SHA-256, fingerprints, ceilings, and M029 deltas (-40,519 and -10,130), and land together with the M087 shared-doc wording; `docs/test-inventory.md` records the measured suite counts.

## Mutation evidence

Each of the five descriptions was reverted in turn; `response_detail_descriptions_state_actual_link_behavior` failed with cargo exit 101 in every case (`~/eggsearch-evidence/2026-12-18/m088/mutation-fetch.log`, `mutation-web_search.log`, `mutation-repo_search.log`, `mutation-research_search.log`, `mutation-security_search.log`), and every file was restored byte-identically: all five original/restored SHA-256 pairs match in `m088/mutation-hashes.txt`, against the implementation hashes in `m088/fix-hashes.txt`.

## Live post-fix probes

The fresh 190-probe r10 trial (`~/eggsearch-evidence/2026-12-18/agent-trial-r10/`, audit `audit-r10.txt`, verification `live-r10-verification.txt`) ran the fixed binary built from the M086-M088 implementation tree; all 14 probe directories have zero missing metadata, all 14 trial logs end `TRIAL_COMPLETE`, and every probe carries `probe_id`, `date: 2026-12-18`, `version: 0.4.5`, and `egress_class: direct`.

- `tools/list` returned 9 unique tools with SHA-256 `d012af8d9e012df110ef3e3240c5cf57097f6441632ce941ff41b144ca927ee5`; live descriptions match the five corrected strings (`fetch`: `Response projection (default compact); compact and brief keep requested links.`; all four search tools: `Response detail defaults to compact; standard keeps full retrieval detail.`), with `DESC_VIOLATIONS []`.
- Link behavior is unchanged: `web-probes/fetch_links_include_brief` returned 37 links, `fixes-probes/fix_fetch_links_compact` returned 37 links, and `fixes-probes/fix_fetch_links_brief_confirm` returned 37 links.
- M084/M085/M086/M087 re-verification: 0 warning-shape, parity, fetch character-accounting, and truth-key violations; `matrix_diff_count 0` across the `knowledge_brief` model-name matrix (48 non-error kb-probes, 12 operator-probes); trailing date probes rejected with `cutoff_override.date` `invalid_semantic_value`; grouped briefs returned primary groups and `scn2_bundle`/`scn3_bundle` succeeded.
- No new live defect was found in r10.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_schema_slimming` | 38 passed, 0 failed (`m088/focused-mcp_schema_slimming.log`; pre-fix 0 passed, 1 failed, 37 filtered in `m088/pre-fix-mcp_schema_slimming.log`) |
| `cargo test --locked --all-features --test mcp_tool_contract` | 34 passed, 0 failed (`m088/focused-mcp_tool_contract.log`) |
| `cargo test --locked --all-features --test mcp_tools` | 82 passed, 0 failed (`m088/focused-mcp_tools.log`) |
| `cargo test --locked --all-features --test mcp_projection` | 64 passed, 0 failed (`m088/focused-mcp_projection.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`m088/focused-static_guards.log`) |
| `cargo test --locked --all-features --test docs_tool_names` | 5 passed, 0 failed (`m088/focused-docs_tool_names.log`) |
| `cargo test --locked --all-features --test docs_config_snippets` | 3 passed, 0 failed (`m088/focused-docs_config_snippets.log`) |
| `cargo fmt --check` | passed with no output (`m088/fmt-check.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed on the amended commit (`GATE_EXIT: 0`); 104 test result lines: 7,278 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-18/m086-m088/gate-impl.log`; closing re-run in `m086-m088/gate-closing.log`). Two earlier attempts failed clippy in `mcp_schema_slimming` (`error: this expression always evaluates to true` and `error: called .iter().count() on a slice`, both `GATE_EXIT: 2`; `gate-impl-attempt1-clippy.log`, `gate-impl-attempt2-clippy.log`) before the constant empty-list assertion became `assert_eq!(EXEMPT.len(), 0, ...)` |

The advertised-surface measurement runs (`m088/measure-mcp_schema_slimming.log`, `m088/measure-mcp_tool_contract.log`) captured the new 37,570-byte array and SHA-256 `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716` and stopped at the old pins until re-pinned; focused suites then passed. Test-list measurements on 2026-12-18: `cargo test --locked --all-features -- --list` counted 7,306 tests and `-- --list --ignored` counted 32 (`m088/list-all-features.log`, `m088/list-all-features-ignored.log`); `--features mock` counted 7,252 tests and 6 ignored (`m088/list-mock.log`, `m088/list-mock-ignored.log`).

## Migration, security, and documentation

- Migration: no response schema, config schema, default, enum, property name, projection behavior, or compact-profile byte changed; only the five full-profile description strings and their pins changed. No config migration, provider change, or fixture change is needed.
- Security: no input, output, network path, trust marker, or file write changed; the edit only corrects advertised description text.
- Documentation: `architecture/mcp.md` records the advertised-surface measurements, SHA-256, fingerprints, re-pinned ceilings, and resolved M029 deltas (-40,519 and -10,130); `docs/tool-matrix.md` states the accurate response-detail behavior and pin paragraph; `docs/test-inventory.md` records the measured counts.

## Known limitations

- The compact profile drops property descriptions, so its measured 22,111 bytes and fingerprint are unchanged; only the full profile bytes and ceilings moved.
- Future description edits must re-measure and re-pin the advertised surface and keep the M044/M054 headroom rule (measured + 17 bytes, search sum measured + 18).
- The r10 `tools/list` and link probes verify the current descriptions and runtime behavior; they are not a general proof for future description edits.

## Record reconciliation

M088 is corrective to M010, M013, M014, M026, and M044 closed earlier, which remain closed and unmodified; M079-M087 remain `closed` and unmodified. M021 stays `proposed`, so the corrective addendum stays `active`.

## Recommendation

Close M088. The description defect is proven by a pre-fix failing regression, post-fix focused suites, five byte-identical mutation restores, the canonical gate exit 0 on the amended tree, and the fresh r10 `tools/list` and link probes showing the corrected descriptions with unchanged runtime behavior.

# M079 Knowledge-Brief Structured Warning Provider Identity — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/079-knowledge-brief-structured-warning-provider-identity.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M079

Implementation: M079-M081 commit on `release/v0.4.5` above `481be1f` (planning baseline `0112b7c`, `eggsearch 0.4.5`).

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Warning strings, warning codes, structured warning fields, per-provider ordering, the advertised tool surface, and every provider/fixture remain unchanged. `collapse_warnings` now treats two warnings as identical only when their code, message, and sorted provider, result, and source id vectors are equal; a repeated fact accumulates `count`, and distinct providers or entities remain separate entries.

## Defect

`collapse_warnings` matched only `code` and `message`. The retained 2026-12-17 pre-fix probe `m079/before/kb_exact_day.json` contained three `provider_timeout` warnings with the same message from `brave`, `duckduckgo`, and `yahoo`; its `structured_warnings` published one `provider_timeout` entry with `provider_ids: ["brave"]` and `count: 3`, dropping the other providers from the typed view. The retained `m079/before/kb_related_disabled.json` probe reproduced the same collapse (`provider_timeout`, `provider_ids: ["brave"]`, `count: 3`).

Two pre-fix regressions fail:
- `core::warning::tests::convert_brief_warnings_preserves_distinct_provider_timeouts` panicked at `src/core/warning/tests.rs:718` (`left: 1`, `right: 3`) in `m079/pre-fix-lib.log`.
- `brief_structured_warnings_keep_provider_identity_for_matching_failures` panicked at `tests/knowledge_delta_brief.rs:1175` in `m079/pre-fix-brief.log`.

## Change

1. `src/core/warning.rs`: `collapse_warnings` compares `code` and `message` plus the sorted `provider_ids`, `result_ids`, and `source_ids` vectors; a matching entry accumulates `count` as `entry.count.unwrap_or(1).saturating_add(warning.count.unwrap_or(1))`, and its doc comment states that distinct providers or entities stay separate. The file is 1,291 lines / 58,310 bytes against the 1,600-line / 80,000-byte ceiling.
2. `src/core/warning/tests.rs`: added `convert_brief_warnings_preserves_distinct_provider_timeouts` (three provider-prefixed timeouts stay three entries with their provider ids and no `count`; two identical `brave` strings collapse to one entry with `count: 2`) and `collapse_warnings_keeps_distinct_entity_ids_and_adds_counts` (distinct `result_ids` and `source_ids` stay separate; counts 2 and 3 merge to 5).
3. `tests/knowledge_delta_brief.rs`: added `brief_structured_warnings_keep_provider_identity_for_matching_failures`, using `MockEngine::hang("brave")` and `MockEngine::hang("duckduckgo")` at a 200 ms adapter timeout and asserting provider-prefixed string warnings beside two typed `provider_timeout` entries each naming its provider with no `count`.

## Mutation evidence

Mutation WP1 removed the sorted id comparisons so the collapse key was code and message again while leaving the incoming-count addition. The focused lib test failed (`0 passed; 1 failed; 4,186 filtered out`, exit 101) and the focused integration test failed (`0 passed; 1 failed; 76 filtered out`, exit 101); logs `m079/mutation.log`. The source was restored byte-identically to SHA-256 `1bc64a2ef3fbe26c5983d309e893a573ff1a2dcffe8c7117e8ce464c614665b5` (`m079/mutation-restored-sha.txt`; the current file hash matches).

## Live post-fix probes

- `m079/after/kb_exact_day.json` and `m079/after/kb_related_disabled.json` were captured over `mcp stdio` on the fixed `target/debug/eggsearch` with the default config. Both returned 11 string warnings and 11 structured warnings. In `kb_exact_day`, the `provider_timeout` entries name `yahoo` and `brave` individually with no `count`; `kb_related_disabled` also carries separate `provider_timeout` entries for `brave` and `yahoo` with no `count`. This run observed `brave` and `yahoo` timeouts and a `duckduckgo` challenge-page block, not the pre-fix three-provider timeout set; the deterministic unit and integration tests carry the three-provider case.
- `_tools_list.json` in `m079/after/` and in `m081/before/` and `m081/after/` is byte-identical (61,361 bytes, SHA-256 `eca686137a1ffc46974e565d2d16195af740f0e2b8cecebc94f8427899a50a4f`), confirming the advertised surface did not move.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib core::warning` | 64 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 78 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test mcp_projection` | 50 passed, 0 failed (`final/focused-tests.log`) |
| `cargo test --locked --all-features --test static_guards` | 87 passed, 0 failed (`final/focused-tests.log`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`); 104 test result lines: 7,259 passed, 0 failed, 32 ignored (`final/gate-impl.log`; closing re-run in `final/gate-closing.log`) |

Test list measurements on 2026-12-17: `cargo test --locked --all-features -- --list` counted 7,287 tests and `-- --list --ignored` counted 32; `--features mock` counted 7,233 tests and 6 ignored (`final/list-all-features.log`, `final/list-all-features-ignored.log`, `final/list-mock.log`, `final/list-mock-ignored.log`). `docs/test-inventory.md` records those totals.

## Migration, security, and documentation

- Migration: only duplicate-fact collapse behavior changes; no wire field, warning code, warning string, provider, config key, preset, alias, or fixture changes.
- Security: no new input, output, network path, trust marker, or file write; message text stays sanitized and the new comparison uses sorted clones of existing id vectors.
- Documentation: `docs/test-inventory.md` records the M079 coverage and re-measured totals; `architecture/mcp.md` already states one entry per provider and needed no change.

## Known limitations

- Identity still normalizes each id vector by sorting; warnings with different messages stay separate even from the same provider (the post-fix probe shows two `yahoo` timeout entries with different messages).
- The live provider mix is timing-dependent; the deterministic unit and integration tests carry the three-provider case.
- No new fixture or warning code was added.

## Record reconciliation

M079 corrects no earlier closure record. M052 and M056 remain `closed`; this change restores M052's stated by-code-and-provider dedupe rule without changing strings, codes, or the advertised surface.

## Recommendation

Close M079. The collapsed provider identity is proven by the pre-fix probe and mutation, the unit and integration regressions pass, the focused suites and canonical gate exit 0, and the advertised surface stays byte-identical.

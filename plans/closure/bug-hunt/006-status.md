# M006 Cycle 6 Cross-Subsystem Defect Correctives — Closure Evidence

Status: closed

Source plan: `plans/implementation/bug-hunt/006-cycle-6-cross-subsystem-defect-correctives.md`

Roadmap: `plans/subsystems/repository-bug-hunt-roadmap.md`, row M006

Implementation: M006 commit `83c5ed3d35290149da90352ccef61d6467fd4f2d` (C6-F1–C6-F6 and documentation/inventory sync) on `release/v0.4.5` above `05ed020afaf5ec57f0fa1fb3edcc83569b8745a2` (planning baseline `05ed020afaf5ec57f0fa1fb3edcc83569b8745a2`, `eggsearch 0.4.5`). The closing tree is `83c5ed3d35290149da90352ccef61d6467fd4f2d`.

Decision authority: ADR-0002 (eggfetch transport ownership), ADR-0006 (deterministic retrieval/identity and ordering), ADR-0022 (nine-tool MCP surface and response contract), and ADR-0029 (knowledge-delta cutoff and local evidence index posture) are untouched. No advertised tool name, tool description, provider inventory/routing policy, fetch safety bound, or deterministic ID semantics changed; the only advertised-surface change is the C6-F5 goal-vocabulary expansion authorized in the plan.

## Defect inventory and corrections

Cycle-6 interrogation confirmed six defects (C6-F1–C6-F6). Every finding has a fix and regression test.

| Finding | Change | Regression coverage |
|---|---|---|
| C6-F1 | `src/core/repo_fetch.rs`, `src/mcp/tools/repo_fetch.rs`: encoded Codeberg/Gitea permalink and raw-permalink helpers; all four fetch URLs derive from one validated host branch. | Met by `forge_permalink_builders_encode_segments` in `src/core/repo_fetch.rs`; `repo_fetch_codeberg_permalink_encodes_special_path` in `tests/research_workflow.rs` |
| C6-F2 | `src/commands/fetch.rs`: no-browser CLI gate rejects explicit browser policy only when the browser is enabled. | Met by `browser_not_compiled_cli_request_has_stable_code`, `browser_disabled_with_browser_policy_fetches_over_http` in `src/commands/fetch.rs` |
| C6-F3 | `src/core/config.rs`, `src/core/config/path.rs`, `src/mcp/tools/knowledge_brief.rs`: runtime non-serialized config path recorded on load; knowledge-brief default index resolves under the active config directory. | Met by `config_dir_tracks_loaded_path_and_is_not_serialized`, `load_missing_file_returns_default` in `src/core/config/tests.rs`; `default_index_path_follows_the_active_config_file` in `tests/knowledge_delta_brief.rs` |
| C6-F4 | `src/startup.rs`: cron state directory prefers the platform state directory and falls back to the data directory. | Met by `cron_state_dir_prefers_state_dir_and_falls_back_to_data_dir`, `cron_state_dir_honors_xdg_state_home_on_linux` in `src/startup/tests.rs` |
| C6-F5 | `src/mcp/tools/canonical.rs`, `tests/mcp_tool_contract.rs`, `tests/mcp_schema_slimming.rs`, `tests/static_guards.rs`, `tests/support/advertised_surface.rs`, docs: advertised goal enums expanded to the complete accepted spellings (29/25/29), parsers gated on constant membership, advertised surface re-pinned. | Met by `goal_vocabularies_match_accepted_spellings_and_stay_unique`, `goal_errors_list_the_expanded_vocabularies` in `src/mcp/tools/canonical.rs`; schema/contract pins in `tests/mcp_tool_contract.rs`, `tests/mcp_schema_slimming.rs`, and `tests/static_guards.rs` |
| C6-F6 | `src/meta/repo_mapper.rs`, `src/meta/suggested_fetches.rs`, `src/core/code_evidence.rs`, `src/meta/engines/gitlab_code.rs`: forge URL builders delegate to shared encoded-segment helpers. | Met by `build_raw_url_encodes_reserved_characters` in `src/meta/repo_mapper.rs` and `src/meta/suggested_fetches.rs`; `derive_urls_encode_reserved_characters` in `src/core/code_evidence.rs`; `test_build_blob_url_encodes_reserved_characters` in `src/meta/engines/gitlab_code.rs` |

## Deviations from planned fix directions

- C6-F3: The active config path is stored as a runtime-only `AppConfig` field (`#[serde(skip)]`) set by `AppConfig::load` rather than plumbed through `ServerState`/CLI/HTTP signatures; serialization is unchanged. The `config_dir` helper lives in the `src/core/config/path.rs` submodule so `src/core/config.rs` stays within its 2,090-line ratchet ceiling.
- C6-F4: `cron_state_dir` prefers `dirs::state_dir()` and falls back to `dirs::data_local_dir()`, retaining the existing error when neither exists. On Linux the default state path therefore moves from `~/.local/share/eggsearch` to `$XDG_STATE_HOME/eggsearch` or `~/.local/state/eggsearch`; pre-existing pid/lock/log files under the old directory are not seen by the new version's croncheck, though the health probe still detects a healthy server.
- C6-F5: The advertised goal enum expansion supersedes plan M052's ten-value advertisement; the schema now advertises the complete runtime-accepted lowercase vocabulary (repo 29, research 25, security 29) and each parser gates acceptance on membership in its corresponding constant so accepted equals advertised. The `repair.accepted` array remains bounded at 20 entries per the existing response contract while the message and enum list all values.
- Pre-gate correction: Clippy `unnecessary_lazy_evaluations` flagged `parse_repo_goal`'s `or_else(|| match ...)` after the C6-F5 edit; it was changed to `or(match ...)`, verified with a focused Clippy pass, and amended into the implementation commit before the clean canonical gate.

## Tests and guards run

| Command | Outcome |
|---|---|
| Focused regression and guard suites (lib unit suites for repository fetch, repo mapper, suggested fetches, code evidence, GitLab code, canonical goals, config, startup; `mcp_schema_slimming`, `mcp_tool_contract`, `static_guards`, `mcp_tools`, `knowledge_delta_brief`, `research_workflow`, `docs_tool_names`, `docs_provider_inventory`, `comment_house_style`, `style_conformance`) | All passed |
| `cargo check --locked --no-default-features` and three `--no-default-features --bin eggsearch` tests | Passed |
| `cargo fmt --check` | Passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | Passed (`GATE_EXIT: 0`): 107 test result lines, 7,637 passed, 0 failed, 32 ignored; format and Clippy clean; no-default and documents feature-off parity passed; `planning-consistency: ok`, `repo-hygiene: ok`, `dependency-policy-check: ok`, catalog verification current, packaging contracts and PowerShell installer contract passed (`~/eggsearch-evidence/2026-12-24/m001-bughunt/gate-c6-closing.log`) |

Test-list measurements: `--all-features` 7,665 tests / 32 ignored; `--features mock` 7,611 tests / 6 ignored (`~/eggsearch-evidence/2026-12-24/m001-bughunt/list-all-features.log`, `list-all-features-ignored.log`, `list-mock.log`, `list-mock-ignored.log`). `architecture/test-inventory.md` records these totals (knowledge_delta_brief 86 tests).

## Migration, security, and documentation

- Migration: no persisted data format, derived-cache renderer version, CLI argument, request schema, response schema, or provider inventory changed. The C6-F5 goal-vocabulary expansion moves the pinned advertised-surface figures: serialized full array bytes 37,570 → 38,843, summed definition bytes 37,560 → 38,833, array SHA-256 `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716` → `409bffd9c9722a38b40e7628d7b4d95f66e865b1c8f89c8567d969704a9d7981`, full/full fingerprint `cfa91044d170ebf7` → `182297966be26975`, full/compact fingerprint `1e3afd9a8970f6e2` → `8355039e50c981f1`, compact full-preset array 22,111 → 22,770 bytes, full array max 37,587 → 38,860, compact array max 22,114 → 22,773, search schema sum max 15,114 → 16,387 (measured 16,369), and summed definition max 37,577 → 38,850. Runtime `config_path` never serializes, and the Linux cron state directory default moves to the platform state directory as noted above.
- Security: all forge locator segments (owner/repo/ref/path) are percent-encoded before interpolation in permalink, raw-permalink, suggested-fetch, code-evidence, and GitLab blob URLs while keeping `/` separators; a disabled browser no longer blocks the no-browser CLI; no new dependency, no production `reqwest`, and no live-network test requirement were introduced.
- Documentation: `architecture/config.md`, `architecture/core.md`, `architecture/mcp.md`, `architecture/overview.md`, `architecture/startup.md`, `architecture/test-inventory.md`, `docs/config.md`, `docs/tool-matrix.md`, `skills/eggsearch-mcp/SKILL.md`, and `CHANGELOG.md` were updated; the cycle-6 bullet lives under Unreleased `### Fixed`.

## Known limitations

- No live-network qualification was required for M006; all tests run keyless and offline.
- C6-F4: pre-existing pid/lock/log files under the old `~/.local/share/eggsearch` state directory are not consulted by the new `~/.local/state/eggsearch` croncheck; the health probe still detects a running server.
- C6-F5: `repair.accepted` remains bounded at 20 entries per the existing contract while the message and advertised enum list every accepted value.
- C6-F1 and C6-F6 are pinned by unit and integration fixtures exercising reserved-character segments rather than live Codeberg/Gitea/GitLab host calls.
- C6-F2 is verified under `--no-default-features` compilation and bin tests in addition to the canonical all-features gate.

## Record reconciliation

M006 is corrective to closed subsystem workstreams without reopening them. The repository bug-hunt workstream remains active for further cycles; only M006 is closed here. Plan, roadmap, registry, and this closure record flip together in the closure change set, and the registry follow-up records the closure commit SHA. `bugs.md` is deleted and absent from the tree.

## Recommendation

Close M006. All C6-F1–C6-F6 defects have fixes and regression coverage, focused and targeted suites and the canonical gate pass on the closing tree, the test inventory matches the re-measured totals, and the closing commit is ready to push to `release/v0.4.5`.

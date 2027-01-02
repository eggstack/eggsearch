# Harness Integration M013 — Harness Quickstart Setup Commands and OpenCode Native Target Readback — Status

Status: closed

Date: 2026-12-21

Milestone: M013 — Harness quickstart setup commands and OpenCode native target readback

Decision authority: ADR-0031 (accepted 2026-12-18)

Planning baseline: `aeb710f5629f98c8609f8d4b04f59d464d87efce` on `release/v0.4.5`

Candidate: uncommitted working tree above `aeb710f` (`docs: correct integration docs and discoverability`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

- `src/integrations/execute.rs`: after a successful native apply, re-resolves the adapter target with the current host environment and refreshes `RenderSpec` and `IntegrationReport::config_path`; readback, mismatch, and server-verification messages now name the file the native CLI actually created. No strategy, argv, dependency, schema, or tool-surface change.
- `tests/integrations_contract.rs`: added `opencode_native_apply_follows_cli_created_jsonc_target`; native fake OpenCode writes `opencode.jsonc` from a fresh root whose planned target was `opencode.json`; the command succeeds with `harness_readback: unavailable`, the JSONC path in `config_path`, and the visible JSONC detail. Suite count is 24 tests.
- `README.md`: replaced the long Quickstart and 27-row harness matrix with a concise doctor/search/fetch example, a registry-ordered `eggsearch integrate` setup command for every canonical adapter, print-only preview commands without `--apply`, Roo Code project-scope apply, scope/HTTP notes, and links to `docs/integrations.md`, `docs/deployment.md`, and `docs/service.md`.
- `bindings/python/PYTHON_README.md`: mirrored the same concise Quickstart section for the PyPI long description and removed the duplicated harness matrix.
- `tests/static_guards.rs`: updated `integration_user_docs_truth_and_discoverability_match` to derive all 27 adapter ids and apply modes from `src/integrations/registry.rs`, require a README setup command for each adapter with correct print-only/`--apply`/`roo-code` project semantics, reject the removed matrix, pin the mirrored Python README Quickstart, and check Kilo/Copilot/Roo/Hermes qualifiers in `docs/integrations.md`; the existing code-derived header/JSON/HTTP/installer/history assertions remain. Static guards are 92 tests.
- `docs/integrations.md`: documents OpenCode post-native target re-resolution, actual `config_path` reporting, JSONC `unavailable`, and strict/missing/wrong/malformed mismatch behavior; the matrix row and readback section reflect the same behavior.
- `architecture/integrations.md`, `architecture/test-inventory.md`, `architecture/testing.md`, `skills/eggsearch-dev/SKILL.md`: record the post-native target refresh, updated guard description, 24-test integration contract, and README Quickstart setup-command guidance.
- Planning records: added this M013 plan, its addendum row, registry control-point and milestone rows, and this closure record. M001–M012 plans and closure records, the closed base roadmap, and the Addendum's completion definition for earlier milestones are untouched.
- Changed-file list: `README.md`; `bindings/python/PYTHON_README.md`; `docs/integrations.md`; `src/integrations/execute.rs`; `tests/integrations_contract.rs`; `tests/static_guards.rs`; `architecture/integrations.md`; `architecture/test-inventory.md`; `architecture/testing.md`; `skills/eggsearch-dev/SKILL.md`; `plans/implementation/harness-integration/013-harness-quickstart-setup-commands-and-opencode-target-readback.md`; `plans/subsystems/harness-integration-corrective-addendum.md`; `plans/registry.md`; `plans/closure/harness-integration/013-status.md`.

No file under `packaging/` changed. No adapter metadata, alias, scope, strategy, readback-state vocabulary, report schema, MCP tool, or installer behavior changed.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| Defect 1: OpenCode native apply follows the target the CLI actually created | `opencode_native_apply_follows_cli_created_jsonc_target` passes in `tests/integrations_contract.rs`; isolated real OpenCode 1.19.0 audit exits 0 with `harness_readback: unavailable`, `config_path` ending `opencode.jsonc`, and detail containing `JSONC`; missing/wrong/malformed fixtures still mismatch | pass |
| Defect 2: concise README Quickstart with a command for every supported harness | `README.md` lists 27 setup commands; the fixture audit runs every README setup line in an isolated temporary HOME/XDG root and reports 27 commands, 0 failures; `bindings/python/PYTHON_README.md` mirrors the section | pass |
| Defect 3: README guard derives setup-command coverage and rejects the matrix | `integration_user_docs_truth_and_discoverability_match` passes in the 92-test static guard suite; temporary zed `--apply` and codegg missing `--apply` mutations each fail closed with the expected message and were restored | pass |
| Defect 4: OpenCode documentation states target re-resolution and JSONC behavior | `docs/integrations.md` readback section, OpenCode matrix row, and core OpenCode bullet; `architecture/integrations.md` strategy and readback tables describe the same behavior | pass |
| Scope, architecture, inventory, and planning records are current | 24 integration contract tests, 92 static guards, architecture/integrations.md guard and test counts, architecture/test-inventory.md and architecture/testing.md rows, dev skill references, and closed M013 records; M001–M012 untouched | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 24 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 92 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links --test docs_config_snippets --test docs_tool_names --test docs_provider_inventory --test docs_keyless_contract --test docs_safety_vocabulary` | pass: 33 passed (11 + 3 + 5 + 1 + 9 + 4) |
| `python3 packaging/check-planning-consistency.py` | pass: `planning-consistency: ok` |
| `./packaging/check-repo-hygiene.sh` | pass: `repo-hygiene: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,327 passed, 0 failed, 32 ignored; `GATE_EXIT: 0`; log `~/eggsearch-evidence/2026-12-20/harness-integration/m013/gate-m013-final.log` |
| Fixture README command audit | pass: 27 commands, 0 failures; log `~/eggsearch-evidence/2026-12-20/harness-integration/m013/readme-command-audit.log` |
| Isolated real-harness audit | pass: codex-cli 0.179.0, OpenCode 1.19.0, Gemini CLI 0.40.1, OpenClaw 2026.4.12, and Grok 2.0.15 all exit 0; OpenCode reports `unavailable` JSONC at its actual `opencode.jsonc` path; log `~/eggsearch-evidence/2026-12-20/harness-integration/m013/real-harness-audit.log` and versions `~/eggsearch-evidence/2026-12-20/harness-integration/m013/harness-versions.txt` |

The first gate attempt stopped in Clippy on the new guard's `iter().any()` equality check; it was replaced with `Vec::contains`, `cargo fmt` was run, and the gate passed. The final gate log records the closing tree.

## Guard fail-closed demonstrations

- Temporarily changed `eggsearch integrate zed` to `eggsearch integrate zed --apply`: the guard failed with `README.md print-only adapter zed must show the preview command`. Restored and passed.
- Temporarily removed `--apply` from `eggsearch integrate codegg --apply`: the guard failed with `README.md adapter codegg must show a command with --apply`. Restored and passed.

## Audit notes and limitations

- The fixture command audit copies the built binary to a temporary install path, uses a deterministic fake `codex`, `claude`, `code`, and `hermes`, and runs every README setup line with `--json` in isolated temporary `HOME`, `XDG_CONFIG_HOME`, and project directories. No host harness configuration is read or written.
- The real-harness audit runs only the installed `codex`, `opencode`, `gemini`, `openclaw`, and `grok` in the same isolated roots; other adapters remain fixture-only and are not claimed as live-verified. The `opencode` JSONC result is a configuration-view readback and does not claim a running session loaded the server.
- No commit, push, tag, release, or installer execution was created by this milestone.

## Recommendation

Close M013. The OpenCode native target-drift readback defect is fixed with fixture and real-harness evidence, README Quickstart now exposes a tested setup command for every supported harness without the matrix, the guard fails closed on README command regressions, and the canonical gate passed with `GATE_EXIT: 0`.

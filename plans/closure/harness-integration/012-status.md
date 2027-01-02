# Harness Integration M012 — User-Facing Integration Documentation Truth and Discoverability — Status

Status: closed

Date: 2026-12-20

Milestone: M012 — User-facing integration documentation truth and discoverability

Decision authority: ADR-0031 (accepted 2026-12-18)

Planning baseline: `d036d0bb5de050f288a973548c187ff8cbc772c8` on `release/v0.4.5`

Candidate: uncommitted working tree above `d036d0b` (`docs: keep user reference distinct from maintainer material`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

The candidate is the M012 documentation, guard, and test-only gate repair working tree above `d036d0b`. M001–M011 plans and closure records, the closed base harness-integration roadmap, and all production and packaging source remain untouched.

- `docs/integrations.md`: replaced implementation-history and research provenance with the current report-field contract, Cursor stdio shape, and capability-detected Hermes behavior; added abbreviated `integrate list` text and JSON samples; added `### Availability` and `### HTTP transport`; retained `## One-command installer integration` as the canonical installer-semantics section; qualified MiniMax Code, Roo Code, and Cline VS Code binary availability.
- `README.md`: corrected the Kilo Code, GitHub Copilot CLI, Hermes Agent, Roo Code, and MiniMax Code matrix qualifiers; added the availability note below the matrix; replaced repeated installer ordering/failure/recovery details with the absolute-path fact and a link to the canonical section.
- `docs/installation.md`, `docs/deployment.md`, `docs/service.md`: linked the canonical installer section, added the explicit HTTP server prerequisite and registration commands, and added the service cross-link to `integrations.md#http-transport`; removed duplicated installer failure/ordering/recovery prose.
- `tests/static_guards.rs`: added `integration_user_docs_truth_and_discoverability_match` with code-derived header, `IntegrationSummary` field, registry-binary, README-row, availability-note, HTTP-command/link, banned-phrase, roadmap-provenance, and canonical installer-ownership assertions; static guards now total 92.
- `tests/mcp_schema_slimming.rs`: repaired the baseline test-only Clippy `const_is_empty` regression at the exemption branch by replacing `if EXEMPT.is_empty()` with an equivalent exhaustive slice `match`; the assertion behavior is unchanged and no lint is suppressed.
- `architecture/integrations.md`, `architecture/test-inventory.md`, `architecture/testing.md`: recorded the fifth integration guard and measured 92-test static-guard count and description.
- `plans/implementation/harness-integration/012-user-facing-integration-documentation-truth-and-discoverability.md`, `plans/subsystems/harness-integration-corrective-addendum.md`, `plans/registry.md`, and this record: registered and closed M012, including the discovered test-only gate regression, without amending M001–M011 records.
- Changed-file list: `README.md`; `docs/integrations.md`; `docs/installation.md`; `docs/deployment.md`; `docs/service.md`; `tests/static_guards.rs`; `tests/mcp_schema_slimming.rs`; `architecture/integrations.md`; `architecture/test-inventory.md`; `architecture/testing.md`; `plans/implementation/harness-integration/012-user-facing-integration-documentation-truth-and-discoverability.md`; `plans/subsystems/harness-integration-corrective-addendum.md`; `plans/registry.md`; `plans/closure/harness-integration/012-status.md`.

No file under `src/` or `packaging/` changed. The base roadmap and M001–M011 plans and closure records were not edited.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| Defect 1: remove maintainer and research phrasing from user reference while preserving roadmap provenance | `docs/integrations.md` now states current report fields, Cursor stdio `type: "stdio"`, and Hermes capability detection without PR/issue/research-date provenance; the guard rejects `Additive fields`, `seven original ids stay unchanged`, `entries now include`, `PR #31979`, `issue #31970`, and `researched on 2026-12-18`, and asserts the roadmap retains Hermes provenance | pass |
| Defect 2: README scope/readback qualifiers are explicit | Kilo and Copilot rows qualify user apply/readback and project print-only behavior; Hermes names `hermes mcp list --json` with unavailable fallback; Roo Code qualifies project strict JSON and user print-only; the guard pins all five rows and the MiniMax row syntax | pass |
| Defect 3: end-to-end HTTP recipe and cross-links | `docs/integrations.md#http-transport` shows `eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp` and `eggsearch integrate <harness> --transport http --apply`, notes loopback-only defaults and that `mcp serve` does not register clients, and links `service.md`; installation and service link the fragment; the guard asserts the commands and links | pass |
| Defect 4: sample `integrate list` output | `docs/integrations.md` shows a tab-separated header and codegg row plus a JSON array object; the guard derives the header from `src/commands/integrate.rs` and all nine fields from `IntegrationSummary` in `src/integrations/plan.rs` and rejects drift | pass |
| Defect 5: availability semantics | `docs/integrations.md` and the README note explain binary detection on `PATH`, MiniMax Code's `mcode`, and the empty declarations for Roo Code and Cline VS Code; the guard derives the three `binaries` declarations from `src/integrations/registry.rs` and asserts matching prose and `available: false` for the empty cases | pass |
| Defect 6: one installer-semantics owner | `docs/integrations.md` keeps the canonical absolute-path, service-ordering, failure-preserving-binary, and rerunnable-command section; README, installation, and deployment link `integrations.md#one-command-installer-integration`; the guard asserts the canonical failure sentence is not repeated elsewhere | pass |
| Defect 7: test-only Clippy gate regression repaired | `tests/mcp_schema_slimming.rs` replaces the const-empty `if` with an equivalent slice `match`; no lint suppression; `cargo clippy --locked --all-targets --all-features -- -D warnings` and `make check` pass | pass |
| Scope, architecture, and measured inventory records stay current | No `src/` or `packaging/` changes; M001–M011 records untouched; `architecture/integrations.md` records five guards; `architecture/test-inventory.md` and `architecture/testing.md` record 92 static guards | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 92 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links --test docs_config_snippets --test docs_tool_names --test docs_provider_inventory --test docs_keyless_contract --test docs_safety_vocabulary` | pass: 33 passed (11 + 3 + 5 + 1 + 9 + 4) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards -- --list` | pass: 92 tests |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo clippy --locked --all-targets --all-features -- -D warnings` | pass |
| `python3 packaging/check-planning-consistency.py` | pass: `planning-consistency: ok` |
| `./packaging/check-repo-hygiene.sh` | pass: `repo-hygiene: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 ./packaging/check-contract.sh` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,326 passed, 0 failed, 32 ignored; log ends `GATE_EXIT: 0` at `~/eggsearch-evidence/2026-12-20/harness-integration/gate-m012-final.log` |

The first canonical-gate attempt stopped in Clippy on the baseline test-only `const_is_empty` regression at `tests/mcp_schema_slimming.rs:650` with `GATE_EXIT: 2`; that attempt is retained at `~/eggsearch-evidence/2026-12-20/harness-integration/gate-m012-clippy-failure.log`. After the test-only slice-match repair, the canonical gate passed with the results above.

## Guard fail-closed demonstrations

- Temporarily changed the README availability note from `available: false` to `available: true`: the new guard failed with the message `README.md availability note must contain "available: false"`. The note was restored and the guard passed.
- Temporarily reinserted `Additive fields` into `docs/integrations.md`: the new guard failed with `docs/integrations.md still contains removed history phrase "Additive fields"`. The phrase was removed and the guard passed.
- An independent verifier audited the plan, diff, guard, and docs, ran the new guard (1 passed, 91 filtered, 92 total), `docs_links` (11 passed), and `cargo fmt --check`; it reported no findings.

## Limitations

- Verification is repository-text and fixture-only. No live harness probe, runtime-loading claim, installer execution, or network access was added by this documentation pass.
- The candidate is an uncommitted working tree above `d036d0b`; no implementation commit, push, tag, or release was created.
- No production source, adapter metadata, CLI output, report field, readback, installer, or packaging behavior changed.

## Recommendation

Close M012. All seven recorded defects are corrected with code-derived, fail-closed regression coverage, the architecture and planning records match the measured 92 static guards, and the canonical gate passed with `GATE_EXIT: 0`.

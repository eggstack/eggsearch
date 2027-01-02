# M019 Stable Native Facade Documentation Contract — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/019-stable-facade-documentation-contract.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M019, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M019

Implementation: `4b0e669` (M019 and M021). The commit carries both milestones on base `864b89baebd39ec3387dcdce20b650d9d6cb88d7` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR applies; the crate's own `#![warn(missing_docs)]` policy in `src/lib.rs` is the contract.

## What changed

`src/sdk.rs`, the narrow native operation facade, loses its `#![allow(missing_docs)]` module exemption and documents its public surface. It grows from 608 to 652 lines.

- A module doc (`//!`) names the facade, the advertised tools, and the owning `architecture/python-library.md` section.
- Twenty-five public items carry rustdoc: `ToolName` and its twelve variants, `ToolName::ALL`, `ToolName::as_str`, `SdkError` and its four fields, and `EggsearchClient` with its five methods `new`, `tool_names`, `tool_contracts`, `execute`, and `close`.

No signature, default, error code, or wire shape changes. The alias set, the advertised tool names, and the tool-contract payload are unchanged.

`tests/style_conformance.rs` holds the guard the plan names: `the_stable_facade_carries_no_documentation_exemption` fails when `src/sdk.rs` re-exempts itself, and `documentation_policy_exemptions_stay_within_their_ratchet` ratchets the tree-wide count. The measured exemption count falls from 113 across 32 files at the baseline to 112 across 31 files on the closing tree, and the guard's ceiling `MAX_MISSING_DOCS_EXEMPTIONS = 112` equals the measured closing value.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| The facade carries no `missing_docs` exemption | `src/sdk.rs` holds no `allow(missing_docs)`; `the_stable_facade_carries_no_documentation_exemption` passes |
| Every public item of the facade carries rustdoc | 25 documented sites; `cargo doc --locked --all-features --no-deps` reports no missing-docs warning for `src/sdk.rs` |
| A guard fails closed when any file under `src/` re-exempts itself | `the_stable_facade_carries_no_documentation_exemption` in `tests/style_conformance.rs` plus the tree-wide exemption count |
| The tree-wide exemption count is ratcheted | `documentation_policy_exemptions_stay_within_their_ratchet` in `tests/style_conformance.rs`; 113 → 112 exemptions, 32 → 31 files |
| No signature, default, error code, or wire shape changes | The tool-name and alias assertions and the tool-contract tests pass unchanged |
| The canonical gate passes | `make check` reports `GATE_EXIT: 0` |

Met by `fn the_stable_facade_carries_no_documentation_exemption` in `tests/style_conformance.rs` for the facade exemption ban.

Met by `fn documentation_policy_exemptions_stay_within_their_ratchet` in `tests/style_conformance.rs` for the tree-wide exemption ratchet.

## Tests and verification

| Check | Result |
|---|---|
| `cargo test --locked --all-features --test style_conformance` | 5 passed, 0 failed |
| `cargo clippy --locked --lib --all-features -- -W missing_docs` | 0 warnings |
| `cargo doc --locked --all-features --no-deps` | ok, no missing-docs warning |
| `cargo fmt --check` | ok |
| `make check` | GATE_EXIT: 0 (log `gate-m017-m022.log`) |

## Retained evidence

`~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/gate-m017-m022.log` carries the canonical gate. The comment-stripped comparison against the baseline names `src/sdk.rs` as a code-differing file because the module exemption is a code token.

## Known limitations

- The other 31 files under `src/` still exempt themselves from `missing_docs`, 112 times in total; they are ratcheted rather than documented, as the plan states.
- The wider module tree stays undocumented by design, per `src/lib.rs`.

## Deferred work

- Documenting the remaining 31 exempting files, recorded in the plan's Deferred work section.

## Deviations

The guard and the ratchet live in `tests/style_conformance.rs`, the suite the M021 plan names, rather than in a file added for M019 alone; the two milestones share the suite because it carries both the facade guard and the style ratchet. This record and the M021 record both cite it.

# M019 — Stable native facade documentation contract

Status: closed
Date: 2026-12-22
Owner: `src/sdk.rs`, the narrow native operation facade
Subsystem: Repository security, supply-chain, and maintenance hardening
Planning baseline: `864b89baebd39ec3387dcdce20b650d9d6cb88d7` on `release/v0.4.5` (`eggsearch 0.4.5`)
Registered by: the M018 Rust style-guide conformance review (`plans/implementation/repository-hardening/018-rust-style-guide-conformance-review.md`), which measured the finding.

## Source roadmap and milestone

`plans/subsystems/repository-hardening-roadmap.md` (active). This is M019, in the roadmap's polish and maintenance band, registered by M018.

## Objective

Make the one module that constitutes the stable native contract obey the crate's own documentation policy.

`src/lib.rs` declares `#![warn(missing_docs)]`, so every public item in the crate carries rustdoc. `src/sdk.rs` declared `#![allow(missing_docs)]` on its first line, which exempted the whole module. The module is the narrow native operation facade that `src/lib.rs` names as the supported entry point for native Rust consumers, so the documented public surface for those consumers was the one surface that was undocumented.

The fix is to remove the exemption and document the facade.

## Current implementation evidence

`src/sdk.rs` is 608 lines and declares twenty-five public documentation sites:

- `ToolName`, an enum with twelve variants — the nine advertised tools and the three callable compatibility aliases `batch_fetch`, `repo_fetch`, and `web_fetch`;
- `ToolName::ALL`, a nine-element constant holding the advertised tools;
- `ToolName::as_str`;
- `SdkError`, with the public fields `code`, `message`, `repair`, and `data`;
- `EggsearchClient`, with `new`, `tool_names`, `tool_contracts`, `execute`, and `close`.

The file carries a single rustdoc line, on the module itself.

## Explicit non-goals

- No behavioural change. No signature, no default, no error code, and no wire shape changes.
- No change to the MCP tool surface, the alias set, or the tool-contract payload.
- No documentation of the wider module tree. `src/lib.rs` states that the remaining top-level modules are internal implementation details with no semver guarantee, and this milestone does not change that.
- No change to user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`).

## Invariants that cannot regress

- The canonical gate passes: `make check` reports `GATE_EXIT: 0`.
- `#![warn(missing_docs)]` remains in force for the crate, and the crate's public surface outside `src/sdk.rs` is unchanged.
- The nine advertised tool names and the three compatibility alias names are unchanged.
- `src/sdk.rs` carries no `missing_docs` exemption.

## Expected production-code changes

- `tests/style_conformance.rs`: a guard asserts that no `src/` module re-exempts itself from `missing_docs`.
- `tests/style_conformance.rs`: a guard asserts that no `src/` module re-exempts itself from `missing_docs`.

## Ordered work packages

1. Remove the module-level exemption.
2. Document `ToolName` and its twelve variants, `ToolName::ALL`, `ToolName::as_str`, `SdkError` and its four fields, `EggsearchClient` and its five methods.
3. Add the guard.
4. Run the canonical gate on the closing tree.

## Verification commands

```bash
cargo test --locked --all-features --test style_conformance
cargo doc --locked --all-features --no-deps
make check
```

## Static guards and documentation updates

- A new guard in `tests/style_conformance.rs` fails closed when any file under `src/` re-exempts itself from `missing_docs`.
- `architecture/test-inventory.md` and `architecture/testing.md` record the new suite.

## Acceptance and stop conditions

- `src/sdk.rs` carries no `missing_docs` exemption.
- Every public item of the facade carries rustdoc.
- `make check` passes on the closing tree.
- No behavioural change.

## Required closure evidence

The canonical gate log on the closing tree, and the `cargo doc` run showing the facade documented without warnings.

## Deferred work

- The remainder of the crate's module tree stays undocumented by design, per `src/lib.rs`.

# Harness Integration M008 — Native Readback Shape and Malformed-Output Truth — Status

Status: closed
Date: 2026-12-19
Milestone: M008 — Native readback shape and malformed-output truth
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above `933b876` (`plans: register harness integration corrective plans`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

The candidate is the integrated M001–M010 working tree above `933b876`; M001–M006 remain uncommitted as before. This record covers M008.

- `src/integrations/readback.rs`: OpenCode readback detects the post-apply v1/v2 shape by reading the current file and compares the expected root for that shape; JSONC remains `unavailable`; Codex parses `--json` strictly and confirms only a structurally identified eggsearch entry; Claude confirms only trimmed stdout equal to the documented `eggsearch configured` shape; malformed/unrelated success output is `mismatch`; command failure is `unavailable`.
- `tests/integrations_contract.rs`: fake native OpenCode cases for fresh and strict-JSON targets writing v1, idempotent re-apply, wrong/missing/malformed mismatch, and JSONC unavailable; Codex malformed JSON, valid JSON without an eggsearch entry, and failed readback; Claude unrelated/bare success output mismatch and failed readback.
- `docs/integrations.md`, `architecture/integrations.md`, `README.md`: document OpenCode shape-aware readback (and JSONC unavailable), Codex structured JSON parsing, Claude documented-shape confirmation, and non-confirmation of malformed output.
- `docs/test-inventory.md`, `skills/eggsearch-dev/SKILL.md`, `architecture/testing.md`: update descriptions and measured counts for the extended contract suite.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| OpenCode native apply on fresh or strict-JSON targets confirms when the CLI wrote v1 and the entry matches; wrong/missing/malformed entries mismatch; JSONC remains unavailable and byte-identical | `opencode_handles_v1_v2_jsonc_and_native_priority` covers fresh v1, strict-JSON v1, idempotent re-apply, wrong/missing/malformed mismatch, and JSONC unavailable; `src/integrations/readback.rs` derives the v1/v2 expected root from the actual file | pass |
| Codex `--json` readback parses JSON and confirms only a structurally identified eggsearch entry; malformed JSON or valid JSON without the entry never confirms; command failure is unavailable | `codex_claude_and_vscode_native_flows_and_unavailable_readback` covers valid `{"name":"eggsearch"}`, malformed JSON, valid `{"name":"other"}`, and failing readback; `src/integrations/readback.rs` uses strict JSON parsing and `find_named_entry` | pass |
| Claude readback confirms only the documented output shape; unrelated or bare success output is mismatch; command failure is unavailable | Same contract test covers `eggsearch configured`, `eggsearch configured extra`, `eggsearch`, and failing readback; `src/integrations/readback.rs` compares trimmed stdout exactly | pass |
| Existing presence semantics hold; no field equality is invented for native text readback; JSONC is not parsed | Readback dispatch and tests assert presence/structure only; JSONC branch returns `unavailable`; no parser dependency was added | pass |
| Docs and inventory match actual parse/state rules; focused suites, guards, planning consistency, and canonical gate pass | Verification table below; `architecture/integrations.md` readback table and `docs/integrations.md` matrix updated | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 23 passed (includes the OpenCode, Codex, and Claude cases above) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 31 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 91 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links` | pass: 11 passed |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,323 passed, 0 failed, 32 ignored; log ends `GATE_EXIT: 0` |

## Limitations

- Verification is fixture-only and keyless using deterministic fake CLIs and temporary roots; no live harness probe was run or retained.
- The candidate is an uncommitted working tree above `933b876`; no implementation commit SHA exists for this candidate.

## Recommendation

Close this milestone. The previously failing OpenCode fresh/strict-JSON native readback case and the malformed Codex/Claude-output cases are covered by deterministic fixtures, and the documented parse/state rules match the delivered branches. Verification is fixture-only: no live OpenCode, Codex, or Claude harness readback was run, and no runtime-loading claim is made.

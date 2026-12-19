# M008 — Native Apply and Readback Truth for OpenCode Shapes and Codex/Claude Output

Status: closed

Date: 2026-12-19

Owner: integrations subsystem maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5` (M001–M006 uncommitted working tree; no code changed in this review)

Registered by: 2026-12-19 post-closure review of M001–M006.

Predecessor (closed, not reopened): M001 (`plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md`; closure `plans/closure/harness-integration/001-status.md`), with M004 for native readback conventions (`004-wave-1b-config-and-interactive-harnesses.md`; closure `004-status.md`). M001's existing-seven migration and M004's OpenClaw/Hermes work are not reopened; their readback claims are corrected here.

Why ready: the defects are reproduced by the current branch structure and missing negative fixtures. ADR-0031 decision 7 defines readback as presence in the harness configuration view, not entry-field equality, so the correction is structural parsing and honest failure states, not a new policy.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M008.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: mutations are explicit, atomic where strict JSON is edited, and never silently fall through; reports stay truthful.
- `plans/001-terminology-and-domain-model.md` §6: server verification and harness readback keep separate meanings; `confirmed` means the configuration view reports the entry and never claims runtime loading.
- `plans/003-planning-process.md` §7: list each defect, explain the missed verification, and add regression tests.

## Applicable ADRs

- ADR-0031 decision 7: stage two is a documented bounded read command or strict JSON comparison; `confirmed`/`unavailable`/`not_run`/`mismatch` are distinct; readback confirms the harness configuration view reports the eggsearch entry, not that a session loaded it. This plan does not require command/args/url equality for native text readback because no documented fixture pins those fields for Codex/Claude; it requires valid documented output identifying the entry and rejects malformed output.
- ADR-0031 decision 4: native CLI is selected first for OpenCode when available; a selected failure never falls through. A successful native apply must read back the shape that CLI actually writes.
- ADR-0031 decisions 4/5: JSONC is never edited by eggsearch; existing JSONC native apply remains native-only and its readback stays `unavailable` with its detail.

## Primary class

Invariant. A successful apply must not be reported as failure because readback compared the wrong shape, and malformed readback output must never report `confirmed`.

## Defects in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | High | OpenCode native apply on a fresh or strict-JSON target yields a false `mismatch` after a successful mutation | `src/integrations/plan.rs:315-323`, `:426-441`, `:443-461`; `src/integrations/readback.rs:72-125` | `select_strategy` selects `native-cli` when `opencode` is on PATH. `opencode_style` returns `OpenCodeV2` when the target is absent or not strict JSON, and expected entry is built as v2. The local CLI adds v1 `mcp.eggsearch`; `strict_readback` compares the saved v2 root using `spec.json_style` and returns `mismatch`, exiting nonzero after the mutation. The only native-apply test (`tests/integrations_contract.rs:1796`) runs against `opencode.jsonc`, where readback returns `unavailable`, so the post-native file shape is never compared. |
| 2 | Medium | Codex and Claude native readback confirms from an arbitrary substring and ignores Codex `--json` structure | `src/integrations/readback.rs:127-157`; `docs/integrations.md:105` | `native_get_outcome` runs the command, then confirms when lowercased stdout contains `eggsearch` anywhere. Codex invokes `mcp get eggsearch --json` but never parses JSON, so malformed JSON or an unrelated success message containing `eggsearch` confirms. `docs/integrations.md:105` says native readback malformed output never claims `confirmed`. Existing fixtures only cover a positive `eggsearch configured`/`{"name":"eggsearch"}` and a failing command; no malformed-success negative exists. |
| 3 | Low | OpenCode readback documentation says strict JSON without the JSONC unavailable outcome | `docs/integrations.md:134`, `:173-178` | The matrix's readback cell says `strict JSON`. `tests/integrations_contract.rs` asserts native apply on a JSONC target reports `harness_readback: unavailable` with a JSONC detail. |

## Why the original verification did not catch these

- The OpenCode test exercised v1/v2 detection and strict JSON fallback, then native apply only against a JSONC file that takes the `unavailable` readback branch. No fake native `opencode` wrote a v1 file at a fresh or strict-JSON target, so the saved v2 comparison was never executed after native apply. The unit for shape detection tested the detector in isolation; it did not test the readback input.
- The Codex/Claude test's fake CLIs printed exactly the positive substring or failed with a nonzero status. The substring rule matched the architecture sentence ("success with `eggsearch` in output confirms"), and no test checked malformed output or a valid JSON entry; the docs sentence forbidding `confirmed` on malformed output had no guard. There is no JSON parse branch to fail because the code never parsed `--json`.
- The OpenCode matrix row described the strict-JSON fallback case and omitted the JSONC native readback branch even though a test asserts it.

## Objective

1. Make OpenCode readback shape-aware: after a native or strict-JSON apply, detect the current file's shape (v1 `mcp.<name>` versus v2 `mcp.servers.<name>`) and compare against the expected root for that shape; keep JSONC readback `unavailable` with the JSONC detail and keep missing/unreadable/malformed outcomes explicit. A native CLI that writes v1 where v2 was planned must report `confirmed` if the entry matches the v1 expected entry, and must still report `mismatch` when the entry is absent or wrong.
2. Make Codex readback parse its `--json` output as JSON and confirm only a structurally identified eggsearch entry; malformed JSON is `mismatch` and never `confirmed`. Make Claude readback confirm only from its documented output shape/fixture that identifies the eggsearch entry; any success output that does not match that shape is `mismatch` or `unavailable`, never `confirmed` from a bare substring.
3. Keep ADR-0031 presence semantics: do not require command/args/url equality for native text readback unless a documented fixture and primary-source output pin those fields. If the Claude output shape cannot be pinned from the existing fixture and documentation, mark Claude readback `unavailable` rather than inventing fields.
4. Update the OpenCode readback matrix and the Codex/Claude architecture table to state exactly what is parsed and when `unavailable`/`mismatch` apply.

## Non-goals

- Do not change strategy precedence, native argv, OpenClaw/Hermes readback branches, server verification, or the readback report schema.
- Do not add a JSONC parser, new parser dependency, Node, or network access; OpenCode JSONC detection remains extension-based and readback remains `unavailable` for JSONC.
- Do not claim a running harness loaded or exercised eggsearch; no live harness probe is required for fixture acceptance.
- Do not reopen M001/M004 or rewrite their closure records.

## Expected production changes

- `src/integrations/readback.rs`: pass the OpenCode path/shape through a shape-aware readback path that derives the current v1/v2 style from the file after apply; implement Codex JSON parsing and Claude documented-shape matching; keep sanitized excerpts bounded as today and preserve the state vocabulary.
- `src/integrations/plan.rs`: if needed, carry the OpenCode path/target metadata into readback without changing the public report or preview; keep `json_style` for planned strict JSON fallback and preview.
- `architecture/integrations.md` table: distinguish Codex structured JSON confirmation, Claude shape-pinned confirmation, and malformed-output non-confirmation.
- `docs/integrations.md` matrix: state OpenCode readback as strict JSON, or `unavailable` for JSONC.
- `tests/integrations_contract.rs`: add fake native OpenCode cases for a fresh target and a strict-JSON target where the fake CLI writes the v1 shape; assert apply succeeds, backup semantics remain (if applicable), readback is `confirmed`, and re-apply is idempotent. Add wrong/missing-entry and malformed-file mismatch cases, and keep the existing JSONC `unavailable` case. Add Codex malformed JSON containing `eggsearch` (`mismatch`, never `confirmed`), valid JSON entry (`confirmed`), valid JSON without the entry (`mismatch`), and command failure (`unavailable`). Add Claude positive documented shape, malformed/unrelated success output containing `eggsearch` (never `confirmed`), and command failure (`unavailable`).
- Update `docs/test-inventory.md` and `skills/eggsearch-dev/SKILL.md`/`architecture/testing.md` row descriptions after measuring final counts.

## Regression coverage and verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links
python3 packaging/check-planning-consistency.py
```

Closure requires the canonical `make check`. Tests remain keyless and fixture-only.

## Acceptance and stop conditions

- OpenCode native apply on a fresh/strict-JSON target where the fake CLI writes v1 reports success and `harness_readback: confirmed`; wrong or missing entries report `mismatch` with nonzero exit; JSONC native apply still reports `unavailable` with its JSONC detail; no new JSONC parser or direct JSONC edit.
- Codex/Claude malformed output never reports `confirmed`; valid documented output identifies the entry; command failure/timeout remains `unavailable`; no field-equality requirement is added without documented fields/fixtures.
- The OpenCode matrix and architecture table describe actual parse and state rules; focused suites, lib tests, static guards, docs links, and canonical gate pass with recorded counts.
- Stop if a new output format or parser dependency is required to pin Codex/Claude; fall back to `unavailable` or a separately planned parser, never to a substring `confirmed`.

## Required closure evidence

- Exact candidate and changed-file list; focused suite outcomes with counts; static guards/docs links/planning consistency; canonical gate log.
- Tests showing both the previously failing cases and the negative malformed/wrong-entry cases; updated documentation; honest statement that verification is fixture-only and no live harness readback was run.

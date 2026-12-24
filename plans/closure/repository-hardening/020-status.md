# M020 Decompose the Two Ratcheted Modules — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/020-ratcheted-module-decomposition.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M020, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M020

Implementation: `19406ae` (M020). The commit carries this milestone on base `864b89baebd39ec3387dcdce20b650d9d6cb88d7` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR applies; the split is code motion recorded in `architecture/maintenance.md`.

## What changed

| File | At the baseline | On the closing tree |
|---|---|---|
| `src/core/identity.rs` | 1,674 lines | 1,338 lines |
| `src/core/identity/canonicalize.rs` | — | 281 lines |
| `src/core/security.rs` | 1,729 lines | 1,518 lines |
| `src/core/security/identifiers.rs` | — | 204 lines |

The URL-canonicalization block of `src/core/identity.rs` moved into `src/core/identity/canonicalize.rs`, and the identifier and query-classification helpers of `src/core/security.rs` moved into `src/core/security/identifiers.rs`. Both parents re-export the moved items, so every public path is unchanged. Every moved function keeps its body, signature and visibility; `pub(super)` preserves the effective visibility exactly.

The size ratchet tables were refreshed together: 53 rows before to 45 rows after in `tests/static_guards.rs` `ceilings`, in the `RATCHETED` list, and in the `architecture/maintenance.md` table, in step with each other.

### The two-kind rule this milestone applied

A row whose ceiling merely lifts the ordinary 1,600-line / 80 KB ceiling is ordinary-ceiling debt, and it leaves the table when its module is back under the ordinary ceiling. A row whose ceiling is deliberately tighter than the ordinary ceiling freezes a decomposition the ordinary ceiling would not protect, and it stays. Eight rows left the table, among them `src/core/identity.rs` and `src/core/security.rs`; the deliberate rows such as `src/meta/dispatch/mod.rs` at 100 lines and `src/meta/dependency_parse/cargo.rs` at 400 lines stay. The rule was stated in the plan before the milestone ran.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| URL canonicalization lives in its own module | `src/core/identity/canonicalize.rs`, 281 lines, re-exported from `src/core/identity.rs` |
| The identifier helpers live in a `security/` submodule | `src/core/security/identifiers.rs`, 204 lines, re-exported from `src/core/security.rs` |
| Both modules are under the ordinary 1,600-line ceiling and off the ratchet | 1,338 and 1,518 lines; both rows are gone from the 45-row table |
| The two ratchet mirrors stay 1:1 | 45 rows in `tests/static_guards.rs` `ceilings`, 45 rows in `RATCHETED`, 45 rows in `architecture/maintenance.md` |
| Every public path, signature and identifier is unchanged | `cargo test --locked --all-features --test static_guards` and the corpus regression pass |
| The canonical gate passes | `make check` reports `GATE_EXIT: 0` |

Met by `fn orchestration_module_size_ratchet` in `tests/static_guards.rs` for the ratchet ceilings.

Met by `fn ordinary_module_size_ceiling_enforced` in `tests/static_guards.rs` for the ordinary 1,600-line ceiling and its exemption list.

## Tests and verification

| Check | Result |
|---|---|
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed |
| `cargo test --locked --all-features --test corpus_runner` | passes |
| `cargo test --locked --all-features --test security_workflow` | passes |
| `cargo fmt --check` | ok |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | 0 warnings |
| `make check` | GATE_EXIT: 0 (log `gate-m017-m022.log`) |

## Retained evidence

`~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/gate-m017-m022.log` carries the canonical gate.

## Known limitations

- The remaining 45 ratchet rows are untouched; each carries its own next-slice note.

## Deferred work

- The remaining ratchet rows, and the panicking-index sites in `src/fetch/span.rs` and `src/fetch/pdf_stream.rs`, recorded by M018 as a separate finding.

## Deviations

None. The change is code motion, and the split modules are `src/core/identity/canonicalize.rs` and `src/core/security/identifiers.rs`, the layout the plan named.

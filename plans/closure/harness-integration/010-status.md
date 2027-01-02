# Harness Integration M010 — Strict-JSON Backup Uniqueness — Status

Status: closed
Date: 2026-12-19
Milestone: M010 — Strict-JSON backup uniqueness
Decision authority: ADR-0031 (accepted 2026-12-18)
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above `933b876` (`plans: register harness integration corrective plans`) on `release/v0.4.5`; no implementation commit was created.

## Candidate and changes

The candidate is the integrated M001–M010 working tree above `933b876`; M001–M006 remain uncommitted as before. This record covers M010.

- `src/integrations/json_store.rs`: factors backup candidate selection with `backup_candidate(path, stamp, suffix)`; creates backups exclusively with `OpenOptions::create_new`, keeping `<path>.bak.<stamp>` first and `.1`, `.2`, and so on on collision; copies original bytes and permissions, fsyncs, removes a partial file on write failure, and returns the actual path; adds the mock-only `EGGSEARCH_TEST_BACKUP_STAMP` fixed-stamp seam and fixed-timestamp unit tests.
- `tests/integrations_contract.rs`: `strict_json_same_stamp_repeated_apply_keeps_distinct_backups` applies twice to Cursor strict JSON with `EGGSEARCH_TEST_BACKUP_STAMP=20261219T120000Z`, changing the executable between applies, and asserts `.bak.20261219T120000Z` and `.bak.20261219T120000Z.1` with original and intermediate bytes preserved.
- `tests/static_guards.rs`: `integration_writes_stay_strict_json_only` still forbids write APIs everywhere else, allows `OpenOptions::new` only in `json_store.rs`, and requires exactly one such call with `.create_new(true)`.
- `docs/integrations.md` and `architecture/integrations.md`: document timestamped collision-safe backups, exclusive creation, suffixing on collision, permissions, and the mock fixed-stamp seam.
- `docs/test-inventory.md`, `skills/eggsearch-dev/SKILL.md`, `architecture/testing.md`: update guard and contract descriptions and measured counts.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| First backup at a timestamp keeps `<path>.bak.<stamp>`; same-timestamp collisions use `.1`, `.2`, … without overwriting any existing backup; creation is exclusive | `integrations::json_store::tests::same_stamp_backups_are_unique_and_preserve_each_state`, `existing_backup_at_stamp_is_never_overwritten`; `strict_json_same_stamp_repeated_apply_keeps_distinct_backups`; writer guard requires `.create_new(true)` | pass |
| Backup bytes and permissions are preserved; original and intermediate files remain recoverable; new/unchanged/malformed files create no backup and stay preserved | `backup_and_update_preserve_permissions`, `new_unchanged_and_malformed_inputs_do_not_create_backups`; existing strict JSON atomic/backup/malformed contract tests remain green | pass |
| Report `backup_path` names the actual created backup file; no retention policy or multi-file transaction added | Contract test asserts the two reported paths equal the actual `.bak.<stamp>` and `.bak.<stamp>.1` files; writer returns the created candidate | pass |
| Docs, measured counts, focused suites, static guards, planning consistency, and canonical gate pass | Verification table below; log `~/eggsearch-evidence/2026-12-19/harness-integration/gate-final.log` | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations` | pass: 31 passed (includes the four fixed-timestamp backup tests) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract` | pass: 23 passed (includes `strict_json_same_stamp_repeated_apply_keeps_distinct_backups`) |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract` | pass: 23 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards` | pass: 91 passed |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links` | pass: 11 passed |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass: 105 test-binary result blocks, 7,323 passed, 0 failed, 32 ignored; log ends `GATE_EXIT: 0` |

## Limitations

- Verification is fixture-only and keyless using deterministic fake CLIs and temporary roots; no live harness probe was run or retained.
- The candidate is an uncommitted working tree above `933b876`; no implementation commit SHA exists for this candidate.

## Timing and concurrency disclosure

The deterministic unit and contract tests inject the fixed timestamp `20261219T120000Z` through the mock-only `EGGSEARCH_TEST_BACKUP_STAMP` seam; they use no wall-clock sleep and do not depend on crossing a second boundary. Exclusive `create_new` behavior is asserted in-process. A concurrent multi-process backup race was not live-verified, and no cross-process guarantee beyond the exclusive-create behavior is claimed.

## Recommendation

Close this milestone. Same-timestamp repeated applies keep distinct backups with original and intermediate bytes preserved, the reported paths are actual files, and the writer refuses to overwrite existing backups. Documentation and the writer guard reflect the behavior; verification is deterministic and fixture-only.

# M010 — Strict-JSON Backup Uniqueness on Repeated Apply

Status: closed

Date: 2026-12-19

Owner: integrations subsystem maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5` (M001–M006 uncommitted working tree; no code changed in this review)

Registered by: 2026-12-19 post-closure review of M001–M006.

Predecessor (closed, not reopened): M001 (`plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md`; closure `plans/closure/harness-integration/001-status.md`) for the strict-JSON atomic backup writer. M001's backup behaviour is corrected here; the closure record is not reopened.

Why ready: the collision is a single deterministic naming flaw in `backup_path`, and a fixed-timestamp helper test can prove the fix without sleeping or host timing.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M010.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: strict JSON edits preserve unrelated keys, write atomically, and back up the previous file when it exists.
- `plans/001-terminology-and-domain-model.md` §6: mutation reports name the actual backup path; no file is lost silently.
- `plans/003-planning-process.md` §7: corrective plan, regression test, and closure evidence.

## Applicable ADRs

- ADR-0031 decision 6: strict JSON edits preserve unrelated keys, write through a temporary file and rename, preserve permissions, create a timestamped backup when the file exists, and leave malformed/non-object files byte-identical. This plan makes the timestamped backup name collision-safe so two edits cannot erase the earlier recovery point.
- ADR-0031 decision 4: a selected strict-JSON failure does not fall through; backup creation failure fails closed without claiming a backup.

## Primary class

Invariant. A second successful mutation must not overwrite the rollback backup created by the first.

## Defect in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | Medium | Backup filename uses one-second resolution and can be reused within the same second | `src/integrations/json_store.rs:178-230`, `:232-235` | `backup_path` formats `%Y%m%dT%H%M%SZ`. `update_json_file` copies the existing file to that path; two mutating applies to the same config in one second produce the same name and the second `fs::copy` overwrites the first backup. The previous original and the intermediate state are distinct recovery points, but only one survives. The scheme predates M001's writer, yet M001's atomic-backed-up contract and tests do not cover same-second repetition. |

## Why the original verification did not catch it

- The strict JSON apply tests run one apply, or two applies that rely on real time and rarely cross a second boundary; no test injects a fixed timestamp or pre-creates a backup path. `chrono::Utc::now` makes the collision timing-dependent and invisible in ordinary runs.
- The atomic test checks that a backup exists and equals the original on the first apply, and idempotence re-applies the same content; it does not assert that two backups coexist or that the first stays byte-identical after the second apply.
- The backup name format was accepted as a timestamped name; no test treats an existing backup path as a collision case.

## Objective

1. Make backup naming and creation collision-safe: the first backup in a timestamped second keeps the existing `<file>.bak.<stamp>` name, and subsequent backups at the same timestamp use distinct suffixed names (for example `.1`, `.2`) without overwriting any existing backup. Create the backup file exclusively so a collision cannot silently replace it.
2. Preserve backup contents and permissions: the existing file's bytes and permissions are copied, and the pre-existing and intermediate files remain recoverable; no backup is created for a new file or a malformed/non-object file, matching current behavior.
3. Keep the change in the writer; no change to report fields, timeout/process behavior, adapter matrix, or config format support.

## Non-goals

- Do not add a retention policy, automatic backup deletion, multi-file transaction, or a new dependency; `chrono`, `tempfile`, `serde_json`, and the existing std file APIs remain sufficient.
- Do not change normal timestamp formatting or the report's backup path shape; only an existing-name collision adds a suffix.
- Do not create a backup on a new file or on malformed/non-object preservation, and do not weaken the atomic write or permission preservation.
- Do not alter native CLI backups or non-strict formats; this is the strict JSON writer only.

## Expected production changes

- `src/integrations/json_store.rs`: factor the timestamped backup candidate into a helper that accepts the timestamp (or a clock/stamp provider for tests), loop over distinct candidates, and create each backup file exclusively; copy the original bytes and permissions, and fail closed if a backup cannot be created without leaving misleading success. Return/report the actual path chosen.
- Unit tests in `src/integrations/json_store.rs`: use a fixed timestamp to assert the first backup path is unchanged and a pre-existing backup at that stamp is never overwritten; create two backups at the same stamp and assert distinct paths and byte-identical contents; cover permissions and the no-backup new-file/malformed cases. No sleep and no reliance on wall-clock seconds.
- `tests/integrations_contract.rs`: extend the strict-JSON apply backup/idempotence matrix with a same-second/repeated-apply case using the deterministic seam, asserting the first backup retains the original bytes, a second backup retains the intermediate bytes, and the report's `backup_path` names the actual backup created.
- `architecture/integrations.md` writer section: state that backups are timestamped and collision-safe; update `docs/test-inventory.md` row descriptions/counts after measurement.

## Regression coverage and verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib integrations
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --features mock --test integrations_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
```

Closure requires the canonical `make check`. Verification is deterministic and keyless.

## Acceptance and stop conditions

- Two backups created with the same fixed timestamp have distinct paths; neither overwrites the other; the first remains the original bytes and the second matches the intermediate state; permissions are preserved; the chosen path is reported.
- Existing single-apply backup, malformed/non-object byte-identical preservation with no backup, new-file no-backup, idempotence, unrelated-key preservation, and permission preservation tests remain green.
- Focused unit/contract suites, static guards, planning consistency, and canonical gate pass with recorded counts.
- Stop if unique naming requires a new dependency or changes the normal timestamp filename; use a suffix only on collision. Stop if a concurrent multi-process guarantee cannot be tested; document the exclusive-create behavior and limit the test to the deterministic single-process seam without claiming an untested cross-process guarantee.

## Required closure evidence

- Exact candidate and changed-file list; fixed-timestamp duplicate-backup test showing two distinct backups and preserved original/intermediate bytes; focused suite outcomes and counts; canonical gate log; docs updates.
- Honest statement that the test uses injected time, not a real-time sleep, and that any cross-process backup race was not live-verified.

# M012 — The Evidence Index Waits 500 ms for a Lock Under a DELETE Journal, and the Two-Process Test Cannot See Why Its Child Failed

Status: closed
Date: 2026-12-09
Owner: the local evidence index in `src/meta/knowledge_delta/index.rs`, and the concurrency contract of its test
Subsystem: Knowledge-delta research (corrective addendum)
Planning baseline: `1fc478462523793d57a926155d0b7861069eb64f` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`), clean working tree
Predecessor (closed, not reopened): M006 (opt-in index setup and seeding), M009 (catalog fact coverage and build-time sync), M010 and M011 (derived-cutoff ladder completeness, catalog validation parity). This plan corrects a concurrency and observability defect those milestones did not cover; it does not reopen them.
Registered by: the 2026-12-09 canonical-gate review of the M037–M041 tree. Evidence: the retained gate log `~/eggsearch-evidence/2026-12-09/gate/make-check-closed-attempt1-flaky-index-test.log` and the retained excerpt `~/eggsearch-evidence/2026-12-09/corrective-plans/gate-failure-excerpts.txt`.

Why `ready`: the defect has a measured reproduction, a named cause in two lines of source, and a bounded remedy set; the observability half is test-only. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/knowledge-delta-corrective-addendum.md` (active). This is M012.

## Long-term requirements

- `plans/000-long-term-specification.md` ``1, 7: the retained index is a local, opt-in store of public evidence; it must behave predictably when two processes use it at once.
- `plans/001-terminology-and-domain-model.md` ``1, 3: a documented state is a state that can be observed and named.
- `plans/003-planning-process.md` ``2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0021 (Opt-In Local Evidence Index): the index stays opt-in, local, and bounded. This plan changes no default and opens no new retention class.
- ADR-0029 (Derived Cutoff Upper Bound): the catalog and derivation are untouched.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the `live` path stays read-only and index-free.

## Primary class

Correctness, on the operability boundary of an opt-in local store. The behaviour a single caller sees is already correct; the behaviour two callers see is not, and the failure is invisible when it happens.

## Current implementation evidence at `1fc4784`

### A1 — the index gives a concurrent writer 500 ms and then fails

`EvidenceIndex::open` (`src/meta/knowledge_delta/index.rs:157`) sets `conn.busy_timeout(Duration::from_millis(500))` (`:162`) and `journal_mode = DELETE` (`:166`), with `secure_delete = true` (`:164`).

Under the DELETE journal, a writer takes an exclusive lock on the database file and readers block behind it. `retain` (`:193`) opens a transaction (`:194`) and writes inside it, so the writer holds the lock for the whole transaction. A second writer waits on SQLite's busy handler for at most 500 ms and then fails with `SQLITE_BUSY`, which `map_sqlite` turns into `IndexError::Unavailable("database is locked")`.

500 ms is a defensible choice for a single-user local store. It is not a defensible choice for the case the repository already claims to support: two processes writing the same database.

### A2 — the failure is reproduced, and its duration is the busy timeout

Under 11 GB of allocated memory pressure on this host, the full `knowledge_delta_index` binary failed 9 of 10 consecutive runs, and each failing run finished in 0.50 s — the busy timeout, exactly. The same suite passes 15 of 15 with the host unloaded, and the single filtered test passed 10 of 10 when it was the only test in the process.

The pressure is not the defect; it is what makes the contention window observable on a fast host. The same two writers collide whenever the parent's write lands inside the child's transaction, and the memory pressure widens that window enough to make the race near-certain.

### A3 — the two-process test cannot report why it failed

`tests/knowledge_delta_index.rs:196` `two_processes_serialize_writes_and_read_the_same_database` spawns the child with `Command::new(current_exe).arg("--exact").arg("two_processes_serialize_writes_and_read_the_same_database").arg("--nocapture").env(CHILD_PATH, &path).spawn()` and no `Stdio` override, so the child inherits the parent's stdout and stderr. `wait_with_output()` then collects nothing, because there are no pipes to collect: `child_output.stderr` is empty.

The retained gate log shows the consequence. The parent's assertion message is `child index writer failed:` with nothing after the colon, while the child's own panic — `Unavailable("database is locked")` at `tests/knowledge_delta_index.rs:201` — appears elsewhere in the same log only because the child wrote to the inherited terminal. A reader of the failure sees an empty cause and a separate, unlabelled panic. The diagnostic is structurally blind at exactly the moment it is needed.

### A4 — the test asserts a race, not the property it names

The test's name claims that two processes serialize their writes. The code does not serialize anything: the parent calls `index.retain(&[record("parent", "anonymous")])` immediately after spawning the child (`tests/knowledge_delta_index.rs:214`), so the two writers race, and the assertion at `:216` is satisfied only if the operating system happens to schedule them so that the child's write completes first. The final `lookup` then expects two hits (`:221`), which is a legitimate end state — but the test does not establish that the index serialises them, only that this particular interleaving worked out.

## Objective

1. A concurrent-writer policy for the evidence index that does not fail a legitimate second writer after 500 ms, with the trade-offs of the chosen journal mode recorded.
2. A two-process test that is deterministic, that captures the child's output, and that asserts the serialization property it names rather than a scheduling accident.
3. A guard that keeps the chosen journal mode, busy timeout, and privacy posture from drifting silently.

## Non-goals

- Do not change the index schema, the partition rules, the retention or eviction policy, the `max_bytes` bound, or the ownership and permission rules.
- Do not change the default: the index stays opt-in, `refresh: "live"` stays read-only and index-free, and no runtime network call is introduced.
- Do not add a daemon, a file lock protocol, a second index, or a background writer.
- Do not change any tool, response field, or advertised schema.
- Do not widen the retained evidence class: only public, cacheable evidence is stored.

## Options considered

- **A write-ahead log with a bounded busy timeout (leading candidate).** WAL lets readers proceed while a writer holds the write lock, and a second writer waits on the busy handler rather than failing instantly. The trade-off is `secure_delete`: a WAL retains old page images in the `-wal` file, so the defence-in-depth posture at `index.rs:164` weakens unless the write-ahead files are handled deliberately (kept inside the owner-only partition directory, checkpointed, and cleaned up). The trade-off must be decided and recorded, not assumed.
- **Keep the DELETE journal and raise the bounded busy timeout, with an explicit retry on `SQLITE_BUSY` (fallback).** It preserves the secure-delete posture exactly. The cost is that a reader still blocks behind a writer, and the wait is longer, which is observable on the HTTP path if the index is being written at the time.
- **Keep the current policy and make the test serialize deliberately (not a remedy on its own).** It removes the flake but hides the production contention failure rather than fixing it. It is acceptable *in addition to* one of the two above, and it is required either way (A4).
- **Use an advisory file lock around the index (rejected).** It introduces a second locking protocol beside SQLite's own, with its own failure modes (stale locks, NFS semantics), to solve a problem the database already solves.
- **Increase the timeout without bound (rejected).** An unbounded wait converts a fast failure into a hang, on a path a caller can reach.

## Invariants that cannot regress

- The index stays opt-in and local; `live` never opens or writes it.
- The schema, the partition rules, the retention and eviction behaviour, and the `max_bytes` bound are unchanged.
- The database file and its partition directory stay owner-only, and any new journal file stays inside that directory with the same ownership.
- Every wait is bounded by a named constant, and the bound is recorded.
- No tool, response field, or advertised schema byte changes.
- The `retain` path stays idempotent and deterministic in eviction order.

## Expected production changes

- `src/meta/knowledge_delta/index.rs`: the journal mode and the busy timeout, either as named constants or as the outcome of the decided policy, plus a bounded retry if that is the chosen remedy.
- `src/meta/knowledge_delta/index.rs` or a sibling module: any handling of the journal files, so their ownership and cleanup match the database's.
- `tests/knowledge_delta_index.rs`: a deterministic two-process test that captures the child's stdout and stderr, establishes the ordering it asserts, and reports the child's output in its failure message.
- `tests/static_guards.rs`: a guard that pins the decided journal mode and busy timeout, and that fails when a new index open path uses different values.
- `architecture/research.md` and `docs/config.md`: the concurrency behaviour and the decided trade-off.

## Migration and compatibility

An existing index file created under the DELETE journal is readable by SQLite under WAL; the mode changes on the next open. No schema migration is required, and no stored evidence is rewritten or lost. A caller sees no change except that a concurrent writer no longer fails after 500 ms, and that the failure — if it still occurs — now names its cause.

## Ordered work packages

1. **WP1 — Reproduce and retain.** Re-take the failure under the retained pressure harness and record the failing rate, the per-run duration, and the child's panic text. Retain the transcript outside the repository.
2. **WP2 — Decide the concurrency policy.** Choose between WAL and a longer bounded busy timeout with retry, record the `secure_delete` trade-off and its resolution, and record why the rejected option was rejected.
3. **WP3 — Implement the policy.** Apply the decided journal mode and busy timeout as named constants, handle the journal files' ownership and cleanup, and keep every wait bounded.
4. **WP4 — Make the test deterministic and observable.** Capture the child's stdout and stderr, establish the ordering the test asserts rather than racing for it, and make the failure message carry the child's output. The test must fail 0 of 10 runs and must still fail, with a readable cause, when the child really does fail.
5. **WP5 — Add the guard.** Pin the journal mode and the busy timeout, and fail if a new index open path uses different values.
6. **WP6 — Verify under pressure.** Re-run the harness. The index suite must fail 0 of 10 under the same pressure where it failed 9 of 10.
7. **WP7 — Documentation and closure.** Document the concurrency behaviour and the decided trade-off, run the focused suites and the canonical gate, and write the closure record.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Under-pressure re-verification: run the retained harness (`11 GB allocated, `CARGO_BUILD_JOBS=1`) and repeat the index suite ten times. The retained before-transcript from WP1 is the comparison.

## Static guards and docs to update

- `tests/knowledge_delta_index.rs` owns the index behaviour tests.
- `tests/static_guards.rs` owns the repository-wide guard inventory and the new journal-mode pin.
- `architecture/research.md` owns the knowledge-delta architecture.
- `docs/config.md` owns the operator-facing index configuration and behaviour.

## Acceptance criteria

1. Under the retained pressure harness, the index suite fails 0 of 10 runs, where the same harness produced 9 of 10.
2. The two-process test fails 0 of 10 consecutive runs on an unloaded host, and its failure message contains the child's captured output when the child fails.
3. The test asserts the serialization property it names: the ordering between the two writers is established, not raced for.
4. The journal mode and the busy timeout are named constants, pinned by a guard, and the `secure_delete` trade-off is recorded with its resolution.
5. Every wait is bounded, and the bound is recorded.
6. The index stays opt-in and local; the `live` path never opens it; the schema, the partition rules, the retention behaviour, and the `max_bytes` bound are unchanged.
7. No tool, response field, or advertised schema byte changes.
8. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the WAL option cannot preserve the owner-only posture of the database and its journal files, stop and record it, and take the bounded-timeout route instead.
- If a deterministic ordering cannot be established without a lock that the index does not have, stop and record the limitation; do not ship a test that still races.
- Do not claim the contention failure is fixed on the strength of an unloaded run. The measurement must be taken under the same pressure that produced the failure.
- Do not raise `max_bytes`, widen the retention class, or enable the index by default to make the contention less likely.
- If the decided policy would require a schema migration, stop and record the migration requirement as a separate milestone.

## Required closure evidence

- The WP1 before-transcript and the WP6 after-transcript: the harness parameters, the failing rate, and the per-run duration, retained under `~/eggsearch-evidence/2026-12-09/m012-knowledge-delta/`.
- The decided concurrency policy and its `secure_delete` trade-off, written down.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained in the same directory.
- `plans/closure/knowledge-delta/012-status.md`, plus the registry and addendum updates.

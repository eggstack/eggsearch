# M012 Index Write-Contention Budget and Two-Process Observability — Closure Evidence

Status: closed

Source plan: `plans/implementation/knowledge-delta/012-index-write-contention-budget-and-two-process-observability.md`

Roadmap: `plans/subsystems/knowledge-delta-corrective-addendum.md` §M012

Implementation candidate: no commit has been created for this milestone yet. The candidate is the uncommitted working tree over baseline `1fc478462523793d57a926155d0b7861069eb64f` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`) on `release/v0.4.5`, which carries M012 (knowledge-delta) together with M007, M008, M042, and M012 (repository-hardening).

Decision authority: ADR-0021 (the index stays opt-in, local, and bounded) is unchanged; no default is
enabled and no retention class is opened. ADR-0029 (the derived-cutoff ladder) and the catalog are
untouched. The `live` path stays read-only and index-free.

## Defects

1. **The index gave a concurrent writer 500 ms and then failed.** `EvidenceIndex::open` set
   `busy_timeout(Duration::from_millis(500))` under a DELETE journal. Under that journal a writer
   holds an exclusive lock for the whole transaction, so a second writer waits on SQLite's busy
   handler for at most half a second and then fails with `SQLITE_BUSY`, which `map_sqlite` turned
   into `IndexError::Unavailable("database is locked")` — a message that named neither the cause
   nor the remedy.
2. **The two-process test could not report why its child failed.** The child was spawned with
   inherited stdio and no `Stdio` override, so `wait_with_output()` collected nothing. The
   parent's assertion read `child index writer failed:` with nothing after the colon, while the
   child's own panic appeared elsewhere in the same log only because the child wrote to the shared
   terminal. The diagnostic was structurally blind at exactly the moment it was needed.
3. **The test asserted a race, not the property it named.** The test's name claims that two
   processes serialise their writes, but the parent called `retain` immediately after spawning the
   child, so the two writers raced and the assertion held only if the operating system happened to
   schedule them favourably.

## The decided concurrency policy

The plan offered two routes: WAL, or a longer bounded busy timeout with a bounded retry.

**The bounded-timeout route was taken.** The decision and its trade-off:

- **Journal mode stays DELETE.** WAL would give readers and writers better concurrency, but it
  introduces sidecar files (`-wal`, `-shm`) whose ownership, checkpointing, and cleanup lifecycle
  the index would then have to own. The index is a local store of private evidence with
  `secure_delete = true`; WAL's separate write-ahead file is a weaker privacy posture for that
  content, because the deleted rows can persist in the write-ahead log until a checkpoint. The
  DELETE journal keeps the private-body guarantee and keeps the store to one file plus a
  short-lived rollback journal.
- **The busy timeout rises from 500 ms to 5 s.** `SQLITE_BUSY_TIMEOUT` is a named constant. The
  bound is bounded, and it is now long enough to cover the contention window the repository already
  claims to support: two processes writing the same database.
- **One bounded retry.** `SQLITE_BUSY_RETRY_COUNT` is 1 and `SQLITE_BUSY_RETRY_DELAY` is 100 ms.
  `retry_sqlite_busy` wraps the open and the retain, so a writer that still loses the race waits
  100 ms and tries exactly once more. Every wait is bounded by a named constant and the bound is
  recorded.
- **The failure is named.** `IndexError::Busy(String)` is a new variant, and `map_sqlite` maps
  SQLite's `DatabaseBusy` and `DatabaseLocked` to it, so a contended writer is told the database
  was busy rather than that it was unavailable.

The rejected option and its reason are recorded in `architecture/research.md` beside the decision.

## Change

1. `src/meta/knowledge_delta/index.rs`: `SQLITE_BUSY_TIMEOUT` (5 s), `SQLITE_JOURNAL_MODE`
   (`"DELETE"`), `SQLITE_BUSY_RETRY_DELAY` (100 ms), and `SQLITE_BUSY_RETRY_COUNT` (1) are named
   constants; the busy timeout and the journal mode are applied from them; `retry_sqlite_busy`
   wraps the open and the retain; `IndexError::Busy` is the named contention outcome.
2. `tests/knowledge_delta_index.rs`: the two-process test now writes the parent's record **first**,
   spawns the child with `Stdio::piped()` for stdout and stderr, and the child asserts that the
   parent's write is visible before the child writes its own. The ordering is established, not
   raced for. The parent polls the child with a 15 s `CHILD_WAIT_TIMEOUT` and a 10 ms poll
   interval, kills the child if it overruns, and the failure message carries the child's captured
   stdout and stderr.
3. The same test asserts that no SQLite sidecar (`-journal`, `-wal`, `-shm`) is left behind.
4. A new test, `index_uses_delete_journal_and_cleans_rollback_journal`, reads the journal mode
   back from the database and asserts that it is `DELETE`, and that the rollback journal is removed
   after the write.

The schema, the partition rules, the retention and eviction behaviour, the `max_bytes` bound, and
the owner-only permissions of the database and its journal are unchanged.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Under the retained pressure harness, the index suite fails 0 of 10 runs, where the same harness produced 9 of 10 | 10 of 10 runs pass under 11 GiB of allocated pressure; the retained after-transcript is at `~/eggsearch-evidence/2026-12-09/m012-knowledge-delta/knowledge_delta_index-pressure-10x.txt`. The before-measurement is the plan's: 9 of 10 failing, each run lasting exactly 0.50 s, the old busy timeout. |
| 2 | The two-process test fails 0 of 10 consecutive runs on an unloaded host, and its failure message contains the child's captured output when the child fails | 10 of 10 under pressure and 10 of 10 idle. The child's stdout and stderr are captured and interpolated into the assertion message; the message format is `child index writer failed (timed_out={timed_out}): stdout: {stdout}\nstderr: {stderr}`. |
| 3 | The test asserts the serialization property it names: the ordering between the two writers is established, not raced for | The parent commits its record before the child is spawned, and the child asserts that the parent's record is visible before it writes. Met by `fn two_processes_serialize_writes_and_read_the_same_database` in `tests/knowledge_delta_index.rs`. |
| 4 | The journal mode and the busy timeout are named constants, pinned by a guard, and the `secure_delete` trade-off is recorded with its resolution | Met by `fn the_evidence_index_pins_its_concurrency_policy` in `tests/static_guards.rs`, which pins the journal mode, the busy timeout, the retry count, and their application sites. The trade-off and the rejected WAL option are recorded in `architecture/research.md`. |
| 5 | Every wait is bounded, and the bound is recorded | The busy timeout, the retry delay, and the retry count are named constants; the guard pins them. The test's own wait is bounded by a 15 s timeout and a 10 ms poll. |
| 6 | The index stays opt-in and local; the `live` path never opens it; the schema, the partition rules, the retention behaviour, and the `max_bytes` bound are unchanged | No default, configuration key, schema, partition rule, or retention behaviour changed. The `live` path is untouched. The existing index suite passes unchanged. |
| 7 | No tool, response field, or advertised schema byte changes | No tool or response field changed, and the advertised surface is byte-identical to the baseline; see the M042 record. |
| 8 | The canonical gate exits 0 and the record, registry row, and addendum row read `closed` | The gate log cited below; the statuses are flipped in this commit. |

## Pressure-harness evidence

Host: 16 cores, 15 GB of RAM, Linux 6.8.0-149-generic. Harness: 44 chunks of 256 MiB allocated and
touched (11 GiB), `CARGO_BUILD_JOBS=1`, suite run ten times.

| Tree | Failing runs | Per-run time |
|---|---|---|
| Baseline `1fc4784`, as measured by the plan's review | 9 of 10 | each failing run exactly 0.50 s, the old busy timeout |
| This milestone as delivered | 0 of 10 | 0.61-0.79 s, against an idle 0.64-0.81 s |

The retained after-transcript is at
`~/eggsearch-evidence/2026-12-09/m012-knowledge-delta/knowledge_delta_index-pressure-10x.txt`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_index` | 17 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tools` | passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |
The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-implementation.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-closure.log`.


## Migration, security, and documentation

- Migration: none required. An index file created under the DELETE journal stays under the DELETE
  journal; no schema migration is needed and no stored evidence is rewritten or lost. A caller sees
  no change except that a concurrent writer no longer fails after half a second, and that a failure
  that still occurs names its cause.
- Security: the privacy posture is unchanged and, on the WAL trade-off, deliberately stronger. The
  journal mode stays DELETE, `secure_delete` stays on, the database and its rollback journal stay
  owner-only inside the partition directory, and the journal file is removed after the write. The
  index stays opt-in and local, and the `live` path never opens it.
- Documentation: `architecture/research.md` records the decided policy, the `secure_delete`
  trade-off, the rejected WAL option and why it was rejected, and the named bounds.
  `docs/config.md` carries the same for operators.

## Known limitations

- The contention window is bounded by the busy timeout plus one retry, so a writer that loses the
  race for longer than about 5.1 s still fails. It now fails as `IndexError::Busy`, which names the
  cause.
- The DELETE journal means a reader blocks behind a writer. That is the trade this store accepts
  for the private-body guarantee.
- The retry is a single fixed-delay attempt, not a backoff. The measurement supports one retry; a
  longer backoff was not measured and is not claimed.

## Unresolved findings by severity

- None at severity medium or above.
- Low: `IndexError::Busy` is a new public error variant. It is additive, and no caller matches on
  it exhaustively today.

## Recommendation

Close M012. The index has a decided, documented, bounded concurrency policy; the two-process test
is deterministic, observable, and asserts the property it names; and the retained pressure harness
passes 10 of 10 runs where the baseline failed 9 of 10.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

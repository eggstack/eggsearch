# M010 — Derived Cutoff Ladder Completeness and the `published_only` Guard — Closure Evidence

Status: closed

## Source plan and roadmap

Source plan: `plans/implementation/knowledge-delta/010-derived-cutoff-ladder-completeness-and-published-only-guard.md`

Roadmap: `plans/subsystems/knowledge-delta-roadmap.md` M010

## Repository baseline reviewed

Repository baseline reviewed: `f8be9e1` on `release/v0.4.5`; the worktree was clean at task start. The source plan records its earlier measured baseline as `42b3bfb`.

## Implementation commits

Implementation commit: `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01` — the merged candidate that carries M010's implementation. This worker was instructed not to commit or push; the integrating parent committed the tree.

## Executive finding

M010 is complete with no production policy or response change. The reduced collection-end rung is disclosed, not removed: production passes `false`, so the 45-day reduced rung is outside the shipped ladder and the stricter as-is bound remains. The previous external-worktree byte comparison is corrected to historical evidence and replaced by a repository fixture generated from the live mock-backed handler. The derived-cutoff warning remains an untyped string under the plan's advertised-code stop condition.

## Requirement-to-evidence matrix

| Finding / work package | Evidence | Result |
|---|---|---|
| F1 / WP1 — reduced collection-end rung | `src/core/knowledge_delta.rs:679,771,809`; `tests/knowledge_delta_catalog.rs:366`; corrected ladder table at `plans/closure/knowledge-delta/008-status.md:44-52` | `COLLECTION_RESOLUTION_DAYS` remains 45 and the public helper signature remains; `derive_cutoff_never_emits_the_reduced_collection_end_rung` asserts the shipped policy is `collection_end_upper_bound`, not `collection_end_resolved`. The default is unchanged. |
| F2 / WP2 — pin whole `published_only` bodies | `tests/knowledge_delta_brief.rs:1141`; `tests/fixtures/m010/published-only-responses.json` | The test runs the handler with mock search results and compares the entire compact JSON response body as bytes. It covers published `gpt-4o`, ladder-only `DeepSeek-V3.1-Terminus` (also checked under the default policy as derived), and unknown `glm-5.3`. The fixture and response pin `catalog_as_of` to 2026-12-01. |
| F3 / WP3 — derived warning typing decision | `src/meta/knowledge_delta/execute.rs:603`; `plans/implementation/knowledge-delta/010-derived-cutoff-ladder-completeness-and-published-only-guard.md` WP3 | `knowledge_brief_cutoff_derived` stays an untyped string. Typing it would add a `WarningCode` and change the published code list, which is the stop condition. It is the one unnamed fact in this path. |
| WP4 — correct closed M008 evidence | `plans/closure/knowledge-delta/008-status.md:44-52,70` | The ladder table marks the reduced rung as not shipped and states production always passes false. Criterion 3 retains the historical probe names and retained artifact, labels the vanished worktree result as a dated observation, and names the in-repository fixture as the standing guard. |

## Production implementation evidence

No production behavior was changed. `derive_cutoff` still calls `resolve_collection_end(fact, false)`; the helper and 45-day constant remain unchanged. No published cutoff value, tool argument, schema, fingerprint, or warning code changed. The in-repo response fixture is test evidence only.

## Verification executed

Commands were run from the assigned worktree root unless a different working directory is shown.

| Exact command | Result |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all` | Passed; exit 0. |
| `git diff --check` | Passed; exit 0. |
| `RUSTUP_TOOLCHAIN=1.89.0 EGGSEARCH_REGENERATE_M010_PUBLISHED_ONLY_FIXTURE=1 cargo test --locked --features mock --test knowledge_delta_brief published_only_matches_the_pinned_response_body_bytes -- --exact --nocapture` | Passed; 1 passed, 0 failed, 0 ignored, 24 filtered. This live mock run wrote the fixture. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_catalog` | Passed; 34 passed, 0 failed, 0 ignored. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test knowledge_delta_brief` | Passed; 25 passed, 0 failed, 0 ignored. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test property_knowledge_delta` | Passed; 11 passed, 0 failed, 0 ignored. |
| `python3 packaging/sync-knowledge-cutoffs.py --check` | Passed; manifest and generated coverage table are current. |
| `cd /tmp && make -C /Users/davidbowman/projects/eggsearch/.worktrees/feat-auto-20261126-82ca75e6 catalog-verify` | Passed from outside the repository; target reports manifest and coverage table current. |
| `git diff --quiet -- src/meta/knowledge_delta/catalog.rs` | Exit 0; validator file is unchanged. |

Full `make check` gate on the merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`: run by the integrating parent on the merged tree of all five correctives. PASS — exit 0; 105 test binaries reported `test result: ok` and 0 reported `test result: FAILED`; 6811 tests passed and 32 were ignored across the aggregate run; `repo-hygiene: ok`; `planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`. The gate ran with `RUSTUP_TOOLCHAIN=1.89.0`. This line was written after that gate; the closure commit re-gates the final tree and records that result in its commit message.

## Invariant review

The stricter as-is collection-end bound and all published values remain unchanged. `published_only` still resolves only published values; fixture bytes include the full response and pin the catalog date. Recorded conflicts remain non-resolving. `core`/`meta` boundaries are unchanged.

## Failure and recovery review

The fixture-generation command listed above first failed compilation because the catalog date is `Option<&str>` (0 tests ran); the assertion was corrected to pin `Some(2026-12-01)`. Its next run failed the published-model assertion because `published_only` intentionally omits `cutoff_basis` (0 passed, 1 failed, 24 filtered); the assertion was corrected to check resolved status and its published date. Neither failed attempt wrote a fixture. The final run of the same exact command passed 1 test, with 0 failed and 24 filtered. All focused suites passed. No failure remains.

## Migration and compatibility review

No wire or policy migration is introduced. The fixture guards the current complete response body; a catalog date or other response change requires an explicit fixture update. No cutoff value or advertised surface changed.

## Security review

Fixture generation and the integration test use the test-only mock engine; no network request or credential is required. No runtime I/O or security policy changed.

## Documentation and operations

The M010 implementation plan is marked closed and includes the WP1 disclosure. M008's closed record is corrected in place. The exact fixture-generation command is recorded above; the fixture is under `tests/fixtures/m010/`.

## Deviations

M008's closed record was corrected in place under WP4: the ladder table now marks the reduced
collection-end rung as excluded from the shipped ladder and states that production always passes
`false`, and criterion 3 now labels the byte comparison's evidence as a dated observation against a
worktree outside the repository while naming the in-repository fixture as the standing guard. This
textual correction does not reopen M008; its acceptance matrix, candidate, and recommendation were
left unchanged. The `published_only` byte comparison was not restored against the vanished
worktree, and no measurement was re-taken.

## Known limitations

The derived-cutoff warning remains one intentionally untyped, unnamed fact, because typing it
would add a `WarningCode` and change the published code list, which is the plan's stop condition.
The `published_only` byte comparison against the vanished external worktree remains a dated
observation; the in-repository fixture is the standing guard. The reduced collection-end rung
remains unreachable in production by design, so the shipped ladder is the five rungs the code
produces and the reduced rung is disclosed as excluded.

## Unresolved findings by severity

- Critical: none.
- High: none.
- Medium: none.
- Low: the derived-cutoff warning remains one intentionally untyped, unnamed fact; the decision and reason are recorded above. It is not an open implementation action for this milestone.

## Roadmap disposition

M010's corrective work is complete. The roadmap status promotion landed with M073's registry promotion in the closure commit: the knowledge-delta roadmap row reads `closed` and links `plans/closure/knowledge-delta/010-status.md`.

## Registry updates

The M010 roadmap and registry promotions landed with M073's registry promotion; the registry milestone row links this record at `plans/closure/knowledge-delta/010-status.md`.

## Recommendation

Accept M010 as closed on merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`, with the
merged-candidate aggregate gate recorded above. The reduced collection-end rung is disclosed as
excluded from the shipped ladder rather than removed, the `published_only` response is pinned byte
for byte by a fixture in the repository, and the derived-cutoff warning stays an untyped string
under the plan's advertised-code stop condition.

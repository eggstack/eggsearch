# M017 Minimal Comment House Style and Rustdoc Narration Reduction — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/017-minimal-comment-house-style.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M017, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M017

Implementation: `bb4a7ee` (M017 and M022). The commit carries both milestones on base `864b89baebd39ec3387dcdce20b650d9d6cb88d7` (`eggsearch 0.4.5`) on `release/v0.4.5`.

Decision authority: no ADR governs comment hygiene in the Rust tree, so the rule is recorded in the plan and the owning roadmap. ADR-0006 and ADR-0031 are unaffected: no engine, parser, provider, browser, artifact, tool-surface, or harness adapter change, and no producer-owned file is touched.

## What changed

The comment corpus of every crate was reduced by subagent shards under the written policy at `~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/POLICY.md`; no script rewrote a comment. A script only measured the corpus, partitioned the shards, and wrote the guard's census.

The census is the guard's own metric, the lexer in `tests/comment_house_style.rs`:

| Layer | At the baseline | On the closing tree |
|---|---|---|
| Inline `//` comment lines | 1,497 | 522 |
| Doc narration lines (runs of four or more consecutive `///` or `//!` lines) | 3,864 | 785 |
| Rustdoc `///` lines | 8,403 | 6,117 |
| Module docs `//!` lines | 945 | 282 |
| Largest per-file inline count | 113 (`src/meta/dispatch/execution.rs`) | 44 (`tests/provider_routing.rs`) |
| `.rs` files in the census | 481 | 485 |

The house style is written into `skills/eggsearch-dev/SKILL.md` § Code Style, with `AGENTS.md` and `skills/eggsearch-architecture/SKILL.md` pointing at it. `architecture/maintenance.md` gains the comment-house-style group in the guard index, `architecture/test-inventory.md` the "Comment House Style (1 suite)" section, `architecture/testing.md` the placement row and the `--test comment_house_style` command, and `architecture/overview.md` the measured suite count.

`tests/comment_house_style.rs` holds five tests: three detectors, the corpus ratchet, and a seeded-violation self-check. Its ceilings are the measured closing-tree values: `MAX_INLINE_COMMENT_LINES = 522`, `MAX_DOC_NARRATION_LINES = 785`, `MAX_INLINE_COMMENT_LINES_PER_FILE = 44`.

### Scope

Every `.rs` file in the repository: 481 files across `src/`, `tests/`, `benches/`, `fuzz/`, and `bindings/python/` at the baseline. Four files hold no prose comment and were left unchanged: `src/core/warning/tests/repo_adapter_guard.rs`, `src/process.rs`, `src/meta/dependency_parse/github_actions.rs`, and `tests/evidence_bundle_handoff.rs`.

Three files were coordinator-owned and were never handed to a worker: `tests/static_guards.rs`, `tests/comment_house_style.rs`, and `src/sdk.rs`. The producer-owned trees (`release/eggpack/`, `.github/workflows/release-eggpack.yml`), the archived evidence fixtures under `plans/closure/**/evidence/`, and user-facing documentation (`README.md`, `docs/`, `bindings/python/PYTHON_README.md`) were not edited.

### What was deleted

Inline comments that restated the next statement, labelled a block, or narrated code line by line were removed, as were decorative separators, historical notes and every comment reference to a planning record. Per-shard census before and after lives in `~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/`.

### What was compressed

Multi-line doc blocks were compressed to their informative core. A one-line `///` summary is kept on every public item because it is the API contract, and a doc-test fence is kept because it is executable documentation. Long module overviews became a one-line pointer to the owning `architecture/` section.

### What was kept

Comments that state an invariant, a bound, a rationale, a security or trust property, an ordering constraint, an external specification, or a producer-provenance fact were kept. The anchor comment in `src/meta/adapter/repo.rs` that the guards locate by literal text survives.

## Findings from the closing-tree audit

The canonical gate on the closing tree and a comment-stripped comparison of the tree against the baseline (a `git archive` extract of `864b89b`) surfaced the following, recorded in the plan's findings section and resolved:

- Rustfmt re-collapsed three constructs that the comment deletions had shortened: a closure body in `src/mcp/tools/repo_fetch.rs`, an empty block in `src/meta/security_search.rs`, and a match arm in `tests/security_applicability_contract.rs`. The reformatting is semantics-preserving and is the only code-token change on those three files.
- `src/fetch/challenge.rs` lost the only doc on the public constant `WALL_SNIFF_BYTES`; the doc was restored.
- The anchor comment above the repo-search path in `src/meta/adapter/repo.rs` is located by literal text in two guards; its exact wording was restored.
- `src/core/warning/tests.rs` pins the line of each repo-adapter warning `SearchWarning::new` call; the comment deletions above those lines moved the three pinned call sites from 176, 184 and 360 to 174, 182 and 355, and the pins were restated.
- The advertised MCP schema pins rustdoc text: `tests/mcp_schema_slimming.rs` pins the serialized `tools/list` array byte-for-byte, and schemars renders the `///` docs on the schema types under `src/mcp/tools/**` as the advertised descriptions. The sweep's doc cuts there changed the pinned bytes, so those doc lines were restored to the baseline text; the directory keeps only the sweep's inline `//` layer, which is why the closing narration and doc counts sit above the fully swept census. `skills/eggsearch-dev/SKILL.md` states the rule: change a schema doc only together with its re-pin.
- A semantic-loss audit of the removed comment lines, run by four verifier shards over the changed files, found three genuine losses and one candidate that was not a loss. The inverted `IssuedCookies::is_empty` doc in `src/meta/challenge/cookie.rs`, the scope-index placement constraint on `ScopeIndexStatus` in `src/meta/engines/models.rs`, and the admission rule on `SWEEP_TABLE` in `tests/bot_challenge_sweep.rs` were restored. The `scan_stream_budget` doc in `src/fetch/pdf_stream.rs` was accurate: `architecture/fetch.md` § "Bounded stream scan (`pdf_stream.rs`)" carries the per-filter rules, and a pointer to that section was added.

## Requirement-to-evidence matrix

| Requirement | Evidence |
|---|---|
| The inline and multi-line doc corpus of every crate is reduced | 1,497 → 522 inline lines, 3,864 → 785 narration lines, 8,403 → 6,117 rustdoc lines, 945 → 282 module-doc lines across 481 → 485 files |
| No executable line changes in the reduction half | Comment-stripped comparison against the baseline: the only code-token differences are the files named in the findings section, the M019, M020 and M022 changes, and this milestone's added guard and documentation surfaces |
| The house style is in the skill and a guard enforces it | `skills/eggsearch-dev/SKILL.md` § Code Style; `tests/comment_house_style.rs`; `architecture/maintenance.md` guard index |
| The guard fails on a seeded violation | `comment_house_style_guard_detects_a_seeded_violation` in `tests/comment_house_style.rs` |
| The guard bans planning-artifact references | `comments_carry_no_planning_artifact_reference` in `tests/comment_house_style.rs` |
| The guard bans decorative separators | `comments_carry_no_decorative_separator` in `tests/comment_house_style.rs` |
| The guard bans append-only markers | `comments_carry_no_append_only_marker` in `tests/comment_house_style.rs` |
| The guard ratchets the corpus | `comment_corpus_stays_within_its_ratchet` in `tests/comment_house_style.rs` |
| The protected anchor comment is byte-identical | `repo_search_local_only_uses_explicit_remote_execution_authority` in `tests/static_guards.rs` passes |
| The canonical gate passes | `make check` reports `GATE_EXIT: 0` in `gate-m017-m022.log` |

Met by `fn comments_carry_no_planning_artifact_reference` in `tests/comment_house_style.rs` for the planning-artifact ban.

Met by `fn comments_carry_no_decorative_separator` in `tests/comment_house_style.rs` for the decorative-separator ban.

Met by `fn comments_carry_no_append_only_marker` in `tests/comment_house_style.rs` for the append-only-marker ban.

Met by `fn comment_corpus_stays_within_its_ratchet` in `tests/comment_house_style.rs` for the corpus ratchet.

Met by `fn comment_house_style_guard_detects_a_seeded_violation` in `tests/comment_house_style.rs` for the seeded-violation proof.

## Tests and verification

| Check | Result |
|---|---|
| `cargo test --locked --all-features --test comment_house_style` | 5 passed, 0 failed |
| `cargo fmt --check` | ok |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | 0 warnings |
| `cargo test --locked --all-features --test static_guards` | 92 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| Comment-stripped comparison against the baseline | 9 code-differing files and 4 added files, every one named in the findings section, the M019, M020 and M022 plans, or this record |
| `make check` | GATE_EXIT: 0 (log `gate-m017-m022.log`) |

## Retained evidence

Under `~/eggsearch-evidence/2026-12-22/code-quality/comment-v2/`:

- `census-baseline.txt` and `census-closing-preaudit.txt` — the census at the baseline and on the closing tree.
- `areas.json` — the per-file comment profile used to balance the shards.
- `shards/` and `audit/shard-{1..4}.txt` — the partition and the semantic-loss audit reports.
- `POLICY.md` — the written minimal-comment policy the shards applied.
- `tree-equivalence.txt`, `changed-files.txt`, `diffstat.txt` and `rs-diffstat.txt` — the comment-stripped comparison and the change set.
- `gate-m017-m022.log` and `fix-two-tests.log` — the canonical gate and the two pin fixes.

The baseline is a `git archive` extract of `864b89b`.

## Measurements

| Measure | Before | After |
|---|---|---|
| Inline `//` comment lines | 1,497 | 522 |
| Doc narration lines | 3,864 | 785 |
| Rustdoc `///` lines | 8,403 | 6,117 |
| Module docs `//!` lines | 945 | 282 |
| Largest per-file inline count | 113 | 44 |
| Files in the census | 481 | 485 |

## Known limitations

- The census counts whole-line comments; a comment sharing a line with code is counted as an inline comment only by the guard's lexer, which reads comment tokens rather than lines.
- The shard workers reported every deleted or changed comment with its line number, but the semantic-loss audit covers the changed files that the four verifier shards read; it is a sample, not an exhaustive proof of every deleted line.
- The comment reduction was applied by subagent workers under the policy, not by a script; the partition is recorded in `shards/`.

## Deferred work

- The comment layer of the packaging and release tooling was swept by M016 before this milestone and is not re-swept.
- The `///` docs under `src/mcp/tools/**` are the advertised MCP schema and stay at their baseline text until a change re-pins `tests/mcp_schema_slimming.rs`.
- The rustdoc of the wider module tree outside the stable facade remains undocumented by design, per `src/lib.rs`; M019 documents only `src/sdk.rs`.
- The archived evidence fixtures under `plans/closure/**/evidence/` were not swept.

## Deviations

The plan's Method section does not name a shard count. The partition ran as eight wave-2 shards under `shards/wave2-1.txt` … `shards/wave2-8.txt`, and shard 4 was relaunched as `shards/wave2-4b.txt` after its worker failed. Each shard report records the files its worker owned.

The plan's Invariants section states that no executable line changes in the reduction half. Rustfmt reformatted three constructs whose comment deletions shortened them, and the M019, M020 and M022 milestones changed code in four files (M022 removes the redundant conditional and allocates three fewer vectors). The invariant is therefore amended to name the rustfmt reformatting, and the comment-stripped comparison on the closing tree is the evidence.

The plan's Scope names every `.rs` file. `src/mcp/tools/**` is swept only in its inline `//` layer: its `///` docs are the advertised MCP JSON schema and are pinned byte-for-byte by `tests/mcp_schema_slimming.rs`, so the doc reduction there is deferred until a change re-pins the surface. The directive pairs with the skill's rule for schema docs.

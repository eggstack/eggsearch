# M008 — Typed-Surface Parity Corrective and Local Guard — Closure Evidence

Status: closed

## Source plan and roadmap

Source plan: `plans/implementation/python-pypi-distribution/008-typed-surface-parity-corrective-and-local-guard.md`

Roadmap: `plans/subsystems/python-pypi-distribution-roadmap.md` M008

Corrects: `a7cc189` (knowledge-delta M008, derived cutoff upper-bound ladder), which advertised the
canonical `knowledge_brief` argument `cutoff_policy` without mirroring it into the Python typed
surface qualified by `plans/closure/python-pypi-distribution/007-status.md`.

## Repository baseline reviewed

Repository baseline reviewed: `0b80358` on `release/v0.4.5`; the worktree was clean at task start.
The source plan records the same baseline.

## Implementation commits

- `59a46aa` — `docs(plans): register python-pypi-distribution M008 typed-surface parity corrective`
  (plan registration, registry row, roadmap row; no code change).
- `da99e0cfb2ecf5abf535969488388835b08c40e2` — `fix(python): mirror knowledge_brief cutoff_policy and
  guard typed-surface parity (M008)`. This is the merged candidate that carries M008's implementation:
  the binding mirror, the local parity guard, the knowledge-delta record annotation, and the
  documentation sync.

## Executive finding

M008 is complete. `KnowledgeBriefRequest` now carries `cutoff_policy`, so the canonical
`knowledge_brief` input schema and the Python typed surface agree on every advertised property, and
the hosted `Python native qualification` assertion that caught the defect passes. A new guard in
`tests/tool_inventory_parity.rs` now compares every canonical input-schema property against the
Python typed surface inside `make check`, so the same class of drift fails locally instead of only
in a hosted lane. The Rust tool surface, the advertised schemas, the fingerprint, the workflows, and
the package versions are untouched.

## Requirement-to-evidence matrix

| Finding / work package | Evidence | Result |
|---|---|---|
| F1 / WP1 — `knowledge_brief` advertises `cutoff_policy`, `KnowledgeBriefRequest` omitted it | `bindings/python/python/eggsearch/types.py` `KnowledgeBriefRequest`; canonical property at `src/mcp/tools/knowledge_brief.rs` (`pub cutoff_policy: Option<String>`, schema type `["string","null"]`) | The field is mirrored as `cutoff_policy: str | None`, matching the schema shape and the adjacent `refresh` property. The local parity harness measures `knowledge_brief` at 10 schema properties and 10 Python fields, and 0 missing properties across all nine advertised tools. Hosted job `Rebuild and smoke extracted sdist` (`143601046451`) and `Emulated ARMv7 installed-wheel smoke` (`143601157040`) both succeed. |
| F2 / WP2 — no local guard could catch this class of drift | `tests/tool_inventory_parity.rs` `python_typed_request_surface_covers_every_canonical_input_property` | The canonical side is `EggsearchClient::tool_contracts()`; the tool-to-type mapping is parsed from the `REQUEST_TYPES` table in `bindings/python/tests/test_native.py`; the typed fields are parsed from the `TypedDict` bodies in `bindings/python/python/eggsearch/types.py`. Neither side is a hand-maintained list. The suite runs in the `make check` test lane. Two negative controls were exercised (see Verification). |
| F3 — the drift was latent in CI for one milestone | `git merge-base --is-ancestor aef3e19 a7cc189` exits 0; hosted run `46735831136` on `aef3e19` is the last green hosted CI | `a7cc189` had never been exercised by a hosted `Python native qualification` run, so the accumulated drift surfaced only on the first push of the branch to a `main` pull request. The local guard now removes that latency class for request property coverage. |
| WP3 — the affected closure record | `plans/closure/knowledge-delta/008-status.md` § Deviations item 6 | The record now states that P5 advertised a canonical argument the Python typed surface did not mirror, that the omission lay outside that milestone's Rust-surface verification, and that the correction lands here. The annotation does not reopen the milestone. |
| WP4 — documentation | `architecture/python-library.md`, `architecture/testing.md`, `docs/test-inventory.md`, `skills/eggsearch-dev/SKILL.md` | The parity statement now names both lanes (the hosted workflow and the `make check` gate); the suite count is 5; the aggregate counts are re-measured at 6839 (`--all-features`) and 6785 (`--features mock`). |

## Production implementation evidence

One production file changed: `bindings/python/python/eggsearch/types.py` gains one line,
`cutoff_policy: str | None`, inside `KnowledgeBriefRequest`. The typed value set stays a free
string because the canonical schema advertises `["string","null"]` and validates `upper_bound` and
`published_only` at runtime, answering an unknown value with a repair hint; a `Literal` in the
binding would be stricter than the canonical contract.

One test file changed: `tests/tool_inventory_parity.rs` gains the guard and two parsing helpers.
No `src/` file changed, no schema changed, no tool, argument, provider, default set, workflow,
package version, or published artifact changed. The advertised fingerprint is unchanged: full+full
`2497d6cf7194bedd` / 32,862 bytes, compact `28b4e2b35bcb18f6` / 22,113 bytes, both asserted by the
passing `mcp_tool_contract` suite.

## Verification executed

Commands were run from the worktree root unless a different working directory is shown.

| Exact command | Result |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity` | Passed; 5 passed, 0 failed, 0 ignored. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity python_typed_request_surface` (negative control 1: `cutoff_policy` removed from `KnowledgeBriefRequest`) | Failed as required: `knowledge_brief request type KnowledgeBriefRequest is missing schema properties: ["cutoff_policy"]`. The control was reverted. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity python_typed_request_surface` (negative control 2: the `knowledge_brief` entry removed from the Python `REQUEST_TYPES` table) | Failed as required: `no Python request type is mapped for knowledge_brief`. The control was reverted. |
| Parity harness over the canonical `tools/list` from `target/debug/eggsearch mcp stdio` and the Python `ast` annotations | `TOTAL_MISSING: 0` across all nine tools; `knowledge_brief` schema 10, Python 10. |
| `python3 -m py_compile bindings/python/python/eggsearch/types.py` | Passed; exit 0. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all --check` | Passed; exit 0. |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | Passed; exit 0. 105 test binaries reported `test result: ok` and 0 reported `test result: FAILED`; 6812 tests passed and 32 were ignored in the aggregate; `repo-hygiene: ok`; `planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features -- --list` / `-- --list --ignored` | 6839 tests, 32 ignored, measured on the merged candidate. |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock -- --list` / `-- --list --ignored` | 6785 tests, 6 ignored, measured on the merged candidate. |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok`. |
| `./packaging/check-repo-hygiene.sh` | Exit 0. |
| `git diff --check` | Exit 0. |

## Hosted chronology

| Run | Commit | Outcome |
|---|---|---|
| `46901779984` | `618ff89` | `Rebuild and smoke extracted sdist` and `Emulated ARMv7 installed-wheel smoke` failed with `AssertionError: knowledge_brief request type is missing schema properties: ['cutoff_policy']`; the smoke matrix cascaded because its wheels were never produced. |
| `46907423918` | `0b80358` | The same two assertions failed for the same reason. |
| `46907423957` | `0b80358` | CI concluded failure because the push of `da99e0c` cancelled the in-flight run under the workflow's `cancel-in-progress: true` concurrency group; the cancelled macOS job is a push artifact, not a defect. |
| `46911279360` (attempt 1) | `da99e0c` | 44 of 41 + 2 jobs succeeded. `Rebuild and smoke extracted sdist` and `Emulated ARMv7 installed-wheel smoke` succeeded. Two `macos-15` jobs (`Smoke aarch64-apple-darwin CPython 3.11`, `Verify explicit browser absence macos-arm64`) were cancelled after waiting roughly thirty minutes for a runner, having executed zero steps; the same cancellation occurred at `618ff89` and `0b80358`, so it is a hosted runner-capacity artifact and not a code defect. |
| `46911279360` (attempt 2) | `da99e0c` | Success: 41/41 jobs. |
| `46911279513` | `da99e0c` | CI success. |
| `46911279369` | `da99e0c` | Release drift guard success. |

Pull request #23 at head `da99e0c`: 46 of 46 checks successful.

## Invariant review

The canonical Rust tool surface, the advertised schemas, and the advertised fingerprint are
unchanged; the fingerprint assertions in `mcp_tool_contract` pass unchanged. The nine advertised
tool names, the three callable compatibility aliases, the ten canonical operations, the tool
presets, and the schema profiles are unchanged. The Python package keeps `py.typed`, the
`abi3-py311` stable ABI, and import-side-effect-free behavior. The value set of `cutoff_policy`
stays a runtime-validated free string. No published artifact was touched.

## Failure and recovery review

Both negative controls failed exactly as required and were reverted; the guard was re-run green
after each revert. The two cancelled hosted jobs were re-run with `gh run rerun` and passed on
attempt 2 of the same SHA, so the qualification remains SHA-specific to `da99e0c`. No M008 failure
mode remains open.

## Migration and compatibility review

The change is additive to the typed surface only: a new optional key that the canonical schema
already advertised. No caller that omits `cutoff_policy` changes behaviour, no wire format changes,
no default changes, and no migration is required. A Python caller that previously could not pass
`cutoff_policy` through the typed surface can now pass it; the value is validated by the Rust
runtime exactly as it was for a JSON caller.

## Security review

The guard reads two repository files and the in-process canonical schemas. It performs no network
access, spawns no process, reads no credential, and expands no privilege. The added binding field
is a type declaration only and adds no validation or execution path. No dependency was added.

## Documentation and operations

M008's implementation plan is marked closed. `architecture/python-library.md` now states that the
request-type coverage check runs in both the hosted `Python native qualification` lane and the
`make check` gate. `docs/test-inventory.md`, `architecture/testing.md`, and
`skills/eggsearch-dev/SKILL.md` carry the suite count and the re-measured aggregate counts. The
knowledge-delta M008 closure record carries the annotation that records the omission. No operator
runbook changes: the local gate that operators already run now covers this class of drift.

## Deviations

1. **The knowledge-delta M008 closure record was annotated in place.** Under WP3,
   `plans/closure/knowledge-delta/008-status.md` § Deviations gains item 6, stating that P5
   advertised a canonical argument the Python typed surface did not mirror, that the omission lay
   outside that milestone's Rust-surface verification, and that the correction lands in this
   milestone. The annotation does not reopen the milestone: its acceptance matrix, candidate, and
   recommendation are unchanged, and no requirement or measured value was revised.
2. **The guard was added to an existing suite rather than a new one.** The plan allowed either. The
   new test lives in `tests/tool_inventory_parity.rs`, which already owns cross-surface inventory
   parity, instead of a new suite file. The cost is that the suite count changed from 4 to 5 and
   the aggregate counts moved by one; both are recorded in `docs/test-inventory.md`.

## Known limitations

1. The local guard covers request property coverage only. The response `TypedDict`s and the fetch
   item union are covered by M007's schema-derived guards in the hosted lane, which still run
   nowhere in `make check`. Widening the local guard to those surfaces is a separate decision.
2. The guard parses Python source text rather than importing the module. It therefore depends on
   the current shape of `types.py`: a class body written with a different layout, or a field
   annotation spanning multiple lines, would not be seen as a field. The class body shape is
   currently uniform and is not enforced by a separate guard.
3. The guard compares property names, not value types. A schema that changed a property's type
   without changing its name would not be detected here; M007's hosted item-field guard is the
   comparison for that shape.
4. Two hosted `macos-15` jobs were cancelled for lack of a runner in the first attempt of the
   qualifying run. The re-run passed on the same SHA. The hosted runner capacity, not the code, is
   the cause, and it also occurred at the two preceding commits.

## Unresolved findings by severity

- Critical: none.
- High: none.
- Medium: none.
- Low: the response `TypedDict`s and the fetch item union still have no local parity guard; the
  hosted lane covers them. The M007 process guard — dispatch `Python native qualification` on the
  branch before fast-forwarding `main` across Rust tool-surface changes — remains unenforced by a
  guard, although the new local guard removes the latency it was written to avoid for request
  property coverage.

## Roadmap disposition

M008's corrective work is complete. The roadmap row for M008 reads `closed` and links
`plans/closure/python-pypi-distribution/008-status.md`. The subsystem remains `active` because
M004 is still blocked on physical ARMv7 32-bit evidence.

## Registry updates

The registry milestone row for M008 reads `closed` and links
`plans/closure/python-pypi-distribution/008-status.md`; the registry's Python PyPI distribution
subsystem row records M008 as closed alongside M007; the recent-closures table gains the M008 row.

## Recommendation

Accept M008 as closed on merged candidate `da99e0cfb2ecf5abf535969488388835b08c40e2`, with hosted
`Python native qualification` run `46911279360` green at 41/41 jobs on that exact SHA and pull
request #23 green at 46 of 46 checks. The typed surface covers the canonical schema again, and the
class of drift that produced it now fails inside the routine local gate.

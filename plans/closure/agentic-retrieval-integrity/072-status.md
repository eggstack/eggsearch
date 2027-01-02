# M072 — Extraction-Signal Record Accuracy and Fixture Pin — Closure Evidence

Status: closed

## Source plan and roadmap

Source plan: `plans/implementation/agentic-retrieval-integrity/072-extraction-signal-record-accuracy-and-fixture-pin.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M072

Corrective to M069, which remains closed: `plans/closure/agentic-retrieval-integrity/069-status.md`.

## Repository baseline reviewed

The assigned working tree was clean at `f8be9e1b925e12785fd2fee2a6e4d476b8d8651e` on `release/v0.4.5`. The M072 plan's historical measurement baseline is `42b3bfb`; fixture digests below were taken from the assigned current `HEAD` and match the committed fixture bytes there.

## Implementation commits

`dcb0bf9941f71a7c8d93e4a4cb45a38894352d01` — the merged candidate that carries M072's implementation.

## Executive finding

F1 and F3 were documentation inaccuracies, corrected without changing the extraction predicate. F2 is now prevented by a content pin in the existing web-fetch integration suite. Both M069 signal outcomes remain covered and passed. The trigger's rule, constants, and thresholds are unchanged. The retained M069 live evidence was not opened in this cycle and remains unverified.

## Requirement-to-evidence matrix

| Finding / package | Requirement and disposition | Concrete evidence |
|---|---|---|
| F1 / WP1 | Describe the values the predicate reads and computes; describe its allocation honestly. | `src/fetch/classify.rs` now says the predicate computes the marker count from its supplied body; `architecture/fetch.md` says the same and identifies the per-call lowercase copy and pre-M069 comparison. The predicate implementation is unchanged. |
| F2 / WP2 | Pin both fixture byte lengths, case-insensitive marker counts, and SHA-256 values with diagnostic failures. | `tests/web_fetch_integration.rs::m069_extraction_signal_fixtures_remain_pinned`; passed in the integration suite. Pins and provenance are recorded below. Existing integration tests still assert the script-mounted signal fires and the complete-article control does not. |
| F3 / WP3 | Correct M069's claim that no allocation occurs without reopening M069. | `plans/closure/agentic-retrieval-integrity/069-status.md` criterion 1 now states one ASCII-lowercased body copy per call and compares the pre-M069 `to_lowercase()` plus second `<` scan. Acceptance matrix, candidate, and recommendation are otherwise untouched. |
| WP1 | Correct both descriptions; no predicate code change. | `src/fetch/classify.rs` and `architecture/fetch.md`; the diff in `src/fetch/classify.rs` changes only the doc comment. |
| WP2 | Keep the two committed fixture byte sequences fixed. | The new pin test asserts length, marker count, and SHA-256 for each fixture and names the fixture/value in each assertion message. Both existing behavior tests passed. |
| WP3 | Correct the closed M069 record textually. | Criterion 1 in `plans/closure/agentic-retrieval-integrity/069-status.md`; no M069 acceptance criteria, candidate, or recommendation changed. |
| WP4 | Record fixture measurements, allocation, and comparison; do not claim unread evidence. | Measurements and cost comparison are recorded here. The retained live artifacts at `~/eggsearch-evidence/2026-12-01/m069/` were not opened and are explicitly **UNVERIFIED** below. |

### Fixture pins and provenance

Expected digests were calculated from the committed files using `git show HEAD:<fixture-path> | shasum -a 256` at baseline `f8be9e1b925e12785fd2fee2a6e4d476b8d8651e`. The working-tree bytes matched those committed bytes. The passing pin test independently checks all three values for each fixture.

| Fixture | Bytes | Case-insensitive `<script` markers | SHA-256 |
|---|---:|---:|---|
| `tests/fixtures/m069/script-mounted.html` | 5,642 | 2 | `c523fce04369c5a180e123501d3746c317ca3d934305b5899857f1021fb954ed` |
| `tests/fixtures/m069/complete-article.html` | 6,129 | 0 | `e69e4d710d6d671a1ca9ae13ece986150317028a103965e07ccded20d1b7309e` |

The predicate allocates one ASCII-lowercased copy of its body per call to count markers. The pre-M069 predicate also decoded the same body with a heavier `to_lowercase()` and performed a second `<` scan. This is a documentation correction, not a cost regression.

**UNVERIFIED:** The retained evidence under `~/eggsearch-evidence/2026-12-01/m069/`, including the twelve probes and `six-page-record.json` named by M069, was not opened in this cycle. No evidence directory was created or changed, and no claim here relies on those artifacts.

## Production implementation evidence

No production behavior changed. In `src/fetch/classify.rs`, `content_arrives_after_scripting` still computes `body.to_ascii_lowercase().matches("<script").count()` and compares the supplied text length and body length using the existing constants. Only its doc comment changed. `sha2` was already a main dependency; hashing is confined to the test.

## Verification executed

- `RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all` — pass; formatter completed without output.
- `git diff --check` — pass; no whitespace errors.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration` — pass: 150 passed, 0 failed, 1 ignored, 0 measured, 0 filtered out. The new pin test and both M069 behavior tests passed.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib` — pass: 4,014 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract` — pass: 14 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards` — pass: 69 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out.
- `python3 packaging/check-planning-consistency.py` — pass: `planning-consistency: ok`.

Full `make check` gate on the merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`: run by the integrating parent on the merged tree of all five correctives. PASS — exit 0; 105 test binaries reported `test result: ok` and 0 reported `test result: FAILED`; 6811 tests passed and 32 were ignored across the aggregate run; `repo-hygiene: ok`; `planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`. The gate ran with `RUSTUP_TOOLCHAIN=1.89.0`. This line was written after that gate; the closure commit re-gates the final tree and records that result in its commit message.

## Invariant review

The predicate's executable body is unchanged; `SCRIPT_GATED_TEXT_FLOOR` remains 200 and `SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR` remains 32. The rule and threshold comparisons are unchanged. The existing unit and integration coverage for the script-mounted case and complete-article control passed.

## Failure and recovery review

No production failure or recovery path changed. The pin test fails on byte-length, marker-count, or digest drift and names both the fixture and the measured value. The UTF-8 diagnostic also names the fixture. Fixture updates therefore require an intentional same-change pin update and recorded reason.

## Migration and compatibility review

No migration or compatibility impact. The trigger's rule, constants, and thresholds are unchanged; no tool, argument, schema, provider, preset, default, or response behavior changed.

## Security review

No new runtime I/O, network access, or trust boundary. The test hashes two repository fixtures using the existing `sha2` dependency; the pin runs locally and deterministically.

## Documentation and operations

The classifier comment, fetch architecture note, and M069 closure statement now match the code. The test extends `tests/web_fetch_integration.rs`; no new suite or test-inventory update is needed. Operators have no new action. A deliberate fixture change must update all three pins and explain why the measurement input changed.

## Deviations

M069's closed criterion-1 cost sentence was corrected in place, as WP3 requires. This textual correction does not reopen M069; its acceptance matrix, candidate, and recommendation were left unchanged. The retained live evidence was not inspected and is recorded as unverified rather than recreated or inferred.

## Known limitations

The retained M069 live evidence under `~/eggsearch-evidence/2026-12-01/m069/` was not opened in
this cycle, so the twelve probes and `six-page-record.json` remain a dated observation and every
claim resting on them is unverified. The local fixture pins and the integration test do not depend
on that evidence. The extraction predicate's rule, constants, and thresholds are unchanged, so this
corrective corrects a description rather than a behavior.

## Unresolved findings by severity

- Critical: none.
- High: none.
- Medium: none.
- Low: the retained M069 live-evidence contents remain unverified because they were not opened in this cycle. The local fixture pins and tests do not depend on that evidence.

## Roadmap disposition

M072's implementation evidence is complete. The roadmap status promotion landed with M073's registry promotion in the closure commit: the agentic-retrieval-integrity roadmap row reads `closed` and links `plans/closure/agentic-retrieval-integrity/072-status.md`.

## Registry updates

The M072 roadmap and registry promotions landed with M073's registry promotion; the registry milestone row links this record at `plans/closure/agentic-retrieval-integrity/072-status.md`.

## Recommendation

Accept M072 as closed on merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`, with the merged-candidate aggregate gate recorded above.

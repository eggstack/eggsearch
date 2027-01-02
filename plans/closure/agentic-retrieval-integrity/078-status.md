# M078 — Anubis Solve Wall-Clock Budget and Projection Truth — Closure Evidence

Status: closed
Date: 2026-12-09

Source plan: plans/implementation/agentic-retrieval-integrity/078-anubis-solve-wall-clock-and-projection-truth.md

Roadmap: plans/subsystems/agentic-retrieval-integrity-roadmap.md M078 (not edited by this worker)

## Exact implementation candidate

Implementation commit: a3cdbb8246ab28469388eadfa7837afeb56bb20e on feat/m078-impl; parent 56f5c391effe2aff8dda0c14a442af4e82517558.

The release binary was built from the parent plus the seven-file implementation patch. The patch SHA-256 was 8f72f7d3f10d8baaeba9494188e3ea635fe8d1616db661f03b8305448ce96980; the committed parent-to-candidate patch has the same digest. The candidate reports eggsearch 0.4.5. Rust 1.89.0 was used with --locked.

## Executive finding

The default Anubis solve ceiling is now 20,000 ms, still capped by the 15,000 ms request deadline. CANDIDATE_NANOS is recalibrated to 353 ns from five cold release measurements. The difficulty-6 pre-flight projection is 5,922 ms. The solver methods, difficulty/attempt/cookie defaults, M021 attempt split, and fetch path are unchanged. The stale configuration and Startpage/parser passages are corrected.

Five fresh-process Startpage searches on the exact candidate all returned five results and recorded solver candidates and wall time. The same-process warm repeat returned five results, increased cookie_hits by one, and did not increment solves_attempted.

## Calibration and exact-candidate measurements

The first five cold calibration probes, retained before the final projection-constant edit, measured:

| Probe | Candidates | Solver ms | Results |
|---|---:|---:|---:|
| m078-stdio-sp-1 | 29,608,149 | 10,695 | 5 |
| m078-stdio-sp-2 | 6,304,852 | 2,206 | 5 |
| m078-stdio-sp-3 | 8,016,342 | 2,793 | 5 |
| m078-stdio-sp-4 | 12,613,856 | 4,404 | 5 |
| m078-stdio-sp-5 | 29,801,080 | 10,306 | 5 |

Total: 86,344,279 candidates in 30,404 ms, or 352.13 ns/candidate; rounded up to 353. The observed mean solve time was 6,080.8 ms. The 5,922 ms projection is 2.6% below that measured mean, within the 25% criterion.

The exact-candidate five-process re-trial measured:

| Probe | Candidates | Solver ms | Results |
|---|---:|---:|---:|
| m078-final-release-sp-1 | 20,652,060 | 7,304 | 5 |
| m078-final-release-sp-2 | 17,019,385 | 5,957 | 5 |
| m078-final-release-sp-3 | 903,490 | 315 | 5 |
| m078-final-release-sp-4 | 6,538,247 | 2,290 | 5 |
| m078-final-release-sp-5 | 4,200,663 | 1,448 | 5 |

All five were cold solves with one successful solve and no provider failure. Their aggregate rate was 351.10 ns/candidate. The challenge sizes varied across probes; the five-probe calibration batch above remains the difficulty-6 projection comparison. The additional final projection check returned five results and recorded 6,264,358 candidates in 2,175 ms while the difficulty-6 projection remained 5,922 ms.

Probe m078-final-release-sp-5 also performed a distinct-query warm search in the same process: five results in 427 ms; warm deltas were solves_attempted +0, cookie_hits +1, cookie_misses +0.

The exact-candidate records identify date 2026-12-09, version eggsearch 0.4.5, direct route class, source parent, and patch digest. Retained files:

- ~/eggsearch-evidence/2026-12-09/m078/m078-stdio-sp-1.json through m078-stdio-sp-5.json (calibration batch)
- ~/eggsearch-evidence/2026-12-09/m078/m078-final-release-sp-1.json through m078-final-release-sp-5.json (exact-candidate re-trial; warm repeat is in probe 5)
- ~/eggsearch-evidence/2026-12-09/m078/m078-release-projection-check.json (final calibrated projection smoke)

## Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Five cold Startpage searches on release candidate return results at least 4/5 with solver telemetry | Exact-candidate probes m078-final-release-sp-1 through -5; each reports five results, candidates, and solver ms | Pass, 5/5 |
| Warm repeat reuses pass cookie without another solve | m078-final-release-sp-5.json, warm_deltas | Pass: cookie_hits +1, solves_attempted +0 |
| Difficulty-6 projection is within 25% of measured solve wall time | Five calibration probes total 86,344,279 candidates / 30,404 ms; projected 5,922 ms versus 6,080.8 ms mean | Pass: 2.6% difference |
| Documented defaults agree with code; docs snippet guard passes | src/core/config/challenge.rs:25-26,87-88; tests/config_validation.rs:9-16; docs/config.md:295-306; architecture/engines.md:350-360,485-489 | Pass |
| Canonical make check and planning-control updates | Integration-owned gate and documents | Met; GATE_EXIT: 0 on the merged tree, and the registry row, the roadmap status line, and this plan's header read closed |

## Production and compatibility evidence

- src/core/config/challenge.rs:25-26,87-88 changes only the default challenge timeout to 20,000 ms and documents that the request deadline still binds first.
- src/meta/challenge/anubis.rs:44-46 pins the measured 353 ns/candidate rate. src/meta/challenge/anubis_tests.rs:501-515 pins the difficulty-6 projection at 5,922 ms and refuses a 5,900 ms budget while admitting 6,000 ms.
- src/core/config/tests.rs:1268-1287 and tests/config_validation.rs:9-16 pin challenge defaults.
- docs/config.md:295-306 and architecture/engines.md:350-360,485-489 now match the shipped defaults and current Startpage parser.
- No wire shape, tool, provider, solver method, search timeout, attempt/difficulty/cookie default, M021 split, or fetch-path behavior changed.

## Verification executed

| Suite / check | Before | After / result |
|---|---:|---:|
| cargo test --locked --all-features --lib challenge | 209 | 210 passed |
| cargo test --locked --all-features --test config_validation | 110 | 111 passed |
| cargo test --locked --all-features --test docs_config_snippets | Not recorded | 3 passed |
| cargo test --locked --features mock --test web_fetch_integration | 170 passed, 1 ignored | 170 passed, 1 ignored |
| cargo test --locked --all-features --test mcp_schema_slimming | Not recorded | 33 passed |
| cargo clippy --locked --all-targets --all-features -- -D warnings | — | Passed, no warnings |
| RUSTUP_TOOLCHAIN=1.89.0 cargo build --release --locked | — | Passed |
| RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all --check; git diff --check | — | Passed |
| make check | — | GATE_EXIT: 0 on the merged tree; 103 test-binary invocations, 7,030 passed, 0 failed, 32 ignored, plus 4 feature-off parity tests. Log: `~/eggsearch-evidence/2026-12-09/gate-closing-m032-m034-m078-closed.log` |
| python3 packaging/check-planning-consistency.py | — | Passed (`planning-consistency: ok`) inside the canonical gate; the registry and roadmap rows were integration-owned and were edited by the integrating session |

MCP surface measurement on the merged tree: full tools/list 36,299 bytes, SHA-256 a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892, fingerprint b6efee129a80ac32; compact tools/list 21,734 bytes, fingerprint f32e9623e23dd93d; aggregate tool definitions 36,289 bytes; four search schemas 14,362 bytes; evidence-bundle definition 2,660 bytes. M078 made no tool surface change; the movement from the 34,050-byte M031 baseline belongs to M033 and is recorded in `plans/closure/mcp-tool-surface/033-status.md`.

## Limitations and integration boundary

- provider_status exposes fetch_proxy.route_class=direct; it did not separately expose a provider-specific egress route. The retained records report the observed direct route class and do not claim independent provider-egress qualification.
- The source plan's acceptance criterion 5 requires make check to exit 0 and the registry and roadmap to be updated. The integrating session ran the canonical gate on the merged tree (GATE_EXIT: 0) and flipped the registry row, the roadmap status line, and this plan's header to closed.
- The pre-change docs_config_snippets and mcp_schema_slimming counts were not captured, so only their post-change counts are reported.

## Recommendation

Close M078 on its recorded focused and exact-candidate evidence and the canonical gate: the merged tree exits 0 with the registry row, the roadmap status line, and this plan's header reading closed.

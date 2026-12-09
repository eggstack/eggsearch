# M038 — A Non-SERP 2xx Body Must Be Classified as Blocked, Not as a Structural Break: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`).
Plan: plans/implementation/mcp-tool-surface/038-non-serp-2xx-classified-as-blocked.md
Implementation: `5bf20c1` (M038, with M037, M039, M040, and M041). The commit carries all five milestones together on base `1613907`.
Evidence: focused suite results and the gate log at ~/eggsearch-evidence/2026-12-09/m038/; the capture attempt at ~/eggsearch-evidence/2026-12-09/m038/capture-attempt.json; the live re-takes `s_cve_only` and `sec_cve` in the same directory.

The M038 implementation closes the outcome-boundary residual the 2026-12-09 agent trial r12 found. A search engine that answers with a 2xx body that is not a result page used to reach the parser and was published as a structural break, which told a caller that the engine's markup had drifted when the engine had in fact served a non-result page. The shared scraper finalizer now asks one question of such a body: does it present the engine's result-page identity, that is, does the document title echo the requested query? A body that echoes the query keeps the structural-break outcome, so genuine markup drift is never reclassified. A body that does not is reported as blocked, and the reason names the deciding identity signal together with the bounded title and body fingerprint. The gate is one shared function, not a per-engine copy, so a second engine with the same shape needs no new classification logic. No result-container selector, outcome name, or warning code changes.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Result-page identity gate | The shared scraper finalizer computes one fingerprint from the document title and the body digest and branches three ways: a present result container with no parseable row stays a structural break; a missing container on a body that echoes the query stays a structural break; a missing container on a body that does not echo the query is blocked. The blocked reason names the missing container, the identity signal, and the fingerprint. | src/meta/engines/mod.rs |
| WP2 — Query threaded through the shared path | The five keyless scrapers parse with the query, and the shared blocked-rendering path re-parses a challenge page with the same query, so the identity gate covers the browser-rendered path and the plain-fetch path with one implementation. The test harness parses with the query as well. | src/meta/engines/render.rs; src/meta/engines/brave.rs; src/meta/engines/duckduckgo.rs; src/meta/engines/mojeek.rs; src/meta/engines/startpage.rs; src/meta/engines/yahoo.rs; src/meta/engines/test_harness.rs |
| WP3 — Fixture and conformance | A held Brave interstitial fixture reports blocked and names the deciding identity signal, and the held genuine-drift fixture still reports the structural break with the missing container and the digest. The fixture provenance is recorded beside the other engine fixtures. | tests/engine_parse_conformance.rs; tests/fixtures/engines/brave/interstitial.html; tests/fixtures/engines/README.md |
| WP4 — Verification and record | The focused suites, the capture attempt record, the live re-takes, the plan status, the registry row, the addendum row, and this record move together. | plans/closure/mcp-tool-surface/038-status.md; plans/registry.md; plans/subsystems/mcp-tool-surface-corrective-addendum.md |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | A held 2xx interstitial fixture for `brave` classifies as `blocked`, and the reason names the deciding identity signal. | Met by `brave_interstitial_fixture_reports_blocked` in tests/engine_parse_conformance.rs: the test parses the held fixture and asserts the blocked outcome, the engine id, the non-result-page wording, the identity-signal wording, the observed title, and the bounded fingerprint. |
| 2 | A held genuine-drift fixture for the same engine still classifies as `parse_error` with the missing container and digest. | Met by `seeded_drift_reports_parse_failed` in tests/engine_parse_conformance.rs: the drift fixture still reports the structural break, and the reason carries the missing container and the fingerprint. |
| 3 | No engine's result-container selector changed, and no new outcome name or warning code was introduced. | Met by `finalize_scrape` in src/meta/engines/mod.rs: the gate reuses the existing blocked outcome and the existing structural-break outcome, adds no outcome name and no warning code, and leaves every scraper's result-container selector untouched; the engine parse library suite covers the five scrapers and is re-counted at closure. |
| 4 | The classification is shared code, not a per-engine copy. | Met by `finalize_scrape` in src/meta/engines/mod.rs: the identity decision is one shared function reached by every scraper through the shared render path, and the five scrapers only thread the query. |
| 5 | `tools/list` is unchanged, all nine tools advertised. | Met by `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in tests/mcp_tool_contract.rs: the pinned surface figures are enforced against the current advertisement, and M038 changed no advertised text. |
| 6 | The canonical gate exits 0, and the closure record, registry row, and addendum row read `closed`. | Met by the gate log at ~/eggsearch-evidence/2026-12-09/m038/gate.log with `GATE_EXIT: 0`, and by the plan, registry row, and addendum row reading `closed`. |

## Deviations from the plan wording

Two things are recorded rather than silently absorbed.

1. **The 2xx body was not captured from this host, so the fixture is a reconstruction.** The plan's capture-first work package required the upstream body to be retained before the classifier was written. Every request shape from this host — the landing page without a query, the search path with and without a query, the request with a browser agent and language headers, a two-hundred-and-forty request loop, the built binary, and the server-side reader — was answered with HTTP 429 and a body titled `Brave Search`. No 2xx body was obtainable, so the capture attempt is retained as unverified at ~/eggsearch-evidence/2026-12-09/m038/capture-attempt.json with every request shape enumerated, and the two retained 429 bodies are kept beside it. The fixture is a title-faithful reconstruction, never labelled as captured, and it follows the precedent the repository already sets with the startpage blocked-search fixture, whose title and digest were observed but whose body was not captured. The fixture provenance row in the engine fixture readme records the reconstruction.
2. **The identity gate lives in the shared scraper finalizer, not in the response reader.** The plan's expected production change placed the gate on the 2xx read path. The delivered gate is inside the one function every scraper calls, which needs no second document parse on the fetch path, covers the browser-rendered path as well, and keeps the decision next to the other outcome decisions. The code-proven root cause the plan identified is unchanged: the 2xx read path returns every body before classification runs, and the finalizer is the first place that sees the parsed document.

## Measured surface

The advertised surface is measured on the compiled candidate. The full-preset, full-schema advertisement is 36,294 bytes with digest `5ad362f329dfe04de315bfb7377c9019fd33ed3904a265f949423f1f74588801`, the advertisement fingerprint is `301a60a24579e937`, the search-surface total is 14,357 bytes, the sum over all tool definitions is 36,284 bytes, and the compact advertisement is 21,734 bytes with fingerprint `f32e9623e23dd93d`. The baseline advertisement at `1613907` was 36,299 bytes with digest `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892` and fingerprint `b6efee129a80ac32`, so this milestone set moved the advertised surface by -5 bytes. The raw `tools/list` array captured over `mcp stdio` is 36,297 bytes with digest `480834573d7ffb2070cf95246af085096950ab4afda2def9b7878d004cb34aa4`; the baseline capture of the same array is 36,302 bytes with digest `83a9ccbba253de61d369b535752c1d0e7df94d23e717f5b6a49ed90014fc1f3c`. M038 changed no advertised property name, description, or schema, so this milestone contributes nothing to that movement; the figures are the ones the companion milestones moved in the same tree.

## Test inventory

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| engine_parse_conformance | 7 passed | 8 passed | +1 held interstitial fixture reports blocked |
| engines (library) | 616 passed | 617 passed | +1 the identity gate is covered inside the scraper suite |
| tool_surface_live | 1 passed | 1 passed | 0 the pinned M029 baseline delta was re-measured for the -5-byte advertised-surface move (-41_795 definition bytes, -10_449 estimated tokens) |

The repository-wide counts move with that one addition: the `--all-features` library run lists 4,081 unit tests and passes with 0 failed.

## Gate result

The canonical gate passed on this candidate.

- Command: `RUSTUP_TOOLCHAIN=1.89.0 make check` from the project root, on the CI-pinned toolchain.
- Result: `GATE_EXIT: 0`.
- Log: ~/eggsearch-evidence/2026-12-09/m038/gate.log.
- `python3 packaging/check-planning-consistency.py` reports `planning-consistency: ok` on the same tree.
- Environment note: the gate ran with the gitignored vendored `.opencode/node_modules` tree moved aside, because the `docs_links` guard walks the working tree and otherwise trips over a vendored package README. The tree was restored after the run.

## Residuals

- The corrective change set is commit `5bf20c1` on base `1613907`, which carries M037, M038, M039, M040, and M041 together; this record, the probe files, and the gate log name that base so the verified tree is identifiable.
- The upstream 2xx body is unverified from this host. The rule is code-proven and fixture-proven; the upstream body that motivated it was not reproducible here, so the capture stays open and is recorded as unverified rather than as evidence.
- The identity gate depends on the document title. An upstream page that echoes the query in its title but is not a result page keeps the structural-break outcome, which is the conservative direction: a genuine drift is never reported as a block.
- The raw challenge markers stay status-gated by design. They are not consulted on a 2xx body, because a normal result page's locale bundle can embed the same strings.
- M009, M013, M025, M026, M028, and M034 keep their closure verdicts. This milestone corrects an outcome boundary and reopens none of them.

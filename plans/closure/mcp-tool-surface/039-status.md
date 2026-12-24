# M039 — Security Identifier Resolution and KEV Disclosure Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`).
Plan: plans/implementation/mcp-tool-surface/039-security-identifier-resolution-and-kev-disclosure-truth.md
Implementation: `5bf20c1` (M039, with M037, M038, M040, and M041). The commit carries all five milestones together on base `1613907`.
Evidence: focused suite results, the gate log, and the live re-takes `s_ghsa_lower2`, `s_ghsa_upper`, `s_kev_off`, and `s_kev_on` at ~/eggsearch-evidence/2026-12-09/m039/.

The M039 implementation closes the identifier-resolution and disclosure residual the 2026-12-09 agent trial r12 found. An advisory identifier is no longer forced into one spelling before the lookup: the provider receives the spelling the caller supplied, and the upstream-served spelling is the bounded fallback when that misses, so a record OSV serves under `GHSA-jfh8-c2jp-5v3q` is now reachable by the caller instead of returning nothing. The published identifier carries the spelling that resolved, and the caller's spelling travels beside it when the two differ. A `query_kind` that said `cve` for a GHSA-only query now names the kind the caller supplied. A vulnerability summary that reports `kev: null` now names the cause beside it, so "not requested" is distinguishable from "the lookup failed". An identifier that resolves to nothing is reported by a warning that names the identifier and the upstream outcome instead of only `severity_unavailable`. No tool, alias, argument, provider, default, or warning-code vocabulary changes.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Identifier spelling | The canonical advisory spelling is derived in one place: a `GHSA-` prefix with a lowercase body, and uppercase for every other scheme. The normalisers and the OSV query parser return that canonical form. The advisory lookup tries the supplied spelling first and retries the canonical spelling on a miss, bounded by the remaining timeout. The advisory plan sends the caller's spelling when one was recorded and the canonical spelling otherwise. | src/core/security.rs; src/meta/engines/osv.rs; src/meta/security_search.rs |
| WP2 — Miss disclosure | A new warning code names an identifier that resolved to nothing. The advisory loop records each miss with its upstream outcome and emits one warning per identifier. | src/core/warning.rs; src/core/warning/prefixes.rs; src/meta/security_search.rs; tests/security_workflow.rs |
| WP3 — `query_kind` | The query-kind classifier derives the kind from the identifier the caller supplied and now has distinct GHSA, OSV, and RustSec kinds. | src/core/security.rs; src/core/security_tests.rs |
| WP4 — KEV cause | The vulnerability summary keeps `kev` and gains a sibling `kev_status` that names why a `null` was published. The vocabulary is derived from the code by a guard that fails when a variant is added without a documentation update. | src/core/security.rs; src/meta/security_search.rs; tests/static_guards.rs; docs/tool-matrix.md; docs/agent-workflows.md |
| WP5 — Verification and record | The focused suites, the advertised-surface measurement, the live re-takes, the plan status, the registry row, the addendum row, and this record move together. | plans/closure/mcp-tool-surface/039-status.md; plans/registry.md; plans/subsystems/mcp-tool-surface-corrective-addendum.md |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | `security_search` with `ghsa_id: "GHSA-jfh8-c2jp-5v3q"` returns the advisory that `GET /v1/vulns/GHSA-jfh8-c2jp-5v3q` serves, and publishes the spelling that resolved. | Met by `a_ghsa_identifier_reaches_the_provider_under_the_callers_spelling` in tests/security_workflow.rs: the advisory provider receives the caller's spelling, and the published identifier carries the canonical spelling with the caller's spelling beside it. |
| 2 | `security_search` with the uppercase spelling also returns it, via the documented fallback. | Met by `lookup_by_id` in src/meta/engines/osv.rs: the supplied spelling is tried first and the canonical spelling is the bounded fallback inside the same lookup budget. Met by `canonical_advisory_id_serves_the_upstream_spelling` in src/core/security_tests.rs: the canonical form of the uppercase spelling is the upstream-served form. |
| 3 | An identifier that misses under every spelling emits a warning naming the identifier and the upstream outcome, and is not reported only as `severity_unavailable`. | Met by `an_identifier_that_resolves_to_nothing_names_itself` in tests/security_workflow.rs: the miss publishes a warning that names the identifier and the upstream outcome. |
| 4 | A GHSA-only query reports a `query_kind` that names a GHSA, not a CVE; the existing CVE, package, CWE, and API cases keep their current kinds. | Met by `the_query_kind_names_the_supplied_identifier_kind` in src/core/security_tests.rs: the classifier returns the GHSA kind for a GHSA-only identifier and keeps the CVE, package, CWE, and API kinds. |
| 5 | `kev` stays `true`/`false` where it is today, and every `null` carries a cause from the documented vocabulary; the vocabulary is guarded against drift from the code. | Met by `a_null_kev_carries_its_cause` in tests/security_workflow.rs: a requested enrichment with no CVE-shaped identifier publishes `kev_status: "no_cve_identifier"` and leaves `kev` null. Met by `a_kev_request_without_a_cve_identifier_names_that_cause` in tests/security_workflow.rs: the same cause is published for the requested case. Met by `tool_matrix_names_every_kev_status_value` in tests/static_guards.rs: the guard derives the vocabulary from the source enum, compares it with the serialized vocabulary, and requires every value in both documentation files. |
| 6 | `tools/list` is unchanged; `make check` exits 0; the closure record, registry row, and addendum row read `closed`. | Met by `descriptions_stay_within_size_budget` in tests/mcp_tool_contract.rs: the pinned advertisement is unchanged by this milestone, and the measured figures are recorded below. The gate log is retained at ~/eggsearch-evidence/2026-12-09/m039/gate.log. |

## Deviations from the plan wording

Five things are recorded rather than silently absorbed.

1. **The canonical spelling is the upstream-served spelling, not a second normalisation.** The plan asked the normaliser to be kept and the assumption that the normalised form is the only queryable one to be dropped. The delivered normaliser returns the spelling the upstream actually serves: a `GHSA-` prefix with a lowercase body, and uppercase for every other scheme. The measurement is recorded below, and every other scheme keeps the behaviour it had.
2. **The published spelling field is `caller_spelling`, not `resolved_spelling`.** The canonical `value` already is the spelling that resolved, so a second field carrying it would be a second truth channel. The additive field carries the caller's spelling and is absent when the caller already used the canonical form.
3. **The upstream bodies were not pinned as fixtures.** The plan's WP1 asked for the retained upstream artifacts to become fixtures. The delivered coverage is hermetic instead: a recording advisory engine captures the spelling the provider received, and the upstream case behaviour is established by the live measurement recorded below and by the live re-takes. The retained artifacts are the live evidence, not test fixtures.
4. **Two modules were split because the guard-enforced ratchet forbids growing them.** `src/core/security.rs` and `src/meta/security_search.rs` both carried a frozen ratchet ceiling, and this milestone's additions pushed them past it. The inline test block of each moved to a sibling file with the module path unchanged, following the pattern the repository already uses for the startpage, Anubis, local-backend, and fetch-client test modules. Both ratchet ceilings were lowered, not raised, and the ownership table in `architecture/maintenance.md` records the new locations.
5. **Pre-existing expectations that encoded the uppercase GHSA form were updated.** The upstream-served spelling is the lowercase form, so the normaliser, the identifier parser, the OSV query parser, and two behavioural suites now expect it. That is the behaviour change the milestone exists to make; the affected assertions are the normaliser, the identifier-list, the OSV query, the security-context, and the corpus assertions.

## Measured identifier behaviour

The upstream case behaviour was measured against the public OSV direct-lookup endpoint on 2026-12-09, with no credentials. The record the trial could reach by CVE was probed under four spellings:

| Identifier | OSV direct lookup | GitHub advisory API |
|---|---|---|
| `GHSA-jfh8-c2jp-5v3q` | 200 | 200 |
| `ghsa-jfh8-c2jp-5v3q` | 404 | 200 |
| `GHSA-JFH8-C2JP-5V3Q` | 404 | 200 |
| `ghsa-JFH8-C2JP-5V3Q` | 404 | 200 |
| `CVE-2021-44228` | 200 | — |
| `cve-2021-44228` | 404 | — |

Nine further real GHSA identifiers behaved identically to the first row, so the case sensitivity is the endpoint's behaviour and not a single-record exception; the plan's first stop condition therefore did not fire. The direct-lookup path is case-sensitive, the GitHub advisory path is not, and the CVE scheme keeps the uppercase form.

## Measured surface

The advertised surface is measured on the compiled candidate. The full-preset, full-schema advertisement is 36,294 bytes with digest `5ad362f329dfe04de315bfb7377c9019fd33ed3904a265f949423f1f74588801`, the advertisement fingerprint is `301a60a24579e937`, the search-surface total is 14,357 bytes, the sum over all tool definitions is 36,284 bytes, and the compact advertisement is 21,734 bytes with fingerprint `f32e9623e23dd93d`. The baseline advertisement at `1613907` was 36,299 bytes with digest `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892` and fingerprint `b6efee129a80ac32`, so this milestone set moved the advertised surface by -5 bytes. The raw `tools/list` array captured over `mcp stdio` is 36,297 bytes with digest `480834573d7ffb2070cf95246af085096950ab4afda2def9b7878d004cb34aa4`; the baseline capture of the same array is 36,302 bytes with digest `83a9ccbba253de61d369b535752c1d0e7df94d23e717f5b6a49ed90014fc1f3c`. M039 changed no advertised property name, description, or schema, so this milestone contributes nothing to that movement; the figures are the ones the companion milestones moved in the same tree.

## Test inventory

| Suite | Before | After | Delta |
|---|---:|---:|---:|
| security_workflow | 24 passed | 28 passed | +4 the caller's spelling reaches the provider, a miss names itself, and the two KEV causes are published |
| core::security (library) | 4,077 passed | 4,081 passed | +4 the canonical spelling, the caller's spelling, and the query-kind label |
| static_guards | 75 passed | 76 passed | +1 the KEV-status vocabulary guard |
| tool_surface_live | 1 passed | 1 passed | 0 the pinned M029 baseline delta was re-measured for the -5-byte advertised-surface move (-41_795 definition bytes, -10_449 estimated tokens) |

The repository-wide counts move with those additions: the `--all-features` run lists 4,081 library unit tests and the all-features integration binaries pass with 0 failed.

## Gate result

The canonical gate passed on this candidate.

- Command: `RUSTUP_TOOLCHAIN=1.89.0 make check` from the project root, on the CI-pinned toolchain.
- Result: `GATE_EXIT: 0`.
- Log: ~/eggsearch-evidence/2026-12-09/m039/gate.log.
- `python3 packaging/check-planning-consistency.py` reports `planning-consistency: ok` on the same tree.
- Environment note: the gate ran with the gitignored vendored `.opencode/node_modules` tree moved aside, because the `docs_links` guard walks the working tree and otherwise trips over a vendored package README. The tree was restored after the run.

## Residuals

- The corrective change set is commit `5bf20c1` on base `1613907`, which carries M037, M038, M039, M040, and M041 together; this record, the probe files, and the gate log name that base so the verified tree is identifiable.
- The canonical GHSA spelling is what the OSV direct-lookup endpoint serves today. A future upstream change to that endpoint's case handling would change which spelling resolves; the fallback covers the direction that matters, because the supplied spelling is always tried first.
- The caller's spelling is bounded and sanitized before publication, so a very long or control-character-bearing spelling is published in its cleaned form rather than verbatim.
- The KEV cause vocabulary distinguishes not requested, no CVE-shaped identifier, lookup did not run, and lookup failed. It does not distinguish one failure cause from another inside the fourth case; the per-provider attempt record keeps that detail.
- M023, M024, and M026 keep their closure verdicts. This milestone corrects a different identifier defect and reopens none of them.

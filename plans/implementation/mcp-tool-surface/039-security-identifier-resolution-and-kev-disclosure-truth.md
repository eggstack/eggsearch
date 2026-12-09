# M039 — Security Identifier Resolution and KEV Disclosure Truth

Status: closed
Date: 2026-12-09
Owner: `security_search` identifier resolution (GHSA case handling), the `query_kind` label, and why a vulnerability summary reports `kev: null`
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree, binary `target/debug/eggsearch`
Predecessor (closed, not reopened): M023 (KEV enrichment identifier union), M024 (empty-state truth), M026. This plan corrects a different identifier defect from the one M023 fixed; it does not reopen M023.
Registered by the 2026-12-09 agent trial r12 against `1613907`, retained at `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`. Probe ids: `s_ghsa_only`, `s_ghsa_lower2`, `s_ghsa_upper`, `s_cve_only`, `sec_cve`, `s_kev_off`, `s_kev_on`, `s_kev_include`. Upstream artifacts under `upstream/` in the same directory.

Why `ready`: the resolution defect is proven end to end (source normaliser, upstream response, MCP payload), and the KEV disclosure defect is a missing field on an object that already exists. Neither needs a product decision, and neither adds a tool, argument, or provider.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M039.

## Long-term requirements

- `plans/000-long-term-specification.md` §§2, 4: an identifier the tool accepted must resolve to what its upstream actually serves, and a security tool must never leave a consumer unable to tell "not listed" from "not checked".
- `plans/001-terminology-and-domain-model.md` §§1, 3: a field named for a kind names that kind. One identifier, one spelling.
- `plans/003-planning-process.md` §§2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): OSV, NVD, and CISA KEV are structured advisory sources; their identifier semantics are the contract.
- ADR-0016 (Unified Fetch Discovery and Legacy Alias Compatibility): response-shape compatibility constrains the fix to additive fields.
- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): no surface change.

## Primary class

Invariant. Two accepted requests resolve to nothing they should resolve to, and one field cannot be read unambiguously.

## Current implementation evidence at `1613907`

### A1 — a GHSA identifier is uppercased before the lookup, and OSV serves the record only in lowercase

`src/meta/engines/osv.rs:41`, `:44`, and `:47` build `OsvQuery::ById(cap[1].to_uppercase())` for every identifier class, and `:281` queries `{DEFAULT_BASE_URL}/vulns/{vuln_id}` — the direct-lookup endpoint, where the id is path content and therefore case-sensitive. `src/core/security.rs:430-476` uppercases the same identifiers a second time, and `:1764` pins the result: `assert_eq!(normalize_osv(id), id.to_uppercase())`.

Upstream, for the advisory the same probes retrieve by CVE:

```
GET https://api.osv.dev/v1/vulns/GHSA-jfh8-c2jp-5v3q  -> 200  (record returned)
GET https://api.osv.dev/v1/vulns/GHSA-JFH8-C2JP-5V3Q  -> 404  {"code":5,"message":"Vulnerability not found"}
```

Both artifacts are retained as `upstream/osv_lower.json` and `upstream/osv_upper.json`.

At the MCP boundary, probes `s_ghsa_lower2` (`ghsa_id: "GHSA-jfh8-c2jp-5v3q"`) and `s_ghsa_upper` (`ghsa_id: "GHSA-JFH8-C2JP-5V3Q"`) both returned `vulnerabilities: []` and both published `resolved_identifiers.ghsa_ids: ["GHSA-JFH8-C2JP-5V3Q"]` — the caller's lowercase spelling is not preserved, and the uppercased spelling is the one OSV rejects. Probe `s_cve_only` returns the same advisory with `ghsa_ids: ["GHSA-JFH8-C2JP-5V3Q"]` and `osv_ids: ["CVE-2021-44228"]`, so the record is reachable by CVE and unreachable by GHSA.

The only warning either GHSA probe published about the miss was `severity_unavailable: no returned vulnerability carries severity data`. No warning names the identifier, the spelling, or the upstream status.

### A2 — `query_kind` reports the wrong kind

Probe `s_ghsa_only` (`ghsa_id` only) published `security_context.query_kind: "cve"` with `identifiers: [{kind: "g_h_s_a", value: "GHSA-JFH8-C2JP-5V3Q", confidence: "exact"}]`. The same object therefore states the identifier is a GHSA and that the query kind is a CVE. `classify_query_kind` (`src/core/security.rs:485`) is the decision point.

### A3 — `kev: null` publishes no reason

`vulnerability_kev_status` (`src/meta/security_search.rs:52-73`) returns `None` for four distinct causes: the vulnerability carries no CVE-shaped identifier at all (`has_cve == false`), the lookup failed (`failed_ids.contains(id)`), the lookup never ran (`!completed_ids.contains(id)`), and the enrichment was never requested. The summary object publishes only `kev: null`; no sibling field and no warning names which cause applies.

Probes:

| Probe | Request | `vulnerability_summaries[0].kev` | KEV warning |
|---|---|---|---|
| `s_kev_off` | `cve_id`, `include_kev: false` | `null` | none |
| `s_kev_on` | `cve_id`, `include_kev: true` | `true` | `kev_match: 1 CVE(s) found in CISA KEV catalog` |
| `s_kev_include` | `cve_id`, `include: ["kev"]` | `true` | `kev_match: 1 CVE(s) found in CISA KEV catalog` |
| `sec_cve` | `cve_id` + `query`, no KEV request | `null` | none |

The KEV feed is reachable and the CVE is in it: `upstream/kev.json` is the CISA feed as served that session, 1,819 entries, `CVE-2021-44228` present. So `null` cannot be read as "not in the catalog", and `s_kev_off` shows it is published with no explanation at all. An agent that reads only `vulnerability_summaries[].kev` cannot tell the default (not requested) from a failed lookup.

## Objective

1. Resolve a security identifier under the spelling the caller supplied, and fall back to the normalized spelling only when the supplied one misses; publish which spelling resolved.
2. When an identifier the tool accepted resolves to nothing, publish a warning naming the identifier and the upstream outcome instead of leaving only `severity_unavailable`.
3. Report `query_kind` from the identifier kind actually supplied.
4. Publish why a vulnerability summary's `kev` is `null`, distinguishing "not requested", "no CVE identifier", "lookup did not run", and "lookup failed", without changing the `true`/`false` meanings.

## Non-goals

- Do not change the bundled catalog, the OSV/NVD/KEV provider set, or the default privilege of KEV enrichment.
- Do not make KEV enrichment unconditional; the request-scoped opt-in stays.
- Do not add an identifier kind, an argument, a tool, or a provider.
- Do not change `resolved_identifiers` shape beyond what WP1 requires; if a new field is needed it is additive and documented.
- Do not reopen M023, M024, or M026.

## Options considered

- **Try the supplied spelling first, then the normalized spelling (chosen).** It resolves the records OSV serves in lowercase without losing the records it serves in uppercase, and it makes the caller's spelling authoritative at the boundary.
- **Stop uppercasing identifiers (rejected).** Most GHSA records are served uppercased; dropping the normalization trades one class of miss for another.
- **Try both spellings in parallel and take the first hit (rejected as the default).** It doubles advisory-provider operations inside a budget M021 already shows is tight; sequential retry costs one extra operation only on a miss.
- **Publish a KEV cause field beside `kev` (chosen).** It keeps `kev` tri-state and adds a bounded reason instead of a second truth channel.
- **Reuse an existing warning for the identifier miss (chosen where one fits).** A new `WarningCode` is allowed only if no existing code names an identifier that resolved to nothing.

## Invariants that cannot regress

- `kev: true` and `kev: false` keep their meanings; only the `null` case gains a reason.
- `resolved_identifiers` continues to report every identifier the caller supplied, with `confidence` and `kind`.
- A CVE, OSV, or RustSec identifier that resolved before still resolves.
- The advisory operation budget is respected; a fallback lookup is subject to the same ceiling.
- No advertised tool, argument, provider, or default moves.

## Expected production changes

- `src/meta/engines/osv.rs`: stop forcing the uppercased id as the only attempt; try the supplied spelling, and retry the normalized spelling on a not-found outcome. Keep the case-modified form for identifiers where the upstream requires it.
- `src/core/security.rs`: keep the normalizer, drop the assumption that the normalized form is the only queryable one, and correct `classify_query_kind` for a GHSA-only query.
- `src/meta/security_search.rs`: publish the KEV cause beside `kev`, and emit an identifier-miss warning naming the identifier and the upstream outcome.
- `docs/tool-matrix.md`, `docs/agent-workflows.md`: state the spelling rule and the KEV reason vocabulary.

## Migration and compatibility

Additive. `kev` keeps its type and its `true`/`false` values; the reason is a sibling. An identifier that previously resolved uppercased still resolves. The one behavioural change is that a lowercase GHSA now resolves instead of returning nothing, which is the correction.

## Ordered work packages

1. **WP1 — Identifier spelling.** Query the supplied spelling, retry the normalized spelling on a miss, publish the resolved spelling, and pin both cases with the retained upstream artifacts as fixtures.
2. **WP2 — Miss disclosure.** Emit a warning naming the identifier and the upstream outcome when every spelling misses, and keep `severity_unavailable` for its own condition.
3. **WP3 — `query_kind`.** Derive the kind from the supplied identifier and cover GHSA, OSV, RustSec, CWE, package, and API query kinds.
4. **WP4 — KEV cause.** Publish the `null` cause for all four states, cover them in one table-driven test, and update the two docs.
5. **WP5 — Verification and record.** Run the focused suites, re-run the four KEV probes and the two GHSA probes live, and write the closure record, registry row, and addendum row.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test provider_capability_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test dispatch_fault_injection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: required. Re-run `s_ghsa_lower2`, `s_ghsa_upper`, `s_kev_off`, and `s_kev_on`, and retain them under `~/eggsearch-evidence/<date>/m039/` beside their `trial-r12` baselines.

## Static guards and docs to update

- `tests/provider_capability_contract.rs` owns the native-advisory capability claims.
- `tests/security_workflow.rs` owns KEV and identifier behaviour.
- `src/core/security.rs` unit tests own the normalizer; `:1764`'s assertion that the normalized form is the only form moves with WP1.
- `docs/tool-matrix.md` and `docs/agent-workflows.md` rows for `security_search`.
- `docs/test-inventory.md` only if a suite count changes.

## Acceptance criteria

1. `security_search` with `ghsa_id: "GHSA-jfh8-c2jp-5v3q"` returns the advisory that `GET /v1/vulns/GHSA-jfh8-c2jp-5v3q` serves, and publishes the spelling that resolved.
2. `security_search` with the uppercase spelling also returns it, via the documented fallback.
3. An identifier that misses under every spelling emits a warning naming the identifier and the upstream outcome, and is not reported only as `severity_unavailable`.
4. A GHSA-only query reports a `query_kind` that names a GHSA, not a CVE; the existing CVE, package, CWE, and API cases keep their current kinds.
5. `kev` stays `true`/`false` where it is today, and every `null` carries a cause from the documented vocabulary; the vocabulary is guarded against drift from the code.
6. `tools/list` is unchanged; `make check` exits 0; the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If the OSV direct-lookup endpoint proves case-insensitive for the general GHSA population and the retained artifacts are a single-record exception, stop and record that; the fix would then belong upstream of this plan's premise.
- If a fallback lookup cannot be bounded by the existing advisory operation budget, stop and record the budget conflict rather than exceeding the ceiling.
- If publishing the KEV cause would require changing `kev`'s type or its `true`/`false` values, stop; the fix must stay additive.
- Do not add a warning code that duplicates an existing identifier-resolution warning.

## Required closure evidence

- Focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/<date>/m039/`.
- Live re-takes of `s_ghsa_lower2`, `s_ghsa_upper`, `s_kev_off`, and `s_kev_on` beside their `trial-r12` baselines.
- The upstream artifacts and their SHA-256 values.
- The advertised-surface measurement, unchanged.
- `plans/closure/mcp-tool-surface/039-status.md`, plus the registry and addendum updates.

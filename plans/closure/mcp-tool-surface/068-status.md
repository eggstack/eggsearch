# M068 Zero-Vulnerability security_search severity_unavailable Warning — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/068-security-search-zero-vulnerability-severity-warning.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M068

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M068.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. Recorded 2026-12-14 under Option B: `severity_unavailable` is emitted only when at least one vulnerability is returned and none carries severity (`!vulnerabilities.is_empty() && !vulnerabilities.iter().any(|v| v.severity.is_some())`); an empty vulnerability list emits no severity warning, while `advisory_not_found` and the retrieval warnings carry the empty-state explanation. Options A (keep the vacuous warning), C (suppress only identifier misses), and adding a new warning code were rejected in the plan Readiness and Options sections: a returned-set severity claim is meaningful only when a record exists, Option B preserves the non-empty no-severity warning, removes noise on identifier misses and genuinely empty queries, and adds no warning vocabulary. No tool, alias, argument, field, warning code, or advertised schema description changed.

## Defect

The before probes under `m068/before-*.json` showed `severity_unavailable` on zero-vulnerability results:

| Before probe | Vulnerabilities | Structured warning codes |
|---|---:|---|
| `before-security_search_ghsa_alias.json` (`GHSA-RXWQ-X6H5-X525`) | 0 | `provider_failed`, `provider_failed`, `generic_context_untrusted`, `advisory_not_found`, `severity_unavailable` |
| `before-security_search_query.json` (generic query) | 0 | `provider_failed`, `generic_context_untrusted`, `severity_unavailable` |
| `before-security_search_cve.json` (`CVE-2024-3094`) | 1 | `provider_failed`, `generic_context_untrusted` |
| `before-security_search_ghsa_lower.json` (lowercase GHSA spelling) | 1 | `request_deadline_exceeded`, `provider_failed`, `generic_context_untrusted` |

The warning text is `severity_unavailable: no returned vulnerability carries severity data`. The predicate `!vulnerabilities.iter().any(|v| v.severity.is_some())` in `src/meta/security_search.rs` is true for an empty list, so the two zero-vulnerability probes claimed unavailable severity beside an empty `vulnerabilities` array while another warning already explained the empty result. Existing docs (`docs/features.md`, `architecture/security.md`, `docs/agent-workflows.md`) and the pre-existing test `generic_only_search_without_severity_keeps_severity_warning` in `tests/security_workflow.rs` admitted both readings, and no test asserted the empty-list case.

## Change

1. `src/meta/security_search.rs`: the predicate is now `!vulnerabilities.is_empty() && !vulnerabilities.iter().any(|v| v.severity.is_some())`. A non-empty list with no severity still emits the same warning text; a non-empty list with at least one severity-bearing record never emits it; an empty list emits no `severity_unavailable`. The `advisory_not_found` path, retrieval warnings, vulnerability extraction, OSV/GHSA resolution, and severity parsing are unchanged.
2. Tests: `tests/security_workflow.rs` replaces the old empty-list warning test with `generic_only_search_with_zero_vulnerabilities_has_no_severity_warning`, adds `a_returned_vulnerability_without_severity_keeps_the_warning` for a non-empty vulnerability list with no severity, and extends `an_identifier_that_resolves_to_nothing_names_itself` to assert zero vulnerabilities, `advisory_not_found` present, and `severity_unavailable` absent. `tests/repo_workflow.rs` updates `security_search_returns_structured_response` to assert no `severity_unavailable` when no vulnerability is returned. The existing `identifier_default_routing_selects_osv_and_returns_advisory_summary` test continues to assert no `severity_unavailable` for a severity-bearing advisory.
3. Docs updated: `docs/features.md`, `architecture/security.md`, and `docs/agent-workflows.md` now state that `severity_unavailable` is emitted only when the returned vulnerability list is non-empty and no record carries severity; an empty list emits no severity warning and an identifier miss keeps its `advisory_not_found` warning.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The selected option is recorded unambiguously and the implementation matches it for all four matrix cases | The 2026-12-14 Readiness entry in the plan and the Decision authority above record Option B with its rationale; `src/meta/security_search.rs` uses the empty-guarded predicate; after probes cover identifier miss (0), generic query (0), and two one-vulnerability queries (1 each). Met by `generic_only_search_with_zero_vulnerabilities_has_no_severity_warning` and `a_returned_vulnerability_without_severity_keeps_the_warning` in `tests/security_workflow.rs`. Met by `security_search_returns_structured_response` in `tests/repo_workflow.rs`. |
| 2 | Empty-list identifier miss still reports `advisory_not_found` and does not falsely claim missing severity under Option B or C | `m068/after/after_security_search_ghsa_alias.json` has 0 vulnerabilities and structured codes `request_deadline_exceeded`, `provider_failed`, `provider_failed`, `provider_failed`, `generic_context_untrusted`, `advisory_not_found`, with no `severity_unavailable`; `an_identifier_that_resolves_to_nothing_names_itself` asserts the zero-list, `advisory_not_found`, and absent-severity-warning invariants. Met by `an_identifier_that_resolves_to_nothing_names_itself` in `tests/security_workflow.rs`. |
| 3 | Non-empty no-severity vulnerabilities still report `severity_unavailable` under every option; non-empty with severity never reports it | `a_returned_vulnerability_without_severity_keeps_the_warning` constructs a one-vulnerability result with no severity and asserts the warning is present; `identifier_default_routing_selects_osv_and_returns_advisory_summary` asserts a severity-bearing advisory emits no `severity_unavailable`; after probes `after_security_search_cve.json` and `after_security_search_ghsa_lower.json` each return 1 vulnerability and no `severity_unavailable`. Met by `a_returned_vulnerability_without_severity_keeps_the_warning` and `identifier_default_routing_selects_osv_and_returns_advisory_summary` in `tests/security_workflow.rs`. |
| 4 | Docs and tests agree with the selected option, and `make check` exits 0 | `docs/features.md`, `architecture/security.md`, and `docs/agent-workflows.md` state the non-empty rule and preserved `advisory_not_found`; the focused suites in `m068/focused.log` pass (`security_workflow` 31, `repo_workflow` 122), the targeted run in `m068/test-evidence.log` passes (3 tests), the full all-features run passes 7,224 tests (7,192 passed, 0 failed, 32 ignored), `python3 packaging/check-planning-consistency.py` reports `planning-consistency: ok`, and `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`. |

## After-probe

All after probes are under `m068/after/`.

| Probe | Vulnerabilities | Structured warning codes |
|---|---:|---|
| `after_security_search_ghsa_alias.json` | 0 | `request_deadline_exceeded`, `provider_failed`, `provider_failed`, `provider_failed`, `generic_context_untrusted`, `advisory_not_found` (no `severity_unavailable`) |
| `after_security_search_query.json` | 0 | `request_deadline_exceeded`, `generic_context_untrusted` (no `severity_unavailable`) |
| `after_security_search_cve.json` | 1 | `request_deadline_exceeded`, `provider_failed`, `generic_context_untrusted` (no `severity_unavailable`) |
| `after_security_search_ghsa_lower.json` | 1 | `provider_failed`, `generic_context_untrusted` (no `severity_unavailable`) |

The governance-relevant contract (zero-list no `severity_unavailable`, non-empty no-severity keeps it, non-empty with severity never emits it, identifier miss keeps `advisory_not_found`) is pinned by the tests above; live provider, timeout, and retrieval warning presence varies from run to run, which is why the after probe code lists differ in retrieval/provider entries from the before lists.

## Advertised surface

Zero advertised-surface change. M068 changes only the warning predicate and docs/tests; no tool description, property description, schema field, or argument changed. The shared measurement constants remain the combined M062–M069 values: serialized nine-tool array 37,502 bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), summed per-tool definitions 37,492 bytes, compact schema 22,111 bytes, four-search schema sum 15,044 bytes; full fingerprint `27712a21c74d9329`, compact fingerprint `46ab53bf0b084b9a`. The full all-features run covers the unchanged surface pins in `tests/mcp_schema_slimming.rs`, `tests/mcp_tool_contract.rs`, and `tests/static_guards.rs`.

## Mutation evidence

No mutation work package was defined by the M068 plan; no mutation claim is made for this milestone.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test security_workflow` | 31 passed, 0 failed |
| `cargo test --locked --all-features --test repo_workflow` | 122 passed, 0 failed |
| Targeted `cargo test --locked --all-features` M068 tests | 3 passed, 0 failed (`m068/test-evidence.log`) |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m068/focused.log`.

## Migration, security, and documentation

- Migration: a zero-vulnerability `security_search` response no longer carries the `severity_unavailable` warning; a non-empty list with no severity still carries it, and a non-empty list with at least one severity never does. All response fields, vulnerability records, `advisory_not_found` behavior, and the `structured_warnings` vocabulary are unchanged; no schema, argument, or advertised-surface change.
- Security: warning classification only; no change to untrusted input handling, network calls, file writes, trust, or sanitization. The `advisory_not_found` and retrieval warnings continue to explain empty results.
- Documentation: `docs/features.md`, `architecture/security.md`, and `docs/agent-workflows.md` state the Option B rule; `docs/test-inventory.md` updates suite coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- Live probes vary in provider-failure and deadline warning presence between runs; the four-case warning matrix is pinned by unit/integration tests rather than by live code lists.
- The non-empty no-severity case is verified with a constructed advisory in `tests/security_workflow.rs`; the live after probes returned either zero vulnerabilities or severity-bearing vulnerabilities, so no live non-empty no-severity advisory was observed.
- A zero-vulnerability identifier miss still emits `advisory_not_found` alongside whatever provider or timeout warnings occurred; no new warning vocabulary or field was added.
- No mutation work package was defined by the plan; mutation evidence is not claimed.

## Recommendation

Close M068. Option B is recorded with its rationale, the predicate emits `severity_unavailable` only for a non-empty list with no severity-bearing record, the identifier-miss `advisory_not_found` contract and non-empty no-severity warning are preserved, docs and tests agree, and the focused, full, planning, and gate evidence pass.

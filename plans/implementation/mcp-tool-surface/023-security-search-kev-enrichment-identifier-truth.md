# M023 — Security Search KEV Enrichment Identifier Truth

Status: closed
Date: 2026-12-08
Owner: `security_search` KEV enrichment and the advisory identifier set
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` (`release/v0.4.5`, M022 closed).
Predecessor (closed, not reopened): none. Registered by the 2026-12-08 agent
trial r10 against `4ec0d48`.

Why `ready`: the defect is reproduced live twice, the code path is named, the
correction is bounded to one identifier set and one summary field, and no
product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is
M023. Evidence: `~/eggsearch-evidence/2026-12-08/agent-trial-r10/`
(`out/w11-security-cve.json`, `out-extra/x08-security-kev-only.json`,
`findings.md` §F1, `manifest.json`). The trial ran 62 live probes through
`mcp stdio` on a binary rebuilt from `4ec0d48`.

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a security conclusion is a
  claim about recorded evidence; a boolean that asserts a lookup negates a
  fact when the lookup never ran is a truth defect.
- `plans/001-terminology-and-domain-model.md` §§1, 3: absence has causes; a
  skipped lookup, a completed miss, and a found record are three outcomes.
- `plans/003-planning-process.md` §§2.4, 2.5: a handoff plan names the failing
  path and the retained artifact that shows it.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (nine advertised tools).

## Primary class

Invariant. This is security-evidence truth, not a new capability.

## Objective

Make KEV enrichment look up every CVE identifier the response already carries,
including a CVE that an OSV record stores as its own `osv_ids` entry, and stop
reporting `kev: false` when no lookup ran.

## Current evidence at the baseline

### F1 — the KEV identifier set omits `osv_ids`

`src/meta/engines/osv.rs:542` builds `cve_ids` only from `vuln.aliases`;
`:676` records `osv_ids: vec![vuln.id]`. When the OSV record id is itself a
CVE, `cve_ids` is empty. `src/meta/security_search.rs:747-753` collects only
`vulnerabilities[].cve_ids`, so the KEV branch at `:752` is skipped.

Live evidence (retained):

- `w11-security-cve` requested `cve_id: CVE-2021-44228` with
  `include: [kev, exploit_context]`. The response resolved
  `resolved_identifiers.cve_ids: [CVE-2021-44228]`, returned one
  vulnerability with `osv_ids: [CVE-2021-44228]` and no `cve_ids`, emitted
  `kev_lookup_skipped: KEV lookup requires CVE identifiers`, and summarised
  `{id: GHSA-JFH8-C2JP-5V3Q, kev: false, severity: critical, source: osv}`.
- `x08-security-kev-only` passed only `cve_id` and `include: [kev]`; it
  repeated the skip, returned `groups: []` beside one vulnerability, and
  spent 15,708 ms on partial retrieval.

`src/meta/security_search.rs:1186` computes
`kev: vuln.kev.is_some()`, so a skipped lookup is indistinguishable from a
completed miss.

## Invariants

- No new tool, advertised argument, provider, configuration key, or
  `WarningCode`; `kev_lookup_skipped` keeps its code and prefix.
- A record that already carries `cve_ids` keeps its current lookup behavior.
- No network call when the response genuinely has no CVE identifier.
- Advisory ranking, result grouping, and applicability logic do not move.
- The advertised surface stays at or below the pinned 34,062-byte ceiling;
  this plan adds no schema property (a tri-state value on an existing field is
  not a new property).

## Expected production changes

- `src/meta/security_search.rs`: build `cve_ids_for_kev` from the union of
  `resolved_identifiers.cve_ids`, each vulnerability's `cve_ids`, and each
  vulnerability's `osv_ids` whose value starts with `CVE-`; deduplicate and
  sort. A CVE the caller supplied is authoritative even when no advisory
  carries it.
- Keep the `NotApplicable` attempt when the union is empty, but split the
  message: the caller supplied no CVE and no advisory carried one, versus the
  caller supplied one that no advisory echoed. The second case is reachable
  only if the caller's id is not used for the lookup.
- `VulnerabilitySummary.kev`: represent 'not looked up' separately from a
  completed miss (for example `Option<bool>` serialised as `null`, or an
  omitted field). `kev: false` is reserved for a completed lookup that found
  nothing.
- No change to `KevClient`, the CISA fetch, or the KEV source.

## Work packages

1. **WP1 — Identifier set.** Union the three sources in
   `security_search.rs`; unit-test the union with a fixture whose `cve_ids` is
   empty and whose `osv_ids` is a CVE.
2. **WP2 — Summary truth.** Carry 'lookup not run' through to
   `vulnerability_summaries[]`; update the JSON shape and any typed-surface
   mirror (`knowledge_delta`-style Python parity is not involved unless
   `tool_inventory_parity` covers the field).
3. **WP3 — Warning truth.** Split the skip message by cause; keep the stable
   prefix and add a regression test that the message does not claim a missing
   identifier when one was supplied.
4. **WP4 — Documentation.** Update the security row in `docs/tool-matrix.md`
   and the KEV paragraph in `docs/features.md` (or the owning security
   architecture page) to state the identifier union and the tri-state.
5. **WP5 — Verification and closure record.** Run the focused suites, the live
   re-probe, and `make check`; write `plans/closure/mcp-tool-surface/023-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib security_search
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_applicability_corpus
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the live re-probe (`cve_id: CVE-2021-44228`, `include: [kev]`, plus the
`w11` request) as one JSON file per probe under
`~/eggsearch-evidence/<date>/m023/`.

## Static guards and docs to update

- `tests/provider_capability_contract.rs`: no provider claim changes; confirm
  the suite stays green.
- `docs/tool-matrix.md` security row: identifier union and `kev` tri-state.
- `docs/features.md` KEV section, if it states that a missing KEV entry is
  `false`.
- `plans/registry.md` and the addendum milestone table move only at closure.

## Acceptance criteria

1. A CVE supplied through `cve_id` is looked up even when the selected OSV
   record stores it only in `osv_ids`; the re-probe shows a `cisa_kev` attempt
   with a non-`NotApplicable` outcome.
2. `vulnerability_summaries[].kev` is `null` (or omitted) when the lookup did
   not run, and `false` only after a completed miss.
3. The skip warning never asks for an identifier the caller supplied.
4. A record that already carried `cve_ids` produces the same lookup and
   summary as before.
5. `make check` exits 0 on the closing tree; the live re-probe is retained and
   enumerated in the closure record.

## Stop conditions

Stop and record rather than assert a truth the payload cannot support if the
tri-state cannot be serialised without a schema break. Do not add a KEV
provider, change the CISA source, or widen the network policy.

## Closure evidence

`plans/closure/mcp-tool-surface/023-status.md` with the re-probe paths, the
focused suite results, `make check` (`GATE_EXIT`), and the measured surface
figure. Evidence root: `~/eggsearch-evidence/<date>/m023/`.

# M088 — Response-detail description accuracy

Status: closed
Date: 2026-12-18
Owner: advertised response_detail descriptions for the four search tools and fetch
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `b67c590` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree
Predecessor (corrective to M044 and closed M010/M013/M014/M026, not reopened): M010 (explicit `include_links` fidelity), M013 and M044 (advertised description contract), and M026 (agent guidance truth).
Registered by: the 2026-12-18 agent trial r9 audit against `b67c590`; retained evidence is under `~/eggsearch-evidence/2026-12-18/agent-trial-r9/` and the audit summary is `~/eggsearch-evidence/2026-12-18/agent-trial-r9/audit-r9.txt`.

Why ready and not proposed: `docs/tool-matrix.md:182` states every advertised request-level property carries a description and the exemption list is empty; `docs/tool-matrix.md:198` and `docs/features.md:39` state brief keeps explicit `links` and requested structured content; `docs/tool-matrix.md:203` states compact honors an explicit `include_links`; and the four search tools produce no top-level or per-result `links` field in standard responses. No policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M088.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: each advertised property description states what the tool actually does.
- `plans/001-terminology-and-domain-model.md` §§1, 3: `response_detail`, `include_links`, and `links` keep their stated meanings.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 and ADR-0022 (the MCP tool surface, request contract, and advertised descriptions).

## Primary class

Polish. Five advertised `response_detail` descriptions make false claims about links: search tools say standard includes links where search responses carry no `links` field, and `fetch` says to use standard for links although explicit `include_links` survives brief and compact.

## Current implementation evidence at `b67c590`

- `scenario-base/_tools_list.json` advertises `response_detail` on `fetch` as `Response projection (default compact); use standard for links.` (`src/mcp/tools/fetch.rs:531`) and on `web_search`, `repo_search`, `research_search`, and `security_search` as `Response detail defaults to compact; standard includes links.` (`src/mcp/tools/web_search.rs:64`, `repo_search.rs:141`, `research_search.rs:91`, `security_search.rs:97`).
- Probe `scenario-base/fetch_links_include_brief.json` (brief plus `include_links: true`) returned 37 `links`; brief's allowlist keeps `links` and compact honors explicit `include_links`, so standard is not required for links.
- Live standard responses from the four search tools contain no `links` field anywhere, so `standard includes links` is false; standard differs from compact by keeping full retrieval/conflict/coverage/telemetry summaries instead.
- No test pins these exact description strings; the advertised byte pins in `tests/support/advertised_surface.rs` and `tests/mcp_schema_slimming.rs` must be re-measured.

## Non-goals

- No runtime behavior change, no new tool, argument, preset, provider, config key, warning code, or schema property.
- No change to `response_detail` defaults, enum values, or projection behavior; no change to compact/standard/diagnostic payloads.
- No change to the exempt-property list, which remains empty.

## Invariants that cannot regress

- All advertised request-level properties remain described; tool names, property names, types, defaults, and the nine-tool surface stay unchanged.
- `tools/list` bytes move only by the measured description delta, with the serialized byte count, summed definitions, search-schema sum, SHA-256, fingerprints, and every ceiling re-pinned in `tests/support/advertised_surface.rs`, `tests/mcp_schema_slimming.rs`, and the owning docs. The compact-profile ceiling and measured bytes move only if the change touches a compact-profile description.
- The four search tools and `fetch` keep the same behavioral contract; only the description text changes.

## Expected production changes

1. `src/mcp/tools/fetch.rs:531`: replace the false claim with an accurate concise description: `Response projection (default compact); compact and brief keep requested links.`
2. `src/mcp/tools/web_search.rs:64`, `repo_search.rs:141`, `research_search.rs:91`, `security_search.rs:97`: replace `standard includes links` with an accurate concise description: `Response detail defaults to compact; standard keeps full retrieval detail.`
3. Re-measure and re-pin the advertised surface constants and ceiling messages; update `architecture/mcp.md` and `docs/tool-matrix.md` measured figures and SHAs; add a regression asserting the five descriptions are accurate (no `standard` link requirement; fetch names `include_links` or requested links surviving compact and brief) and that the exempt list stays empty.

## Work packages

1. **WP1 — Pre-fix regression.** Add a focused test in `tests/mcp_schema_slimming.rs` (or `tests/mcp_tool_contract.rs`) asserting the five `response_detail` descriptions do not claim standard is required for links and that fetch states requested links survive compact and brief; run before the fix and retain failure.
2. **WP2 — Correct descriptions.** Update the five `schemars(description = ...)` attributes in the five tool modules; verify the descriptions are truthful against the projection code and docs.
3. **Source-map and pins.** Measure `tools/list` serialized bytes, summed definitions, search sum, compact full-preset bytes, SHA-256, and both content fingerprints; update `tests/support/advertised_surface.rs` measured constants, re-derive every affected full-profile ceiling to measured + 17 bytes (search sum measured + 18) following the M044/M054 precedent, and update the three ceiling assertion messages, `architecture/mcp.md` advertised-surface measurements, and `docs/tool-matrix.md` paragraph.
4. **WP3 — Focused suites.** Run `mcp_schema_slimming`, `mcp_tool_contract`, `mcp_tools`, `mcp_projection`, `static_guards`, `docs_tool_names`, `docs_config_snippets`, `cargo fmt --check`, and the canonical gate.
5. **WP4 — Mutation.** Revert one description at a time in turn, confirm the regression fails, restore byte-identically, and retain hashes and logs.
6. **WP5 — Docs, inventory, close, live.** Update `docs/test-inventory.md`, write the closure record, flip statuses, run planning consistency, commit, run the closing gate on the closed tree, and re-run the r9 `tools/list` and link probes in r10 to prove advertised descriptions and brief links behavior live.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_tool_names
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_config_snippets
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `tests/support/advertised_surface.rs`, `tests/mcp_schema_slimming.rs` ceiling messages.
- `architecture/mcp.md` advertised-surface measurements and re-pinning section; `docs/tool-matrix.md` advertised pin paragraph; `docs/test-inventory.md` counts; closure record, registry, addendum.
- Keep `AGENTS.md` as an index; no contributor rule duplicated there.

## Acceptance criteria

1. All five `response_detail` descriptions are accurate: none requires standard for links; fetch states requested links survive compact and brief; the four search-tool descriptions name the fuller standard summaries without claiming links.
2. The advertised surface is re-pinned to the measured values: exact serialized bytes, summed definitions, search sum, compact bytes, SHA-256, and fingerprints, with ceilings re-derived to the measured value plus the M044/M054 headroom and every assertion message and doc figure agreeing.
3. Pre-fix regression fails, post-fix focused suites and `make check` exit 0, mutations fail and restore byte-identically, and fresh r10 `tools/list` plus link probes show the corrected descriptions and unchanged runtime behavior.

## Stop conditions

- If any description change alters runtime schema shape, defaults, enum values, or the exemption list, stop and record the conflict.
- If re-pinning cannot stay inside re-derived ceilings without changing the approved headroom rule, stop and reconcile the measurement before proceeding.
- If a fresh r10 probe finds a new defect, register a separate corrective plan.

## Required closure evidence

- Pre-fix failing regression log, mutation logs with restored hashes, focused suite logs, canonical gate log ending `GATE_EXIT: 0`, measured advertised-surface values and fingerprints, closure record, registry/addendum updates, planning-consistency log, and fresh r10 `tools/list`/link probes under `~/eggsearch-evidence/2026-12-18/agent-trial-r10/` carrying probe id, date, version, and egress class.

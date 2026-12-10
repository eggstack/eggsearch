# M042 Advertised-Surface Pin-Site Consolidation — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/042-advertised-surface-pin-site-consolidation.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md` §4, row M042

Implementation candidate: no commit has been created for this milestone yet. The candidate is the uncommitted working tree over baseline `1fc478462523793d57a926155d0b7861069eb64f` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`) on `release/v0.4.5`, which carries M042 together with M007, M008, M012 (knowledge-delta), and M012 (repository-hardening).

Decision authority: ADR-0022 (nine-tool surface) and ADR-0016 (alias compatibility) are untouched. The advertisement does not move; only the checks that pin it change.

## Defect

The advertised MCP surface was pinned in three independent places, in two different byte
representations, and every surface move re-pinned all three by hand.

| Site | Representation | Figure |
|---|---|---|
| `tests/mcp_schema_slimming.rs` | serialized `tools/list` array | 36,294 bytes, SHA-256 `5ad362f3…` |
| `tests/mcp_schema_slimming.rs` | summed per-tool definition objects | 36,284 bytes |
| `tests/mcp_tool_contract.rs` | advertisement fingerprint | `301a60a24579e937` |
| `tests/tool_surface_live.rs` | M029 reduction delta | -41,795 bytes, -10,449 tokens |

The M037-M041 move was five bytes and required all three sites to be re-pinned by hand. One site
was left asserting a green check against a pre-change figure, and the M041 record had to correct a
stale ceiling *message* separately from the ceiling *value*, so the site was simultaneously wrong
and right.

Two failure shapes follow from the duplication. A partially re-pinned site fails with a message that
names only itself, so the remaining sites are found by running the gate again rather than by reading
the failure. A site whose message was not re-pinned passes with a stale claim in its text, which is
worse: the guard is green and the record is wrong.

## Change

1. `tests/support/advertised_surface.rs` (new): the single source of truth. Fourteen named constants
   hold every advertised-surface figure, including the two ceilings families, the array-framing
   constant, and the M029 baseline pair.
2. The three pin sites read it through `#[path = "support/advertised_surface.rs"] mod advertised_surface;`.
   No build step, no generated file, no network fetch: the module is checked in and read directly.
3. `tests/tool_surface_live.rs` derives the M029 delta from the shared absolute figure
   (`SUMMED_DEFINITION_BYTES as i64 - BASELINE_TOTAL_BYTES`, and `.div_ceil(4) - BASELINE_EST_TOKENS`)
   instead of re-deriving it by hand from the baseline constant.
4. `tests/mcp_tool_contract.rs` gains `advertised_surface_pin_sites_share_one_expectation`, which compares
   the three sites' effective expectations against the live advertisement and names every site that
   must move when they disagree.
5. `tests/static_guards.rs` gains `advertised_surface_figures_have_one_source_of_truth`, with a per-site
   ownership map: the shared module must own each figure and its value, each site must read the
   constants it owns, and no site may hard-code a figure.
6. `tests/mcp_schema_slimming.rs` gains one exact pin (`total == SUMMED_DEFINITION_BYTES`). The summed
   figure was previously only bounded; it is now asserted. This is an addition, not a weakening.

No change in `src/`. No tool, property, argument, alias, default, or `WarningCode` is added, removed,
or renamed. The advertisement is byte-identical to the baseline.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Every advertised-surface figure appears exactly once in the source of truth, and the three pin sites read it | Met by `fn advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`; the shared module is `tests/support/advertised_surface.rs`. A grep for the figure literals across the three sites returns no match. |
| 2 | The three sites' effective expectations are provably consistent | Met by `fn advertised_surface_pin_sites_share_one_expectation` in `tests/mcp_tool_contract.rs`. The array framing relation is asserted: 36,294 - 36,284 = 10 bytes, and `ARRAY_FRAMING_BYTES` is 10. |
| 3 | `tools/list` is byte-identical to the baseline | Met by `fn full_preset_advertisement_is_byte_identical_to_the_pinned_surface` in `tests/mcp_tool_contract.rs`: 36,294 serialized bytes, SHA-256 `5ad362f3…`, full+full fingerprint `301a60a24579e937`, full+compact fingerprint `f32e9623e23dd93d`, 21,734 compact bytes, and the M029 deltas of -41,795 bytes and -10,449 tokens. |
| 4 | A guard fails when one site is deliberately made stale, and names every other site that must move | Observed and reverted; see the mutation evidence below. |
| 5 | The movement procedure and the site list are documented, naming the measurement each figure is taken in | The section "Advertised-Surface Measurements and Re-Pinning" in `architecture/mcp.md`. |
| 6 | The canonical gate exits 0 and the record, registry row, and addendum row read `closed` | The gate log cited below; the three statuses are flipped in this commit. |

## Mutation evidence

The stale-site mutation was performed, observed, and reverted.

- Mutation: `tests/mcp_schema_slimming.rs` pinned the pre-M037-M041 value `36_299` in place of
  `advertised_surface::SERIALIZED_FULL_ARRAY_BYTES`.
- Observation 1, the new static guard: it failed and named the affected site and the figure, saying
  `tests/mcp_schema_slimming.rs must read the shared figure advertised_surface::SERIALIZED_FULL_ARRAY_BYTES`
  and `tests/mcp_schema_slimming.rs must not hard-code the advertised-surface figure 36_299`.
- Observation 2, the cross-site guard: it failed with the message that every re-pin must update
  `tests/mcp_schema_slimming.rs`, `tests/mcp_tool_contract.rs`, and `tests/tool_surface_live.rs`.
- Observation 3, the stale site itself: its own byte assertion failed with `left: 36294` against
  `right: 36299`.
- Reverted: the file's checksum after the revert equals its checksum before the mutation, and the
  three suites are green again.

The transcript is retained at `~/eggsearch-evidence/2026-12-09/m042/stale-site-mutation.txt`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test mcp_schema_slimming` | 33 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tool_contract` | 32 passed, 0 failed |
| `cargo test --locked --all-features --test tool_surface_live` | 1 passed, 1 ignored (the opt-in live comparison) |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `cargo test --locked --all-features --test docs_links` | 11 passed, 0 failed |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |
The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-implementation.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-closure.log`.


## Migration, security, and documentation

- Migration: none. Test-only; no client-visible, schema, or configuration change.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the
  outbound-request policy. The consolidation touches no production source.
- Documentation: `architecture/mcp.md` gained the "Advertised-Surface Measurements and Re-Pinning"
  section, which names every figure, the measurement each one is taken in, the array-framing
  relation, and the list of sites a surface move must update. `docs/tool-matrix.md` was adjusted to
  match.

## Known limitations

- The shared module is a test-support file, not a library export. The production advertisement is
  not derived from it; the advertisement is still produced by `src/mcp/server.rs`. The module
  records what the advertisement must measure, not what it is.
- The fingerprints and the SHA-256 still have to be recomputed by hand when the advertisement moves.
  The consolidation removes the need to move three sites by hand and makes a forgotten site fail
  loudly; it does not remove the need to recompute a digest.
- The guard reads source text, not the live advertisement. The live cross-check is the separate
  in-binary test.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the ceilings in the shared module are read by one site each, so a ceiling and its message
  can still drift apart. The message is in the same file as the value, which reduces the drift
  window but does not remove it.

## Recommendation

Close M042. The advertised surface has one source of truth, the three pin sites read it, the delta
is derived rather than re-derived, and a deliberately stale site fails with a message that names
every site that must move. The advertisement did not move and no other milestone is reopened.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_surface_live
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

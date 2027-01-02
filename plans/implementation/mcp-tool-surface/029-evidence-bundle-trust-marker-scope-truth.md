# M029 — Evidence Bundle Trust-Marker Scope Truth

Status: closed
Date: 2026-12-08
Owner: `build_evidence_bundle` fetched-item trust fields and the `response_detail` guidance
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` plus the uncommitted M023–M026 change set that this review
examined; the review gate on that tree exited 0.
Predecessor (closed, not reopened): M026
(`plans/closure/mcp-tool-surface/026-status.md`), and M010/M011/M013 before it.
Registered by the 2026-12-08 post-closure review
(`~/eggsearch-evidence/2026-12-08/review/findings.md` §F5–F7).

Why `ready`: the mismatch is visible in the resolver's own field order, the verbatim case
is already covered by a retained probe, and the correction is a provenance gate on two
fields plus a wording correction. No product decision is outstanding; the plan's
non-goals name the adjacent fields it deliberately leaves alone.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M029.
Review evidence: `~/eggsearch-evidence/2026-12-08/review/findings.md` §F5–F7,
`~/eggsearch-evidence/2026-12-08/m026/bundle-reprobe.json`, and
`~/eggsearch-evidence/2026-12-08/review/surface-pin.txt`.

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: agent-facing guidance is part of the
  contract, and a handoff claim about framing is a claim about that handoff's own text.
- `plans/001-terminology-and-domain-model.md` §§1, 3: framed text is a property of the
  content; a marker set that describes different content changes the trust class.
- `plans/003-planning-process.md` §7: the corrective names why the original verification
  missed the case and adds the regression that prevents recurrence.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (nine advertised tools).

## Primary class

Invariant for the marker scope; polish for the `response_detail` default sentence.

## Objective

Make an evidence-bundle fetched item carry trust markers only for text that the marker
source actually described, and make the agent-facing `response_detail` default sentence
true for every advertised tool.

## Current implementation evidence at the reviewed tree

### F5 — envelope markers can describe caller-supplied text

`EvidenceFetchInput::deserialize` resolves each field independently
(`src/core/evidence_bundle.rs:470-517`): `text = wire.text.or_else(envelope text)`,
`url`, `fetched`, `truncated`, `content_type`, `language`, and then
`trust = wire.trust.or_else(envelope trust)`,
`trust_markers = wire.trust_markers.or_else(envelope trust_markers)`.

A caller that clips, rewrites, or excerpt-summarizes `text` and passes the source
`response` alongside it therefore receives the envelope's `text_framed`,
`text_sanitized`, `control_chars_removed`, and `injection_hits` for text the envelope
did not describe. The M026 plan fixed the verbatim case (F7 at the baseline) and left the
provenance of `text` undecided; its invariant only says a caller-supplied top-level
`trust_markers` wins. Direct marker assertion was always possible, but the automatic fill
is what pairs a marker with foreign text without the caller asking.

### F6 — the omitted `response_detail` default is stated for a tool that does not use it

Seven projecting tools resolve an omitted value through `from_opt_for_profile`
(`compact` in the full schema profile, `brief` in compact):
`src/mcp/projection.rs:39-47`, `src/mcp/tools/web_search.rs:339`,
`provider_status.rs:498`, `repo_map.rs:381`, `batch_fetch.rs:576`,
`web_fetch.rs:1560`, `repo_search.rs:493`, `research_search.rs:405`,
`security_search.rs:337`. `src/mcp/tools/evidence_bundle.rs:106` uses the bare
`from_opt` (`src/mcp/projection.rs:35-37` → `diagnostic`), and
`project_with_limits` returns the bundle unchanged in every mode
(`src/mcp/projection.rs:156,170,303`), so its resolved default is inert.

`skills/eggsearch-mcp/SKILL.md:20`, `docs/tool-matrix.md:174`, and
`docs/agent-workflows.md:12` state the profile-aware default for "every tool except
`knowledge_brief`". That is false for the bundle's resolved value, even though its output
is identical in every mode.

### F7 — the trust-precedence test cannot distinguish precedence

`FetchTrust` has one variant (`src/core/fetch.rs:295-302`), and the top-level-wins test
uses an invalid nested value (`src/core/evidence_bundle.rs:941-979`), which parses to
`None`. The assertion passes for any implementation. The markers precedence case uses two
distinct marker objects and is real.

## Why the M026 verification missed it

M026's WP2 handoff case is a full verbatim envelope: `text` and `response` come from the
same fetch result, which is exactly the shape the fix was for. No case supplied text
without the envelope's text, and the guidance edit was checked against the surface's
accepted values and the two profiles, not against the one tool whose handler bypasses the
profile helper.

## Non-goals

- No change to `truncated`, `content_type`, `language`, `fetched`, or `warnings`
  resolution. They were delivered before M026 and gating them is a separate caller-contract
  decision; this plan records that residual rather than widening the change.
- No change to bundle identity, the canonical bundle content, the bundle caps, or the
  advertised schema.
- No new marker fields and no new tool or argument.

## Invariants

- A verbatim fetch result (text taken from the envelope) keeps the envelope's `trust` and
  `trust_markers`.
- A caller-supplied top-level `trust` or `trust_markers` still wins over the envelope's
  copy.
- `bundle_id`, `source_id`, and `original_id` do not move; `EvidenceBundleFetchedItem`'s
  serialized shape does not change.
- The advertised surface stays 34,050 bytes / `b564b005…`; the guidance files are not
  part of `tools/list`.
- The skill mirrors stay symlinks; only `skills/` is edited.

## Expected production changes

1. `src/core/evidence_bundle.rs`: compute `text_from_envelope = wire.text.is_none() &&
   text.is_some()` after `text` resolves, and adopt the envelope's `trust` and
   `trust_markers` only when it is true. A caller-supplied `text` leaves both fields at the
   caller's own value (or absent).
2. Tests in the same file: keep the markers precedence case; add a case with top-level
   `text` plus envelope `trust_markers` that asserts no markers are adopted; add a case
   where the envelope is the only text source; replace the unobservable `trust`
   precedence assertion with the observable cases (nested valid → `Some(ExternalUntrusted)`,
   nested invalid → `None`, top-level valid + nested invalid → top-level value) and state
   the single-variant limit in the test name or body.
3. `tests/evidence_bundle_handoff.rs`: add the foreign-text case (top-level text, copied
   envelope) asserting `trust_markers` is absent (or not `text_framed: true`), beside the
   existing verbatim case.
4. Guidance: in `skills/eggsearch-mcp/SKILL.md:20`, `docs/tool-matrix.md:174`, and
   `docs/agent-workflows.md:12`, state the profile-aware default for the projecting tools
   and say the bundle's output is identical in every mode (its resolved default is
   unobservable). Keep the `knowledge_brief` exception and the four accepted values.
5. `tests/static_guards.rs` `eggsearch_mcp_skill_response_detail_matches_tool_surface`:
   keep the negative assertions, update the positive ones to the corrected sentence, and
   require the bundle carve-out so the blanket claim cannot return.

## Migration and compatibility

A caller that supplied its own `text` and relied on the envelope's markers now gets no
markers until it supplies them explicitly. Verbatim handoff is unchanged. The guidance
change states the same accepted values and adds a sentence; no request or response shape
moves.

## Work packages

1. **WP1 — Provenance gate.** Implement `text_from_envelope` and gate both trust fields.
2. **WP2 — Unit coverage.** Rework the unit test per Expected production changes 2.
3. **WP3 — Handoff regression.** Add the foreign-text case to
   `tests/evidence_bundle_handoff.rs`.
4. **WP4 — Guidance and guard.** Correct the three sentences and the static guard.
5. **WP5 — Verification and closure.** Focused suites, the bundle re-probe in both shapes,
   `make check`, and `plans/closure/mcp-tool-surface/029-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib evidence_bundle
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_bundle_handoff
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain under `~/eggsearch-evidence/<date>/m029/`: the verbatim probe, the foreign-text
probe, and the identity comparison for both.

## Static guards and docs to update

- `tests/static_guards.rs`: the response_detail guard's positive assertions.
- `skills/eggsearch-mcp/SKILL.md:20`, `docs/tool-matrix.md:174`,
  `docs/agent-workflows.md:12`.
- `docs/test-inventory.md` only if the handoff suite count changes.

## Acceptance criteria

1. A verbatim fetch `results[]` entry produces a bundle item whose `trust` and
   `trust_markers` equal the inner `response` values; `text_framed` is true for framed
   text.
2. A caller-supplied `text` with a copied envelope never acquires the envelope's markers;
   the item reports its own value or none.
3. A caller-supplied top-level `trust_markers` still wins for envelope text.
4. `bundle_id`, `source_id`, and `original_id` are identical across the verbatim and
   foreign-text cases for the same inputs.
5. The three guidance files state the projection default only for projecting tools, name
   the bundle's mode-independent output, and the guard fails if the blanket claim returns.
6. `make check` exits 0; the advertised surface stays 34,050 / `b564b005…`.

## Stop conditions

Stop if the provenance gate would change `bundle_id` or the canonical bundle content;
identity preservation outranks the marker scope. Stop if gating `trust` alone would change
a serialized shape; both fields stay optional.

## Closure evidence

`plans/closure/mcp-tool-surface/029-status.md` with the two retained probes, the identity
comparison, the focused suite tallies, `GATE_EXIT`, and the measured surface. Evidence
root: `~/eggsearch-evidence/<date>/m029/`.

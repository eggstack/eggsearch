# M026 — Agent Guidance and Handoff Trust-Marker Truth

Status: closed
Date: 2026-12-08
Owner: the `eggsearch-mcp` integration skill and `build_evidence_bundle` envelope inputs
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` (`release/v0.4.5`, M022 closed).
Predecessor (closed, not reopened): M010 and M013 (projection and
description truth), M011 (request-surface truth).

Why `ready`: both defects are reproduced live, both fixes are bounded, and the
corrected guidance is already written in `docs/tool-matrix.md:174`, so no
product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is
M026. Evidence: `~/eggsearch-evidence/2026-12-08/agent-trial-r10/`
(`out/w20-kb-response-detail.json`, `out-bundle/y02-bundle-fetch.json`,
`out/tools_list.json`, `findings.md` §§F6-F7, `manifest.json`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: agent-facing guidance is
  part of the contract; guidance that contradicts the surface costs a turn and
  teaches the wrong default.
- `plans/001-terminology-and-domain-model.md` §§1, 3: framed text is a
  property of the content, and a handoff that drops the marker changes the
  trust class of the text.
- `plans/003-planning-process.md` §2.4: a handoff artifact names the exact
  files and the regression that prevents recurrence.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (nine advertised tools).

## Primary class

Invariant for the trust markers; polish for the skill sentence. The plan's
primary class is invariant because F7 changes what a handoff consumer may
conclude about framing.

## Objective

Make the agent-facing guidance describe the advertised detail surface
accurately, and make a verbatim fetch result keep its trust markers when it
enters an evidence bundle.

## Current evidence at the baseline

### F6 — the skill's `response_detail` claim contradicts the surface

`skills/eggsearch-mcp/SKILL.md:20` states: 'All search/fetch tools except
diagnostic-only `provider_status` accept optional `response_detail`
(`compact`/`standard`/`diagnostic`, default `diagnostic`).'

The surface disagrees in three ways:

- `knowledge_brief` rejects the field. `w20-kb-response-detail` returns
  `invalid_request`, `field: response_detail`, with the accepted field list.
- The accepted values include `brief`; `docs/tool-matrix.md:174` names
  `compact`, `standard`, `brief`, and `diagnostic`.
- The omitted default is `compact` in the full schema profile and `brief` in
  the compact profile, not `diagnostic`.

`docs/tool-matrix.md:174` already has the correct sentence ('Every tool except
`knowledge_brief` accepts optional `response_detail`...'). The skill is the
stale copy.

### F7 — a verbatim fetch result loses its trust markers

`y02-bundle-fetch` passes a verbatim `results[0]` from `fetch` into
`build_evidence_bundle`. The resulting `fetched_items[0].text` begins with
`<<<EXTERNAL_UNTRUSTED field=text ...>>>`, while its `trust_markers` reports
`text_framed: false` and `text_sanitized: false`. The inner
`response.trust_markers` reports `text_framed: true`.

`src/core/evidence_bundle.rs:456-520` merges `text`, `url`, `fetched`,
`truncated`, `content_type`, `language`, and `warnings` from the nested
`response`, but not `trust` or `trust_markers`. `architecture/evidence-workflow.md:35`
says `EvidenceBundleFetchedItem` preserves both.

## Invariants

- No advertised schema property, tool, alias, provider, or default changes;
  the `tools/list` surface stays at 34,049 bytes.
- `build_evidence_bundle` identity (`bundle_id`, `source_id`, `original_id`)
  does not move; only a fetched item's trust fields may be filled from the
  envelope it already accepts.
- A caller-supplied top-level `trust_markers` continues to win over the
  envelope's copy.
- The skill mirrors stay symlinks; only `skills/` is edited.

## Expected production changes

- `src/core/evidence_bundle.rs` `EvidenceFetchInput` deserialization: when the
  top-level `trust` or `trust_markers` is absent, deserialize the same field
  from the nested `response` object. If `FetchTrust` is not `Deserialize`,
  add the derive or map the known string values.
- No change to `EvidenceBundleFetchedItem`'s serialized shape.
- `skills/eggsearch-mcp/SKILL.md:20`: replace the stale sentence with a
  statement that matches `docs/tool-matrix.md:174`: every tool except
  `knowledge_brief` accepts `compact`/`standard`/`brief`/`diagnostic`; the
  omitted default is `compact` in the full schema profile and `brief` in the
  compact profile; `provider_status` accepts it; the bundle is
  identity-preserving across modes.
- Add a guard in `tests/static_guards.rs` that reads the skill and fails when
  the stale claims (`except diagnostic-only \`provider_status\` accept
  optional \`response_detail\`` or `default \`diagnostic\``) return, and that
  requires the corrected sentence to name `knowledge_brief` as the exception.

## Work packages

1. **WP1 — Envelope trust merge.** Implement the merge and a unit test in
   `src/core/evidence_bundle.rs` for both fields, including the
   top-level-wins case.
2. **WP2 — Handoff regression.** Extend
   `tests/evidence_bundle_handoff.rs` with a verbatim fetch result carrying
   `response.trust_markers`; assert the bundle item matches and `text_framed`
   is true for framed text.
3. **WP3 — Skill correction.** Rewrite the sentence in
   `skills/eggsearch-mcp/SKILL.md:20`; confirm the mirrors resolve to the
   edited file.
4. **WP4 — Guard.** Add the static guard and confirm it fails against the
   baseline sentence before the edit (retain the failure).
5. **WP5 — Verification and closure.** Focused suites and `make check`; write
   `plans/closure/mcp-tool-surface/026-status.md`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib evidence_bundle
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_bundle_handoff
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the guard's baseline failure and the fixed re-run under
`~/eggsearch-evidence/<date>/m026/`, plus the bundle re-probe JSON.

## Static guards and docs to update

- `tests/static_guards.rs`: the new skill-claim guard.
- `skills/eggsearch-mcp/SKILL.md:20`: the corrected sentence.
- `docs/agent-workflows.md:12` and `docs/tool-matrix.md:174` already state the
  correct rule; confirm they still agree and do not edit them.

## Acceptance criteria

1. A verbatim `fetch` `results[]` entry produces a bundle fetched item whose
   `trust` and `trust_markers` equal the inner `response` values;
   `text_framed` is true for framed text.
2. A caller-supplied top-level `trust_markers` still overrides the envelope.
3. The skill sentence names `knowledge_brief` as the only exception, lists all
   four values, and states the profile-aware default.
4. The new guard fails on the baseline sentence and passes after the edit.
5. `tools/list` remains 34,049 bytes with the pinned sha; `make check` exits 0.

## Stop conditions

Stop if preserving the envelope markers would change `bundle_id` or the
canonical bundle content in any other respect; identity preservation outranks
the marker fill.

## Closure evidence

`plans/closure/mcp-tool-surface/026-status.md` with the guard's before/after
logs, the bundle re-probe, the focused suite tallies, and `GATE_EXIT`.
Evidence root: `~/eggsearch-evidence/<date>/m026/`.

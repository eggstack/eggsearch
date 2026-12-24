# M033 — Advertised Output-Schema and Request-Description Fidelity

Status: closed
Date: 2026-12-09
Owner: the advertised `outputSchema` envelopes, the `goal`/`research_domain`/`response_detail` descriptions, `research_search` paging metadata, and two agent-facing sentences
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `bf61699` on `release/v0.4.5` (the 2026-12-09 trial-r11 binary, `eggsearch 0.4.5`).
Predecessor (closed, not reopened): M011 (request-surface descriptions), M013 (cross-tool schema descriptions), M017 (projected descriptions), and M026 (agent guidance). This plan does not reopen their acceptances; it corrects envelope keys and descriptions they did not cover, and it pins the advertised names against the handler output rather than against the architecture table alone.
Registered by the 2026-12-09 agent trial r11 (`~/eggsearch-evidence/2026-12-09/trial-r11/`, 87 retained probes).

Why `ready`: every correction is a name, a sentence, or an inserted field that the handler already produces or already knows. The response shapes do not change, the vocabularies are documented rather than unified, and the byte delta is a measured cost with a stated cap.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M033.
Trial evidence: `~/eggsearch-evidence/2026-12-09/trial-r11/` (the `tools-list.json` capture and probes `rs-understand`, `res-libcompare`, `res-offset`, `sec-cve`, `bundle-mixed`, `rm-axum`, `ps-full`, `kb-related`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: an advertised contract that names a field the handler never returns is a truth defect, even when the schema is permissive.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a caller must be able to choose a documented vocabulary, not guess among three overlapping ones.
- `plans/003-planning-process.md` §§2.5, 7, 9: retained evidence; corrective work is a new plan; the registry is the control surface.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (nine advertised tools). The tool set does not change.
- ADR-0020 (cutoff-aware knowledge brief). The brief's response shape does not change.

## Primary class

Invariant.

## Current implementation evidence at `bf61699`

### A1 — the advertised envelope names fields the handlers do not return

The permissive envelopes at `src/mcp/output_schema.rs:30-118` are documented in `architecture/mcp.md:368-378`. A live `tools/list` compared with 87 handler responses shows:

| Tool | Advertised but never returned | Returned but not advertised |
|---|---|---|
| `repo_search` | `results`, `retrieval_summary` | `groups`, `retrieval_status`, `resolved_hints_summary`, `conflict_indicator`, `trust_markers` |
| `research_search` | `results` | `groups`, `claims`, `evidence_gaps`, `research_domain`, `retrieval_status` |
| `security_search` | `results` | `groups`, `vulnerabilities`, `applicability`, `security_context`, `remediation_actions` |
| `build_evidence_bundle` | `fetches`, `warnings` | `fetched_items`, `bundle_id`, `created_at`, `gaps`, `limits`, `provider_summary`, `trust_summary` |
| `repo_map` | `structure_truncated` | `projection_entries_truncated`, `entries`, `important_files`, `commit_sha`, `tree_sha` |
| `provider_status` | none | `health`, `health_views`, `code_hosts`, `fetch_proxy`, `mcp_advertisement`, `workflow_recipes` |
| `knowledge_brief` | none | `not_evidence_of_absence` |

`fetch`, `web_search`, and `knowledge_brief` are the only envelopes whose declared names are emitted in at least one documented condition; even those omit conditional keys on some responses (for example `fetch` omits the item-window keys when no window is addressed), and the brief omits the undeclared `not_evidence_of_absence`. The group-shaped tools declare `results` while returning `groups`; the bundle declares `fetches` while returning `fetched_items`. The schema is permissive (`additionalProperties: true`) and mostly `required: []`, so a strict validator does not fail, but an agent that reads the schema looks for a field that is not there. The skill tells harnesses to 'validate `outputSchema` when practical', which makes the wrong name actionable.

Why M011, M013, and M017 missed it: the envelope test compares `output_schema.rs` to the architecture table, and both were written from the same assumption. No test compares an advertised property to a handler response.

### A2 — five high-value knobs ship with empty descriptions

| Knob | Anchor | Live schema |
|---|---|---|
| `repo_search.goal` | `src/mcp/tools/repo_search.rs:48` | enum of 10 values, no description |
| `research_search.goal` | `src/mcp/tools/research_search.rs:68` | enum of 13 values, no description |
| `research_search.research_domain` | `src/mcp/tools/research_search.rs:25` | enum of 15 values, no description |
| `security_search.goal` | `src/mcp/tools/security_search.rs:84` | enum of 15 values, no description |
| `provider_status.response_detail` | `src/mcp/tools/provider_status.rs:27` | no description |

The goal enums are injected by `apply_search_schema_enums` at `src/mcp/server.rs:437-458` from `REPO_GOAL_VALUES`, `RESEARCH_GOAL_VALUES`, and `SECURITY_GOAL_VALUES` in `src/mcp/tools/canonical.rs`; the injection sets the enum and leaves the description empty. `provider_status.response_detail` has no doc comment, unlike the same field on the other tools (`fetch.rs:531`, `research_search.rs:91`, `security_search.rs:89`, `web_search.rs:61`).

### A3 — three overlapping goal vocabularies are undocumented

The three lists share five values (`understand`, `debug`, `compare`, `pre_change`, `post_change`) and differ in the rest: `repo_search` has `understand`/`architecture`/`debug`/`migration`/`security`/`dependency`/`performance`/`compare`/`pre_change`/`post_change`; `research_search` has `general`/`architecture_decision`/`api_evaluation`/`library_comparison`/`migration_planning`/`security_review`/`performance_investigation`/`ecosystem_survey` plus the shared five; `security_search` has `security_review`/`api_comprehension`/`repository_architecture`/`error_investigation`/`version_migration`/`dependency_evaluation`/`performance_investigation`/`comparative_research`/`pre_change_evidence`/`post_change_review` plus the shared five. Nothing tells an agent which vocabulary its tool expects or how the synonyms map.

### A4 — `research_search` omits the paging metadata its schema declares

`src/mcp/tools/research_search.rs:387-403` inserts `aggregate_scope`, `total_groups`, and `returned_groups` only when `addressed` (an offset or limit was supplied). Probe `res-libcompare` (no offset) omits all five paging keys (`aggregate_scope`, `total_groups`, `returned_groups`, `group_from`, `next_offset`); probe `res-offset` (offset 1, limit 1) emits all five. `src/mcp/output_schema.rs:100-104` declares them unconditionally. An agent that does not already know it can page has no signal that it should.

### A5 — `related_topics` is described as 'no live search', but the live pass still runs

The `knowledge_brief` field comment at `src/mcp/tools/knowledge_brief.rs:48` reads 'Read indexed topics; no live search.' The execute path at `src/meta/knowledge_delta/execute.rs:513` sets `reads_index` when `related_topics` is true but does not change `refresh`, so a default `live` request still runs the live retrieval. Probe `kb-related` (`related_topics: true`) emits `yahoo` timeout warnings and `retrieval_deadline_exhausted`, proving the live pass ran.

### A6 — the `eggsearch-mcp` skill lists two fetch item types, the schema advertises three

`skills/eggsearch-mcp/SKILL.md` says to set each item's `type` to `web` or `repo`; the live `FetchItem` schema advertises `web`, `repo`, and `site`, and the site item carries `include_subdomains`, `link_discovery`, `normalize_query`, and `limit`. The skill also omits the document `offset`/`limit`, `include_screenshot`, `pdf`, and `snapshot` knobs. M026 corrected one `response_detail` sentence; this is a different passage.

## Objective

1. Make every advertised envelope property a name the handler can emit, and name the fields an agent needs (`groups`, `vulnerabilities`, `fetched_items`, `bundle_id`, `entries`).
2. Describe the five undocumented knobs and state each tool's own goal vocabulary, without unifying them.
3. Emit the paging metadata on every `research_search` response, not only when the caller already asked to page.
4. Correct the `related_topics` and skill sentences so they match what the code does.

## Non-goals

- Do not rename or remove any response field. `groups` stays `groups`; `fetched_items` stays `fetched_items`.
- Do not unify the three goal vocabularies or change their accepted values. They are tool-specific; the plan documents them and their synonyms.
- Do not add a tool, argument, warning code, or response property.
- Do not change the permissive envelope policy (`additionalProperties: true`, minimal `required`) or expand full typed schemas.

## Invariants that cannot regress

- Each envelope stays under its 1200-byte budget and the advertised surface delta is measured and pinned.
- No response key is renamed, removed, or reordered in a way that changes identity.
- Every advertised property is emitted by its handler in at least one documented condition; every `required` property is emitted in every success.
- The three goal vocabularies keep their accepted values and parsing behavior.

## Expected production changes

- `src/mcp/output_schema.rs`: correct the property names for `repo_search`, `research_search`, `security_search`, `build_evidence_bundle`, `repo_map`, `provider_status`, and `knowledge_brief`; keep each envelope within its byte budget.
- `src/mcp/server.rs:437-458`: attach a description when injecting the goal and research-domain enums, sourced from `src/mcp/tools/canonical.rs`.
- `src/mcp/tools/provider_status.rs:27`: describe `response_detail`.
- `src/mcp/tools/research_search.rs:387-403`: always insert `aggregate_scope`, `total_groups`, and `returned_groups`; insert `group_from` and `next_offset` when a next group exists.
- `src/mcp/tools/knowledge_brief.rs:48`: correct the `related_topics` sentence.
- `architecture/mcp.md:366-378`: correct the envelope table and state that the schema is advisory and permissive.
- `skills/eggsearch-mcp/SKILL.md`: name the `site` item type and the document knobs.

## Migration and compatibility

Additive and corrective. Advertised property names change only where the old name was never emitted; no response changes. `research_search` gains paging keys on default calls, which is additive. The advertised surface grows by the measured description and property delta; the plan sets a +1,600-byte cap and requires the measured figure and fingerprint in the closure record.

## Ordered work packages

1. **WP1 — Envelope names.** Correct `output_schema.rs` and the `architecture/mcp.md` table; add a test that derives the emitted top-level keys from each handler's minimal response and asserts every advertised property is emitted or explicitly conditional.
2. **WP2 — Knob descriptions.** Describe the five knobs, attach the goal and research-domain descriptions at the injection site, and add a schema test that each is non-empty and names its accepted values.
3. **WP3 — Paging metadata.** Always emit the research paging keys; pin default and addressed responses.
4. **WP4 — Sentences and skill.** Correct `related_topics` and the skill's fetch item-type passage; add a guard that the skill names every advertised item type.
5. **WP5 — Verification and closure.** Focused suites, `make check`, surface measurement, live re-trial, closure record, registry and addendum updates.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming -- --nocapture
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_surface_evaluation
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test research_search_workflow
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: `tools-list`, `res-libcompare`, `res-offset`, `sec-cve`, `bundle-mixed`, `rm-axum`, `ps-full`, `kb-related`, captured under `~/eggsearch-evidence/2026-12-09/m033/`.

## Static guards and docs to update

- `tests/mcp_schema_slimming.rs` pins the surface bytes, SHA, and fingerprint; record the new figures and the ceiling.
- `tests/mcp_tool_contract.rs` owns the envelope-key assertions; the new handler-derived check belongs there or in `tests/mcp_tools.rs`.
- `architecture/mcp.md`, `docs/tool-matrix.md`, `skills/eggsearch-mcp/SKILL.md`, `docs/test-inventory.md`.

## Acceptance criteria

1. A test fails if any advertised output property is never emitted by its handler under the documented condition.
2. The group-shaped envelopes advertise `groups` (and `vulnerabilities`/`applicability` where delivered); the bundle advertises `fetched_items`; `repo_map` advertises `projection_entries_truncated`.
3. The five knobs have non-empty descriptions that name their accepted values, and the three goal vocabularies are stated without being unified.
4. A default `research_search` response includes `aggregate_scope`, `total_groups`, and `returned_groups`; an addressed response also includes `group_from` and `next_offset`.
5. The `related_topics` sentence and the skill's item-type sentence match the code, and a guard pins the skill list.
6. The surface delta is measured and pinned within the +1,600-byte cap; `make check` exits 0.
7. The closure record cites this plan, the probes, and the gate log; the registry and addendum read `closed`.

## Stop conditions

- If an advertised property cannot be verified against a handler response without a new fixture, add the fixture; do not guess the name.
- If the surface delta exceeds the cap, stop and record the measured cost instead of trimming an unrelated description.
- Do not rename response fields, unify the vocabularies, or change validation behavior.

## Required closure evidence

- Candidate re-trial with the named probes under `~/eggsearch-evidence/2026-12-09/m033/`.
- `make check` log with `GATE_EXIT:0`.
- Advertised-surface measurement (bytes, SHA, fingerprint, delta) and each envelope's size.
- `plans/closure/mcp-tool-surface/033-status.md`, plus registry and addendum updates.
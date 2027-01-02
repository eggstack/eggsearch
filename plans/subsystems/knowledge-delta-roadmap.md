# Knowledge-Delta Research Roadmap

Status: closed (M001–M011 closed)
Date: 2026-11-19
Revised: 2026-11-20 — M005–M007 closed on implementation candidate `e817dfde35372aa307f5580a144d7ededcb55574` through the corrective addendum; M007 is measurement-only. M001–M003 closed on exact implementation candidate c0f71909cfe2e6016512423e55b9d00fdb7220c5; Linux/Windows footprint evidence has threshold_applied=false and no numeric budget pass is claimed. A live default-configuration review on 2026-11-20 registered corrective M004 (brief delta production and honest diagnostics) against M001; M004 is closed on exact implementation candidate `380a55cd7ea7c0b37dc6eff53851926e96e894d0`.
Planning baseline: `0f52c8fc812c99e8aee75f515f1b1d8dd32a9789` on `feat/auto-20261117-044c4885`
Owner: research retrieval and evidence handoff, with optional local evidence persistence

References: `plans/000-long-term-specification.md` §§1–4, 6–8;
`plans/001-terminology-and-domain-model.md` §§1–3;
`plans/002-long-term-roadmap.md`;
`plans/003-planning-process.md`;
ADR-0001, ADR-0006, ADR-0016; accepted ADR-0020; accepted ADR-0021.

## 1. Purpose and ownership boundary

Surface **candidate** dated changes relevant to a topic and a model's
published knowledge cutoff, including related events that a stale model may
not name. Stay deterministic and keyless by default. The agent interprets
the evidence; eggsearch does not run an LLM or claim knowledge of the
agent's internal memory.

Own a typed knowledge-delta planner on the existing search adapter, a
bundled cutoff snapshot, a bounded evidence selector, and optionally a
persistent local index of evidence a live brief already selected. Do not
own provider execution, fetch-transport policy, general research ranking,
or the agent's orchestration loop. New external sources must go through
existing provider and fetch seams.

## 2. Work classification

- **Invariant:** deterministic output identities and tie ordering; the
  ADR-0020 cutoff comparison rule; bounded I/O, payload, and context cost;
  untrusted-source framing; no false claims of model ignorance, event date,
  source verification, or search completeness; a `live` call that does
  not become a write when an index is enabled.
- **Capability:** a cutoff-aware, source-backed brief; later, one-step
  discovery of an indexed subject the topic did not name.
- **Infrastructure:** bundled cutoff snapshot, typed planner, date
  classifier, optional local index.
- **Polish:** operator diagnostics and storage maintenance after the
  capability gates pass. A catalog importer, feed crawler, and refresh
  scheduler are not polish. They are out of this roadmap.

## 3. Current state

At the planning baseline, `research_search` provides typed subqueries,
source-role grouping, RRF results, claim and gap analysis, and a retrieval
ledger. `Freshness` and `SearchDateRange` are provider filters, not a
cutoff judgment. `fetch` supports bounded extraction. Existing caches are
process-local and are not an event index. No canonical `knowledge_brief`
exists. The specification advertises nine tools and forbids recursive
crawling and answer-generating agents. `AGENTS.md` still says "exactly
10 tools"; the specification and the code-derived inventory control.

## 4. Target architecture

`model ID + topic -> cutoff resolver -> bounded typed subqueries ->
adapter search -> approved bounded fetch -> ADR-0020 classification ->
ranked candidate deltas -> compact MCP handoff`.

The planner is new. It uses `MetadataSearchAdapter`,
`RetrievalAttemptSet`, and `FetchCandidateBuilder`. It is not a
`ResearchWorkflow` variant. The comparison rule lives in ADR-0020.
Snippet prose is not a date source.

Enabling a local index does not change this path. `live` neither reads
nor writes the index. `prefer_live` and `index` are opt-in modes
defined by ADR-0021. Indexed pages and cutoff metadata cannot open a new
network destination or expand privileges. Cross-topic edges are derived
only from already indexed public documents. There is no feed crawler and
no in-server LLM loop.

Cutoff precedence: caller override, operator `[knowledge_delta.cutoffs]`,
bundled snapshot (provider-official, then Models.dev, then OpenRouter),
then unknown. The snapshot records source URL, verification date, and
precision. No runtime importer, and no inference from model family. A
cutoff filters dated evidence. It is not proof of what a model knows.

## 5. Dependency graph

```text
ADR-0020 accepted 2026-11-20 ── hard ──> M001 knowledge brief
M001 closed ───────────────── hard ──> M002 local index
ADR-0021 accepted 2026-11-20 ─ hard ──> M002 local index
M002 closed ───────────────── hard ──> M003 topic discovery
M001 request schema ──────── interface ──> CodeGG and eggui consumers
default-target footprint ──── operational ──> calling M002 shippable
```

ADR-0021 was accepted 2026-11-20 and selects bundled rusqlite. M001,
M002, and M003 are closed on exact candidate
`c0f71909cfe2e6016512423e55b9d00fdb7220c5`; their records are in
`plans/closure/knowledge-delta/`. The Linux and Windows default-target
qualification and footprint evidence are complete. Every footprint
record states `threshold_applied=false`; no numeric threshold pass is
claimed. The experimental ARMv7 physical run remains unrun and
non-gating. ADR-0020 and ADR-0021 remain accepted. CodeGG and eggui may
pass `model_id` against the M001 schema; their parallel consumer work is
not asserted complete.

## 6. Ordered milestones

| Milestone | Primary class | Status | Handoff plan | Dependency and visible exit |
|---|---|---|---|---|
| M001 — Cutoff-aware knowledge brief | capability | closed | `plans/archive/implementation/knowledge-delta/001-cutoff-aware-knowledge-brief.md` | Closed on candidate `c0f71909cfe2e6016512423e55b9d00fdb7220c5`; see `plans/closure/knowledge-delta/001-status.md`. |
| M002 — Optional local evidence index | infrastructure | closed | `plans/archive/implementation/knowledge-delta/002-local-evidence-index.md` | Closed on candidate `c0f71909cfe2e6016512423e55b9d00fdb7220c5`; Linux/Windows records and target qualification are in `plans/closure/knowledge-delta/002-status.md`; no numeric threshold pass is claimed. |
| M003 — Source-driven topic discovery | capability | closed | `plans/archive/implementation/knowledge-delta/003-source-driven-topic-discovery.md` | Closed on candidate `c0f71909cfe2e6016512423e55b9d00fdb7220c5`; omission fixture and negative controls are in `plans/closure/knowledge-delta/003-status.md`. |
| M004 — Brief delta production and honest diagnostics | capability (corrective to M001) | closed | `plans/archive/implementation/knowledge-delta/004-brief-delta-production-and-honest-diagnostics.md` | Closed on candidate `380a55cd7ea7c0b37dc6eff53851926e96e894d0`; see `plans/closure/knowledge-delta/004-status.md`. Hard dependency M001 (closed); interface ADR-0020 and ADR-0021 (both accepted). A brief over a provider set with no result timestamps names that reason instead of returning a bare empty delta list; a resolved cutoff over dated sources still emits deltas with unchanged `kdelta_` identities; a live brief still does not open the index. |
| M005 — Verified model-cutoff coverage | capability (corrective to M001) | closed | `plans/archive/implementation/knowledge-delta/005-verified-model-cutoff-coverage.md` | Closed on candidate `e817dfde35372aa307f5580a144d7ededcb55574`; see `plans/closure/knowledge-delta/005-status.md`. Eleven verified cutoffs across OpenAI, Anthropic, and xAI, five explicit no-published-cutoff dispositions, a manifest validated against the bundled snapshot in both directions, and `model_resolution.catalog_as_of`. |
| M006 — Opt-in index onboarding and seeding | capability (corrective to M002 and M003) | closed | `plans/archive/implementation/knowledge-delta/006-opt-in-index-onboarding-and-seeding.md` | Closed on candidate `e817dfde35372aa307f5580a144d7ededcb55574`; see `plans/closure/knowledge-delta/006-status.md`. `index_status: disabled` is distinct from `offline`; an index refresh separates `index_not_seeded` and `index_stale` from `no_matching_index_hits`; the disabled path never opens the database. No default or schema change. |
| M007 — Live discovery quality qualification | capability (corrective to M003) | closed (measurement-only) | `plans/archive/implementation/knowledge-delta/007-live-discovery-quality-qualification.md` | Closed on candidate `e817dfde35372aa307f5580a144d7ededcb55574`; see `plans/closure/knowledge-delta/007-status.md`. Frozen 88-case corpus plus a 15-topic live study. No production change and no recall-improvement claim; the ablation shows the shipped index expansion is what recovers withheld evidence, and provider breadth limits live discovery. |
| M008 — Derived cutoff upper-bound ladder | capability (corrective to M005's recorded breadth limitation) | closed | `plans/implementation/knowledge-delta/008-derived-cutoff-upper-bound-ladder.md` | Closed on `a7cc189`; see `plans/closure/knowledge-delta/008-status.md`. A model with no published cutoff resolves from the best recorded bound: collection end and release date are used as-is and may support `after_cutoff`; measured horizon, parent cutoff, and family first release are lower bounds and may only label `after_estimated_cutoff`. A recorded conflict never resolves, and `cutoff_policy: published_only` reproduces the pre-ladder response. One authorised fingerprint re-pin (`2497d6cf7194bedd`, 32,862 bytes). |
| M009 — Catalog fact coverage and build-time sync | capability and infrastructure (corrective to M005's recorded breadth limitation) | closed | `plans/implementation/knowledge-delta/009-catalog-fact-coverage-and-build-time-sync.md` | Closed on `a7cc189`; see `plans/closure/knowledge-delta/009-status.md`. The manifest is generated from models.dev and OpenRouter: 700 rows, of which 129 resolve from a published value (11 verified, 118 secondary) against a measured 129-ID vendor-namespace ceiling, and 499 resolve only through the derived ladder. Two consecutive generator runs are byte-identical, `make catalog-verify` runs inside `make check`, and `make release-check` fails once `catalog_as_of` is older than 120 days. |
| M010 — Derived cutoff ladder completeness and the `published_only` guard | polish (contract completeness and test coverage; corrective to M008) | closed | `plans/implementation/knowledge-delta/010-derived-cutoff-ladder-completeness-and-published-only-guard.md` | Corrective to M008. The reduced collection-end rung is unreachable because `derive_cutoff` always calls `resolve_collection_end(fact, false)`, and the closure record's ladder table does not disclose it; the `published_only` byte identity rests on a comparison against a worktree outside the repository that no longer exists, and the in-repo test asserts field absence for one model rather than byte reproduction; and the derived-cutoff warning is an untyped string. Four packages: decide the unreachable rung, pin the `published_only` response in the repository, decide the warning's typing, and correct `008-status.md`. The as-is bound is the stricter bound, so this is a disclosure and test-coverage defect and not a soundness one. Closed; see `plans/closure/knowledge-delta/010-status.md`. |
| M011 — Catalog validation parity and documentation guard | polish (validation parity, guard coverage, build wiring; corrective to M009) | closed | `plans/implementation/knowledge-delta/011-catalog-validation-parity-and-documentation-guard.md` | Corrective to M009. The enforced conflict rule counts dated values, not URLs, so the plan's "both URLs" wording was never the rule and is only disclosed for one row; the documentation guard asserts five of the table's seven columns and leaves the corroboration label and the release date unchecked; and `packaging/check-contract.sh` duplicates the `catalog-verify` command instead of invoking the target. Three packages: record the enforced rule, extend the guard to the label columns and the per-tier counts, and invoke the target. All 72 shipped conflict rows carry one URL, so the narrowing is recorded rather than enforced. Closed; see `plans/closure/knowledge-delta/011-status.md`. |

## 7. Cross-cutting requirements

**Protocol and consumers.** M001 changes the advertised inventory only
under accepted ADR-0020. Keep the nine incumbent tools and both fetch
aliases. Full and Research advertise `knowledge_brief`. Code and
Minimal do not. Update contracts, CodeGG docs, the SDK facade, Python
parity, presets, and full/compact schema measurements together. The
implementation change, not this roadmap, amends `plans/000` and adds the
`plans/002` pointer.

**Safety and privacy.** Use existing SSRF, redirect, origin, credential,
and browser-profile policy. Store only selected anonymous public evidence
that `should_cache_response` would accept. Keep untrusted markers.
Partition any index by `anonymous` or the opaque `prof_` ID. Record
policy denials as retrieval outcomes.

**Storage.** M001 has no store. M002 adds opt-in versioned storage for
the engine ADR-0021 accepts. Failures on `live` leave the call
unchanged. `index` and `prefer_live` report degraded coverage. No
extra binary SKU. No feed table.

**Failure and resources.** Bound fan-out, bytes, characters, and
wall-clock time. Unknown metadata, a filter that was not applied, missing
dates, provider failures, a stale index, and partial coverage stay
visible. A no-match result is not a verified absence of developments.
`truncated` means excerpt text was clipped.

**Observability.** Return cutoff provenance, attempts, coverage, basis,
precision, source IDs, truncation, and warnings through the existing
warning-prefix table. No persisted raw prompts or secrets by default.
New delta IDs are `kdelta_` FNV-1a IDs. Source IDs stay `src_`.

**Documentation.** On implementation, update `architecture/research.md`,
`architecture/evidence-workflow.md`, `architecture/mcp.md`,
`architecture/codegg-contract.md`, `architecture/testing.md`,
`docs/tool-matrix.md`, `docs/config.md`, `docs/agent-workflows.md`,
`docs/test-inventory.md`, and the registry. Do not copy those rules
into `AGENTS.md` beyond the tool-count sentence the implementation
change must correct.

## 8. Verification and risks

M001 gates on the ADR-0020 comparison fixtures, not on a recall
threshold. An equal-budget comparison with `research_search` may be
reported and does not gate closure. M003 gates on the omission fixture
and its negative controls. Live precision and recall, if measured, are
labeled ungated.

Key risks: provider dates are often publication dates, not event dates;
model cutoffs are incomplete; a plausible source is not a corroborated
fact; query expansion can add noise; SQLite may enlarge the default
binary. A feed importer is not a mitigation available to these
milestones. Do not add one to close them.

No recursive crawler, autonomous browser interaction, background LLM,
embedding requirement, general-purpose `site_map`, private-data archive,
or new public MCP listener is authorized.

## 9. Completion rule

A milestone is closed only after its exact-candidate implementation meets
the stated exit, the focused and broad gates, the security evidence that
applies, a closure record under
`plans/closure/knowledge-delta/NNN-status.md`, and synchronized registry
and roadmap updates. M001, M002, and M003 are closed on exact implementation candidate
`c0f71909cfe2e6016512423e55b9d00fdb7220c5`; see their closure records
under `plans/closure/knowledge-delta/`. M004 is a corrective pass to M001 and is
closed on exact implementation candidate
`380a55cd7ea7c0b37dc6eff53851926e96e894d0`; see
`plans/closure/knowledge-delta/004-status.md`.
M005, M006, and M007 close the coverage, operability, and evaluation gaps recorded in
`plans/subsystems/knowledge-delta-corrective-addendum.md`; all three are closed on
implementation candidate `e817dfde35372aa307f5580a144d7ededcb55574`, and M007 asserts no
production behavior change.
ADR-0020 and ADR-0021 remain
accepted. Linux/Windows measurements state `threshold_applied=false`;
no numeric budget pass is claimed. ARMv7 physical evidence remains
unrun and non-gating.

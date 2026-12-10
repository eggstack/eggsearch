# M013 — A `retain: true` That Retains Nothing Is Silent, and the Seeding Advice Repeats the Caller's Own Step

Status: closed
Date: 2026-12-10
Owner: the knowledge-delta index write path and the empty-state advice it feeds
Subsystem: knowledge-delta (corrective addendum)
Planning baseline: `083e88d0799d20fad44e2506ee245c1d3aaa3e1b` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-127-g083e88d`), clean working tree
Predecessor (closed, not reopened): M006 (the opt-in index), M008 and M009 (the cutoff coverage and the catalog facts), M010 and M011 (the cutoff ladder and the catalog validation), M012 (the index write-contention budget and the two-process observability). This plan corrects the reporting gap those milestones left; it does not reopen them.
Registered by: the 2026-12-10 agent trial (84 live calls over `mcp serve` on `127.0.0.1:11320`-`11324`) against `083e88d`; evidence `~/eggsearch-evidence/2026-12-10/agent-trial/`.

Why `ready`: the defect reproduces in one live call, the cause is one boolean gate with a named vocabulary mismatch, and the positive control proves the write path itself is sound. No product decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/knowledge-delta-corrective-addendum.md` (active). This is M013.

## Long-term requirements

- `plans/000-long-term-specification.md` §3, §7: the local index is part of the retrieval contract, and what it holds must be knowable from the response that wrote it.
- `plans/001-terminology-and-domain-model.md` §2: one vocabulary, one meaning; `cache_status` and indexability are the same fact seen from two sides.
- `plans/003-planning-process.md` §2.5, §7: corrective work is a new plan rather than an amendment.

## Applicable ADRs

- ADR-0021 (accepted, the knowledge-index concurrency and durability policy): the index is a local, opt-in, privacy-bounded store; this plan changes no policy in it.
- ADR-0029 (the knowledge-delta cutoff provenance ladder): the cutoff ladder and the derived rungs are unaffected.
- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the fetch cache policy is upstream evidence, not this plan's to change.

## Primary class

Truth on the index write path. A caller is told that evidence was retained when none was, and is then told to perform the step it already performed.

## Current implementation evidence at `083e88d`

The trial ran an index-enabled server on `127.0.0.1:11322` with `[knowledge_delta.index].enabled = true`, `path = "/tmp/egg_trial/index/knowledge.db"`, the index directory at mode `0700`, and the keyless providers `hn_algolia` and `wikipedia`.

### A1 — a live retain that writes nothing says nothing

`knowledge_brief` with `{"topic": "sqlite write contention single writer", "model_id": "gpt-5.5", "retain": true, "max_items": 3}` returned, live:

```json
{"deltas": [ ... 2 deltas ... ], "warnings": [], "coverage": {"index_status": "open", "fetch_completed": 2, ...}}
```

No warning. The index file existed afterwards with the schema created and **zero rows**: `documents` 0, `candidate_events` 0, `subjects` 0, `subject_evidence_edges` 0. The same happened for three further topics whose top card was a Wikipedia or GitHub page. The `retain: true` request was honoured by writing nothing, and the response said nothing about it.

### A2 — the gate is the cacheability rule, and the vocabulary is one name short

`index_records` (`src/meta/knowledge_delta/execute.rs:1272-1280`) keeps a delta only when it is not expanded, its provenance is `live_checked`, its `date_source` is `provider_index`, and `delta.indexable` is true. `delta.indexable` is set from the fetched evidence's cacheability (`execute.rs:399`). The tool's rule (`fetched_evidence_is_cacheable` in `src/mcp/tools/knowledge_brief.rs`) accepts a fetch whose `cache_status` is `miss`, `hit`, or `revalidated`.

The fetch pipeline emits a fourth value, `not_cacheable`, and counts it as `cache_not_cacheable` in its own telemetry (`src/mcp/tools/batch_fetch.rs:965`). Live, on the same host:

| URL | `cache_status` | Indexable |
|---|---|---|
| `https://en.wikipedia.org/wiki/PostgreSQL` | `not_cacheable` | no |
| `https://github.com/vihren-dev/belay` | `not_cacheable` | no |
| `https://news.ycombinator.com/item?id=48222268` | `hit` | yes |
| `https://tokio.rs/blog/2021-05-14-inventing-the-service-trait` | `revalidated` | yes |
| `https://www.sqlite.org/wal.html` | `hit` | yes |

A page the cache may not store is, correctly, not indexable. The defect is that the rule is written as a closed list of three names against a vocabulary of four, and that a delta dropped by it produces no report.

### A3 — the positive control: the write path works

The retain whose top card was `https://news.ycombinator.com/item?id=48222268` wrote one document row, and the next `knowledge_brief` with `{"refresh": "index"}` returned one delta with `provenance: "index_only"` and `date_basis: "publication"`. The `related_topics: true` read returned the same delta. The index machinery, the lookup, and the partition are sound; the gate decides who gets in, and the report of that decision is missing.

### A4 — one drop reason is reported, the rest are silent

`execute.rs:641-651` counts the deltas whose date came from a page declaration and warns `knowledge_brief_document_dates_not_retained`. A write *failure* warns too (`execute.rs:654-656`). A write that had no records to write is the only silent path, and it is the path the trial hit.

### A5 — the follow-up advice repeats the caller's own step

The empty-state reason `index_not_seeded` (`src/meta/knowledge_delta/execute.rs:1042-1044`) renders as "the enabled index holds no retained documents for this partition; retain: true after a live call is the seeding step". The trial's next call was exactly that — a live call with `retain: true` — and the advice that came back was to do it again.

## Objective

1. A retain that writes no records says so, and names the reason the records were not written.
2. The indexability rule and the fetch `cache_status` vocabulary are one fact, stated once, and agree.
3. The `index_not_seeded` advice is conditional: a caller who already retained is told what to do next, not to repeat the step.
4. The retained and skipped counts are visible in the response that asked for the retain.

## Non-goals

- Do not make non-cacheable evidence indexable. A page the cache may not store stays out of the index.
- Do not change the index schema, the retention window, the partition rule, the busy-timeout and journal policy (M012), or the catalog.
- Do not change the cutoff ladder, the derivation, or the empty-state reasons other than the advice text named above.
- Do not add a tool, an argument, or a `WarningCode`.
- Do not reopen M006, M008-M012.

## Options considered

- **Report the retained and skipped counts and the reason (chosen).** The response that carried the retain names how many records were written and why the rest were not. The vocabulary check between the fetch `cache_status` values and the indexability rule is one place, so a new `cache_status` cannot silently fall out of it again.
- **Treat `not_cacheable` as indexable (rejected).** It would make the trial's retain write rows, but it would put evidence in the index that the fetch layer deliberately refused to store, for reasons that belong to the origin's cache policy.
- **Widen the indexability rule to ignore cacheability (rejected).** Same objection, and it removes the rule that keeps the index's contents inside the fetch layer's policy.
- **Leave the retain response silent and only fix the advice text (rejected alone).** The advice is downstream of a silent write; fixing it alone leaves the caller believing evidence was retained when it was not.

## Invariants that cannot regress

- A page whose `cache_status` is `not_cacheable` is never written to the index.
- The index schema, the `0700` directory and `0600` file modes, the retention window, and the busy-timeout policy are unchanged.
- A retain that writes records still writes exactly the records it wrote before, and still reports its warnings.
- The `index_not_seeded` reason keeps its name and keeps naming the seeding step for a caller who has not seeded.

## Expected production changes

- `src/mcp/tools/knowledge_brief.rs`: the cacheability rule and the fetch `cache_status` vocabulary agree, so a `not_cacheable` page is recognised as not indexable rather than falling through an unmatched name.
- `src/meta/knowledge_delta/execute.rs`: the retain path reports the retained count, the skipped count, and the reason; the `index_not_seeded` advice becomes conditional on the seeding step not having been taken.
- `tests/`: coverage for a retain whose evidence is not indexable, for a retain that writes records, and for the conditional seeding advice.
- `architecture/research.md` and `docs/config.md`: the indexability rule and what a retain reports.

## Migration and compatibility

The index contents do not change. A response gains fields or a warning that names what was and was not retained; no retained record changes shape, and no caller that reads only `deltas` sees a difference.

## Ordered work packages

1. **WP1 — Record the live evidence.** Retain the A1-A5 probes, the index row counts before and after, and the `cache_status` table under `~/eggsearch-evidence/2026-12-10/m013/`. No production change.
2. **WP2 — One vocabulary.** Make the indexability rule derive from the fetch `cache_status` vocabulary rather than a hand-written list of three names, so a new value is recognised by construction.
3. **WP3 — Report the retain.** Publish the retained count, the skipped count, and the reason in the retain response, alongside the existing warnings.
4. **WP4 — Conditional seeding advice.** Make the `index_not_seeded` advice distinguish a caller who has not seeded from one who seeded and got nothing.
5. **WP5 — Verification and record.** Run the focused suites and the canonical gate, write `plans/closure/knowledge-delta/013-status.md`, and update the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial on the candidate: the A1 retain must name what was not written and why; the A3 retain must still write one row and the index read must still return the delta; the A5 advice must change for a caller who already seeded. Captured under `~/eggsearch-evidence/2026-12-10/m013/`.

## Static guards and docs to update

- `tests/knowledge_delta_index.rs` owns the index write, lookup, and partition behaviour.
- `tests/knowledge_delta_brief.rs` owns the brief response contract, including the empty-state reasons and the model-id spelling tests.
- `tests/static_guards.rs` owns the repository-wide guard inventory.
- `architecture/research.md` owns the knowledge-delta subsystem contract; `docs/config.md` owns the operator-facing index and cutoff documentation.

## Acceptance criteria

1. A retain whose evidence is not indexable reports the retained count, the skipped count, and the reason; the response is not silently successful.
2. The indexability rule derives from the fetch `cache_status` vocabulary, and a page with `cache_status: not_cacheable` is still never indexed.
3. A retain that writes records still writes the same records, and the index read still returns the delta with `provenance: "index_only"`.
4. The `index_not_seeded` advice differs for a caller who has not seeded and one who seeded and got nothing.
5. `make check` exits 0, and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If reporting the skipped reasons would require the index to store evidence the fetch layer refuses, stop and record it. The fetch policy wins.
- If the retained record shape would change, stop and record it. A shape change is a schema decision and a separate milestone.
- Do not reopen M012's busy-timeout and journal policy to make a write land.

## Required closure evidence

- The A1-A5 probes and the index row counts before and after each retain.
- The `cache_status` table from the candidate, with the indexability decision beside it.
- The focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/2026-12-10/m013/`.
- `plans/closure/knowledge-delta/013-status.md`, plus the registry and addendum updates.

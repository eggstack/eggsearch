# M027 — Knowledge Brief Zero-Source Empty-State Truth: Closure Record

Status: closed
Date: 2026-12-09
Baseline: 4ec0d48 (release/v0.4.5) plus the uncommitted M023–M026 change set
Plan: plans/implementation/mcp-tool-surface/027-knowledge-brief-zero-source-empty-state-truth.md
Evidence: ~/eggsearch-evidence/2026-12-09/m027/ (live probes and probe summary)
Registered by: the 2026-12-08 post-closure review of the M023–M026 tree
  (~/eggsearch-evidence/2026-12-08/review/findings.md §F1).
Corrected 2026-12-09: M031 (`plans/implementation/mcp-tool-surface/031-m027-m029-record-citation-and-claim-truth.md`) declares the warning dedup and narrows the `no_selected_sources` warning clause; audit `~/eggsearch-evidence/2026-12-09/audit-m027-m029/findings.md`.

The zero-source empty state now states what the run can support. A live retrieval that completes with
at least one successful provider and selects no card reports `no_selected_sources` instead of
`all_sources_at_or_before_cutoff`, which asserted a dated comparison the run never made. The
documented reason vocabulary now equals the code's vocabulary, and a guard fails closed when a reason
reaches the enum without the owning documentation.

## Delivered work

| Work package | Change | Evidence |
|---|---|---|
| WP1 — Ladder, reason, and warning dedup | `EmptyStateReason::NoSelectedSources` (`no_selected_sources`) added. The fallback carve-up is now `selected_cards == 0` → `NoSelectedSources`, `dated == 0` → `NoDatedSources`, otherwise `AllSourcesAtOrBeforeCutoff`. The index branches above it are unchanged. The empty-state warning is pushed only when `warnings` does not already contain it (`warnings.contains(&warning)`), which suppresses the duplicate `knowledge_brief_index_disabled:` sentence the disabled-index path pushes at `:518-521`; without the dedup the `index_disabled` response carries that sentence twice. The plan's Expected production changes omitted this dedup; it is declared here. | src/meta/knowledge_delta/plan.rs:14, :30; src/meta/knowledge_delta/execute.rs:518-521, :626-635, :950-955; unit tests in src/meta/knowledge_delta/execute/empty_state_carveup_tests.rs |
| WP2 — Warning and docs | The new warning reads "live retrieval returned no selectable card, so no live card was date-compared" and is emitted as `knowledge_brief_no_selected_sources: …`. M031 narrowed the causal clause from "no dated evidence was compared" because a `prefer_live` index read can compare and reject a retained hit without counting it; the reason and its condition are unchanged. The four documentation enumerations now agree with `as_str()`. | src/meta/knowledge_delta/execute.rs:1029-1031; docs/tool-matrix.md:13; docs/config.md:829-837; architecture/evidence-workflow.md:314-320; architecture/research.md:297; docs/knowledge-delta-cutoffs.md:122-131 |
| WP3 — Behavioral tests | The zero-card live shape, the dated-card precondition on `all_sources_at_or_before_cutoff`, the selected-card precondition on `no_dated_sources`, the ambiguous `published_only` id, and the single `index_disabled` warning are pinned. `disabled_index_refresh_reports_disabled_and_creates_no_file` is the pin for the single warning and is the assertion the dedup above satisfies. | tests/knowledge_delta_brief.rs (58 tests; 57 at closure, M031 added the `prefer_live` rejection case) |
| WP4 — Vocabulary guard | A new guard derives every reason from `src/meta/knowledge_delta/plan.rs` and requires `architecture/evidence-workflow.md`, `docs/tool-matrix.md`, and the two `docs/config.md` sentences to name each one. | tests/static_guards.rs `knowledge_brief_empty_state_vocabulary_matches_code` |
| WP5 — Verification and closure | Focused suites, live re-probes, the canonical gate, and this record. | this record |

## Requirement-to-evidence matrix

| # | Criterion | Evidence and result |
|---|---|---|
| 1 | A brief whose selected providers all return zero results, with a resolved cutoff, reports `no_selected_sources`, `selected_cards: 0`, and its warning, and reports neither `no_dated_sources` nor `all_sources_at_or_before_cutoff`. | Met by `a_clean_live_zero_card_retrieval_reports_no_selected_sources` in tests/knowledge_delta_brief.rs: two mock providers return empty result lists, the coverage reports `selected_cards: 0`, the reason is `no_selected_sources`, the warning carries the `knowledge_brief_no_selected_sources:` prefix, and the serialized response contains neither other reason. |
| 2 | `all_sources_at_or_before_cutoff` is reachable only with at least one dated selected card and is pinned with `at_or_before_cutoff >= 1`. | Met by `same_day_and_unknown_model_make_no_temporal_claim` in tests/knowledge_delta_brief.rs, which now asserts `selected_cards >= 1`, `dated >= 1`, and `at_or_before_cutoff >= 1` alongside the reason. |
| 3 | `no_dated_sources` remains reachable only with at least one selected card and no dated card. | Met by `completed_live_retrieval_keeps_no_dated_sources_reason`, which now asserts `selected_cards >= 1`, `dated == 0`, and `undated >= 1`. |
| 4 | Every current `EmptyStateReason` value appears in the owning documentation, and the new guard fails when a value is added without them. | Met by `knowledge_brief_empty_state_vocabulary_matches_code` in tests/static_guards.rs. It parses the `as_str` mapping, asserts exactly 11 derived reasons with no duplicates, partitions them into the four index reasons and the seven live reasons, requires each reason as a backticked token in `architecture/evidence-workflow.md` and `docs/tool-matrix.md`, and requires the `docs/config.md` index sentence and live sentence to carry their respective reasons. |
| 5 | An ambiguous catalog id under `published_only` still reports `unknown` with candidates; an `index_disabled` response carries one warning, not two. | Met: the `published_only` ambiguity behavior is unchanged and covered by the existing `knowledge_delta_brief` suite; `disabled_index_refresh_reports_disabled_and_creates_no_file` now asserts the reason is exactly `index_disabled` and that exactly one warning carries the `knowledge_brief_index_disabled:` prefix. |
| 6 | The canonical gate passes and the advertised surface does not move. | Met; see Gate result and Measured surface. |

## Focused validation

```
cargo test --locked --all-features --lib                            4072 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test knowledge_delta_brief        57 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test static_guards                74 passed; 0 failed; 0 ignored
cargo test --locked --all-features --test mcp_schema_slimming          33 passed; 0 failed; 0 ignored
```

The new unit module `src/meta/knowledge_delta/execute/empty_state_carveup_tests.rs` covers the three
carve-up cases directly: zero selected cards → `NoSelectedSources`, selected but undated cards →
`NoDatedSources`, and dated-at-cutoff cards → `AllSourcesAtOrBeforeCutoff`.
`src/meta/knowledge_delta/execute.rs` is 1,529 lines, inside the 1,600-line ratchet recorded in
architecture/maintenance.md; the new test bodies live in the sibling module.

## Live probes

Two live `knowledge_brief` requests were re-run against the closing tree through `mcp stdio`, both
retrieved under ~/eggsearch-evidence/2026-12-09/m027/ with the probe summary in
`live-probe-summary.json`:

| Probe | Request | Reason | `selected_cards` | Retained response |
|---|---|---|---:|---|
| m027-kb-zero-card-w19-canonical | topic `agentic tool calling`, model_id `gpt-5.5`, max_items 3 | `retrieval_deadline_exhausted` | 0 | m027/m027-kb-zero-card-w19-canonical.json |
| m027-kb-zero-card-m01-verified-day | topic `agentic tool calling`, model_id `gpt-5.5`, max_items 2 | `retrieval_deadline_exhausted` | 0 | m027/m027-kb-zero-card-m01-verified-day.json |

In this environment every live provider attempt was blocked or timed out — `duckduckgo` returned a
challenge page, `startpage` was refused by its anubis challenge, and `brave` and `yahoo` timed out
— so the run carried deadline attempts and the ledger classified it
`retrieval_deadline_exhausted`, which is the correct classification for that shape. No live provider
succeeded with zero results, so the `no_selected_sources` branch is not live-reachable here. The
plan's stop condition applies: the mock case plus the retained pre-change trace is the closure
evidence for this criterion.

The retained pre-change trace is the live brief at
~/eggsearch-evidence/2026-12-08/agent-trial-r10/out/w19-kb-canonical.json — the same request against
the pre-M027 tree, with `selected_cards: 0` and `empty_state_reason: no_dated_sources`, the
unsupported dated claim in its M024 form. Its post-M024 re-probe at
~/eggsearch-evidence/2026-12-08/m024/out/w19-kb-canonical.json reported
`retrieval_deadline_exhausted`. The pre-change fallback is also readable directly at
`git show 4ec0d48:src/meta/knowledge_delta/execute.rs`.

## Measured surface

| File | Baseline 4ec0d48 lines | Closing lines | Note |
|---|---:|---:|---|
| src/meta/knowledge_delta/plan.rs | 163 | 167 | One additive enum value and its `as_str` arm. |
| src/meta/knowledge_delta/execute.rs | 1,754 | 1,529 | Three-branch carve-up, one warning arm, one module declaration. The closing tree is smaller than the baseline because the M023–M026 change set moved this file's in-file test modules into the `execute/` sibling modules; the pre-M027 reviewed tree measured 1,521 lines at the 2026-12-08 review (`~/eggsearch-evidence/2026-12-08/review/`) and the closing tree 1,529, inside the 1,600-line ratchet. |
| src/meta/knowledge_delta/execute/empty_state_carveup_tests.rs | new | 59 | New sibling module holding the carve-up unit tests. |
| tests/knowledge_delta_brief.rs | 2,449 | 2,592 | Behavioral coverage for the new reason and the two preconditions. |

The closing tree also carries the M023–M026 change set, so the column delta is not attributable to
this milestone alone.

The advertised surface is unchanged: full `tools/list` 34,050 bytes, SHA-256
b564b005b660499db98893b3070e921f0dc2ddc421615120588cd60d7786e3ab, fingerprint 340dde5144f22b34;
compact `tools/list` 21,734 bytes; all tool definitions 34,040 bytes. The full surface is 12 bytes
below the 34,062-byte ceiling. Reason values are response vocabulary, not schema properties, so no
tool description or property moved.

## Gate result

The canonical gate passed on the tree that carries this change: **GATE_EXIT: 0**; 105
test-binary invocations; 7,015 passed, 0 failed, 32 ignored. Logs:
`~/eggsearch-evidence/2026-12-09/gate-impl.log` (the implementation tree) and
`~/eggsearch-evidence/2026-12-09/gate-closing.log` (the closing tree with this record in place);
both runs carry the same totals.
The reconciled inventory is 7,042 all-features tests with 32 ignored, and 6,988 `--features mock`
tests with 6 ignored, measured with `cargo test --locked <features> -- --list`.

## Residuals

- The live `no_selected_sources` branch stays unreachable while every live provider attempt in this
  environment is blocked or times out. The mock suite and the retained pre-change trace carry the
  criterion.
- `no_dated_sources` and `all_sources_at_or_before_cutoff` are now strictly narrower, so a caller
  that matched the old zero-card behaviour sees `no_selected_sources` instead. This is the intended
  additive migration; no schema, tool, or argument changed.

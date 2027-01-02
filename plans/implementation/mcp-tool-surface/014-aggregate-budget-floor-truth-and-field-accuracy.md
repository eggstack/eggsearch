# M014 — Aggregate Budget Floor Truth and Measured-Field Accuracy

Status: closed
Date: 2026-12-07
Owner: MCP tool-surface budget truth and response-field accuracy
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `b709a34` (`release/v0.4.5`, M012 and M013 closed), the tree the 2026-12-07
post-closure review of `1724371..b709a34` examined.
Predecessors (closed, not reopened): M012, M013. This plan completes M012's sub-floor requirement
and M013's `cutoff_override` description requirement and does not withdraw an acceptance criterion
from either.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M014. Registered by
the 2026-12-07 review of the M012/M013 implementation range, which read the full production diff,
re-read the retained r8 payloads, and re-ran the retained probe driver against the M012/M013
candidate binary. Evidence: `~/eggsearch-evidence/2026-12-07/m014-budget-floor/` for the floor
threshold probes (identifier, date, version, and egress class in its `manifest.json`), and
`~/eggsearch-evidence/2026-12-06/agent-trial-r8/` for the retained probe set.

## Long-term requirements

- `plans/000-long-term-specification.md`: a bounded retrieval result states its bound; a stated
  minimum is a budget that actually returns content.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a validation error, an omission, and a
  truncation are distinct outcomes with distinct causes.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (unified fetch discovery and legacy alias compatibility).

## Primary class

Corrective: one unclosed M012 acceptance criterion and three response-accuracy defects found by
review of a change that had already passed its gate. None depends on a provider or a blocked
upstream.

## Objective

1. Make the `max_total_chars` floor true: a request the ladder cannot render is a validation error
   carrying a minimum that renders, never a zero-content omission.
2. Make `document.text_chars_returned` report body characters after a budget clip.
3. Make the advertised `cutoff_override.date` state the spelling each precision accepts, and make
   the format rejection repairable.
4. Correct the operator documentation that claims the precision enum is rejected at the schema
   layer.

## Readiness

- Hard dependencies: none. M012 and M013 are `closed`.
- The synthetic minimum helper exists (`src/mcp/tools/batch_fetch_budget.rs:288`), and the ladder
  already projects a candidate at any content limit between 1 and the field maximum
  (`src/mcp/tools/batch_fetch.rs:1335-1380`), so the tight minimum is a projection at limit 1.
- `CutoffOverrideInput` already carries per-field documentation and the advertised enum
  (`src/core/knowledge_delta.rs:954-960`); the parser and its error variants exist
  (`:1071-1084`, `:1008-1021`).
- No new tool, argument, provider, preset, config key, or default.

## Current implementation evidence at the baseline

### F1 — The floor guard reports a lower bound and admits budgets that return nothing

`run_batch_fetch_with_item_windows_and_progress` rejects `max_total_chars` below
`minimum_projected_batch_payload_chars` (`src/mcp/tools/batch_fetch.rs:574-596`), which projects a
synthetic item (`src/mcp/tools/batch_fetch_budget.rs:288-400`): placeholder `"x"` text, with
`title`, `description`, `links`, `attributes`, and document metadata removed. The omit/keep
decision is made later by `truncate_batch_result_to_budget_for_detail` through
`enforce_projected_batch_total_budget`, which measures at `ResponseDetail::Diagnostic`
(`src/mcp/tools/batch_fetch_budget.rs:105`) while the guard measures at the caller's resolved
detail. The synthetic envelope omits fields the real item keeps (`content_type`,
`representation`, `links_seen`, the link-cut `structured_warnings`, `cache_status`, `stale`,
`transport`, `browser_escalated`, `manual_interaction_required`, `focus`,
`browser_profile_scope`), so the reported number is a necessary lower bound, not the item
minimum.

Measured on the M012/M013 candidate binary with probe `38`'s item
(`https://kubernetes.io/docs/concepts/workloads/pods/disruptions/`, `max_chars: 800`,
`include_links: true`):

| `max_total_chars` | Outcome |
|---|---|
| 1,000 | `invalid_semantic_value`, `field: max_total_chars`, "at least 1489 Unicode scalar characters" |
| 1,500 (probe `38`) | item omitted, `batch_total_budget_exhausted`, `total_chars_returned: 0`, `isError: false` |
| 1,875 | item omitted, same shape |
| 1,900 | item rendered, `chars_returned: 710`, `degraded_fields: [title, content_truncated_to_budget]` |

So every budget in 1,489..1,875 passes the guard and returns the empty omission the milestone
exists to remove. The retained r8 payload for `38-fetch-cap-total` is byte-identical to r7's.

Why M012's verification missed it: the acceptance evidence named probe `38` at 1,500, and the
closure record records the unchanged omission as "not treated as a floor-check failure" because
1,500 exceeded the recorded 1,489. The committed fixture (`tests/batch_fetch_retrieval.rs:726-767`)
passes only because its URL carries a 512-character path, which inflates the synthetic label
enough to push the lower bound above 1,500; a real-length label does not. The test asserted the
bound rather than the outcome.

### F2 — `document.text_chars_returned` counts the untrusted-content frame after a clip

`set_batch_content_char_limit` writes `shortened.chars().count()` into
`document.text_chars_returned` (`src/mcp/tools/batch_fetch.rs:1252`, `:1311-1312`), and `shortened`
still carries the `<<<EXTERNAL_UNTRUSTED …>>>` header and footer. The field's established value is
the body count: `src/fetch/client.rs:954` records `bounded_text.chars().count()` before framing,
the web-fetch fitter records body characters (`src/mcp/projection/content_budget.rs:222-223`), and
probe `37` (unclipped) reports `297` for a 297-character body. Probe `42` reports `2,064` for a
1,951-character body; probe `23` reports `954` for `841`. The over-report is the frame length.

### F3 — The `cutoff_override.date` description contradicts the parser

The advertised `date` description reads `YYYY-MM-DD, e.g. 2025-06-01`
(`src/core/knowledge_delta.rs:955-956`), but `parse_calendar_date` (`:286-294`) dispatches on
precision: `parse_month` requires exactly `YYYY-MM` (`:337-350`) and `parse_year` exactly `YYYY`
(`:352-361`). `{date: "2025-06-01", precision: "month"}` returns
`MalformedOverride("date does not match precision")` (`:1081-1083`), which
`src/mcp/tools/knowledge_brief.rs:320` maps to `ToolError::Validation` — `invalid_request`, no
`field`, no `accepted`. The description M013 added to stop a caller failing once now teaches a
format that fails for two of the four advertised precisions.

### F4 — The operator documentation claims schema-level enforcement

`docs/knowledge-delta-cutoffs.md:103-105` states that a value outside the precision enum "is
rejected as a schema error before retrieval runs". `precision` is a `String`
(`src/core/knowledge_delta.rs:959`); serde accepts any value, and the server rejects it at runtime
with `invalid_semantic_value` (`:1071-1072`). The same change's test asserts that a bogus string
passes argument preflight (`tests/mcp_schema_slimming.rs:529-540`). The claim is wrong for the MCP
server and would mislead a host developer.

## Invariants that must not regress

- Nine canonical tools and three callable aliases; no new tool, argument, provider, preset,
  config key, or default.
- `tools/list` moves only by the measured description delta, inside the unchanged ceilings: full
  `<= 34_062`, all-tool-definitions total `<= 34_052`, compact `< 22_114`
  (`tests/mcp_schema_slimming.rs`). Only measured equality pins may move.
- The budget ladder keeps its order: content is shortened before optional envelope fields are
  dropped; `content_truncated_to_budget` keeps its meaning; no successful item carries zero
  content.
- Probe `22` keeps `links_truncated_reason: budget`; probe `23` keeps its two-item accounting;
  probe `42` keeps its shortened `document.text`; probe `37` is unchanged.
- `document.parts[].chars` keeps its wire-text count (the container test asserts it).
- `MAX_SITE_MAP_BYTES`, `MAX_SITE_MAP_READS`, and `MAX_LINKS` are unchanged.
- Deterministic ordering and content-derived IDs are unchanged.
- The sitemap disclosure (`sitemap_read_truncated`, `counts.sitemap_documents_truncated`) and its
  rule are unchanged.

## In scope

- The sub-floor validation: the reported minimum and the outcome it promises.
- `document.text_chars_returned` on a budget-clipped item.
- The `cutoff_override` date description and the format rejection's repair metadata.
- The precision-enforcement sentence in the cutoff documentation.
- Tests, documentation, registry, and addendum records.

## Out of scope

- Changing the ladder's enforcement detail from `Diagnostic` to the caller's resolved detail; the
  floor must match the ladder, not the reverse. One sentence in the handoff records the question.
- Raising `MAX_LINKS`, `MAX_SITE_MAP_BYTES`, or `MAX_SITE_MAP_READS`.
- The non-empty `empty_state_reason` semantics M012's WP1 acceptance evidence requires.
- Converting `precision` to a serde enum; that would move the rejection into argument preflight
  and lose the M013 repair path, so the documentation is corrected instead and the decision is
  recorded.
- Reopening M011, M012, or M013.

## Required production changes

### WP1 — Make the floor minimum true (invariant, M)

- Keep the pre-dispatch check as a fast rejection and describe it as a lower bound.
- When the ladder cannot fit even one content character for an item that would be the first
  rendered item, return `invalid_semantic_value` naming `max_total_chars`, the requested value,
  and the item's measured minimum: the projected payload with the content limit set to one
  character, measured with the same `ResponseDetail` the ladder uses. Do not emit an in-band
  `batch_total_budget_exhausted` omission for that item.
- Keep the per-item omission message for later items once at least one item has rendered.
- Acceptance evidence: probe `38` at 1,500 is `isError: true` with `field: max_total_chars` and a
  minimum that renders content for its item; on a fixture the reported minimum renders and
  `minimum - 1` is rejected; probes `23` and `42` are unchanged; a two-item request whose first
  item fits keeps its existing second-item omission.

### WP2 — Report body characters (invariant, S)

- Write `batch_content_text_chars` of the clipped root text into `document.text_chars_returned`.
- Keep `document.parts[].chars` as the clipped wire-text count.
- Acceptance evidence: probe `42` reports its 1,951-character body, not 2,064; probe `23`
  reports `841`, not `954`; probe `37` stays `297`; a container part's `chars` is unchanged.

### WP3 — State the date spelling and repair the format rejection (polish, S)

- Describe the per-precision spelling in `CutoffOverrideInput.date` and in the `cutoff_override`
  property description: `YYYY-MM-DD` for `day`, `YYYY-MM` for `month`, `YYYY` for `year`;
  `unknown` needs no date.
- Map the format rejection to a repairable error naming `cutoff_override.date` and listing the
  accepted spellings, keeping the existing message text where it is accurate.
- Acceptance evidence: a probe with `{date: "2025-06", precision: "month"}` resolves; a probe
  with `{date: "2025-06-01", precision: "month"}` returns `field: cutoff_override.date` with the
  spellings in `repair.accepted`; the advertised schema states all three; probes `20` and `21`
  keep their current outcomes.

### WP4 — Correct the enforcement sentence (polish, S)

- Rewrite `docs/knowledge-delta-cutoffs.md:100-109` so it says the advertised schema lists the
  enum and the server rejects an unknown value at runtime with a repairable error.
- Acceptance evidence: no document claims the server rejects the value before retrieval runs;
  probe `21` still reports `invalid_semantic_value`, `field: cutoff_override.precision`, and the
  vocabulary.

### WP5 — Verification and records (S)

Run the focused suites and `make check`; re-take probes `20`, `21`, `23`, `37`, `38`, and `42`,
and add the two `month`-precision probes, with the retained driver; write
`plans/closure/mcp-tool-surface/014-status.md`; update `plans/registry.md` and this addendum in the
same change; correct the `012-status.md` sentence that presents 1,489 as the item's minimum
(without changing that record's status) and record the correction in the M014 closure record.

## Ordering and dependencies

WP2, WP3, and WP4 are independent of each other and of WP1. WP5 runs last.

## Failure, timeout, and recovery semantics

- The pre-dispatch check still fails without I/O for budgets below the provable lower bound.
- The post-dispatch conversion spends the item's fetch before returning the validation error; the
  error is the truthful outcome and no content is discarded silently. The closure record states
  the tradeoff.
- The conversion is deterministic for a given response: the same item shape yields the same
  minimum.
- No new retry, timeout, or provider path.

## Compatibility and migration

- A `max_total_chars` in the gap becomes `invalid_semantic_value` instead of a success envelope
  with an omitted item. A host that treated `isError: false` as "the call was valid" now learns
  the budget was too small.
- `document.text_chars_returned` gets smaller for clipped web items by the frame length; nothing
  else changes.
- `cutoff_override.date` accepts the same values it accepted before; only the description and the
  error metadata change.
- `tools/list` moves only by the measured description delta.

## Required tests

- `tests/batch_fetch_retrieval.rs`: the tight minimum renders and `minimum - 1` is rejected; a
  real-length label (not a 512-character path) exercises the gap; the two-item accounting keeps
  its second-item omission.
- `tests/mcp_tools.rs`: the error envelope for the post-dispatch conversion.
- `tests/batch_fetch_retrieval.rs` or `tests/web_fetch_integration.rs`: `text_chars_returned`
  equals the body length of a clipped framed text.
- `tests/knowledge_delta_brief.rs`: month and year precision resolve at their own spelling; a
  day-spelled month date is repairable.
- `tests/mcp_tools.rs` or `tests/knowledge_delta_brief.rs`: the `cutoff_override.date` repair.
- `tests/mcp_schema_slimming.rs`: the re-measured surface after the description change.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Re-take the named probes with `~/eggsearch-evidence/2026-12-06/agent-trial-r8/driver.py` and that
directory's `calls*.json`, writing to `~/eggsearch-evidence/2026-12-07/m014-after/` rather than
overwriting r8.

## Documentation updates

- `docs/tool-matrix.md`: the aggregate-budget minimum is a budget that renders content.
- `docs/config.md`: the same rule beside the character-budget table.
- `architecture/mcp.md` only if the error envelope gains a rule.
- `docs/knowledge-delta-cutoffs.md`: the date spelling per precision and the runtime rejection.
- `plans/closure/mcp-tool-surface/012-status.md`: correct the 1,489 sentence, status unchanged.

## Acceptance criteria

- A `max_total_chars` the ladder cannot render is a validation error naming `max_total_chars` and
  a minimum that renders; no zero-content success exists at or above the reported minimum.
- `document.text_chars_returned` equals the body length of the returned `text`.
- The advertised `cutoff_override.date` states the spelling each precision accepts, and a
  mismatched spelling is repairable.
- No document claims the server rejects an unknown precision at the schema layer.
- `make check` is green, and the `tools/list` bytes and sha are measured and pinned within the
  unchanged ceilings.

## Stop conditions

- Stop if the tight minimum cannot be measured from the response before the ladder discards it.
- Stop if `text_chars_returned` cannot be corrected without changing `document.parts[].chars`.
- Stop if the per-precision description cannot fit the unchanged surface ceilings without
  reclaiming prose, and report the measured overage instead of raising a ceiling.

## Closure evidence

`plans/closure/mcp-tool-surface/014-status.md` with the WP table, the finding-to-evidence matrix,
suite counts, the `make check` figure, the before/after probe pairs, the new `tools/list` byte
count and sha, and the record of the `012-status.md` correction. Registry and addendum move in the
same change.

## Handoff notes

- Read `plans/closure/mcp-tool-surface/012-status.md` and `013-status.md` first; this plan
  completes two of their requirements and reopens neither milestone.
- The ladder projects at `ResponseDetail::Diagnostic` (`src/mcp/tools/batch_fetch_budget.rs:105`);
  measure the minimum with that detail or the two numbers will not agree.
- The fixture at `tests/batch_fetch_retrieval.rs:726-767` passes because of a 512-character path;
  replace it with a real-length label and assert the outcome, not the bound.
- Do not present the synthetic lower bound as the item minimum in prose or documentation.
- The non-empty `empty_state_reason` in M012 WP1 is intended; do not change it here.

# M098 — Warning recommendation and batch budget notice truth

Status: closed
Date: 2026-12-24
Owner: agent-facing warning recommendation and fetch budget-notice truth
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `dd660e0` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why ready and not proposed: the 2026-12-24 agent-trial probes showed a structured `forge_tree_truncated` warning whose message says eggsearch applied the entry limit while its recommended action says the provider truncated the response, and a degraded `batch_fetch` item emitting both `batch_payload_budget_degraded` and `batch_total_budget_exhausted` with `remaining budget=50000` when the item was degraded (not omitted) and 6,356 chars remained. The docs say `batch_total_budget_exhausted` is for omission, not degradation. These are wording/truth defects, not policy choices.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M098.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: warning messages, codes, and recommended actions state the actual cause and bound.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: truncation by eggsearch, provider truncation, degradation, and omission are distinct facts.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `WarningCode::ForgeTreeTruncated` default recommended action (`src/core/warning.rs:673`) says the provider truncated the tree, while `src/meta/forge_adapter/{github,gitlab,gitea}.rs` emit `forge_tree_truncated: entry limit reached by eggsearch` for a local entry cap; provider truncation has its own `response_truncated_by_provider` warning. `enforce_projected_batch_total_budget` (`src/mcp/tools/batch_fetch_budget.rs:109-118`) sets `batch_total_budget_exhausted: item ... was degraded; remaining budget=<before item>; max_total_chars=<cap>` for a degraded item, and `batch_payload_budget_degraded` also says `remaining budget=<before item>`; the docs (`docs/features.md:63-75`, `docs/tool-matrix.md` fetch row) reserve `batch_total_budget_exhausted` for omission when no content can remain.

## Current implementation evidence at `dd660e0`

- `~/eggsearch-evidence/2026-12-24/agent-trial/remaining-probes/repo_map_same_brief.json` and `repo_map_same_compact.json` show `warnings[].message` = `forge_tree_truncated: entry limit reached by eggsearch` beside `structured_warnings[].recommended_action` = `Tree response was truncated by the provider; results may be incomplete.` for a repo_map whose entries hit `max_entries`.
- `~/eggsearch-evidence/2026-12-24/agent-trial/followup1/fetch_focus_compact.json` shows `warnings[0]` `batch_payload_budget_degraded: item https://en.wikipedia.org/wiki/Rust_(programming_language) dropped document.blocks; payload_chars=6356; remaining budget=50000; max_total_chars=50000` and `warnings[1]` `batch_total_budget_exhausted: item https://en.wikipedia.org/wiki/Rust_(programming_language) was degraded; remaining budget=50000; max_total_chars=50000`, with `total_payload_chars: 6356`, `truncated: false`, `fetched: 1`, `failed: 0`, and `telemetry.aggregate_budget_exhausted: true`.
- `src/core/warning.rs:673` default recommendation; `src/meta/forge_adapter/github.rs:137-142`, `gitlab.rs:144-149`, `gitea.rs:185-190` producer messages; `src/mcp/tools/batch_fetch.rs:1476-1501` message builders; `src/mcp/tools/batch_fetch_budget.rs:109-118` current total-budget warning placement.

## Why original verification did not catch it

- Forge tests assert the warning code and provider id, not that the recommended action agrees with the local entry-limit message.
- Batch tests find the `batch_payload_budget_degraded` line and a structured warning containing `content_truncated_to_budget`, not the absence of a contradictory `batch_total_budget_exhausted` notice on a successful degraded item.

## Non-goals

- No change to budget caps, degradation ladder, warning code enum values, warning prefixes, or structured warning serialization.
- No change to provider truncation detection; only align recommendation/notice wording.
- No schema or advertised-surface byte change.

## Invariants that cannot regress

- `WarningCode::ForgeTreeTruncated` has a non-empty recommended action that does not falsely attribute a local entry cap to the provider; both local-limit and provider-truncated warnings still map to `forge_tree_truncated`/`ForgeTreeTruncated` as before.
- A degraded but successful batch item emits one `batch_payload_budget_degraded` warning with truthful item allowance wording and no `batch_total_budget_exhausted` warning; an omitted/failed item still emits `batch_total_budget_exhausted` when its budget cannot render content.
- Existing batch tests, warning prefix/identity registries, and docs stay green; `make check` and `planning-consistency` pass.

## Work packages

1. **WP1 — Forge recommendation truth.** Update `WarningCode::ForgeTreeTruncated::default_recommended_action` to a neutral truthful sentence covering both causes (for example "Tree listing was truncated; results may be incomplete."). Add a `src/core/warning/tests.rs` or `tests/forge_adapter.rs` assertion that the converted local entry-limit warning's recommended action does not claim provider truncation and still says results may be incomplete.
2. **WP2 — Batch notice truth.** In `src/mcp/tools/batch_fetch.rs`/`batch_fetch_budget.rs`, change `batch_payload_budget_degraded` wording from `remaining budget=...` to a truthful allowance label (for example `item allowance=...`) and emit `batch_total_budget_exhausted` only for an omitted/failed item (not for a successful degraded item), or align the message to the docs if a reachable genuine exhaustion branch needs it. Keep `aggregate_budget_exhausted` behavior unless a code-derived truth audit shows it contradicts the public docs; document the chosen semantics in `docs/features.md` if needed.
3. **WP3 — Tests.** Extend `tests/batch_fetch_retrieval.rs` to assert a successful degraded item has `batch_payload_budget_degraded` and no `batch_total_budget_exhausted` warning, has a truthful allowance field, and still has `ok: true`, `truncated` false for structural drops, and correct payload counts; keep the existing omission test asserting `batch_total_budget_exhausted` on a failed/omitted later item. Add/extend `tests/forge_adapter.rs` for the recommendation wording.
4. **WP4 — Live re-probe and records.** Rebuild and re-run the repo_map/focus probes under `~/eggsearch-evidence/2026-12-24/m098/` with `manifest.json`; verify the warning text/recommendation and batch notices; update docs/test inventory as needed, write `plans/closure/mcp-tool-surface/098-status.md`, and update registry/addendum.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test forge_adapter
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

1. The `forge_tree_truncated` recommendation is truthful for both local entry-limit and provider truncation causes; tests pin the local-limit case.
2. A degraded successful batch item emits one `batch_payload_budget_degraded` warning with truthful allowance wording and no `batch_total_budget_exhausted` warning; omission/failure still emits `batch_total_budget_exhausted`.
3. Existing warning registries, docs, and tests pass; live re-probes confirm both fixes; `make check` is green and `planning-consistency` passes.

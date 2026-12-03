# M006 — Trial-Found Correctness Correctives: Closure

Status: closing
Date: 2026-12-03
Baseline: `79656757ecae6dbccc0d263ced964de76d040d24` on `release/v0.4.5`
Plan: `plans/implementation/mcp-tool-surface/006-trial-correctness-correctives.md`
Live evidence: `~/eggsearch-evidence/2026-12-03/trial-tool-surface/`

Implementation is complete on the working tree over the baseline. The commit SHA is not yet
recorded because no commit was authorised in this turn; status stays `closing` until it is.

## Delivered

| WP | Change | Files |
|---|---|---|
| WP1 | Host-aware default ref: `HEAD` on GitHub, GitLab, and Codeberg; `main` on Gitea and Forgejo. Applied in the repo-fetch tool, locator resolution, code evidence, and suggested fetches. `ref_resolved` reports the ref used. | `src/core/repo_fetch.rs`; `src/mcp/tools/repo_fetch.rs`; `src/core/fetch_locator.rs`; `src/core/code_evidence.rs`; `src/meta/suggested_fetches.rs` |
| WP2 | `EvidenceFetchInput` accepts a verbatim `fetch` result: nested `response.text`, `response.url`/`final_url`, `ok` as `fetched`, and envelope content type/language/warnings. A source card's `stable_id` is accepted as `id` and preserved as `original_id`. The advertised schema is unchanged. | `src/core/evidence_bundle.rs` |
| WP3 | A span, line-range, symbol, or character-clamped repo response sets `document` to null; `text` and `lines` carry the span. A full-file repo response keeps the document. | `src/mcp/tools/repo_fetch.rs` |
| WP4 | `batch_fetch` carries `item_from`, `item_to`, and `item_total` whenever the resolved item window omits an item, not only for an explicit `offset`/`limit`. | `src/mcp/tools/batch_fetch.rs` |
| WP5 | Documentation: host default ref, span-bounded document, item-window rule, and verbatim bundle entries. | `docs/tool-matrix.md`; `architecture/fetch.md`; `architecture/mcp.md` |

## Regression tests

- `core::repo_fetch::tests::default_ref_resolves_the_host_default_branch`
- `core::fetch_locator::tests::target_resolution_defaults_ref_per_host`
- `evidence_bundle_handoff::verbatim_fetch_envelope_preserves_text_and_source_identity`
- `corpus_runner::repo_fetch_default_ref_uses_head_and_bounds_the_document`
- `batch_fetch_retrieval::max_items_reports_the_processed_item_window`

## Verification

Focused suites passed:

```text
cargo test --locked --all-features --lib ref_                     11 passed
cargo test --locked --all-features --test evidence_bundle_handoff 21 passed
cargo test --locked --all-features --test batch_fetch_retrieval   1 passed (new test)
cargo test --locked --all-features --test corpus_runner           1 passed (new test)
cargo test --locked --all-features --test mcp_tool_contract       26 passed
cargo test --locked --all-features --test tool_inventory_parity    5 passed
cargo test --locked --all-features --test docs_tool_names          passed
```

`make check` passed, including the pinned full-preset advertisement equality test, so the
`tools/list` surface and fingerprint are unchanged.

## Live before and after

| Defect | Baseline probe | Baseline | Fixed probe | Fixed |
|---|---|---|---|---|
| T1 repo ref | 12, 15, 17 | `http_status: 404` for existing tokio and serde paths | 51, 52 | success, `ref_resolved: HEAD`, 2,457 and 2,467 bytes |
| T2 fetch text | 23 | no `text` key; 5 `source_unfetched` gaps | 55 | 139 text characters preserved; `fetched: true` |
| T3 source identity | 23, 28 | `stable_id` ignored; no `original_id` | 55 | `original_id` equals the input `stable_id` |
| T4 span payload | 21 | 8,579 payload bytes for 578 characters; blocks covered the whole 60-line file | 53 | 2,924 payload bytes for 574 characters; `document: null` (66% smaller) |
| T5 paging | 33 | no `item_total`; `items_requested: 2`; `truncated: false` | 54 | `item_total: 3`, `item_from: 0`, `item_to: 2`, `next_offset: 2` |

Fixed evidence: `~/eggsearch-evidence/2026-12-03/trial-tool-surface/fixed/` and
`fixedbundle/`; a durable copy is retained with the plan's evidence record.

## Not delivered

The trial recorded further findings that this milestone did not own: warning duplication,
`providers_failed` reconciliation, `next_actions` executability, `provider_status` detail-level
cost and brief/compact equivalence, `response_detail` documentation, alias shape unification,
site cross-origin redirects, and `knowledge_brief` empty-state utility. They remain recorded in
the trial evidence without a registered plan.

## Status rule

Close M006 by recording the commit SHA here and flipping the plan, addendum, and registry to
`closed` in the same change. Do not modify predecessor closure records.

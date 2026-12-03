# M006 — Trial-Found Correctness Correctives

Status: closing
Date: 2026-12-03
Subsystem: MCP tool surface
Milestone class: invariant (fetch correctness, handoff integrity, bounded payload, envelope honesty)
Baseline: commit `79656757ecae6dbccc0d263ced964de76d040d24` on `release/v0.4.5`
Corrects: tool-surface succession M004 (repository-read consolidation, closed). None is reopened and
none of its acceptance criteria is withdrawn; this plan records defects that extend delivered
requirements.
Closure: `plans/closure/mcp-tool-surface/006-status.md` (written at closure)
Decision authority: `plans/003-planning-process.md` §7; `plans/002-long-term-roadmap.md`.
References: `src/mcp/tools/repo_fetch.rs`; `src/core/fetch_locator.rs`;
`src/core/code_evidence.rs`; `src/meta/suggested_fetches.rs`;
`src/core/evidence_bundle.rs`; `src/meta/evidence_bundle.rs`;
`src/mcp/tools/batch_fetch.rs`; `src/mcp/tools/common.rs`;
`docs/tool-matrix.md`; `architecture/fetch.md`; `architecture/mcp.md`;
ADR-0011 (bounded fetch); ADR-0016 (unified fetch and alias compatibility);
ADR-0022 (nine-tool surface).

Live evidence: `~/eggsearch-evidence/2026-12-03/trial-tool-surface/` (`findings.md`,
`probes.json`, `raw/`), from 45 stdio probes at the baseline.

Registration note: registered by the 2026-12-03 agent-style trial run. No code changed at
registration.

## Objective

Five defects observed when the MCP server was driven as a normal agent across all nine tools and
three aliases. Each is a correctness defect in an existing behaviour, not a missing capability.

1. A repository fetch with no `ref_name` assumes `main` and returns an opaque 404 for any
   repository whose default branch is not `main`.
2. `build_evidence_bundle` discards the text of fetch results passed verbatim, and reports every
   source as unfetched, with no error.
3. The bundle ignores a source card's `stable_id`, so its `source_id` cannot be joined back to the
   search results it came from.
4. A repository fetch with a line span returns the whole file in `document.blocks` and
   `document.chunks`, so a 12-line request carries the full-file payload.
5. `max_items` truncation reports neither `item_total` nor the processed window in the response
   envelope, so the caller sees `items_requested: 2` for a 3-item request and `truncated: false`.

## Observed defects and why verification missed them

### T1 — Repository fetch assumes the ref is `main`

Probes 12, 15, and 17 returned `http_status: HTTP error: 404` for existing paths in
`tokio-rs/tokio` and `serde-rs/serde`; probes 16, 20, 21, 26, and 43 succeeded with
`ref_name: master`, and probe 19 succeeded for a `main`-default repository. The default is set in
`src/mcp/tools/repo_fetch.rs:211` and `:250`, `src/core/fetch_locator.rs:87`,
`src/core/code_evidence.rs:405`, and `src/meta/suggested_fetches.rs:299`.

Why verification missed it: every unit fixture supplies `ref_name: Some("main")`, so the default
branch never participates in a test, and no test asserts a resolved ref other than the requested
one.

### T2 — The bundle discards verbatim fetch text

Probe 23 passed `fetch` results into `fetches` exactly as the tool description instructs. The
result contained `fetched_items` without a `text` key and five `source_unfetched` gaps. Probe 27
with a flat `{url, text, source_id}` preserved 8,881 characters.

Why verification missed it: `EvidenceFetchInput` only models the flat shape, and both fixtures
construct that shape directly (`src/meta/evidence_bundle.rs` tests). No test feeds a serialized
`fetch` response through the tool boundary.

### T3 — The bundle ignores `stable_id`

Probe 23's source cards used `stable_id`; the bundle re-derived `source_id` and emitted no
`original_id`. Probe 28 passed `id` and received `original_id`, confirming only `id` is read.

Why verification missed it: `EvidenceSourceInput.id` is the only accepted key, and the dedup tests
use it directly.

### T4 — The span does not bound the document payload

Probe 21 requested lines 1–12 of a 60-line file: `text` and `lines` were the span, while
`document.blocks` covered lines 1–60 and `chunks` held the whole file (8,579 payload bytes for
578 returned characters). Probe 45 showed the same shape degrading differently at 1,382 lines.

Why verification missed it: the response reuses `resp.document` from the HTTP fetch
(`src/mcp/tools/repo_fetch.rs:636`), and no test compares a span's document range with its returned
line range.

### T5 — `max_items` omission is not in the envelope

Probe 33 requested 3 items with `max_items: 2`: the warning `batch_item_count_truncated` named the
omission, but the envelope carried no `item_total` and `truncated: false`, and
`telemetry.items_requested` was 2. Probe 34 with `offset` carried `item_from`, `item_to`, and
`item_total`.

Why verification missed it: `with_addressing_keys` is applied only when `offset` or `limit` is
supplied (`src/mcp/tools/batch_fetch.rs:958`), and the fixtures for `max_items` assert warnings
and item counts, not envelope keys.

## Invariants

- Nine canonical tools, three callable compatibility aliases; no new tool, alias, argument, preset,
  provider, default, configuration key, or `WarningCode`.
- The advertised schemas and the `tools/list` fingerprint do not change. A deserialization alias and
  a schema-skipped envelope field are input conveniences, not advertised properties.
- Repository fetch remains bounded, authorized, and sanitized; no new outbound path and no
  unbounded read.
- Deterministic IDs keep their current construction for a given normalized input.
- Tests stay keyless, offline, and browser-free.

## Work packages

### WP1 — Resolve the repository default ref

- Add one host-aware default: `HEAD` for GitHub, GitLab, and Codeberg (verified 200 on all three),
  and the current `main` for Gitea/Forgejo, whose branch-URL form does not resolve `HEAD`
  without a server to verify.
- Apply it in `repo_fetch`, `resolve_fetch_target`, `code_evidence`, and `suggested_fetches`.
- Report the resolved ref in the existing `ref_resolved` field; never invent a ref in the error.
- A 404 for an explicit `ref_name` keeps its current shape.

### WP2 — Accept a verbatim fetch envelope in the bundle

- Add a schema-skipped, deserialization-only envelope to `EvidenceFetchInput` carrying
  `text`, `url`, `final_url`, and `status`.
- Read `url` from the envelope when the flat field is absent, and `text` from the envelope before
  the flat field. Accept `ok` as the alias of `fetched` and `label` as a URL fallback when it is
  an http(s) URL.
- Accept `stable_id` as the alias of `EvidenceSourceInput.id` so `original_id` survives.
- Reject nothing that worked before; a fetch input that yields no text for a succeeded item must
  now be visible as `fetched: true` with no text only when the caller supplied no text.

### WP3 — Bound the repository document to the returned span

- When the returned slice is narrower than the file (span, explicit range, symbol, or character
  clamp), do not attach the whole-file `resp.document`. Build no replacement: `text` and `lines`
  already carry the span, and workspace source fetch returns `document: None`.
- Keep the document for a full-file repo fetch and for non-source representations (PDF and other
  container documents).

### WP4 — Report the item window whenever items are omitted

- Apply `with_addressing_keys` whenever `offset`/`limit` is supplied or the resolved window does
  not cover every item, not only in the addressed case.
- Keep `truncated` meaning per-item content truncation; the window fields carry batch omission.

### WP5 — Documentation

- `docs/tool-matrix.md`: state the default-ref rule and that the bundle accepts verbatim fetch and
  source entries.
- `architecture/fetch.md` and `architecture/mcp.md`: state the span-bounded document rule and the
  item-window envelope rule where the existing text describes those responses.
- Do not restate tool inventories in `AGENTS.md`.

### WP6 — Verification and closure

- Focused suites and the live re-trial below; closure record with the commit, the probes, and the
  measured before/after payloads.

## Verification

Focused:

```bash
cargo test --locked --all-features --test repo_fetch --test batch_fetch \
  --test evidence_bundle --test mcp_tools --test repo_workflow
cargo test --locked --all-features --test tool_inventory_parity --test docs_tool_names
```

Broad: `make check`.

Live re-trial: the same `tools/call` probes for T1 (tokio and serde with no ref), T2/T3 (verbatim
fetch output into the bundle), T4 (12-line span payload), and T5 (`max_items` without `offset`),
retained under `~/eggsearch-evidence/2026-12-03/trial-tool-surface/fixed/`.

## Acceptance criteria

- A repository fetch with no `ref_name` succeeds on a `master`-default and a `main`-default
  repository, and `ref_resolved` names the ref actually used.
- A bundle built from verbatim `fetch` and `web_search` output carries the fetched text, links the
  fetched source, and exposes the input `stable_id` as `original_id`.
- A 12-line repository span returns a payload without whole-file blocks, and its payload is a
  fraction of the baseline 8,579 bytes.
- `max_items` truncation reports `item_from`, `item_to`, and `item_total`.
- `make check` is green and the `tools/list` fingerprint is unchanged.

## Stop conditions and non-goals

- Stop if `HEAD` is not resolvable for a host without a server; keep that host's existing default
  and record it.
- Stop if bounding the document requires a new public type or an advertised output-schema property.
- Stop if accepting the fetch envelope changes the advertised input schema or fingerprint.
- Non-goals: T3's full ID-preservation redesign, warning deduplication, `providers_failed`
  reconciliation, `next_actions` executability, detail-level differentiation, and alias shape
  unification; those remain recorded findings without a registered plan.

## Closure evidence

- Commit and diff for WP1–WP5.
- Focused and broad test results.
- Live re-trial probes with before/after payload sizes.
- Closure record at `plans/closure/mcp-tool-surface/006-status.md`; addendum and registry updated
  in the same change.

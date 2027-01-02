# M062 — A Cache-Hit Fetch Re-Frames the Title for the Wrong URL

Status: closed
Date: 2026-12-14
Owner: `fetch` derived-cache projection and title framing
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `ec59899` on `release/v0.4.5` (`eggsearch 0.4.5`), dirty working tree with the 15 uncommitted M005 files
Predecessor (closed, not reopened): M019 (`plans/closure/agentic-retrieval-integrity/019-status.md`), fetch document budget and trust framing. This plan preserves M019's budget, truncation, and trust-envelope decisions and corrects only the cache-hit title/description frame.
Registered by: the 2026-12-14 agent trial over `mcp stdio`; evidence `~/eggsearch-evidence/2026-12-14/agent-trial/TRIAL.md` and probes `repro-probes/repro_fetch_com_1.json`, `repro_fetch_org_1.json`, `repro_fetch_com_2.json`, and `repro_fetch_org_2.json`.

Why ready and not proposed: the defect is reproducible with two URLs, the cache key already excludes the URL, and the miss path already frames title and description with the final URL. The hit path must produce the same frame for the URL it actually returns; no product policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M062.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: untrusted text keeps its provenance label, and optimization is optimization-with-equivalence.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a trust frame names the document and URL it qualifies; cached derived content is not a new source.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0006 (deterministic identity and ordering).
- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. A cache hit returns the requested URL's document with the title trust frame naming a previously fetched URL, so the response attributes one URL's title to another.

## Current implementation evidence at `ec59899`

### A1 — the probes

`repro-probes` fetched `https://example.com/` and `https://example.org/` on misses, then fetched each again on hits under the default configuration.

| Probe | URL / `final_url` | Outcome | Framed title id | Framed text id |
|---|---|---|---|---|
| `repro_fetch_com_1` | `https://example.com/` | miss | `https://example.com/` | `https://example.com/` |
| `repro_fetch_org_1` | `https://example.org/` | miss | `https://example.org/` | `https://example.org/` |
| `repro_fetch_com_2` | `https://example.com/` | hit | `https://example.org/` (wrong) | `https://example.com/` |
| `repro_fetch_org_2` | `https://example.org/` | hit | `https://example.org/` | `https://example.org/` |

On `repro_fetch_com_2` the response envelope and `text` frame identify `https://example.com/@/, while the framed title carries `id=https://example.org/` from the shared derived cache entry. A caller that trusts the title frame attributes the wrong page title to `example.com`.

### A2 — the code path

- `src/fetch/cache.rs:654 build_raw_response_hash` hashes the response body (and extraction inputs), and `:713-734 build_derived_key_scoped_with_route` excludes the request URL so caller windows share one derived entry.
- `src/mcp/tools/web_fetch.rs:580-597` performs the derived lookup.
- `src/mcp/tools/common.rs:1295-1306 derived_cache_entry` stores the derived response's `title` and `description`; `:1219-1292 cached_document_response` copies them at `:1244-1245` and calls `project_cached_response` at `:1291`.
- `src/mcp/tools/common.rs:1193-1217 project_cached_response` re-projects and re-frames `text` but not `title` or `description`.
- On a miss, `src/fetch/client.rs:1520-1543` sanitizes and frames title and description with the hit's `final_url`.
- `renderer_version` is pinned at 8 in `src/fetch/cache.rs:69,240,736`; `architecture/fetch.md:287-296` documents the derived key and stored title/description/text.

### A3 — why existing tests missed it

`tests/mcp_tools.rs:2489 cache_hit_matches_miss_and_reprojects_per_window` exercises one URL across a miss and a hit, so the stored title frame id and the hit URL match by construction. `src/fetch/cache/tests.rs:587 html_derived_keys_share_one_entry_across_caller_windows` checks cache-key identity across windows, not the rendered title frame. No test fetched two distinct URLs that share a derived entry.

## Objective

1. Store the derived entry's title and description URL-neutrally rather than baking one fetch's final URL into the stored value.
2. On a cache hit, project and frame title and description with the hit's `final_url` (using the same sanitization and framing path as a miss); keep the existing `text` projection.
3. Bump `renderer_version` from 8 to 9 so older entries with a pre-framed title are not reused.
4. Keep derived entries shared across caller windows and preserve `sanitize_output`, trust markers, truncation, and budget behavior.
5. Update `architecture/fetch.md:287-296` to state that the derived entry stores URL-neutral title/description and the hit path frames them for the hit's final URL.

## Non-goals

- Do not include the URL in the derived cache key; sharing across caller windows and URL variants stays.
- Do not change the markdown/readable extraction or the document text.
- Do not change fetch budgets, item windows, extract modes, continuation, aliases, or the advertised tool surface.
- Do not weaken `sanitize_output` or the external-untrusted trust fence.

## Invariants that cannot regress

- On every hit, the title frame id and description frame id equal the response's `final_url`, and the text frame id does too.
- A same-URL hit and subsequent miss produce the same framed title, description, text, and trust markers (apart from timestamps/cache-status fields).
- Two distinct URLs that share one derived entry each get their own `final_url` frame for title, description, and text.
- `sanitize_output: false` and `sanitize_output: true` behaviors remain distinct and preserve their existing markers.
- Old renderer-version-8 entries are invalidated; no stale pre-framed metadata survives.
- The advertised `tools/list` surface is byte-identical.

## Expected production changes

- `src/fetch/cache.rs`: bump `renderer_version` 8 → 9; adjust stored derived metadata so title and description are URL-neutral.
- `src/mcp/tools/common.rs`: in `cached_document_response` / `project_cached_response`, frame title and description using the hit's `final_url`, matching the miss path; keep text projection and trust flags.
- `src/mcp/tools/web_fetch.rs` and `src/fetch/client.rs`: ensure the miss path populates the cache entry with URL-neutral metadata and the response path frames with the same helper.
- Tests: `tests/mcp_tools.rs` for the two-URL sequence and hit/miss equality; `src/fetch/cache/tests.rs` for the metadata shape and version invalidation.
- Docs: `architecture/fetch.md:287-296`.

## Migration and compatibility

Cache format only. Bumping `renderer_version` invalidates version-8 derived entries; they are regenerated on the next fetch. No wire shape, argument, default, or tool list change. Cache behavior on a miss stays the same.

## Ordered work packages

1. **WP1 — Regress.** Add the two-URL miss/hit test and confirm the title frame id mismatch before editing.
2. **WP2 — Store.** Make the derived entry's title/description URL-neutral and bump `renderer_version` to 9.
3. **WP3 — Project.** Frame title and description for the hit's `final_url` on every cached hit, reusing the miss framing logic.
4. **WP4 — Cover.** Add tests for two URLs sharing one derived entry, hit/miss parity, version invalidation, and `sanitize_output` both ways.
5. **WP5 — Docs.** Correct `architecture/fetch.md:287-296`.
6. **WP6 — Mutation.** Restore the URL-baked stored title (or skip the hit re-frame); observe the new test fail; revert.
7. **WP7 — Verify and record.** Run focused suites and `make check`; record closure, registry row, and addendum row under `~/eggsearch-evidence/2026-12-14/m062/`.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib fetch::cache
    RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check

## Static guards and docs to update

- `architecture/fetch.md:287-296` (derived entry contents and hit projection).
- `docs/test-inventory.md` and `architecture/testing.md` when suite counts change.
- Advertised-surface tests must confirm zero byte change.

## Acceptance criteria

1. A live replay of `repro_fetch_com_1` → `repro_fetch_org_1` → `repro_fetch_com_2` returns `id=https://example.com/` on the hit's title and description frames.
2. A hit for `example.org` returns `id=https://example.org/` on title, description, and text frames.
3. Same-URL hit and miss produce equivalent framed content and trust markers.
4. A shared derived entry serves two URLs with no cross-URL frame leakage.
5. `renderer_version` is 9 and version-8 entries are not reused.
6. The advertised surface is unchanged and `make check` exits 0.

## Stop conditions

- If a stored body can differ for two final URLs that share a derived key, keep the entry URL-neutral and ensure title/description framing uses only content valid for the hit; if title cannot be attributed safely, omit the title frame rather than label it with another URL and record the decision.
- If bumping `renderer_version` invalidates a retained fixture unrelated to this defect, update the fixture with the retained migration evidence instead of weakening the version bump.
- If a caller-visible contract assumes pre-framed stored titles, stop and record the compatibility conflict rather than removing the frame.

## Required closure evidence

- Before/after probe JSON for the two-URL sequence and a real `mcp stdio` replay.
- The rendered title/description/text frame ids, renderer-version change, and hit/miss parity result.
- Mutation failure output with the reverted working tree and focused plus `make check` logs under `~/eggsearch-evidence/2026-12-14/m062/`.
- Closure record `plans/closure/mcp-tool-surface/062-status.md` plus the registry and addendum rows.
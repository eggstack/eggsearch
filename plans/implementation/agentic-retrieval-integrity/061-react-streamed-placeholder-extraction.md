# M061 — React Streamed Placeholder Extraction

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: invariant (content fidelity)
Baseline: commit `b61fe92548ddf245f2d107f401bdb9f9467f133c`
Decision authority: user approval of the 2026-12-01 sharp-search comparison. New work, not a
corrective pass; it extends extraction fidelity without changing any closed milestone's contract.

References: ADR-0022 (agent-facing contract); M055 (active, extractor completeness); M007
(web-acquisition-expansion, the `renderer_version` precedent); `architecture/fetch.md`;
`AGENTS.md` § Scraper Fidelity (fixture-backed parser behaviour).

## Objective

Recover body text from pages that use React's streaming SSR placeholder protocol, which today
extracts as loading skeleton or nothing.

React 18/19 streaming moves late content into place after the initial HTML: the server emits a
placeholder (often inside `<template>`) and an inline script calls
`$RC(boundaryId, contentId)` or `$RS(segmentId, placeholderId)` to relocate the real nodes. A
streamed page therefore contains the content in the HTML, but not in the position a DOM-order walk
reads. sharp-search implements this remapping (`place_streamed` in its `src/fetch.py`) and
eggsearch does not.

## Evidence (2026-12-01)

`grep -rn '\$RC|__next_f|\$RS' src/` returns no matches. The extractor walks the parsed DOM in
document order and has no notion of a placeholder that is filled by a script call. Every existing
extraction fixture is static SSR, so nothing asserts that a streamed page yields its body text.

This is an extraction gap, not a challenge capability: it is independent of bot detection, applies
to any origin that adopted streaming SSR, and is testable offline with a synthetic fixture.

## Contract and invariants

- No JavaScript is executed and no browser is required. The pass pattern-matches script text and
  relocates nodes; it never evaluates it.
- Every scan and every move is bounded. A page that exceeds a bound keeps its current output rather
  than producing a partial remap.
- A page with no placeholder protocol is byte-identical to today's output.
- Extracted text remains untrusted and is sanitized by the existing tiers.
- Keep the nine tools, aliases, arguments, providers, and trust framing unchanged.

## Expected production changes

| File | Change |
|---|---|
| `src/fetch/render/streaming.rs` | New pure pass: locate placeholder nodes, parse the two calls from bounded inline-script text, relocate content, report the move count. |
| `src/fetch/render/blocks.rs` | Run the pass on the parsed document before the block walk. |
| `src/fetch/cache.rs` | `renderer_version` 6 → 7 (see Compatibility). |
| `tests/web_fetch_integration.rs` | Streamed fixture yields body text; a non-streamed page is unchanged. |
| `tests/fixtures/fetch/nextjs-streamed.html` | New synthetic fixture with a recorded-provenance note. |

No dependency, CLI, configuration, provider, or packaging change.

## Work packages

### WP1 — Placeholder pass (M)

`pub fn place_streamed(root: &NodeRef) -> usize` in a new `src/fetch/render/streaming.rs`:

- Collect inline `<script>` text, bounded to 64 script nodes and 512 KiB total.
- Extract `$RC(a,b)` and `$RS(a,b)` call pairs with a literal scanner, not a general parser.
- `$RS`: relocate the node with id `b` into the position of the node with id `a`, then drop the
  placeholder wrapper.
- `$RC`: relocate the node with id `b` to the position of the node with id `a`, removing the
  loading fallback from `a` up to the matching `<!--/$-->` comment, counting the `$`, `$?`, `$!`, and
  `/$` boundary comments for depth.
- Stop at 256 moves. A missing id, a self-referential pair, or a malformed depth count skips that
  pair and continues; the pass never panics and never removes content it could not place.

### WP2 — Placement in the walk (S)

Call the pass once on the parsed document, before `select_content_root`, so the content root itself can
be a relocated node. The move count is available to the caller for the acceptance test.

### WP3 — Fixtures, version, documentation (M)

- `tests/fixtures/fetch/nextjs-streamed.html`: synthetic reconstruction carrying a
  `<template id="B:0">` skeleton, two boundary comments, and inline `$RC`/`$RS` calls that move
  real paragraphs into place. Record it as synthetic in the fixture README; never claim a live
  capture.
- `tests/web_fetch_integration.rs`: the streamed fixture returns its paragraphs; a control page
  with the same text and no protocol returns identical output; a page with a dangling id returns its
  unmodified output.
- Bump `renderer_version` to 7 and update the test that pins it.

## Ordering and dependencies

WP1 with unit tests, then WP2, then WP3. Dependencies: hard — none. Interface — M055 (active: owns
extractor completeness; this plan must not claim its sparse/selector findings), M007 (closed: the
`renderer_version` bump convention).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'fetch::render::streaming'
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

## Compatibility and migration

`renderer_version` is a cache-key component. Bumping 6 → 7 invalidates derived entries once: a
previously cached streamed page is re-extracted on next fetch, which is the intended effect, and an
unchanged page re-derives to identical text. State the one-time invalidation in `CHANGELOG.md`.
No snapshot key changes and no stored row is rewritten.

## Acceptance criteria

- A streamed fixture returns its real paragraphs, and the pass reports a non-zero move count.
- A control page without the protocol returns byte-identical output and reports zero moves.
- A malformed or dangling reference leaves the document unmodified rather than dropping content.
- No JavaScript is evaluated; no browser is required; the suite is keyless and network-free.
- `renderer_version` is 7 and a test pins it.
- `make check` and the planning consistency check pass on the candidate.

## Stop conditions and non-goals

Stop if the pass needs a JavaScript engine, a DOM library beyond the existing parser, or a
dependency addition.

Do not parse `self.__next_f.push` flight payloads: that is a serialized component stream, not a
DOM relocation, and reconstructing it is a separate decision. Do not change the block walk, the
content-root selection, or the selector behaviour — M055 owns those.

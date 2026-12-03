# M077 — Fetch Document Identity and Render Escalation

Status: closed
Date: 2026-12-03
Subsystem: agentic retrieval integrity
Milestone class: corrective (fetch signalling precision) plus documentation
Baseline: commit `33e9b95` on `release/v0.4.5`
Extends: M068 (warning typed-code conformance, closed), M069 (extraction-signal trigger, closed),
M071 (producer coverage, closed). Corrective scope follows `plans/003-planning-process.md` §7.
Closure: `plans/closure/agentic-retrieval-integrity/077-status.md`

Decision authority: this plan authorises no new tool, argument, provider, default, preset, or
advertised-schema key, and no change to `isError` semantics. It may add **at most one**
`WarningCode`, and only if WP3's recorded decision gate shows that `render_suspected` cannot
carry the signal.
References: `src/core/warning.rs`; `src/fetch/challenge.rs`; `src/fetch/classify.rs`;
`src/fetch/site_map.rs`; `src/mcp/tools/batch_fetch.rs`; `tests/web_fetch_integration.rs`;
`docs/tool-matrix.md`; `docs/agent-workflows.md`; `architecture/fetch.md`.

## Objective

Make `fetch` report what it actually returned. Three live outcomes from the 2026-12-03 surveys
are misdescribed today.

## Current implementation evidence

All four findings are reproducible from retained artifacts under
`~/eggsearch-evidence/2026-12-03/site-survey/` and `~/eggsearch-evidence/2026-12-03/social-fetch/`.

1. **Challenge false positive.** `https://medium.com/about` returned genuine page text
   (1,754 chars, byte-identical to the rendered extraction) while carrying
   `fetch_challenge_page` (`payload-medium-static.json`). A caller that filters on the code
   discards a valid document.
2. **Unlabelled non-document response (consent wall).** `https://www.amazon.com/dp/B08N5WRWNW`
   returned HTTP 200, 213 chars of "Click the button below to continue shopping", `ok: true`,
   and only `untrusted_external_content` (`payload-amazon-product-static.json`).
3. **Unlabelled non-document response (JS shell).** `https://www.reddit.com/r/rust/comments/1q7c1ff/...`
   returned HTTP 200, 127 chars of frame markers with no `render_suspected`, while
   `old.reddit.com` and `youtube.com` did receive that code in the same run.
4. **Render can regress a working page.** `https://www.npmjs.com/package/react` returns content
   statically (1,290 chars) and `browser_manual_interaction_required` when rendered, so
   `render: "browser"` is not a safe default for arbitrary URLs.

Supporting facts: the challenge code is produced in `src/fetch/challenge.rs`
(`WarningCode::FetchChallengePage` at :104 and :379), `render_suspected` is a string constant
(`src/fetch/classify.rs:26`) backed by `WarningCode::RenderSuspected`
(`src/core/warning.rs:124`), and a blocked item reports `ok: false` with
`error: "upstream_failed: http_status: HTTP error: 403"` while the tool envelope keeps
`isError: false` (`src/mcp/tools/batch_fetch.rs`).

## Non-goals

- No change to `isError`; the item-level `ok`/`failed` contract is documented, not redesigned.
- No new tool, argument, provider, default, or advertised-schema key.
- No benchmark or performance work; the 2026-12-03 figures need no action.

## Invariants that cannot regress

- A real interactive challenge still produces `fetch_challenge_page` (Quora, Reddit, npm).
- A blocked fetch still reports `upstream_failed` with the HTTP status, and a successful fetch
  still reports `ok: true`.
- Warning codes remain stable strings; no existing code is renamed or repurposed.
- The advertised tool contract and its pinned fingerprints are unchanged.

## Work packages

### WP1 — Capture the fixtures and pin today's behaviour

Add captured responses under `tests/fixtures/` for: `medium.com/about` (false positive),
`amazon.com` consent wall, the Reddit www shell, a Quora challenge (positive control), the
YouTube shell (positive control for `render_suspected`), and two clean controls (MDN, BBC).
Pin the current classification in `tests/web_fetch_integration.rs` so every later change is
measured against a green baseline.

### WP2 — Correct challenge-detection precision

Change `src/fetch/challenge.rs` so `FetchChallengePage` requires one of three sufficient
conditions: a proof-of-work container (Anubis, ALTCHA); an interactive instruction visible in
the readable extraction; or an extraction below `CHALLENGE_TEXT_FLOOR` (200 readable
characters). A substantial extraction is a document even when its markup embeds a CAPTCHA
widget, a platform script, or a prose marker. The live record's byte-identical static and
rendered extracts are the evidence for that threshold, not a runtime comparison: `fetch` never
renders in order to classify. Evidence of the rule belongs beside `detect`; the Medium fixture
must lose the code while Quora, Reddit, and npm keep it.

### WP3 — Decide and implement the non-document signal

The decision gate: can `render_suspected` carry both "needs a renderer" and "this is not the
requested document"? If yes, extend its producers in `src/fetch/classify.rs` and leave the
vocabulary alone. If no, add exactly one `WarningCode` (for example
`fetch_interstitial_page`) with its string, message, docs row, and contract tests in the same
change. The Amazon consent wall and the Reddit shell are the two fixtures that must classify
correctly, and the MDN/BBC controls must stay clean.

### WP4 — Document the envelope and render escalation

In `docs/tool-matrix.md` and `docs/agent-workflows.md`: the item-level failure contract
(`isError` stays false; read `failed`, `ok`, and the item `error`), the meaning of
`fetch_challenge_page` and `render_suspected`, and the npm counterexample that makes
`render: "browser"` an explicit escalation rather than a default.

## Expected production changes

`src/fetch/challenge.rs` (precision), possibly `src/core/warning.rs` and
`src/fetch/classify.rs` (one code or one producer), `tests/web_fetch_integration.rs` plus
fixtures, and the two documentation files above. No migration, no cache-key change, no
`renderer_version` bump, no schema change.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test provider_capability_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
bash packaging/check-contract.sh && bash packaging/check-repo-hygiene.sh
```

Live re-run against the seven fixture URLs in both static and rendered modes, with the
artifacts retained under `~/eggsearch-evidence/<date>/m077/`.

## Acceptance and stop conditions

- Medium loses `fetch_challenge_page`; Quora, Reddit, and npm keep it.
- The Amazon consent wall and the Reddit shell carry a named non-document signal; MDN and BBC
  carry none in the same run.
- Documentation matches behaviour, and `make check` is green.
- Stop and re-scope if WP2's precision rule breaks the positive controls, or if WP3's chosen
  code would require re-pinning the advertised contract.

## Required closure evidence

A requirement-to-evidence matrix, the before/after classification table for the seven fixtures,
the live artifact paths, the WP3 decision record.

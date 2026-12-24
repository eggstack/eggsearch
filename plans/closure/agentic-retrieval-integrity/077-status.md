# M077 Fetch Document Identity and Render Escalation — Closure Evidence

Status: closed
Date: 2026-12-03

## Source plan and roadmap

Source plan: `plans/implementation/agentic-retrieval-integrity/077-fetch-document-identity-and-render-escalation.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M077

Registered by: `plans/registry.md` revision 17, from the 2026-12-03 live site and social-fetch
surveys.

Decision authority: the source plan. No new tool, argument, provider, default, preset, or
advertised-schema key, and no `isError` change. Exactly one `WarningCode` was added, through the
WP3 decision gate recorded below.

## Repository baseline reviewed

Reviewed base: `33e9b95` on `release/v0.4.5`, which is also `origin/release/v0.4.5`. M077's source,
test, and documentation changes were validated in the working tree on that base. The tree also
carries the uncommitted M076 work and the uncommitted README performance section, which this
milestone neither edits nor attributes to itself. No commit or push was made. That tree was later committed as `c478f0e` on `release/v0.4.5`, together with M076; the dependency remediation is `7c67254`, below it.

## Executive finding

`fetch` now names what it returned. Challenge labelling requires one of three sufficient
conditions: an interactive instruction visible in the readable extraction; an Anubis or ALTCHA
proof-of-work container; or an extraction below `CHALLENGE_TEXT_FLOOR` (200 non-whitespace
characters) carrying a recognised title or markup marker. A successful HTML response that returns
a consent or continuation gate, or that yields no readable text at all, carries the new
`fetch_interstitial_page` warning naming its kind.

The live re-take on the same day shows the Medium false positive gone at an unchanged 1,754-character
extraction, the Amazon consent gate and the Reddit www shell now named as non-document responses,
and the Quora verification wall, the rendered Reddit humanity check, the Cloudflare wall, and the
Anubis/ALTCHA fixtures still carrying `fetch_challenge_page`.

## Requirement-to-evidence matrix

| Finding | Package | Result and evidence |
|---|---|---|
| Six surveyed shapes were reproducible only from retained payloads | WP1 | `tests/fixtures/m077/` carries six bodies with provenance in `tests/fixtures/m077/README.md`: `medium-article.html`, `cloudflare-wall.html`, `amazon-consent-gate.html`, `reddit-empty-shell.html`, `reddit-humanity.html`, and `clean-article.html`. Two are verbatim captures from 2026-12-03, three are distilled from the retained payloads, and one is a composed control. |
| The classification needed a green pin before it changed | WP1 | Seven integration tests at `tests/web_fetch_integration.rs:5342-5425` serve each fixture through the real web-fetch handler under `render: "http_only"`; the suite passes 159 with 1 ignored. |
| `fetch_challenge_page` fired on a page that returned its document | WP2 | `src/fetch/challenge.rs:104` gates every marker except a proof-of-work container and visible challenge text behind `readable_chars(text) >= CHALLENGE_TEXT_FLOOR` (`:83`, `:116`). The Medium fixture keeps its 1,754-character extraction and loses the code (`web_fetch_keeps_medium_article_with_challenge_markup_as_document`). |
| Widget and platform-script markers are markup a document can embed | WP2 | `a_widget_embedded_in_a_document_does_not_mask_the_document` (`src/fetch/challenge.rs`) pins that a 880-character article carrying `g-recaptcha` is not a challenge. The floor is the runtime form of the plan's "matches the rendered extraction" clause, which cannot be a runtime render comparison because `fetch` never renders in order to classify. |
| Real walls had to keep the code | WP2 | `web_fetch_marks_cloudflare_wall_as_verification_challenge` (200, `Cloudflare` wall body) and `web_fetch_marks_reddit_humanity_page_as_interactive_challenge` pin the two families; the Anubis and ALTCHA tests in the same file still pass unchanged, and the live re-take keeps `fetch_challenge_page (verification)` on Quora at 160 characters. |
| `render_suspected` could not carry "this is not the document" | WP3 | Decision record below. |
| A successful gate or shell was unlabelled | WP3 | `src/fetch/classify.rs:232` classifies a 2xx HTML response with no readable text as `EmptyShell` and one under 400 readable characters carrying a `CONSENT_GATE_MARKERS` instruction as `ConsentGate`; `interstitial_warning` (`:252`) names the kind; `src/fetch/client.rs:1791-1798` emits it only when no challenge was detected, so the two codes never describe the same response. |
| The new code had to be a stable string with a documented row | WP3 | `WarningCode::FetchInterstitialPage` at `src/core/warning.rs:118`, string `fetch_interstitial_page` at `:280`, severity `warning` at `:380`, recommended action at `:539`. `an_interstitial_warning_names_its_kind` pins code, string, and both messages. |
| The item-level envelope and the render counterexample were undocumented | WP4 | `docs/tool-matrix.md:152` and `:206`, `docs/agent-workflows.md` § Reading a `fetch` result, `architecture/mcp.md:153`, and `architecture/fetch.md` § Challenge pages on the HTTP path now state the `isError`-versus-item contract, the three warning meanings, the precision rule, and both dated render counterexamples. `docs/test-inventory.md` names the new suite coverage. |
| The advertised contract and the warning vocabulary stayed stable | Invariants | No tool, argument, provider, default, or schema change: the integration, tool-matrix, and docs-contract tests pass, and `bash packaging/check-contract.sh` reports `planning-consistency: ok`. No existing `WarningCode` was renamed or repurposed. |

## WP3 decision record

Question: can `render_suspected` carry both "this response needs a renderer" and "this response is
not the requested document"?

Answer: no. Three reasons, each from the retained record or the producer's own code.

1. **The producer cannot fire on either shape by construction.** `render_suspected` is emitted only
   under `auto` when `content_arrives_after_scripting` holds, which requires at least two script
   tags and at least 32 body bytes per readable character (`src/fetch/classify.rs`). The Amazon
   gate carries no scripts at all and 213 readable characters; the Reddit www shell yields no
   readable text. Neither shape describes script-mounted content.
2. **Its message names a retry that the record shows does not work.** The producer emits
   `render_suspected: retry with render: "browser"` and the code's recommended action is
   `Retry with render: "browser".` In the live re-take the Amazon URL returns `upstream_failed`
   HTTP 404 when rendered, and the Reddit URL returns the `Interactive challenge detected` refusal.
   Attaching that instruction to either outcome would be wrong advice.
3. **Extending the producer would change an existing code's meaning,** which the plan's invariants
   forbid.

Decision: add exactly one code, `fetch_interstitial_page`, with two kinds. Challenge detection
runs first, so a challenge page is never also reported as an interstitial. The recorded alternative
— no new code and no signal — was rejected because it leaves both shapes reading as successful
documents, which is the defect the milestone exists to fix.

## Before and after classification

Before: the retained 2026-12-03 survey payloads under `~/eggsearch-evidence/2026-12-03/site-survey/`
and `~/eggsearch-evidence/2026-12-03/social-fetch/` (probes at 15:29 and 15:39 UTC).
After: `~/eggsearch-evidence/2026-12-03/m077/m077.json`, probe `20261203T171941Z`, debug build on
`33e9b95` plus the M077 change, `render: "http_only"` and `render: "browser"` per row.

| URL | Before (static) | After (static) | After (browser) |
|---|---|---|---|
| `https://medium.com/about` | 200, 1,754 chars, `fetch_challenge_page` (verification) | 200, 1,754 chars, advisory only | 200, 2,229 chars, advisory only |
| `https://www.amazon.com/dp/B08N5WRWNW` | 200, 213 chars, advisory only | 200, 213 chars, `fetch_interstitial_page` (consent gate) | item failed: `upstream_failed` HTTP 404 |
| `https://www.reddit.com/r/rust/comments/1q7c1ff/…` | 200, 127 chars, advisory only | 200, 127 chars, `fetch_interstitial_page` (empty shell) | 200, 371 chars, `fetch_challenge_page` (interactive), `manual_interaction_required: true` |
| `https://www.quora.com/What-is-the-meaning-of-life` | 200, 160 chars, `fetch_challenge_page` (verification) | 200, 160 chars, `fetch_challenge_page` (verification), `manual_interaction_required: true` | 200, 11,947 chars, advisory only |
| `https://www.youtube.com/watch?v=dQw4w9WgXcQ` | 200, 269 chars, advisory only | 200, 269 chars, advisory only | 200, 687 chars, advisory only |
| `https://developer.mozilla.org/en-US/docs/Web/JavaScript` | 200, 6,001 chars, advisory only | 200, 6,001 chars, advisory only | 200, 6,001 chars, advisory only |
| `https://www.bbc.com/news` | 200, 7,465 chars, advisory only | 200, 7,466 chars, advisory only | 200, 7,467 chars, advisory only |

The npm counterexample was re-taken separately: `~/eggsearch-evidence/2026-12-03/m077/npm.json`,
probe `20261203T171437Z`, shows `https://www.npmjs.com/package/react` returning 1,290 characters
statically and 337 when rendered, against a rendered `browser_manual_interaction_required` refusal
in the 15:39 survey. Rendering is neither a superset of the static result nor stable across
attempts on the same day.

## Deviations and findings

- **The WP2 predicate is a floor, not a render comparison.** The plan's sentence "cannot fire when
  the extracted body is substantial and matches the rendered extraction for the same URL" names a
  comparison that cannot be performed on the static path without rendering, which the plan's
  non-goals and the fetch contract forbid. The implemented predicate is the extraction floor, with
  the byte-identical 1,754-character static and rendered Medium extracts as the evidence that the
  floor identifies the same condition. The plan's WP2 text records the substitution.
- **CAPTCHA widget selectors are not sufficient structure.** `g-recaptcha`, `cf-turnstile`,
  `h-captcha`, `hcaptcha.com`, and `recaptcha/api` appear on ordinary documents that embed a
  login, comment, or contact form. Treating them as sufficient would re-create the exact defect
  this milestone fixes: a caller filtering on `fetch_challenge_page` would discard a valid
  document. They are therefore gated with the prose and platform-script markers, while Anubis and
  ALTCHA containers remain sufficient. `a_widget_embedded_in_a_document_does_not_mask_the_document`
  pins the decision.
- **The browser transport briefly converted a marked response into a refusal.** Routing the visible
  text into the browser disposition turned the rendered Reddit humanity check into
  `browser_manual_interaction_required` and dropped `fetch_challenge_page` on that surface. The
  disposition now stays on the refusal classifier while the challenge family reads the visible
  text, so the re-take returns the marked 371-character response with
  `fetch_challenge_page (interactive)`, matching the pre-M077 envelope. The intermediate probe was
  re-run and replaced, so no artifact records the withdrawn behavior; the finding is recorded here
  because the first live run showed it.
- **The replay gate keeps the pre-M077 classification.** `challenge_replay::detect_challenge` has no
  extraction to offer, so it passes an empty one; a refusal body is classified on its markup, which
  is the condition the replay path needs. No replay decision changed.
- **Two fixtures are distilled, not captured.** The live bodies behind the Reddit www shell and the
  Reddit humanity page were not retained; the fixtures reproduce their inputs (no readable text;
  visible `Prove your humanity` text with a `g-recaptcha` widget) and the README names each
  provenance.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --check
bash packaging/check-contract.sh
bash packaging/check-repo-hygiene.sh
```

Results: the library suite passes 4,047 tests; `web_fetch_integration` passes 159 with 1 ignored;
`cargo fmt --check` is clean; `check-contract.sh` reports `planning-consistency: ok` and
`catalog-verify: ok`; `check-repo-hygiene.sh` reports `repo-hygiene: ok`. The two documentation
checks are the ones the source plan's verification block names in addition to the full gate.

The first `make check` of this tree passed everything the milestone touches and then stopped in
`dependency-policy`. That failure was not an M077 regression: `Cargo.lock` and `deny.toml` were
unmodified relative to `HEAD`, so the same checkout without this milestone's edits failed
identically — the advisory database had moved under a lockfile this change never touched.

- `fmt`, `clippy` (`--all-targets --all-features -- -D warnings`), `feature-check`,
  `parity-check`, `test` (`--all-features`), and `hygiene` exited zero in that run; make builds
  prerequisites in declaration order, so a failing stage would have stopped the gate before
  `dependency-policy` ran.
- `dependency-policy` failed with `error[vulnerability]` RUSTSEC-2026-0628 against `calamine
  0.38.0` (a direct dependency of the default `documents` feature) and `error[yanked]` against
  `pin-project-lite 0.2.17`.
- Neither finding could be waived: `docs/dependency-security.md` forbids accepting a reachable
  vulnerability through the ignore mechanism. `cargo update --dry-run -p calamine` resolved
  nothing inside the pinned `0.38` requirement, while the advisory's patched range starts at
  `>=0.39.0`.

Both were then remediated rather than deferred, and the remediated tree passes the whole gate:

- `calamine` moved to `0.39.0` with no source change. The `documents` feature reaches the crate
  through `open_workbook_auto_from_rs`, which sniffs the container format, so the parsers the
  advisory names are not excluded by document classification; the version is the fix. The
  `sheet_names` / `worksheet_range` surface behind the feature is unchanged and the extraction
  tests pass unmodified.
- The yanked `pin-project-lite 0.2.17` entry was replaced by `0.2.19` in the root and
  `bindings/python` graphs. `fuzz/Cargo.lock` is a separate workspace outside the scanned graph
  and keeps its stale entry, which `make fuzz-smoke` regenerates on use.
- Both remediations are recorded under Remediated lockfile findings in `docs/dependency-security.md`.

A second `make check` on the remediated tree completes: `advisories ok, bans ok, licenses ok,
sources ok`, then `packaging-check` with `workflow-pin-check: ok`, `packaged-assets: ok`,
`planning-consistency: ok`, and `catalog-verify: ok`.

## Live artifacts

- `~/eggsearch-evidence/2026-12-03/m077/m077.json` — probe `20261203T171941Z`, seven URLs, both
  render modes, with one payload file per probe.
- `~/eggsearch-evidence/2026-12-03/m077/npm.json` — probe `20261203T171437Z`, the npm
  counterexample.
- `~/eggsearch-evidence/2026-12-03/m077/m077_probe.py` and `npm_probe.py` — the probe scripts.
- `~/eggsearch-evidence/2026-12-03/site-survey/` and `~/eggsearch-evidence/2026-12-03/social-fetch/`
  — the retained before-state payloads cited above.

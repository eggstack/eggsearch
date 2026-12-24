# M077 fetch classification fixtures

Response bodies for
`plans/implementation/agentic-retrieval-integrity/077-fetch-document-identity-and-render-escalation.md`.
Each file is served by a local test server; nothing here is fetched at test time.

| File | Provenance | Expected classification |
|------|------------|-------------------------|
| `medium-article.html` | Composed: the article text is the extraction retained in `payload-medium-static.json` under `~/eggsearch-evidence/2026-12-03/site-survey/`; the trailing `challenge-platform` script and the `verifying` flag reproduce the markup marker the live probe carried. | No `fetch_challenge_page`; no `fetch_interstitial_page`. |
| `cloudflare-wall.html` | Verbatim body captured from `https://medium.com/about` on 2026-12-03 (HTTP 403, `Just a moment...`). | `fetch_challenge_page` naming `verification`. |
| `amazon-consent-gate.html` | Verbatim body captured from `https://www.amazon.com/dp/B08N5WRWNW` on 2026-12-03 (HTTP 200, 158 readable characters, no scripts). | `fetch_interstitial_page` naming `consent gate`. |
| `reddit-empty-shell.html` | Distilled from `payload-reddit_post-static.json`, whose extraction was 127 characters of framing markers with no readable text. | `fetch_interstitial_page` naming `empty shell`. |
| `reddit-humanity.html` | Distilled from the block page captured from `https://www.reddit.com/r/rust/comments/1q7c1ff/` on 2026-12-03 (HTTP 200, `Prove your humanity`, `g-recaptcha`). | `fetch_challenge_page` naming `interactive`. |
| `clean-article.html` | Composed control page with no challenge, consent, or shell marker. | Trust advisory only. |

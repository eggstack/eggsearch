# Search Engines Deep Dive

**Location:** `src/meta/engines/` (50 files: 43 engine implementations plus 7 support modules)
**Purpose:** One self-contained implementation per upstream provider. Engines are internal to the
metasearch adapter — engine types never leak past `MetadataSearchAdapter`; callers receive
`crate::core::SourceCard` values. MCP tools call the adapter, never engines directly.

The 43 engines plus the local workspace backend cover the 44 registered provider IDs
(`KNOWN_PROVIDER_IDS` in `src/core/provider.rs`); `local_workspace` is served by the local
workspace backend (`src/meta/local_backend.rs`), not an engine file.

---

## File Map

| File | Responsibility |
|------|---------------|
| `mod.rs` | `SearchEngine` trait, `AdvisoryCapabilities`, engine struct definitions, shared transport builders (`build_http_client`, `build_http_client_with_egress`, `engine_timeout`), bounded body reader (`read_bounded_body`, `push_bounded_chunk`), `map_request_error` |
| `request.rs` | `EngineSearchRequest` — provider-neutral structured request; `RepoScope` (`owner`/`repo`, never reparsed from free text) |
| `models.rs` | `SearchResult`, `ResultMetadata` (issue/release/advisory/code-search merge), `AggregatedResult`, `EngineSearchBatch` / `EngineRetrievalMetadata` / `ScopeIndexStatus` |
| `normalizer.rs` | URL canonicalization: fragment strip, tracking-param strip, query-param sort, locale-prefix strip, index-file strip, trailing-slash trim, scheme/host lowercase |
| `error.rs` | `EngineError`: `Timeout`, `Http`, `BadStatus`, `RateLimited`, `ParseFailed`, `Blocked`, `NetworkError`, `Unsupported` |
| `test_harness.rs` | `mock`-gated `parse_html(provider_id, html, query, max_results)` used by the captured-fixture conformance suite; absent from default builds |
| `kev.rs` | Shared `KevClient`: fetches and caches the CISA Known Exploited Vulnerabilities catalog (used by the `cisa_kev` engine and by `ServerState` for KEV enrichment) |
| `<provider>.rs` × 43 | One upstream mapping each: request shaping, bounded read, response parse, `SearchResult` construction |

Verify the count with `ls src/meta/engines | wc -l` (50, including `mod.rs`, `request.rs`,
`models.rs`, `normalizer.rs`, `error.rs`, `kev.rs`, `test_harness.rs`).

---

## The `SearchEngine` Trait (`mod.rs`)

```rust
pub trait SearchEngine: Send + Sync {
    fn name(&self) -> &'static str;

    fn search<'a>(&'a self, request: &'a EngineSearchRequest)
        -> BoxFuture<'a, Result<Vec<SearchResult>, EngineError>>;

    fn search_batch<'a>(&'a self, request: &'a EngineSearchRequest)
        -> BoxFuture<'a, Result<EngineSearchBatch, EngineError>>; // default: search + empty metadata

    fn supports_role(&self, role: &EvidenceRole) -> bool { true }

    fn advisory_capabilities(&self) -> AdvisoryCapabilities { default }

    fn lookup_advisory<'a>(&'a self, vuln_id: &'a str, timeout: Duration)
        -> BoxFuture<'a, Result<Option<VulnerabilityMetadata>, EngineError>> { Ok(None) }

    fn query_advisories_by_package<'a>(&'a self, ecosystem: &'a str, package: &'a str,
        version: Option<&'a str>, max_results: usize, timeout: Duration)
        -> BoxFuture<'a, Result<Vec<VulnerabilityMetadata>, EngineError>> { Ok(vec![]) }
}
```

Contract notes:

- `search(&EngineSearchRequest)` is the only required method. Engines read query, budgets,
  intent, and optional constraints from the request and ignore constraints they do not natively
  support. Unsupported capabilities stay explicit — an engine simply does not map that field
  upstream — and dispatch records the gap rather than silently dropping it (see below).
- `search_batch` defaults to `search` plus empty `EngineRetrievalMetadata`. Only specialist
  engines with retrieval-state evidence override it; today that is `FirecrawlDeveloperEngine`,
  which preserves the `repos`/`sources` scope-index echo.
- `supports_role` defaults to `true` (conservative: assume generic search can reach any evidence
  role) and is overridden only where an engine provably cannot serve a role. Today only
  `FirecrawlDeveloperEngine` overrides it, accepting `OfficialDocumentation`,
  `IssueOrIncidentDiscussion`, and `PullRequestOrDesignReview`.
- `AdvisoryCapabilities { lookup_by_id, query_by_package }` defaults to all-false. Overrides
  exist in `OsvEngine` (both true), `GithubAdvisoryEngine` (both true), `NvdEngine` (id only),
  and `RustSecEngine` (id only). `CisaKevEngine` implements `lookup_advisory` (CVE-only, via the
  shared `KevClient` catalog) without setting advisory-capability flags.
- Defaulted advisory methods return `Ok(None)` / `Ok(vec![])`: absence of support is
  indistinguishable from absence of results at this layer. The adapter's capability partitioning
  prevents unsupported advisory lookups from being dispatched at all.
- Timeout is supplied by the adapter and bounded above by the configured global timeout. Engines
  never set their own timeouts; they convert it with `engine_timeout(timeout)` per request.
- Boxed futures (`Pin<Box<dyn Future + Send>>`) keep the trait dyn-compatible across tokio's
  multi-thread runtime.

---

## `EngineSearchRequest` (`request.rs`)

Provider-neutral input every engine receives:

| Field | Meaning |
|-------|---------|
| `query` | Raw query text |
| `max_results` | Per-engine result budget |
| `timeout` | Per-engine deadline (adapter-bounded) |
| `intent` | `SearchIntent` (web, news, docs, issues, …); drives endpoint/topic selection |
| `safe_search` | Optional `SafeSearch`; mapped upstream only by engines with native support |
| `freshness` / `date_range` | Relative freshness and exact date ranges; mapped upstream only by engines with native support |
| `include_domains` / `exclude_domains` | Host allow/deny lists; mapped upstream only by engines with native support |
| `language` / `region` | BCP-47 / ISO codes; mapped upstream only by engines with native support |
| `excerpt_count` | Bounded excerpt demand (`wants_excerpts()`); engines fetch highlights/chunks only when nonzero |
| `repo_scope` | Optional `RepoScope { owner, repo }`; populated from the resolved repo locator by the planner, never reparsed from free text. Engines declaring `applies_repo_scope` consume it natively; dispatch gives every other engine a scope-qualified query, and Gitea code/issues additionally filter locally to the scoped repository |

---

## Result Models (`models.rs`)

- `SearchResult { title, url, snippet, source_engine, metadata, excerpts, published_at }` is the
  per-engine row. Structured payloads ride in `ResultMetadata`: `Issue`, `Release`, `Advisory`,
  `CodeSearch` (matched symbol plus text fragment), or `None`.
- `ResultMetadata::merge` is idempotent and order-independent: the richer variant wins, so a
  `github_issues` row carrying real `IssueMetadata` is never overwritten by a `None` from a
  generic scraper that happened to return the same URL during RRF aggregation.
- `EngineSearchBatch { results, retrieval_metadata }` pairs results with provider-neutral
  retrieval state. `EngineRetrievalMetadata` currently carries only `scope_index` evidence
  (`ScopeIndexStatus { scope, indexed }`), letting callers distinguish "scope not indexed" from
  "indexed but zero matches". `EngineSearchBatch::from_results` builds the empty-metadata case.
- `normalizer::normalize` runs before aggregation: fragments stripped, tracking params
  (`utm_*`, `fbclid`, `gclid`, `msclkid`, `yclid`, `ref`, `source`) stripped, remaining query
  params sorted, locale prefixes and `index.*` files stripped, case and trailing slashes folded.
- `EngineError` keeps failures provider-scoped: timeouts, HTTP transport errors, non-success
  statuses, bounded-body overflows (`ParseFailed`), and explicit `Unsupported` operations. A
  failing engine degrades its own attempts; it never fails the whole search.

---

## Shared Transport Ownership

Engines own no HTTP stack. All HTTP goes through one shared `Arc<eggfetch_core::Client>` built
once in `build_default_engines` (`src/meta/adapter/builders.rs`) via `build_http_client_with_egress`
in `engines/mod.rs`, and cloned into each engine struct. Consequences:

- There is no local `reqwest` usage in engines: connection pooling, redirect policy (bounded,
  strict, max 10), timeouts, and optional egress routing are configured in exactly one place.
- Keyed engines receive their key at construction; keys resolve from env at startup
  (`api_key_env`, plus direct `SEMANTIC_SCHOLAR_API_KEY` / `SOURCEGRAPH_API_KEY` / `NVD_API_KEY`
  reads) and are never logged.
- Per-request deadlines reuse the shared client through `engine_timeout(timeout)`; fetch-timeout
  overrides keep equal/shorter values on the shared transport and build one widened client only
  for longer values.
- Every upstream body is forged only via `read_bounded_body` (streaming byte cap with an upfront
  `Content-Length` check, `ParseFailed` on overflow; `MAX_BODY_BYTES` is 2 MiB per engine).
- The client carries no cookie store: a long-lived MCP server must not persist cookies across
  requests or operator sessions.
- The default user agent is a browser-like fallback used only when the operator has not configured
  their own; HTML scrape engines rely on automatic gzip/Brotli negotiation and transparent
  decompression on every search request.

---

## Scraper Fidelity

Keyless HTML scraping is a first-class product capability, not a fallback awaiting an API
(ADR-0006). The shipped defaults are HTML engines, and upstream markup changes are a normal
maintenance cost of the design. Five engines parse HTML: `brave`, `duckduckgo`, `mojeek`,
`startpage`, `yahoo`. `searxng` is a JSON API and is not part of this contract.

The HTML block extractor emits two extraction-coverage warnings: `extraction_sparse` means rendered text is a small fraction of the scoped document text, and its payload carries `text_chars`, `dom_text_chars`, and `ratio`; `selector_no_blocks` means an include selector matched nodes but produced no text. `extraction_sparse` is evaluated only for unscoped extraction, because an include selector legitimately returns a fraction of the page.

Every HTML parser MUST distinguish four outcomes, because the retrieval ledger treats them
differently:

| Outcome | Return | Ledger effect |
|---|---|---|
| Results parsed | `Ok(rows)` | `SuccessWithResults` |
| Documented empty-state marker matched | `Ok(vec![])` | `SuccessZeroResults` → evidence absence |
| Neither results nor an empty marker | `Err(EngineError::ParseFailed { reason })` | provider failure → coverage indeterminate |
| Block, consent wall, or challenge page | `Err(EngineError::Blocked { reason })` | provider failure, non-retryable |

Returning `Ok(vec![])` because a selector stopped matching is a correctness defect: it converts a
broken provider into a confident claim that no evidence exists, which is the one distinction the
product exists to preserve. An empty-state marker is a literal string or container captured from
real markup, never a guess.

**Implementation.** `mod.rs` owns `ScrapeShape` (result container plus empty and blocked markers),
`PageMarker` (a CSS selector or a literal run of rendered page text), and `finalize_scrape()`. Each
scraper declares a `SHAPE` constant next to its parser and returns `finalize_scrape(...)`, so the
four-outcome decision has exactly one implementation. Text markers are matched against rendered
text with `<script>` and `<style>` content excluded, so a locale bundle cannot masquerade as an
empty-state marker. Ordering: parsed rows win; then a blocked marker; then an empty marker; then
the result-page identity gate on the no-container path; then `ParseFailed` with a reason that names
the container (`missing` versus `produced no parseable results`) and appends a bounded fingerprint:
the document `<title>` (sanitized, at most 80 characters) and a 16-hex digest of the canonical node
tree. The digest walks elements in document
order with attributes sorted by name, so it is stable across parses even though the HTML serializer
is not; no page body text enters the message.

A challenge page can arrive with a non-success status: Brave answers its proof-of-work wall with
HTTP 429 while serving the challenge document. The body is therefore read for every status and run
through the same blocked markers, so the outcome is `Blocked` with the status named in the reason,
never a bare rate limit. A non-success body that matches no marker keeps `BadStatus`; a `429` with
no marker becomes `RateLimited`, carrying the parsed `Retry-After` hint when the upstream sent one.
The engine-side cooldown uses that hint immediately (clamped to 300 s) and otherwise falls back to
the 60-second class default after the consecutive-failure threshold.

**Result-page identity.** A 2xx body that carries no result container is only a structural break
while it still presents the engine's result-page identity, which is the requested query echoed in
the document title. Every result page echoes it (`<query> - Brave Search`, `<query> at DuckDuckGo`,
`<query> - Mojeek`, `<query> - Startpage`, `<query> - Yahoo Search Results`), so the echo is the
counter-signal that separates a drifted result page from a body that is not a result page at all.
A body without the echo is reported as `Blocked` with the deciding signal named, so an agent
switches provider instead of chasing a selector that never matched. The gate needs no extra
request, no rendering pass, and no new dependency. A query that cannot be echoed (an empty one)
leaves the body on the structural-break outcome, so drift is never silently reclassified.

### Browser-rendered access

A wall that only executes JavaScript cannot be reached by any header set: Brave answers HTTP 429
with a proof-of-work page whose `Verify` control completes it, and Yahoo answers HTTP 500 with an
empty body to a client that announces a headless browser. Both are served to a browser.

`brave` and `yahoo` therefore keep the HTTP request as the first attempt and escalate to the
shared browser render once, inside the same request deadline, when that attempt fails in a way a
browser can fix: any `Blocked` outcome, or `BadStatus` in the `429`/`5xx` class. The rendered DOM
is parsed by the provider's existing parser, so the four-outcome contract is unchanged. Without a
browser build, a discovered browser, or the browser enabled, the provider reports the HTTP failure
exactly as before.

The status class is defined once, by `fetch::challenge::is_browser_gated_status`, and
`meta::engines::render::is_browser_gated` delegates to it, so search escalation and fetch
escalation cannot disagree about which statuses a browser may serve. `meta` may depend on
`fetch`; the reverse stays forbidden.

The contract is `meta::engines::render::SerpRenderer`; engines never import the browser module.
The implementation lives in `src/serp_render/browser.rs`, above both `meta` and `fetch`, so
`src/fetch/**` stays independent of `src/meta/**`. The server state installs it when
`[fetch.browser].enabled` is true and a browser was discovered, reusing the process-wide lifecycle
that `fetch` already owns.

Two consequences worth stating:

- A rendered Brave result links to an opaque `/go/v1#…` token, and its displayed URL is the only
  readable destination. `brave.rs` rebuilds it from `cite.snippet-url`, joining breadcrumb
  segments while they stay URI-shaped and stopping at the first human-readable one, so a truncated
  display degrades to its exact prefix rather than inventing a path.
- A browser-gated search costs a render (seconds, not milliseconds). The cost is bounded by the
  request deadline and the render caps; a provider that cannot be served in that budget reports the
  HTTP failure, never a partial result set.

`EngineError::Blocked` classifies as `ErrorClass::Blocked` (`blocked`) and mirrors as
`FailureClass::Blocked`; it is a provider failure with a rate-limit cooldown, never absence.
`ParseFailed` maps to `parse_error` and to `parse_shape = shifted`.

`provider_status` reports `parse_shape` (`ok`, `empty`, `shifted`) per provider, derived from the
most recent classified outcome: `ok` when rows were returned, `empty` on success-with-zero-results,
`shifted` on a structural parse failure. The field is omitted for providers with no observation, so
operators see drift without reading logs. For keyless-results degradation triage, see the
[keyless-tier degradation runbook](../docs/provider-setup.md#keyless-tier-degradation-runbook).

Requirements for any change to an HTML parser:

- Captured fixtures under `tests/fixtures/engines/<provider>/`: `results.html`, `empty.html`, and
  `blocked.html`. Redact cookies, tokens, and identifiers; keep files small. The fixture README
  records which files are live-captured (with URL, UTC date, and status) and which are synthetic
  reconstructions — never claim a capture that did not happen.
- `tests/engine_parse_conformance.rs` is table-driven over all five scrapers and asserts parsed
  rows, explicit empty state, block classification, and a seeded-drift case that renames the
  result container and requires `ParseFailed`. A parser that reverts to bare empty output fails it.
- Bounded computational challenge solving is permitted under ADR-0009 and must follow the rules in
  § Challenge solving. Interactive CAPTCHA solving, OCR, third-party or human solving services,
  credential bypass, proxy rotation, user-agent spoofing, and retry widening to conceal an outage
  remain prohibited.

## Challenge solving

ADR-0009 permits in-process solving of published computational proof-of-work challenges and
nothing else. The capability is on by default (ADR-0019 §4); when it is explicitly off or the
budget is exhausted, the provider reports `blocked` exactly as the unsolved case does. Nothing in this section authorizes answering
an interactive CAPTCHA, driving a browser, or contacting a solving service.

Two upstreams in the engine set use this gate. Measured parameters on 2026-11-11:

| Upstream | Scheme | What the server publishes | Cost model |
|---|---|---|---|
| `startpage` | Anubis `fast` (`script#anubis_challenge`) | `rules.difficulty`, `challenge.id`, `challenge.randomData`, `redir` | expected `16^difficulty` SHA-256 candidates; measured difficulty 6 at 23.07M candidates / 3.05 s single-core in a release build (debug builds are ~100× slower) |
| `mojeek` | ALTCHA (`GET /captcha/challenge`) | `algorithm` (`PBKDF2/SHA-256`), `cost`, `keyLength`, `keyPrefix`, `salt`, `nonce` | up to `maxCounter` PBKDF2 derivations; measured `cost = 8000` solved at counter 291 in 0.42 s, worst case 1000 counters ≈ 1.4 s on one core |

Anubis publishes the method in `challenge.method`, falling back to `rules.algorithm`. Five methods
are covered; ADR-0010's registry, extended by ADR-0013's evaluation, is the permitted set rather
than a hardcoded pair:

| Method | Trigger | Answer | Difficulty unit |
|---|---|---|---|
| `fast` | `challenge.method == "fast"` | ascending nonce search over `randomData` until the digest carries `difficulty` leading hex zeros | hex nibbles: `16^difficulty` expected candidates |
| `slow` | `challenge.method == "slow"` | deprecated alias of `fast`; identical scheme, submission, and cost | hex nibbles, as `fast` |
| `preact` | `challenge.method == "preact"` (`script#preact_info`) | `sha256(challenge)` submitted as `GET {base}{redir}&result=<hex>` after the minimum elapsed time | hex nibbles, as the elapsed-time floor |
| `metarefresh` | `challenge.method == "metarefresh"` | echo `challenge.randomData` at the pass-challenge target after the published wait; no hashing and no attempt consumed | none: the wait is time, not difficulty |
| `sha256` | `challenge.method == "sha256"` (WASM family) | ascending `u32` nonce search over the hex-decoded `randomData` until the digest carries `difficulty` leading zero bits | bits: `2^bits` expected candidates, admitted when `ceil(bits / 4) <= max_difficulty` |

A method string outside that evaluated set still fails closed as `unsupported scheme`; it never
inherits permission from the list. `sha256` is the cheapest member of the v1.28 WASM family
(ADR-0013): the data is the hex-decoded `randomData`, bounded before decoding, with invalid hex
reported as `malformed parameters`, and the nonce is a `u32` searched from zero whose four bytes are
little-endian when the last data byte is at least 128 and big-endian otherwise. The hash is
`SHA-256(data || nonce_bytes)`, and the submission carries
`id`, `response` (hex digest), `nonce`, `redir`, and `elapsedTime`. Difficulty is leading zero bits
on the raw 32-byte digest, while `max_difficulty` stays measured in fast-equivalent nibbles: 4
admits 16 bits and rejects 17, and 6 admits 24. Projection uses `2^bits`, and 128 bits or more is
refused as unprojectable before hashing. `argon2id` and `hashx` are the memory-hard and
ASIC-resistant siblings; both remain `unsupported scheme`, with no WASM runtime and no new
dependency.

`metarefresh` is a time challenge, not a proof-of-work: it submits only values the challenge itself
published. The echo token is `challenge.randomData`; a legacy `challenge` field is accepted only when
`randomData` is absent, and a page carrying both uses `randomData`. The presentation is optional: a
`<meta http-equiv="refresh">` element or a `Refresh:` response header supplies the wait and target
when present, a bounded JSON `wait` is accepted when neither exists, and otherwise the wait is
`difficulty + 1` seconds. The target is
`{origin}{base_prefix}/.within.website/x/cmd/anubis/api/pass-challenge?redir=<request URL>&challenge=<randomData>&id=<id>`,
and a published target is used only when it resolves same-origin. The submission never appends
`result=`.

Five parse-time rules apply to every Anubis method, all before any hashing or request:

- `script#anubis_base_prefix` is honoured. The payload is a JSON string (Anubis publishes `""`),
  validated as a bounded path prefix: at most 256 bytes, leading `/`, no `//`, no scheme, query,
  fragment, backslash, control or whitespace character, and no `..` segment. An unusable value is
  `unsafe base prefix`, never silently ignored.
- `challenge.spent == true` is refused as `already spent`; an absent field means unspent, and a
  present non-boolean is malformed.
- The cost is projected before hashing. Expected candidates are `16^difficulty` for the nibble
  methods (`fast`, `slow`, `preact`) and `2^bits` for `sha256`; with the recorded release cost of
  130 ns per candidate, a challenge that exceeds `max_attempts` or the remaining wall clock is
  refused with the projection and the operative ceiling in the sentence. The projection is an
  admission check: an admitted challenge still stops on the per-attempt ceiling.
- A published `redir` is accepted only as a same-origin absolute URL or a single-slash root-relative
  path with no `..` segment and no control characters. Anything else falls back to the request URL,
  so no non-`http(s)` scheme reaches the query string and a `preact` submission can never carry the
  challenge cookies to a foreign origin.
- `challenge.extensions` is parsed and bounded. Absent, `null`, and `[]` are solvable; a present list
  holds at most 8 names of 1–64 bytes each, drawn from ASCII alphanumerics, `-`, `_`, and `.`, and
  anything else is `malformed parameters`. A non-empty list containing a name other than `css-load`
  is refused before the difficulty ceiling, any wait, any hash, and any request, with the sentence
  `anubis challenge declares unsupported extensions [<names>]` recorded under `unsupported scheme`.

Anubis `css-load` is the one extension this build performs (ADR-0012), and only while
`[search.challenge].enabled` is true. After parsing and before the difficulty ceiling it performs
exactly one same-origin `GET` to
`{origin}{base_prefix}/.within.website/x/cmd/anubis/ext/css-load/{uuid}`, built from the validated
base prefix and challenge id, with no cookie, no authorization header, redirects disabled, the
remaining solve deadline, and a 4 KiB body that is discarded. A 2xx continues to the method proof
and the pass request; a non-2xx status, a transport error, a timeout, an unsafe id, or a cross-origin
target refuses with `blocked` under `unsupported scheme` and a sentence such as
`anubis css-load extension was not satisfied (status 404)`, with zero pass requests. `headless` and
every unknown name keep the zero-request refusal above: the extension list is never an instruction
channel, and no JavaScript, image, CSS-parsing, or rendering step is added.

Implementation:

- One shared module, `src/meta/challenge/` (`anubis.rs`, `altcha.rs`, and the budget/cache/cookie
  plumbing in `mod.rs`). Engines call it and do not carry per-engine solver copies; each file stays
  inside the ordinary-file limits in `architecture/maintenance.md`.
- `sha2` is the Anubis primitive; ALTCHA uses the `pbkdf2` and `base64` crates. All three are
  offline, pure-computation dependencies and no network, TLS, browser, or service dependency was
  added. The verify POST hand-builds its `multipart/form-data` body with a fixed boundary because
  the guard `eggfetch_feature_budget_stays_bounded` forbids the `multipart` eggfetch feature.
- One ALTCHA solve implementation serves both callers. `src/meta/challenge/altcha.rs` owns the
  parse, the counter search, and the verification POST; the engine-side caller fetches the
  challenge document first, and the fetch-path caller in `src/challenge_replay/altcha.rs` may hand
  over a document the page published inline. The published PBKDF2 `cost` is the work factor of a
  single counter iteration, so it is the one published parameter that can overrun the wall-clock
  ceiling on its own; a `cost` above `MAX_PBKDF2_COST` is refused as `malformed parameters`
  rather than started.
- Every solve runs under four ceilings: a challenge-difficulty ceiling, a total candidate/iteration
  ceiling, a wall-clock ceiling, and one solve per provider per cookie TTL. A solve that reaches a
  ceiling fails; it never loops. The ceilings are configuration, not constants. The shipped
  `max_attempts` default of 100,000,000 admits the expected 16,777,216 candidates at difficulty 6;
  difficulty 7 projects 268,435,456 candidates and is refused by the attempt ceiling. The
  pre-flight projection makes that relationship visible: it refuses a challenge whose expected
  candidates or projected milliseconds cannot fit the configured ceilings, naming both numbers. Its
  release rate is calibrated from five cold Startpage solves on 2026-12-09: 86,344,279 candidates in
  30,404 ms, rounded up to 353 ns per candidate. Difficulty 6 projects 5,922 ms; the observed solve
  times averaged 6,081 ms and ranged from 2,206 to 10,695 ms.
- Configuration surface, consistent with existing `[search.*]` tables:

  ```toml
  [search.challenge]
  enabled = true            # default; set false to disable the solver
  max_difficulty = 6        # Anubis ceiling; difficulty 6 is ~16.8M expected candidates
  max_attempts = 100000000  # candidate / PBKDF2-derivation ceiling per solve
  timeout_ms = 20000        # wall-clock ceiling per solve; request deadline still binds first
  cookie_ttl_seconds = 240  # pass-cookie reuse window, per provider
  ```

- The fetch path shares this solver rather than carrying a copy. With `[search.challenge].enabled`,
  `web_fetch` classifies its bounded body with `src/fetch/challenge.rs`, solves a detected Anubis
  challenge once via `anubis::solve_and_verify`, and replays once with the cookie pairs the pass
  response issued, joined with `; `, on the first hop. `src/fetch/**` remains independent of
  `src/meta/**`; the shared `src/challenge_replay/` module orchestrates the solve for every
  surface, and `src/mcp/tools/web_fetch.rs`, `src/mcp/tools/repo_fetch.rs`, and
  `src/commands/fetch.rs` all reach it. A fetch-side pass pair set is reused from the
  process-local, origin-keyed cache in `src/challenge_replay/cache.rs`, so `cookie_ttl_seconds`
  governs the search upstreams and the fetch path alike.
- A stored pair set the upstream refuses evicts the entry and the same call continues into the
  ordinary solve path, so a stale pair set costs no second fetch (ADR-0018). The refusal is a
  challenge page; a transport error, a timeout, and a non-2xx status are not refusals, so the
  stored pair set is kept and no solve is attempted. The call still performs at most one solve and
  one replay, and the refused pair set is presented at most once.
- Pass-cookie identity is opaque, like the challenge id. The Anubis solver never looks for a fixed
  name: it accepts `Set-Cookie` pairs only from a successful or redirecting verification response
  (an error response's cookies are ignored and the solve is refused), takes every non-deletion pair
  that response set (empty values and deletion cookies dropped, duplicate names resolved by the
  last non-deletion value at the first position), replays them joined with `; `, and derives the
  reuse window from the longest usable published lifetime among them. `spchal-auth`, `techaro.lol-anubis-auth`, and dynamic-suffix names such as
  `techaro.lol-anubis-auth-347ddb4a` all work without a source or configuration change. ALTCHA keeps
  its published `chllg` name and emits `chllg=<value>` as the replayable pair; its `Max-Age=0` case
  still performs one replay and stores nothing. No runtime replay path formats a fixed cookie name,
  and there is no cookie-name knob. The pairs are secret-like: never log them, never serialize them
  into `provider_status`, diagnostics, or fixtures.
- Lifetime derivation: `src/meta/challenge/cookie.rs` owns pass-cookie lifetime parsing for both
  schemes. The reuse window is the longest usable lifetime the upstream published across the
  replayed pairs — `Max-Age` (which wins over `Expires`, RFC 6265 §5.3) or `Expires` as IMF-fixdate
  — clamped by `cookie_ttl_seconds`. Neither attribute falls back to the previous fixed window; a
  malformed attribute or an expiry at or before `now` stores nothing; an empty ceiling stores
  nothing; an empty value or a deletion cookie never enters the pair set and never extends the
  window. `SolveOutcome::Solved` carries the replayable `Cookie` header value and the reuse-relevant
  published lifetime so an engine never re-parses headers, and its `Debug` prints the attribute kind
  with every value redacted. The window can never exceed `cookie_ttl_seconds`, and a pair set the
  upstream rejects on replay is evicted per provider (`PassCookieCache::remove`), so the next
  request starts cold instead of replaying a dead token.
- Egress binding: a pass token may be bound to the client's egress address, and the client observes
  only the effect. eggsearch keeps using the cached cookie, never detects an address, never shortens
  the window because a route exists, and never rotates exits; when the exit changes the upstream
  re-challenges or rejects, the failing search still reports `blocked` with `pass cookie rejected`,
  and the next search re-solves. `eggsearch doctor` warns when `[egress]` is routed and cookie reuse
  is enabled.
- Solving is attempted at most once per search request per provider. A solved request proceeds
  through the normal parser and `finalize_scrape()`; a solved but unparseable page is still
  `ParseFailed`, not `Blocked` and not empty.
- Cold-start contract: the pass cookie is written to the process-local cache before the replay
  request is awaited, so a solve that completes but whose replay misses the request deadline still
  leaves a warm cookie for the next call. That next call replays without a second solve. The solve
  itself never runs past the request deadline: its wall-clock ceiling is
  `min([search.challenge].timeout_ms, request timeout)`. Operators should expect at most one cold
  attempt per challenged provider; after the probe-budget fix, `provider_status(probe = true)` is
  the supported way to warm the cookie without a user-visible search.
- Determinism: fixed constants for any client-chosen field the upstream does not verify (for
  example ALTCHA's `solution.time`), so a recorded challenge always produces the same answer.
- Tests: synthetic challenge fixtures with a known solution and a known-bad answer, budget
  exhaustion for each ceiling, unsupported-method fail-closed, cookie replay against a mock
  transport that issues a challenge and then serves a result page, and a negative control proving
  a disabled solver still reports `blocked`. Live verification per provider is recorded in
  `tests/fixtures/engines/README.md`.

- Observability: `src/meta/challenge/ledger.rs` keeps a bounded, process-local `SolveLedger`
  (four provider ids, `u64` saturating counters) and `provider_status` reports it on every call as a
  top-level `challenge_solver` object, sibling of `providers`, `health`, and `search_cache`:

  ```json
  "challenge_solver": {
    "enabled": true,
    "untracked_providers": 0,
    "providers": {
      "mojeek": {
        "solves_attempted": 3,
        "solves_succeeded": 1,
        "solves_errored": 0,
        "refusals": {
          "difficulty above ceiling": 0,
          "attempts exhausted": 1,
          "wall clock exhausted": 0,
          "unsupported scheme": 0,
          "malformed parameters": 0,
          "pass cookie absent": 0,
          "pass cookie rejected": 1,
          "challenge expired": 0,
          "already spent": 0,
          "unsafe base prefix": 0
        },
        "cookie_hits": 4,
        "cookie_misses": 3,
        "browser_completions": 0,
        "last_candidates": 291,
        "last_wall_clock_ms": 420
      }
    }
  }
  ```

  `solves_attempted == solves_succeeded + refusals_total + solves_errored` holds by construction
  because one recording call increments the attempt and exactly one outcome under one lock.
  `browser_completions` is that counter's sibling, not a solve: it counts walls a browser render
  completed on the fetch path, moves no solve or refusal counter, and carries no cookie or challenge
  parameter.
  `last_candidates` is the budget attempts the most recent attempt consumed; `last_wall_clock_ms` is
  its parse-to-decision time, excluding every HTTP request. Both are `0` when the attempt ended
  before any computation. The refusal key set is fixed and always emitted in full, so a zero is
  evidence that the bound never fired; `challenge expired` has no producer today, and
  `unsafe base prefix` also carries the fail-closed cost-projection refusal, which keeps its dynamic
  sentence while recording an attributable key. The block is emitted whether or not
  `[search.challenge].enabled` is set — "the solver is disabled" is the most common answer to "why
  is this provider blocked" — with `enabled` reflecting configuration and `providers` empty until the
  first solve. Counters are process-lifetime totals that reset on restart, are not rates, and are
  never persisted, exported, or projected; a provider id beyond the four-entry cap is not tracked and
  increments `untracked_providers` once per dropped record. Nothing in the ledger stores a cookie,
  nonce, salt, derived key, challenge id, or redirect target: every reported value is a number.

Anubis difficulty is risk-scored per client rather than fixed: on 2026-11-11 the honest `eggsearch`
user agent received difficulty 6 while a Chrome user agent received 4. Budget for the honest agent.

SearXNG caps Anubis at `max_difficulty = 4` and refuses today's difficulty-6 wall. Startpage is
independent: its existing `div.result` parser extracts results after a permitted solve, so it needs
neither a raised difficulty ceiling nor a JSON-payload parser. The 20,000 ms solve ceiling is still
bounded by the request deadline. Mojeek needs only the ALTCHA solver and its existing
`ul.results-standard` parser.

---

## Engine Inventory

IDs below are exactly `KNOWN_PROVIDER_IDS` order, grouped by category. Capabilities quoted are the
`ProviderCapabilities` flags in `src/core/provider.rs`; do not invent others.

### Generic web (11) plus Firecrawl Developer Index specialist

| Provider ID | Engine | Transport / Credential |
|-------------|--------|------------------------|
| `duckduckgo` | `DuckDuckGoEngine` | HTML scrape, keyless |
| `brave` | `BraveEngine` | HTML scrape, keyless (distinct from `brave_api`) |
| `startpage` | `StartpageEngine` | HTML scrape, keyless; upstream serves an Anubis proof-of-work wall (`#anubis_challenge`). The solver is on by default at `max_difficulty = 6`; with `[search.challenge]` disabled or a lower ceiling the engine reports `blocked`, and a permitted solve replays the pairs the pass response issued. Not in `default_providers` |
| `yahoo` | `YahooEngine` | HTML scrape, keyless |
| `mojeek` | `MojeekEngine` | HTML scrape, keyless; upstream serves an ALTCHA proof-of-work wall. By default the ALTCHA challenge is solved once, `chllg` is replayed, and the normal `ul.results-standard` parser runs; with `[search.challenge]` disabled the engine reports `blocked` |
| `searxng` | `SearxngEngine` | JSON API, self-hosted `base_url` required; skipped as `missing_searxng_config` otherwise; no native capability flags claimed |
| `brave_api` | `BraveApiEngine` | JSON API, `BRAVE_API_KEY`; native safe-search, freshness/date-range, language, region, news, result timestamps |
| `exa` | `ExaEngine` | JSON API (`POST /search`), `EXA_API_KEY`; native freshness/date-range, domain filters, result timestamps; highlights fetched only on excerpt demand |
| `tavily` | `TavilyEngine` | JSON API (`POST https://api.tavily.com/search`, `Authorization: Bearer`), `TAVILY_API_KEY`; native safe-search, freshness/date-range, language, region, domain filters, news; `chunks_per_source` 1–3 from excerpt demand; always `include_answer=false`, `include_raw_content=false`, `include_images=false`, `auto_parameters=false` |
| `serpapi` | `SerpapiEngine` | Google SERP through SerpApi (`q`, `safe`, `hl`, `gl`; `tbs` deliberately left unmapped), required key via `[search.api.serpapi]`; native safe-search, language, region; claims no freshness, domain-filter, news, or result-timestamp support |
| `kagi` | `KagiEngine` | JSON API, required key via `[search.api.kagi]`; native safe-search (`safe_search`), freshness/date-range (`filters.after` / `filters.before`), region, domain filters (`sites_included` / `sites_excluded`), result timestamps (`data.search[].time`) |
| `firecrawl_developer` | `FirecrawlDeveloperEngine` | Keyless-optional `JsonApi` specialist for `POST /v2/search/developer` (never the generic `/v2/search` SERP). `[search.providers].firecrawl_developer = true` routes keyless; optional `[search.api.firecrawl_developer]` attaches `Authorization: Bearer` for higher limits. `k` clamped 1–20, passages default 2 max 3, `types` restricted only for Docs/Issues intents, `repos` from `RepoScope`. Never claims `supports_code_search`. |

### Forge code / issues / releases (9) plus Sourcegraph

Three hosts × three capabilities. Credentials and base URLs resolve through
`[search.api_providers]` (`api_key_env`, `base_url`); missing keys skip as `missing_api_key`,
and Gitea additionally requires an explicit base URL (`missing_base_url`).

| Host | Code | Issues | Releases |
|------|------|--------|----------|
| GitHub | `github_code` | `github_issues` | `github_releases` |
| GitLab | `gitlab_code` | `gitlab_issues` | `gitlab_releases` |
| Gitea/Forgejo | `gitea_code` | `gitea_issues` | `gitea_releases` |

Capability shape is conservative per host: GitHub code claims code/repo/org/path/language-filter/
symbol-hint search; GitHub issues claims issue search plus repo/org filters and result timestamps;
GitHub releases claims release search plus repo filter and result timestamps; GitLab mirrors that
minus language-filter/symbol-hint; Gitea claims only the single search kind per engine (plus result
timestamps on issues/releases) with no advertised repo/path/language filters, while repo requests
still scope results: Gitea code and issue adapters filter parsed items locally to the scoped
repository and Gitea releases qualifies the query with the repo token. GitLab code, issues, and
releases adapters pass `EngineSearchRequest.repo_scope` as the URL-encoded `owner/repo` project
path to the project-scoped `/api/v4/projects/:id/...` endpoints; a scoped releases request
therefore performs I/O, while an unscoped one stays empty. Wire shapes follow each host's search
API: GitHub releases deserialize a top-level array, GitHub issues classify a pull request by its
`pull_request` object or a real `/{owner}/{repo}/pull/{number}` path segment, Gitea code search
uses `/api/v1/search/code` with an `items` array, and Gitea issue search uses
`/api/v1/repos/issues/search` with a top-level issue array. The forge tree/structure APIs used by
`repo_map` live under `src/meta/forge_adapter/`, not in these engines.

| Provider ID | Engine | Credential |
|-------------|--------|------------|
| `sourcegraph` | `SourcegraphCodeEngine` | Optional `SOURCEGRAPH_API_KEY`; claims code search, path/language filters, repo indexing; streams `/.api/search/stream?q=...&v=V3` as SSE (`Accept: text/event-stream`) and maps `event: matches` records (`repository`, `lineMatches`, `language`) |

### Security advisories (5)

| Provider ID | Engine | Credential | Engine advisory surface |
|-------------|--------|------------|-------------------------|
| `osv` | `OsvEngine` | keyless | `lookup_by_id` + `query_by_package`; parses CVE/GHSA/RustSec IDs and `package:`/`ecosystem:`/`version:` hints from free text |
| `github_advisory` | `GithubAdvisoryEngine` | via `api_providers` | `lookup_by_id` + `query_by_package`; list responses parse top-level arrays; package lookups map ecosystems and send `ecosystem=<mapped>&affects=<package>`; multi-token keyword queries return `Unsupported` while single-token keyword queries still filter by `affects` |
| `nvd` | `NvdEngine` | optional `NVD_API_KEY` | `lookup_by_id` only; keyword search path also available via `search`; CPE ranges preserve `versionStartIncluding`, `versionStartExcluding`, `versionEndIncluding`, and `versionEndExcluding` |
| `cisa_kev` | `CisaKevEngine` | keyless, shared `KevClient` catalog cache | `lookup_advisory` for CVE IDs; no `advisory_capabilities` override (provider descriptor still advertises lookup-by-id plus exploit/KEV status) |
| `rustsec` | `RustSecEngine` | keyless | `lookup_by_id` only through OSV `GET /v1/vulns/{id}` (404 is empty), preserving `VulnerabilitySource::Rustsec`; keyword queries in `search` return `Unsupported` |

### Package registries (8, all keyless JSON APIs)

| Provider ID | Engine |
|-------------|--------|
| `crates_io` | `CratesIoRegistryEngine` |
| `pypi` | `PypiRegistryEngine` |
| `npm_registry` | `NpmRegistryEngine` |
| `go_pkg` | `GoPkgRegistryEngine` |
| `maven_central` | `MavenCentralRegistryEngine` |
| `nuget` | `NugetRegistryEngine` |
| `rubygems` | `RubygemsRegistryEngine` |
| `packagist` | `PackagistRegistryEngine` |

All eight advertise `supports_package_metadata` plus `supports_structured_changelog`. Registry
metadata lookups beyond plain search are also reachable through `package_resolver.rs`, which shares
these upstreams.

### Scholarly (5)

| Provider ID | Engine | Credential | Notes |
|-------------|--------|------------|-------|
| `openalex` | `OpenAlexEngine` | keyless | Scholarly search plus DOI lookup; result timestamps |
| `crossref` | `CrossRefEngine` | keyless | Scholarly search plus DOI lookup; maps Crossref's hyphenated keys (`container-title`, `abstract`, `date-parts`, `content-type`) |
| `semantic_scholar` | `SemanticScholarEngine` | optional `SEMANTIC_SCHOLAR_API_KEY` | Scholarly search plus DOI lookup; maps camelCase `paperId`, `externalIds`, `abstract`, `citationCount`, and `openAccessPdf` |
| `arxiv` | `ArxivEngine` | keyless, shared `arxiv::RequestGate` | Atom feed parsed with `quick_xml`; scholarly search plus result timestamps; see [arXiv Pacing Gate](#arxiv-pacing-gate) |
| `pubmed` | `PubmedEngine` | optional `NCBI_API_KEY`, optional `NCBI_API_EMAIL` contact identity | `esearch` + one bounded `esummary` batch; scholarly search plus result timestamps |

### Source-specific keyless (5 — the two scholarly ones, `arxiv` and `pubmed`, are inventoried above)

Explicit-source providers, disabled by default and never members of `default_providers`.

| Provider ID | Engine | Credential | Native surface |
|-------------|--------|------------|----------------|
| `wikipedia` | `WikipediaEngine` | keyless | MediaWiki `action=query&list=search`; result timestamps (`srprop=timestamp`) |
| `hn_algolia` | `HnAlgoliaEngine` | keyless | HN Search API constrained to `tags=story`; native freshness/date-range via `numericFilters=created_at_i…` plus result timestamps; an exact range's inclusive end covers the full UTC end day |
| `github_repositories` | `GithubRepositoriesEngine` | optional `GITHUB_TOKEN` | `GET /search/repositories` discovery; result timestamps (`pushed_at`); never claims `supports_code_search` or `supports_repo_indexing` |

`wikipedia` and `hn_algolia` ship without an operator `base_url` override; `pubmed` and
`github_repositories` read `base_url` from their optional `[search.api.<id>]` section the same
way `firecrawl_developer` does. Their engine `search()` functions still accept an optional base
URL so wire-level request/response fixtures can run against a local mock server.

`wikipedia`, `hn_algolia`, and `github_repositories` reduce API-provided HTML fragments
(MediaWiki `searchmatch` spans, HN `story_text`) through `fetch::extract::HtmlExtractor` instead of
a bespoke stripper, then hand plain text to the common sanitization pipeline.

#### arXiv Pacing Gate

`arxiv::RequestGate` is the smallest provider-local synchronization primitive in the engine
layer, added because the arXiv API terms require at most one request every three seconds on a
single connection. It holds a `tokio::sync::Mutex<Option<Instant>>`:

- acquiring sleeps until at least `interval` has elapsed since the previous request **started**,
  so concurrent calls cannot compress the request rate;
- the returned `GateTurn` keeps the lock, so only one arXiv request is ever in flight;
- `arxiv::shared_gate()` is a process-wide `OnceLock<Arc<RequestGate>>`, and `ArxivEngine` holds
  that shared instance, so the policy holds across every engine instance in the process rather
  than per instance.

The gate is deliberately provider-local: it introduces no generic scheduler, no global rate
limiter service, and no change to the shared `eggfetch-core` client. `RequestGate::new` is the
injection seam tests use to keep pacing assertions fast and deterministic.

Other providers deliberately do **not** get a gate: `pubmed` runs its two E-utilities calls
sequentially inside one search and relies on the existing per-provider concurrency cap, and the
remaining providers are unaffected. This asymmetry is a recorded limitation, not an oversight.

### Local workspace (backend, not an engine)

| Provider ID | Implementation | Notes |
|-------------|---------------|-------|
| `local_workspace` | `LocalWorkspaceBackend` (`src/meta/local_backend.rs`) | No engine file. Bounded file walking over configured `[local]` roots, `.gitignore`-aware, inventory-cached; claims code search plus path/language filters |

---

## Construction (`build_default_engines` in `adapter/builders.rs`)

Every enabled provider ID resolves to exactly one outcome: a constructed engine or a typed
`SkippedProvider` (`missing_searxng_config`, `missing_api_key`, `missing_base_url`,
`unknown_provider`, …). Skips surface as provider-scoped warnings — never global failures — and
feed `provider_status` skip codes. Firecrawl Developer, PubMed, and GitHub Repositories are
keyless-optional: enabling the provider routes keyless, and a missing or empty optional key falls
back keyless with a startup warning rather than `missing_api_key`. `serpapi` and `kagi` are
required-credential providers: they are built only when the operator enables `[search.api.<id>]`
and the referenced environment variable resolves, and they are never enabled by
`[search.providers].<id>` (that map is excluded from `API_PROVIDER_IDS` members). Direct env vars cover Semantic
Scholar, Sourcegraph, NVD, and the optional `NCBI_API_EMAIL` contact identity; everything in
`api_providers` resolves through its `api_key_env`.

---

## Native Enforcement Matrix

Six providers declare at least one natively enforced generic-search constraint (`brave_api`,
`exa`, `tavily`, `serpapi`, `kagi`, `hn_algolia`). The table below covers the five generic-search
services it has columns for; everything else either ignores
the constraint upstream (local approximation applies downstream) or is a specialist whose native
surface is its own API shape. Source of truth: `ProviderCapabilities` in `src/core/provider.rs`,
pinned by `tests/provider_capability_contract.rs`; operator prose in `docs/provider-setup.md`.

| Constraint | `brave_api` | `exa` | `tavily` | `serpapi` | `kagi` |
|------------|-------------|-------|----------|-----------|--------|
| Safe-search | native | — | native (`Strict` collapses to `true`, therefore approximate) | native (`safe=active\|off`; two-state, therefore approximate) | native (`safe_search` boolean; three-state model, therefore approximate) |
| Freshness / date-range | native (relative `pd\|pw\|pm\|py` and exact ranges) | native (`startPublishedDate` / `endPublishedDate` as UTC day boundaries) | native (exact ranges to `start_date`/`end_date`; relative to `time_range`) | — (`tbs` value syntax undocumented upstream; local approximation) | native (exact ranges to `filters.after`/`filters.before`; relative windows to a UTC cutoff) |
| Language | native (`search_lang`) | — | native (BCP-47 normalized, `filter_by_language=true`) | native (`hl`, e.g. `en`, `en-us`) | — (no language field; region only) |
| Region | native (`country`, 2-letter codes) | — | native (country names; general topic only, omitted for news) | native (`gl`, 2-letter code) | native (`filters.region`, ISO 3166-1 alpha-2) |
| Domain filters | local approximation | native (`includeDomains` / `excludeDomains`) | native (`include_domains` / `exclude_domains`, `include_domains_mode=filter`) | — (no site-restriction parameter) | native (inline lens `sites_included` / `sites_excluded`) |
| News | native (dedicated `/res/v1/news/search` on news intent) | — | native (`topic=news` on news intent) | — (would need the separately billed `tbm=nws` vertical) | — (news workflow is a separate collection eggsearch never requests) |
| Result timestamps | native (`age` when parseable) | native (`publishedDate` when parseable) | — (no per-result dates; freshness is request-side only) | — (`organic_results` carry no documented date) | native (`data.search[].time` when parseable) |

Rules that follow from the matrix:

- Domain filters are natively enforced only by providers advertising `supports_domain_filters`
  (currently `exa`, `kagi`, and `tavily`); all other domain filtering is local approximation.
- `supports_freshness` is provider-side (the upstream request carries the constraint);
  `supports_result_timestamps` is client-side (timestamps feed bounded freshness reranking after
  retrieval). GitHub/GitLab/Gitea issues and releases use the client-side model only.
- The five HTML scrapers (`duckduckgo`, `brave`, `startpage`, `yahoo`, `mojeek`) and `searxng`
  claim no native capabilities at all; every constraint on those paths is local approximation.
- Freshness is natively enforced by exactly five providers: `brave_api`, `exa`, `tavily`,
  `hn_algolia` (via `numericFilters=created_at_i…`), and `kagi` (via `filters.after` /
  `filters.before`). `nvd` does not declare it: it is an advisory service whose engine maps
  only `keywordSearch` onto the upstream request, and `tests/provider_capability_contract.rs`
  asserts the flag stays false. `serpapi`
  deliberately does not claim it: the current engine page documents
  `tbs` only generically and without value syntax, so sending it would be a guess. `wikipedia`,
  `arxiv`, `pubmed`, and `github_repositories` also do not claim it — none of them has a
  documented freshness parameter mapped, so the capability stays local approximation.
- `arxiv` is the only provider whose `ProviderKind` is `structured_api`; every other provider keeps
  its pre-existing kind, so no existing `provider_status.kind` wire value changed.
- `never invent tool-like or provider names in docs`: the inventory test derives tool names from
  `src/mcp/server.rs` and provider IDs from `KNOWN_PROVIDER_IDS`. Prose must agree with the code.

---

## Dispatch Capability-Skip Semantics

Dispatch never silently omits an unsupported capability. For each `(subquery, provider)` job,
`partition_roles_for_engine` (`src/meta/dispatch/types.rs`) splits intended evidence roles with
`supports_role` into supported and unsupported sets, recorded as `CapabilityDisposition`
(`FullySupported`, `PartiallySupported`, `Unsupported`, `NotApplicable`):

- Supported and partially-supported jobs execute normally against `search_batch`.
- Unsupported jobs are never sent upstream. Dispatch emits a `RetrievalAttempt` with outcome
  `SkippedCapabilityUnavailable` (or `NotApplicable`), zero results, and the query fingerprint —
  visible evidence that the provider was considered and skipped for cause.
- Capability skips do not count toward subquery completion and are never reported as timeouts or
  transport failures; provider health and cooldown state are untouched by skips.
- Advisory routing applies the same principle one layer up: the adapter consults
  `advisory_capabilities` (and the provider `supports_advisory_lookup_by_id` /
  `supports_advisory_lookup_by_package` flags) before attempting native advisory operations, so
  unsupported lookups are partitioned away rather than attempted and failed.

---

## Adding a New Provider

1. Create `src/meta/engines/<provider>.rs` implementing `SearchEngine`: shape the upstream
   request from `&EngineSearchRequest`, read via `read_bounded_body` (never bare `.text()` /
   `.bytes()`), sanitize untrusted text, and return `SearchResult` rows. Reuse the defaulted
   advisory methods unless the upstream serves advisories; leave unsupported constraints
   unmapped (explicit, never silent). HTML parsers must implement the three-outcome contract in
   § Scraper Fidelity from the start, with captured fixtures.
2. Declare the module in `engines/mod.rs` and add the engine struct plus its `SearchEngine` impl
   (shared `Arc<eggfetch_core::Client>`; keyed engines take their key at construction).
3. Add the ID to `KNOWN_PROVIDER_IDS` in `src/core/provider.rs` and declare its 24-flag
   `ProviderCapabilities` honestly in `built_in_provider_descriptor` — claim only natively
   enforced behavior, and document the native-vs-local split.
4. Register construction in `build_default_engines()` (`src/meta/adapter/builders.rs`), including
   any `api_providers` handling and typed skip reasons for missing keys or base URLs.
5. Wire the provider into profile and provider resolution so profiles can select it.
6. Document the native-vs-local enforcement in `docs/provider-setup.md` without inventing names.
7. Extend `tests/provider_capability_contract.rs` with the new provider's capability assertions,
   add behavioral coverage in the relevant suite (`web_search` integration, `provider_routing`,
   `provider_probe_conformance`, workflow suites), add captured parser fixtures for HTML
   scrapers, and keep the docs inventory tests green.

---

[← Back to Overview](overview.md) | [Metasearch Adapter →](meta.md) | [Core Types →](core.md) |
[Provider Setup](../docs/provider-setup.md) | [Testing](testing.md)

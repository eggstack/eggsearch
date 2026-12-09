# Agentic Retrieval Integrity and Context Economy Roadmap

Status: active (M001–M077 closed; M078 ready; ADR-0028 accepted)
Workstream status rule: derive the status word from the registered milestone set, never copy it from a precedent. A workstream is `closed` only when every registered milestone is `closed`; in every other case it is `active`. A milestone marked `superseded`, `blocked`, `conditionally closed`, `ready`, or `active` therefore keeps its workstream `active`. The audit's latest revision, registry subsystem row, and roadmap status line use this same result from the same milestone set.
Planning baseline: `4de20a0f0d748b89147829a51384e385a5bee388` (origin/main, 2026-11-24 UTC)

References: `plans/000-long-term-specification.md` §1, 3, 5, 7, 8; `plans/001-terminology-and-domain-model.md` §1–5; `plans/002-long-term-roadmap.md`; `plans/003-planning-process.md`; accepted ADR-0001, ADR-0006, ADR-0016.

Prior closed evidence: `plans/subsystems/deterministic-retrieval-quality-roadmap.md` (M001–M006 closed, including the M004 methodology limitation and the M006 comparative report `docs/retrieval-quality-comparison.md`); `plans/subsystems/standalone-mcp-local-inference-roadmap.md` (M001–M008 closed, compact remains opt-in with a mixed quality disposition); `plans/subsystems/tool-surface-consolidation-roadmap.md` (M001–M007 closed); `plans/subsystems/search-capability-roadmap.md`.

## 1. Purpose and ownership

Close the gap between retrieval **plumbing** and retrieval **policy**. The adapter, dispatch, fetch, cache, and evidence layers are ahead of the layer that decides what to ask, which candidate to keep, which provider to route, and how many bytes the model receives.

Eggsearch owns scraper fidelity, candidate generation/routing policy, fusion and selection, fetch negotiation, response economy, evidence metadata, and MCP advertisement. Hosts own model choice, prompting, tool disclosure, and answer synthesis. This workstream adds no inference, no crawler, and no vendor mandate.

### Work classification

- **Invariant:** keyless HTML metasearch first-class and no-key functional (ADR-0006); inference-free deterministic retrieval; the nine-tool canonical inventory established by ADR-0016 and M029, with only the two legacy fetch aliases callable but unadvertised; stable IDs; sanitization and trust framing; explicit absence-versus-failure ledger; Mode-Off zero-remote-dispatch; bounded I/O and deadlines.
- **Capability:** truthful empty-versus-broken provider state; lower token cost per useful evidence; intent-appropriate provider routing; smaller advertised tool surfaces.
- **Infrastructure:** search-result cache and coalescing; captured scraper fixtures; a candidate-snapshot ranking harness; deterministic intent derivation.
- **Polish:** diagnostics, telemetry, and documentation that do not establish a capability boundary.

## 2. Current state and gaps

The baseline has 44 provider IDs, ten MCP tools, RRF fusion, intent reranking, evidence postprocessing, two-tier fetch cache, and a keyless default of `duckduckgo`, `startpage`, `yahoo`. Five generic engines are HTML scrapers (`brave`, `duckduckgo`, `mojeek`, `startpage`, `yahoo`).

Measured or code-evidenced gaps:

- A scraper whose DOM shape changes returns `Ok(vec![])`; `EngineError::ParseFailed` is only produced for invalid selector syntax. Structural drift is therefore recorded as `success_zero_results` and surfaced to agents as absence. No captured-HTML fixtures exist.
- Search results are never cached and concurrent identical calls are not coalesced, so agent retry loops re-hit scrapers.
- `web_fetch` sends no `Accept` header, so markdown-for-agents negotiation (Cloudflare, February 2026) is unused; `should_cache_response` additionally rejects `Vary: Accept`, so negotiation cannot be cached naively.
- `tests/retrieval_quality.rs` scores a pre-merged fixture list and never calls `aggregate_rrf`; ranking changes cannot be measured, which is why DRQ M004 could only conclude "no lift established".
- `intent` rewrites the query and biases reranking but does not influence provider selection; `native_*_unavailable` warnings are the observable symptom.
- Compact advertisement is 18.5–19.4 KB for ten tools (roughly 4.8k tokens); the full profile still defaults `response_detail` to `diagnostic`.
- Excerpt budgets are per card, with no cross-result budget and no redundancy suppression.
- The Anubis clearance cookie is selected by the fixed name `spchal-auth`, but the name is the
  deployment's `--cookie-prefix` plus `-auth`, optionally suffixed by a hash of the cookie
  settings. Three live deployments observed on 2026-11-13 use `spchal-auth`,
  `techaro.lol-anubis-auth`, and a dynamically suffixed name, so a valid solve on a default
  deployment is reported as `pass cookie rejected` (a 302 with an unrecognised name) even though
  the proof was accepted.
- `metarefresh` is implemented against an invented synthetic shape: a
  `<meta http-equiv="refresh">` element and a `challenge` JSON field. A live Anubis v1.28.3 page
  published the refresh only in the `Refresh:` header and the echo token in `randomData`, so both
  assumptions fail.
- `challenge.extensions` is ignored. A page declaring `css-load` is solved, submitted, and rejected
  by the extension validator, and the operator sees `pass cookie rejected` instead of the
  unperformed extension.
- Anubis v1.28's WASM methods (`sha256`, `argon2id`, `hashx`) are outside ADR-0010's evaluated set
  and are refused as `unsupported scheme`; `sha256` is the same primitive and per-candidate cost as
  `fast`.
- The bounded solve reaches only the MCP web family. `repo_fetch`'s remote path contains no
  challenge handling at all, and the CLI `eggsearch fetch` command calls `FetchClient` directly,
  so its payload carries neither `structured_warnings` nor `manual_interaction_required` and an
  Anubis wall reaches the operator as ordinary content.
- `architecture/fetch.md` records that `batch_fetch` does not solve. That note predates the batch
  rework that routed batch web items through the shared web-fetch handler; the code path suggests
  batch now inherits the solve, but no test proves it either way.
- The fetch path detects ALTCHA but never solves it. The ALTCHA solver is coupled to fixed
  same-origin challenge and verify endpoints, so a general page's embedded challenge has no
  reviewed path to a solve.
- A fetch-side pass cookie is never reused. Every challenged fetch pays a full solve, and the
  upstream-published lifetime that M014 made safe to parse is not applied on the fetch path.
- The unified `fetch` envelope charges a repo item its whole serialized response. A
  10,574-character README serializes to 59,555 characters and is omitted at the default 50,000
  budget, while `repo_fetch` returns it; the omitted item still reports `ok: true`, counts as
  fetched, and carries no warning. A 66,928-character response for an eight-line slice of
  `std/src/lib.rs` (the full-file document is included) behaves the same at the default budget.
- Local `repo_search` uses the source-role bonus as an admission floor, so a query matching
  nothing returned five workspace README cards and `local_search_completed_no_matches` cannot
  fire while any README or implementation file exists. `include_local` defaults true even when the
  request names a remote repository, so a scoped query can return unrelated workspace files.
- `security_search` selects only `default_providers` for identifier queries, so an enabled OSV
  provider is never queried for a CVE; the response warns to enable a provider that is already
  enabled, a native result still emits `severity_unavailable`, and native vulnerabilities carry no
  summary, forcing a second fetch.
- The unified `fetch` envelope bounds the readable measure, not the emitted payload: a
  three-item windowed repo batch reported 12,223 characters but serialized 186,812 bytes, and an
  eight-line `std` window carried a 64,158-byte whole-file `document`.
- Local `repo_search` reads only `max_results * 2` path-ranked candidates (ten at defaults), so a
  content-only or symbol query for a symbol outside that window returns no matches although the
  file exists; `git grep` over the same tree takes 0.05 s.

## 3. Invariants and non-goals

- HTML scrape engines remain first-class retrieval paths per ADR-0006. Do not replace them with API dependencies, hide them, or label them legacy. Bounded computational challenge solving is allowed under ADR-0009 (proof-of-work only, opt-in, ceilinged); interactive CAPTCHA solving, OCR, solving services, proxy rotation, user-agent spoofing, and unbounded retries remain prohibited.
- Pass-cookie identity is opaque. The solver replays the cookie pair(s) the pass-challenge response published and never selects a cookie by a hardcoded name; a deployment's prefix and dynamic suffix are data, not protocol constants.
- A challenge extension is refused unless an accepted ADR names it. ADR-0012 proposes `css-load` only; `headless`/BotStopper and every interactive, visual, or code-executing extension stay prohibited.
- No Eggsearch-side inference: no embeddings, vector index, LLM reranker, generated answer, or hosted classification in any execution path. Existing opt-in semantic **providers** are unchanged upstream sources.
- No general MCP tool growth, removal, or rename and no unrelated schema-breaking change. The sole planned exception is M029 under ADR-0016: replace the advertised `web_fetch` and `batch_fetch` entries with one advertised `fetch`, while retaining both old names as callable, unadvertised compatibility aliases. Advertisement profiles may still hide tools; hidden tools still execute.
- Preserve stable FNV-1a IDs, RRF tie ordering unless an accepted measured change says otherwise, sanitization tiers, trust markers, per-provider attempt ledger, capability-skip semantics, deadlines, and Mode-Off remote denial.
- Do not change shipped default features, binary SKUs, or Python wheel behavior. A default behavior change requires its own measured acceptance inside the owning milestone.
- No recursive crawling, automatic link following, billing, or credential requirements in routine CI.

## 4. Measurement architecture

Three strictly separate lanes:

1. **Snapshot lane (routine CI, no network):** committed candidate snapshots replayed through the production selection functions, with frozen judgments. Gates every ranking change and provides negative controls.
2. **Opt-in live observation (manual/dispatch):** bounded keyless queries recording revision, configuration, locale, and outcome hashes. Never required for normal CI.
3. **Host model qualification (consumer-owned):** LM Studio and similar runs stay in the host harness; this workstream may hand off fixtures but does not claim model quality.

Acceptance rule: a selection, routing, or payload change is accepted only when the snapshot lane shows no regression and either a measured improvement or an explicitly recorded no-change decision. A harness that cannot detect a deliberately worse selector is itself a defect.

## 5. Milestone dependency graph

```text
M001 scraper fidelity ──────────────────────────────┐
M002 search result cache ───────────────────────────┤ (independent)
M003 markdown-first fetch ──────────────────────────┘
M004 candidate snapshot benchmark
  +--> M006 intent-aware provider routing (hard, with M005)
  +--> M007 cross-result excerpt economy (hard)
M005 deterministic intent derivation ──> M006
M008 tool advertisement presets (interface ADR-0001)
M009 long-running progress and pagination (interface MCP 2026-07-28 Tasks)
M010 challenge-solving framework + ALTCHA ──> M011 Anubis solver + difficulty ceiling ──> M012 Startpage payload extraction
ADR-0010 solver coverage and cost policy ──> M016 Anubis metarefresh
M013 challenge solver conformance corrections  (ADR-0010 coverage; independent)
M014 pass-cookie lifetime and egress binding    (independent)
M015 challenge solvability observability        (independent)
M017 routing shipped-set evidence               (discharges M006's named condition)
M018 pagination consistency across pages        (corrective to M009)
M022 fetch-side challenge classification        (corrective to the fetch path; independent)
M022 detection ──> M023 fetch-side Anubis solve and replay
M023 ──> M024 deployment-independent pass-cookie replay
M016 ──> M025 metarefresh presentation corrective
M026 unsupported-extension refusal  (independent)
M026 + ADR-0012 ──> M027 css-load extension
ADR-0013 ──> M028 wasm sha256 method
ADR-0016 ──> M029 unified fetch discovery and legacy aliases
ADR-0017 ──> M031 fetch-path challenge solve parity ──> M032 ALTCHA on the general fetch path
M031 ──> M033 fetch-side pass-cookie reuse ──> M034 fetch-side stale pass-cookie recovery
ADR-0018 ──> M034 fetch-side stale pass-cookie recovery
ADR-0019 ──> M035 browser challenge completion
ADR-0019 §4 ──> M044 challenge solving on by default (corrective to M035)
ADR-0006 + ADR-0019 §5 ──> M045 browser-fidelity provider access (closed)
                          └──> M046 fetch browser-escalation parity (closed; corrective to M045)
M039 ──> M047 projection-aware batch-fetch payload budget (closed; corrective)
M048 inline HTML whitespace fidelity (closed; independent)
M045 work package 1 ──> M049 Mojeek non-success block classification (closed)
M029 unified fetch ──> M036 unified fetch repo-item budget and outcome
M006 repo workflow ──> M037 local repo-search relevance and scope
M006 routing ──> M038 security-search native advisory routing
M036 ──> M039 fetch emitted-payload budget (corrective)
M037 ──> M040 local content-aware candidate generation (corrective)
M037 + M040 ──> M043 local repo-search empty-result determinism (corrective; registered by the 2026-11-20 hosted qualification)
ADR-0022 §3 + M051 (closed) ──> M052 agent-facing contract ergonomics (closed; independent)
M052 (closed) + ADR-0022 §3 ──> M053 executable follow-up pointer binding correctives (closed; corrective)
M054 (closed) ──> M063 agent-facing payload economy remainder (closed)
M055 (closed) ──> M064 fetch extraction signal remainder (closed)
M063 (closed) ──> M065 agent-facing payload economy remainder, second pass (closed)
M060 (closed), M062 (closed), M064 (closed) ──> M066 durable live-evidence re-take and retention (closed)
M065 (closed) ──> M067 caller character budget enforcement (closed)
M063 (closed) ──> M068 fetch warning typed-code conformance (closed)
M064 (closed) ──> M069 extraction-signal trigger and evidence metric (closed)
M054 (closed), M063 (closed), M065 (closed), M066 (closed) ──> M070 planning-status and record reconciliation (closed)
M068 (closed) ──> M071 fetch warning producer coverage and record correction (closed)
M069 (closed) ──> M072 extraction-signal record accuracy and fixture pin (closed)
M070 (closed) ──> M073 planning-status reconciliation remainder (closed)
M073 (closed) ──> M074 agent-trial tool contract and diagnostic correctives (closed)
M074 (closed) ──> M075 audit revision-header accuracy and cutoff-recovery discoverability (closed)
M074 (closed) ──> M076 document-declared publication dates (closed)
M071 (closed) ──> M077 fetch document identity and render escalation (closed)
ADR-0019 ──> puzzle-class and identity milestones not yet registered
M014 acceptance reconciliation ──> M030 expiry-safety criterion (closed; path 1 accepted)
ADR-0011 fetch document addressing ──> M019 fetch document budget ──> M020 offset addressing and cursor retirement ──> M021 non-HTML document-scoped addressable text
M059 wall classification ──> M060 bot-challenge conformance sweep (measurement) ──> M062 WP2 h2 gate
M061 streamed placeholder extraction (independent; interface M055)
ADR-0028 (accepted) ──> M062 WP1/WP2 (WP3 stays blocked upstream)
```

## 6. Milestones and exit boundaries

| Milestone | Class | Handoff | Dependencies | User-visible exit |
|---|---|---|---|---|
| M001 — scraper fidelity contract | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/001-scraper-fidelity-contract.md` | none | A broken upstream parser reports provider failure, never absence; captured fixtures gate every scraper change |
| M002 — search-result cache and coalescing | infrastructure | `002-search-result-cache-and-coalescing.md` | none | Repeated identical search calls within the TTL do not re-hit providers and return identical payloads |
| M003 — markdown-first fetch negotiation | capability | `003-markdown-first-fetch-negotiation.md` | none | Cooperative origins return markdown; tokens drop; caching and fallback stay correct |
| M004 — candidate snapshot ranking benchmark | infrastructure (corrective to DRQ M004) | `004-candidate-snapshot-ranking-benchmark.md` | none | `make eval-retrieval-quality` exercises the real selection path and detects a seeded regression |
| M005 — deterministic intent derivation | infrastructure | `005-deterministic-intent-derivation.md` | none | Intent is derived from the query with fixed precedence and reported; no new required argument |
| M006 — intent-aware provider routing | capability | `plans/archive/implementation/agentic-retrieval-integrity/006-intent-aware-provider-routing.md` | hard M004, M005 | Default routing includes intent-appropriate providers; acceptance evidence recorded before the default flips |
| M007 — cross-result excerpt economy | capability | `plans/archive/implementation/agentic-retrieval-integrity/007-cross-result-excerpt-economy.md` | hard M004 | One response-level excerpt budget with redundancy suppression and reported collapse counts |
| M008 — tool advertisement presets | capability | `plans/archive/implementation/agentic-retrieval-integrity/008-tool-advertisement-presets.md` | interface ADR-0001 ten-tool contract | Config-selected presets shrink `tools/list`; hidden tools still execute; `next_actions` stay callable |
| M009 — long-running progress and pagination | infrastructure | `plans/archive/implementation/agentic-retrieval-integrity/009-long-running-progress-and-pagination.md` | interface MCP 2026-07-28 Tasks extension | Bounded progress reporting and a resumable cursor for long research and fetch payloads |
| M010 — bounded challenge-solving framework and ALTCHA | capability | `plans/archive/implementation/agentic-retrieval-integrity/010-challenge-solving-framework-and-altcha.md` | none (ADR-0009 accepted) | With `[search.challenge]` enabled, Mojeek returns rows inside configured ceilings; disabled, it stays `blocked` |
| M011 — Anubis solver and operator difficulty ceiling | capability | `plans/archive/implementation/agentic-retrieval-integrity/011-anubis-solver-and-difficulty-ceiling.md` | hard M010 | Raising `max_difficulty` is the supported way to pay for a harder challenge; the default ceiling leaves Startpage `blocked` with a named reason |
| M012 — Startpage payload extraction | capability | `plans/archive/implementation/agentic-retrieval-integrity/012-startpage-payload-extraction.md` | hard M011 (capture and live proof) | A solved Startpage SERP yields parsed rows; unsolved stays `blocked`, drift stays `parse_error` |
| M013 — challenge solver conformance corrections | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/013-challenge-solver-conformance-corrections.md` | none (ADR-0010 accepted) | A prefixed deployment and a `slow` deployment both solve; a spent, over-budget, or unprojectable challenge fails closed with a named reason before any hashing |
| M014 — pass-cookie lifetime and egress binding | capability | `plans/archive/implementation/agentic-retrieval-integrity/014-pass-cookie-lifetime-and-egress-binding.md` | none | A cookie is never reused beyond a usable published lifetime or the configured ceiling; expired or malformed lifetimes disable reuse, while providers publishing no lifetime retain the existing ceiling fallback; no solve-count reduction is claimed |
| M015 — challenge solvability observability | capability | `plans/archive/implementation/agentic-retrieval-integrity/015-challenge-solvability-observability.md` | none | An operator can see solve attempts, outcomes by bound, and cookie cache hits without reading logs, and no secret material appears |
| M016 — Anubis `metarefresh` solver | capability | `plans/archive/implementation/agentic-retrieval-integrity/016-anubis-metarefresh-solver.md` | ADR-0010 | A deployment offering only the no-JavaScript method is reachable with zero hashing, and the echoed payload contains only published values |
| M017 — routing shipped-set evidence and keyword predicate | invariant (corrective to M006) | `plans/archive/implementation/agentic-retrieval-integrity/017-routing-shipped-set-evidence-and-keyword-predicate.md` | hard M004, M005, M006 | The shipped default provider set is measured, so `intent_mode` is decided by evidence; and no routing entry can be one that rejects a keyword query |
| M018 — pagination consistency across pages | invariant (corrective to M009) | `plans/archive/implementation/agentic-retrieval-integrity/018-pagination-consistency-across-pages.md` | hard M009; discharged by M020 | Pages carry comparable content (offset windows), `focus` and aggregates state their scope consistently, and no two pages can contradict each other |
| M019 — fetch document budget and truncation semantics | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/019-fetch-document-budget-and-truncation-semantics.md` | none (ADR-0011 accepted) | The extracted document exceeds one caller's window, and truncation is reported as two distinct facts so a caller is never told "not truncated" while holding less than the document contains |
| M020 — offset addressing and cursor retirement | capability (interface) | `plans/archive/implementation/agentic-retrieval-integrity/020-offset-addressing-and-cursor-retirement.md` | hard M019 (closed) | A caller reads any window of a fetched document in one call by re-specifying the request with `offset`/`limit`; no opaque token remains in any advertised schema |
| M023 — fetch-side Anubis solve and replay | capability | `plans/archive/implementation/agentic-retrieval-integrity/023-fetch-side-anubis-solve-and-replay.md` | hard M022; interface M014 | With `[search.challenge]` enabled, a fetched Anubis wall is solved once and replayed so the caller receives the document; otherwise the page stays marked |
| M022 — fetch-side challenge classification | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/022-fetch-side-challenge-classification.md` | none (ADR-0009/ADR-0010 scope unchanged) | A plain HTTP fetch of an Anubis or ALTCHA wall reports `manual_interaction_required: true` with a `fetch_challenge_page` warning instead of a short ordinary document; `render: "auto"` escalates it when a browser is available |
| M021 — non-HTML document-scoped addressable text | invariant (corrective; discharges M020's named condition) | `plans/archive/implementation/agentic-retrieval-integrity/021-non-html-document-scoped-addressable-text.md` | hard M020 (closed) | For every representation, `text_total` is the extracted document rather than the caller's window, so an addressed read never reports a document as complete while text remains unreachable |
| M024 — deployment-independent Anubis pass-cookie | invariant (corrective to M011/M023) | `plans/archive/implementation/agentic-retrieval-integrity/024-deployment-independent-anubis-pass-cookie.md` | none; M011/M013/M023 closed, M014 conditional (cache interface only) | A pass response with any configured prefix or dynamic suffix is replayed and cached; no runtime code selects the cookie by a fixed name |
| M025 — `metarefresh` presentation corrective | invariant (corrective to M016) | `plans/archive/implementation/agentic-retrieval-integrity/025-metarefresh-presentation-corrective.md` | ADR-0010; M016 closed | A header-only or presentation-less `metarefresh` page solves from the published `randomData` and a derived wait |
| M026 — unsupported extension refusal | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/026-anubis-extension-fail-closed.md` | none | A non-empty `extensions` list fails closed before submission with an attributable reason; no extension is authorized |
| M027 — `css-load` extension | capability | `plans/archive/implementation/agentic-retrieval-integrity/027-anubis-css-load-extension.md` | hard ADR-0012 acceptance; hard M026 | A `css-load` challenge is satisfied with one bounded same-origin GET; unknown and `headless` stay refused |
| M028 — WASM `sha256` method | capability | `plans/archive/implementation/agentic-retrieval-integrity/028-anubis-wasm-sha256-method.md` | hard ADR-0013 acceptance; M026 | A `sha256` challenge solves under the fast-equivalent ceiling; `argon2id`/`hashx` stay refused |
| M029 — unified fetch tool and legacy aliases | capability | `plans/archive/implementation/agentic-retrieval-integrity/029-unified-fetch-tool-and-legacy-aliases.md` | interface ADR-0016 accepted | One canonical nine-tool inventory advertises `fetch` for one or many web/repo items; `web_fetch` and `batch_fetch` remain callable with legacy behavior but are absent from discovery and `next_actions`; full and compact schemas are smaller than baseline |
| M030 — M014 expiry-safety acceptance reconciliation | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/030-m014-solve-count-acceptance-reconciliation.md` | operational: user-selected path 1 | M014's expiry-safety criterion is evidenced; its original solve-count-reduction clause is superseded, not met, and no reduction is claimed |
| M031 — fetch-path challenge solve parity | capability | `plans/archive/implementation/agentic-retrieval-integrity/031-fetch-path-challenge-solve-parity.md` | hard ADR-0017 (accepted) | Every fetch surface that can observe a published challenge attempts one bounded solve and one replay through a single shared implementation; `repo_fetch` and the CLI gain the classification the MCP web family already has; the `batch_fetch` residual is proven by test and its stale note corrected |
| M032 — ALTCHA on the general fetch path | capability | `plans/archive/implementation/agentic-retrieval-integrity/032-altcha-on-the-general-fetch-path.md` | hard ADR-0017 (accepted); hard M031 | A general fetch that meets a published ALTCHA PBKDF2 challenge solves it under the same ceilings and replays once; a challenge or verify endpoint that cannot be derived same-origin fails closed as `unsupported scheme` |
| M033 — fetch-side pass-cookie reuse | capability | `plans/archive/implementation/agentic-retrieval-integrity/033-fetch-side-pass-cookie-reuse.md` | hard ADR-0017 (accepted); hard M031; interface M014 | A fetch-side pass cookie is reused for the issuing origin only, within its published lifetime and the operator ceiling, never past expiry, and is evicted when the upstream rejects it |
| M034 — fetch-side stale pass-cookie recovery | capability | `plans/archive/implementation/agentic-retrieval-integrity/034-fetch-side-stale-pass-cookie-recovery.md` | hard ADR-0017 (accepted); hard ADR-0018 (accepted); hard M031; hard M033 | A fetch that meets a refused cached pass cookie evicts it and recovers in the same call, so the caller never has to await a second fetch to get a document; one solve and one replay of a solved pair set per call still hold |
| M035 — browser challenge completion | capability | `plans/archive/implementation/agentic-retrieval-integrity/035-browser-challenge-completion.md` | hard ADR-0019 (accepted); hard M031, M034 | Under `policy = auto` a solvable wall reaches the solver instead of Chrome, a script-driven wall completes in the browser and returns the document, and an unresolved wall is returned marked rather than as a bare wall |
| M036 — unified fetch repo-item budget and outcome | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/036-unified-fetch-repo-item-budget-and-outcome.md` | hard M029 (closed); interface adaptive M002 (closed) | A repo item is charged the same readable-text measure as a web item, truncates before it is omitted, and an omitted item is `ok: false`; no item reports success with no content |
| M037 — local repo-search relevance and scope | invariant (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/037-local-repo-search-relevance-and-scope.md` | none; interface M006 (closed) | A local result requires a query, path/file, or symbol match; a no-match query returns an explicit empty state; a remote-scoped request includes local results only when `include_local: true` is explicit |
| M038 — security-search native advisory routing | capability (corrective) | `plans/archive/implementation/agentic-retrieval-integrity/038-security-search-native-advisory-routing.md` | none; interface M006 (closed) | An enabled native advisory provider is selected for identifier queries by default, the availability and severity warnings match reality, and a native vulnerability carries a bounded summary |
| M039 — fetch emitted-payload budget | invariant (corrective to M036) | `plans/archive/implementation/agentic-retrieval-integrity/039-fetch-emitted-payload-budget.md` | hard M036 (closed) | `max_total_chars` bounds the emitted payload; optional `document`/`lines` degrade before the requested text is clipped, and `payload_chars` reports the true emitted size |
| M040 — local content-aware candidate generation | capability (corrective to M037) | `plans/archive/implementation/agentic-retrieval-integrity/040-local-content-aware-candidate-generation.md` | hard M037 (closed) | A content or symbol query finds matches beyond the path-ranked window inside a scan bound; truncation and no-match describe the scan honestly |
| M041 — linked worktree identity resolution and prefer-local honesty | capability (corrective to M037, M040) | `plans/archive/implementation/agentic-retrieval-integrity/041-linked-worktree-identity-resolution.md` | hard M037 (closed); hard M040 (closed) | A checkout in a linked git worktree resolves its remote identity through the common directory, so `prefer_local` returns the local copy instead of silently falling back to a remote fetch; a skipped local copy is stated |
| M042 — fetch item shape diagnostics | invariant (corrective to M029) | `plans/archive/implementation/agentic-retrieval-integrity/042-fetch-item-shape-diagnostics.md` | hard M029 (closed) | A `fetch` item with a missing or unknown `type` tag returns an actionable error naming the accepted shapes; no fetch error names a private Rust type |
| M046 — fetch browser-escalation parity | correctness (corrective to M045) | `plans/archive/implementation/agentic-retrieval-integrity/046-fetch-browser-escalation-parity.md` | hard M045 (closed); interface ADR-0019 (accepted) | Closed at `20c0672ad835796a22b6f4e830757a97753ca49f`: `fetch`, `batch_fetch`, the `fetch` alias, and the CLI escalate once to the browser for the same `429`/`5xx` class that `web_search` already escalates, under a return rule that keeps a genuine outage as `http_status`; refusals, `http_only`, and the CLI surface (no new flag) are unchanged. Closure: `plans/closure/agentic-retrieval-integrity/046-status.md`. |
| M045 — browser-fidelity provider access | correctness | `plans/archive/implementation/agentic-retrieval-integrity/045-browser-fidelity-provider-access.md` | hard ADR-0006, ADR-0019 (accepted); interface M044 (closed) | Closed at `364014c6fd9c29e6dd082915bd334ccf9bc148dd`: a challenge served with a non-success status is classified as `blocked` with the status in the reason, and `brave` and `yahoo` fall back once to a bounded render of the shipped browser and parse the rendered DOM, so both return five results on this egress (4.8–5.7 s and 3.8–4.2 s). The browser presents its own Chrome identity instead of `HeadlessChrome/…`, and valued flags now reach Chromium as key/value pairs. No tool, argument, schema property, configuration key, or provider id changed. Closure: `plans/closure/agentic-retrieval-integrity/045-status.md`. |
| M044 — challenge solving on by default | invariant (corrective to M035, ADR-0019 §4) | `plans/archive/implementation/agentic-retrieval-integrity/044-challenge-solving-on-by-default.md` | hard ADR-0019 (accepted); interface M035 (closed) | Closed at `7b28436ce913bbed52bd7fdc3ba5cf14f9c85f70`: `[search.challenge].enabled` defaults to true at `max_difficulty 6`, `max_attempts 100000000`, `timeout_ms 10000`, so a challenged `mojeek` or `startpage` request returns results without operator configuration (1.6 s / 2.6 s first, then sub-second reuse); `enabled = false` restores the previous behaviour. Closure: `plans/closure/agentic-retrieval-integrity/044-status.md`. |
| M043 — local repo-search empty-result determinism | invariant (corrective to M037, M040) | `plans/archive/implementation/agentic-retrieval-integrity/043-local-repo-search-empty-result-determinism.md` | hard M037 (closed); hard M040 (closed); interface M041 (closed) | A local `repo_search` whose bounded content pass did not run or was clipped is distinguishable from a true no-match, and the content-only positive fixture is deterministic under saturated parallel load |
| M050 — repository tool live-surface corrective | invariant (corrective to M029, M042) | `plans/implementation/agentic-retrieval-integrity/050-repo-tool-live-surface-corrective.md` | hard M029 (closed); interface M042 (closed) | A live sweep of the twelve callable MCP names found that `repo_fetch` reported upstream failures as JSON-RPC internal errors, `repo_map` ignored its documented optional `host` and returned an empty map, and the `repo_map` finalizer discarded the specific forge-failure warning; all three close without changing the tool inventory, aliases, arguments, or error codes |
| M051 — live-surface reliability and robustness correctives | correctness (corrective program) | `plans/implementation/agentic-retrieval-integrity/051-live-surface-reliability-correctives.md` | interface M049 (active); interface M050 (closed) | A release-binary review of the areas M050 deliberately left open yields eight bounded packages: probe budget and health isolation, cold challenge-solve contract, `Retry-After` cooldowns, short JavaScript-gate escalation, parse-failure fingerprints, the `repo_map` generic-notice conflict, field-level `[search]` defaults, and a release-mode live target; no tool, argument, provider, or default-set change |
| M052 — agent-facing contract ergonomics | correctness (ergonomics corrective) | `plans/implementation/agentic-retrieval-integrity/052-agent-facing-contract-ergonomics.md` | no hard dependency; interface ADR-0022 §3; interface M051 (closed) | One goal spelling set is accepted by `repo_search`, `research_search`, and `security_search`; every tool that suggests a follow-up emits `next_actions` whose templates carry the values the response already knows; the advertised `probe` description matches the implementation; exactly one authorised fingerprint re-pin. No tool, alias, argument, provider, or default-set change |
| M053 — executable follow-up pointer binding correctives | invariant (corrective to M052) | `plans/implementation/agentic-retrieval-integrity/053-executable-follow-up-pointer-binding-correctives.md` | interface M052 (closed); interface ADR-0022 §3 (accepted) | Package-only applicability actions carry package/ecosystem and optional known version without an empty query; single-source repo fetch actions bind that source card's known `CodeMetadata.path`; no tool, alias, argument, schema, provider, or default-set change. Closed; see `plans/closure/agentic-retrieval-integrity/053-status.md` |
| M054 — agent-facing payload economy and brief-projection correctives | invariant (corrective program) | `plans/implementation/agentic-retrieval-integrity/054-agent-facing-payload-economy-correctives.md` | interface M052 (closed); interface M039 (closed); interface M042 (closed) | A release-binary live trial found that `fetch` under `brief` — and therefore under the `compact` schema-profile default — returns zero items with no warning, that one item is emitted as up to 4.1× copies of the same content, and that default-detail search responses reach 40–65 KB. WP0, WP2, WP3, WP4, WP5, WP6, and WP7 landed, with one authorised advertised-fingerprint re-pin; WP1, WP8, and the recorded tails are delivered by M063. Conditionally closed; see `plans/closure/agentic-retrieval-integrity/054-status.md` |
| M055 — fetch extraction completeness and render-path status correctives | invariant (corrective program) | `plans/implementation/agentic-retrieval-integrity/055-fetch-extraction-completeness-correctives.md` | interface M054 (closed); interface M039 (closed); interface M042 (closed) | A deterministic fixture and live pages show that extraction keeps only block-level content, so `div`/`span` body copy is dropped silently (`quotes.toscrape.com`: 10 quote blocks, 115 returned chars); `include_selectors` matched 25 anchors on `lobste.rs` and returned 0 chars; and browser transport returns a 404 page as `ok: true`. Five bounded packages; no tool, argument, provider, or default-set change. Closed; see `plans/closure/agentic-retrieval-integrity/055-status.md`: the packages it recorded as outstanding were delivered by M064, and the label was lifted on 2026-12-01 |
| M056 — live-surface diagnostic honesty and keyless-tier degradation correctives | invariant (corrective program) | `plans/implementation/agentic-retrieval-integrity/056-live-surface-diagnostic-honesty-correctives.md` | interface M051 (closed); interface M054 (active); interface M055 (active) | Closed: a bare `cutoff` string becomes a repair hint, a resolved cutoff with zero timestamp-capable providers warns, the `transport` field stops reading as escalation state, reserved `.invalid`/`.test`/`.localhost` names fail closed with a distinct message, and keyless degradation has a runbook. Five bounded packages; no tool, alias, provider, default-set, or trust-framing change; WP1 took option B. Closure: `plans/closure/agentic-retrieval-integrity/056-status.md`. |
| M057 — M056 audit follow-up correctives | invariant (corrective to M056) | `plans/implementation/agentic-retrieval-integrity/057-m056-audit-follow-up-correctives.md` | interface M056 (closed) | The post-closure audit of M056 at `99b2532` found five defects: browser interception never applies the reserved-hostname classifier, trailing-dot FQDNs bypass every hostname predicate in both paths, the redirect wrapper re-adds the `private network: ` prefix, a present-but-null `cutoff` still rejects, and two in-repository documentation fragments do not resolve. Five bounded packages with one shared classifier, an explicit null-is-absent rule, and a fragment-only Markdown guard; no fingerprint re-pin, no new `FetchErrorKind`, no tool/alias/provider/default-set/trust-framing change |
| M058 — live sweep defect correctives | invariant (corrective program) | `plans/implementation/agentic-retrieval-integrity/058-live-sweep-defect-correctives.md` | interface M003 (closed); interface M009 (closed); interface M049 (closed) | The 2026-11-30 live sweep of all twelve callable names found three silent wrong answers: a container document always compares as `same` because the snapshot projects an empty block list, a Startpage block page classifies as a structural parse failure, and a completed deferred task keeps `statusMessage: "working"`. Three bounded packages; no tool, alias, argument, provider, default-set, or advertised-schema change. Closed; see `plans/closure/agentic-retrieval-integrity/058-status.md` |
| M059 — fetch-path wall classification and escalation inputs | capability (correctness; upstream reachability) | `plans/implementation/agentic-retrieval-integrity/059-fetch-path-wall-classification-and-escalation-inputs.md` | no hard dependency; interface M049 (active); interface M055 (active); interface ADR-0017 | The 2026-12-01 comparison found that the fetch path discards every non-2xx body at `client.rs:559-561`, so a `403` wall is neither classified nor escalatable and `is_browser_gated_status` admits only `429` and `5xx`. Four bounded packages: a bounded non-2xx body sniff, the script-completed-versus-interactive split that makes it useful for Cloudflare, AWS WAF and Cloudflare header signals, and the pinned-test contract replacement. `402`/`404` and a markerless `403` stay byte-identical; no new `FetchErrorKind`, tool, alias, provider, or default-set change. Closed; see `plans/closure/agentic-retrieval-integrity/059-status.md` |
| M060 — bot-challenge conformance sweep | infrastructure (measurement) | `plans/implementation/agentic-retrieval-integrity/060-bot-challenge-conformance-sweep.md` | no hard dependency; interface M059 (closed); interface ADR-0019 | The 2026-12-01 comparison could not compare scores: the third-party set is network-dependent, and this egress returned `200` on all three Anubis hosts with the solver disabled. A new opt-in `live-smoke` suite scores per bot-detection system from a bounded checked-in table, keeps reports outside the repository, and is never a CI gate. No production-source change. Closed; see `plans/closure/agentic-retrieval-integrity/060-status.md` |
| M061 — React streamed placeholder extraction | invariant (content fidelity) | `plans/implementation/agentic-retrieval-integrity/061-react-streamed-placeholder-extraction.md` | no hard dependency; interface M055 (active); interface M007 (closed, `renderer_version` convention) | `$RC`/`$RS` and `__next_f` have no handling anywhere in `src/`, so a streamed page extracts as its loading skeleton. Three bounded packages: a literal-scanner relocation pass with move and scan ceilings, its placement before the content-root walk, and fixtures with `renderer_version` 6 → 7. No JavaScript execution, no browser, no dependency. Closed; see `plans/closure/agentic-retrieval-integrity/061-status.md` |
| M062 — client TLS posture: protocol currency and the impersonation boundary | capability (reachability; transport posture) | `plans/implementation/agentic-retrieval-integrity/062-client-tls-posture-protocol-currency-and-impersonation-boundary.md` | no hard dependency; interface M060 (closed); interface ADR-0028 (accepted); interface ADR-0002 | Records the transport half of the 2026-12-01 comparison as a gated recommendation, not a change: `eggfetch-core 0.2.2` sets ALPN to `[h2, http/1.1]` only under `transport-http2`, and because eggsearch never sets `HttpVersionPolicy` the `Auto` default downgrades silently while that feature is absent. Four packages: a loopback ClientHello negative control, the double-gated h2 flip with a re-derived per-origin request bound, a named partial profile blocked on an upstream eggfetch API, and operator documentation. BoringSSL impersonation refused; no new dependency, no MCP surface change. WP2 was measured and declined on a zero-to-negative M060 delta, and WP3 is not started; closed; see `plans/closure/agentic-retrieval-integrity/062-status.md` |
| M063 — agent-facing payload economy remainder | invariant (corrective program; remainder of M054) | `plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md` | interface M054 (closed); interface M039 (closed); interface M042 (closed) | The M054 packages that were not delivered: one canonical representation per fetch item with payload-ratio ceilings, the default-detail move and telemetry collapse, the advertised-schema size targets and the build-variant assertion, the uniform argument-error envelope, a `repo_map` local selector, one identifier per card with warning discipline, and caller character budgets on the PDF and container paths. One authorised fingerprint re-pin; no tool, alias, argument, provider, or default-provider-set change. Closed; see `plans/closure/agentic-retrieval-integrity/063-status.md`: the packages it did not deliver were carried by M065 and M067, and the label was lifted on 2026-12-01 |
| M064 — fetch extraction signal remainder | invariant (corrective program; remainder of M055) | `plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md` | interface M055 (closed); interface M059 (closed); interface ADR-0006 (accepted) | The M055 packages that were not delivered: the duplicate-emission property over random nesting, the `render_suspected` signal for the `auto` policy, the browser-versus-HTTP `404` parity test, and the five-page live record with the control-page ratios that justify the sparse-extraction threshold. No tool, alias, argument, provider, or default-provider-set change. WP4's six-page live record was held under `/tmp/eggsearch-m064/` and is not retained, so the original observation is recorded as unverified; M066 WP3 re-took and durably retained it at `~/eggsearch-evidence/2026-12-01/m064/`, so the condition the label named is met and it was lifted from `conditionally closed` to `closed` on 2026-12-01 by the registry owner's decision. Closed; see `plans/closure/agentic-retrieval-integrity/064-status.md`. |
| M065 — agent-facing payload economy remainder, second pass | invariant (corrective program; remainder of M063) | `plans/implementation/agentic-retrieval-integrity/065-agent-facing-payload-economy-remainder-second-pass.md` | interface M063 (closed); interface M039 (closed); interface M042 (closed) | The packages M063 did not deliver: the advertised-schema size targets with the build-variant assertion and the advertised-versus-emitted key test, the uniform argument-error envelope across the nine tools, the `repo_map` local selector, the suggested-fetch and next-action caps with an explicit omitted count, and the caller character budget on the container path. One authorised fingerprint re-pin; no tool, alias, argument, provider, or default-provider-set change. Delivered: WP3's schema compaction with the build-variant assertion and the advertised-versus-emitted key test, which found four emitted keys `fetch` did not advertise; WP4's uniform argument envelope; WP5 by documentation and rejection; WP6's tail; and WP2's tail. Closed; see `plans/closure/agentic-retrieval-integrity/065-status.md`; WP8's tail showed the caller character budget did not bind returned readable text on any representation, M067 delivered that bound on `3f6b29f`, and the label was lifted on 2026-12-01 |
| M066 — durable live-evidence re-take and retention | corrective (evidence retention; no product change) | `plans/implementation/agentic-retrieval-integrity/066-durable-live-evidence-retake-and-retention.md` | interface M060 (closed); interface M062 (closed); interface M064 (closed) | Corrects the citation basis of M060, M062, and M064: their live artifacts were held under `/tmp/eggsearch-m0{60,62,64}/` and are not retained, so §2.5 records those observations as unverified. Five packages: a durable retention convention under the operator's home, the M060 sweep re-take, the M064 six-page extraction re-take, the M062 loopback ClientHello re-take, and the record corrections. No production source change; no milestone decision is re-litigated. Closed; see `plans/closure/agentic-retrieval-integrity/066-status.md`. The re-take is retained at `~/eggsearch-evidence/2026-12-01/`: the sweep scored 6/9 against a recorded 7/9 baseline and is reported as moved, the ClientHello capture reproduces the recorded observation exactly, and the six-page extraction record names six URLs and both render policies. M067, registered for the caller-budget defect M065's WP8 tail found, is `closed` |
| M067 — caller character budget enforcement | invariant (corrective program; remainder of M065's WP8 tail) | `plans/implementation/agentic-retrieval-integrity/067-caller-character-budget-enforcement.md` | interface M039 (closed); interface M063 (closed); interface M065 (closed); interface ADR-0022 (accepted) | Makes the character budget a caller sets bind the readable text the caller receives. M065's WP8 measurement showed `max_chars` bounds what extraction keeps addressable while `limit` bounds the rendered text, so `batch_fetch`'s `max_chars_per_item` returned 695 characters for a 183-character budget at every detail level, and `web_fetch` did the same. Five packages: decide which argument promises the bound, make it bind for text, HTML, PDF, and container documents, keep `offset`/`limit` pagination coherent, pin the matrix in the behavioral suites, and document it. No default budget is lowered and M039's accounting stays fixed. Delivered all five and closed on `3f6b29f`; see `plans/closure/agentic-retrieval-integrity/067-status.md`: `max_chars` and `max_chars_per_item` bound returned readable text for text, HTML, container, and PDF documents at every detail level, the pagination window still addresses the same document, and no advertised-surface change or fingerprint re-pin was needed |
| M068 — fetch warning typed-code conformance | invariant (agent-facing contract) | `plans/implementation/agentic-retrieval-integrity/068-fetch-warning-typed-code-conformance.md` | interface M063 (closed); interface M065 (closed); interface ADR-0022 (accepted) | What the revision-8 audit found: `convert_fetch_warnings` matches on the text before a `": "` separator, so the trust advisory every fetch carries and `content truncated at block boundary` reach the caller as `fetch_warning` while `untrusted_external_content` and `fetch_content_truncated` exist, `selector_no_match` has no entry, and the colon-free `workspace_fetch_truncated_by_max_chars` can never match. Five packages: decide the trust advisory's code and severity, make the matcher match the producers, hold the table with a conformance guard, document the codes with a retained demonstration, and close. No new `WarningCode` variant; trust framing moves only by decision. Closed; see `plans/closure/agentic-retrieval-integrity/068-status.md`: the table is twelve reachable entries keyed off producer constants, the matcher tries the separator form and then the whole string, the trust advisory publishes `untrusted_external_content` at `severity: warning` (Option A), and `table has irregular row lengths` is the one fact left untyped because no existing code names it. |
| M069 — extraction-signal trigger and the M064 evidence metric | invariant (agent-facing signal) | `plans/implementation/agentic-retrieval-integrity/069-extraction-signal-trigger-and-evidence-metric.md` | interface M055 (closed); interface M064 (closed); interface ADR-0006 (accepted) | What the revision-8 audit found: `carries_script_markers` requires a script share above a tenth of all tags, so the script-mounted page that motivated the signal (23 extracted characters from a 5,808-byte body carrying 2 scripts of 68 tags) reports neither `render_suspected` nor `extraction_sparse` under `auto`; and the retained record reports the framed payload length (104) as the extracted count (23) and computes its ratios from it. Five packages: re-derive the trigger from inputs already on the path, add fixtures and pins, correct the measured quantity, re-take the six-page record, and close. No second parse, no escalation, no domain rule. Closed; see `plans/closure/agentic-retrieval-integrity/069-status.md`: `content_arrives_after_scripting` fires on the retained 5,642-byte script-mounted shape and not on a 6,129-byte complete article, two fixtures and three tests pin the pair, and M064's record now measures extracted text against raw bytes. Deviations: no DOM-text input, and the plan's own p4 figure (4,034) is the framed payload, not the extracted count (3,966). |
| M070 — planning-status and live-record reconciliation | polish (planning records; no production change) | `plans/implementation/agentic-retrieval-integrity/070-planning-status-and-record-reconciliation.md` | interface M054 (closed); interface M063 (closed); interface M065 (closed); interface M066 (closed) | What the revision-8 audit found: the M054, M063, and M065 plan headers then read `Status: conditionally closed` while their records and the registry read `closed`; those headers now read `Status: closed`; `063-status.md` states both 105 and 104 test binaries; and `066-status.md`'s recorded `REPORT=~/.../sweep-{1,2,3}.json` brace-expands into three assignments, of which make keeps the last, so one run writes one file and cannot produce the three named. Four packages: retire the stale labels, correct the count, make the reproduction honest, and record the reconciliation. Planning text only. Closed; see `plans/closure/agentic-retrieval-integrity/070-status.md`: 054/063/065 read `Status: closed`, the present-tense dependency lines name the delivering milestone, `063-status.md` reads 105 in both places and states the counting rule, and `066-status.md` records the `for n in 1 2 3` loop with the explanation of why a brace expansion writes one file. |
| M071 — fetch warning producer coverage and record correction | invariant (agent-facing contract; corrective to M068) | `plans/implementation/agentic-retrieval-integrity/071-fetch-warning-producer-coverage-and-record-correction.md` | interface M068 (closed); interface M069 (closed) | What the revision-10 review found: the injection-marker fact reaches the caller with no typed code on the HTTP path, because the HTTP and browser paths each emit a string no table key matches, and the HTTP path publishes no structured warning for the fact at all; M068's compatibility statement is true of `structured_warnings[].message` and false of the short `warnings` list; two table keys duplicate producer-built prefixes as literals; `docs/tool-matrix.md` omits two of the seven fetch codes; and three producers publish facts no existing code names, of which only one is disclosed. Six packages: type the marker fact from one producer constant across both paths, replace the literal keys with producer constants, pin the evidence-contract assertions to those constants, correct `068-status.md`, complete the published code list, and add a producer-side guard with an explicit allowlist. No new `WarningCode` variant. Closed; see `plans/closure/agentic-retrieval-integrity/071-status.md`. |
| M072 — extraction-signal record accuracy and fixture pin | polish (record accuracy and test pinning; corrective to M069) | `plans/implementation/agentic-retrieval-integrity/072-extraction-signal-record-accuracy-and-fixture-pin.md` | interface M069 (closed); interface M064 (closed) | What the revision-10 review found: the trigger's doc comment and `architecture/fetch.md` claim the predicate reads a script count the render path already computed, while it computes that count itself; the closure record states "no additional decode, no extra allocation", which the predicate does not do; and nothing pins the bytes of the two fixtures the signal is measured on, so an edit could move the measurement under a green suite. Not a cost regression: the pre-M069 predicate decoded the same body with a heavier `to_lowercase()` plus a second scan. Four packages: correct the description, pin both fixtures by byte length, script-marker count, and digest, correct `069-status.md`, and record the measurement. The trigger's rule, constants, and thresholds do not change. Closed; see `plans/closure/agentic-retrieval-integrity/072-status.md`. |
| M073 — planning-status reconciliation remainder | polish (planning records; no production change; corrective to M070) | `plans/implementation/agentic-retrieval-integrity/073-planning-status-reconciliation-remainder.md` | interface M070 (closed); interface M064 (closed); interface M055 (closed) | What the revision-10 review found: one dependency line still reads `M055 (conditionally closed)` after the label was lifted on 2026-12-01; two control-surface rows describe their own finding in the present tense; the workstream's status word has no rule behind it; and nothing prevents the divergence M070 fixed, which M070 recorded as its own known limitation. Four packages: retire the stale line, rephrase the two rows, replace the status word with a written rule, and add a guard that compares each plan's `Status:` header against its own closure record. The guard does not ban `conditionally closed`, which is legitimate vocabulary. Planning text only. Closed; see `plans/closure/agentic-retrieval-integrity/073-status.md`. |
| M074 — agent-trial tool contract and diagnostic correctives | invariant (agent-facing contract; corrective to knowledge-delta M004 and MCP tool surface succession M003) | `plans/implementation/agentic-retrieval-integrity/074-agent-trial-contract-and-diagnostic-correctives.md` | interface knowledge-delta M004 (closed); interface MCP tool surface succession M003 (closed) | What a seven-turn live agent-trial review on `opencode_go/muse-spark-1.3-contributor` found: `knowledge_brief` says "every selected provider failed" when the aggregate deadline expired before any response was counted, and the `upstream_failed` payload drops the resolved `model_resolution`, so the model cannot say whether a cutoff is published or derived; a partial `trust_markers` object is rejected one field at a time although the schema advertises an open object; and the `fetch` item-shape error names three accepted shapes in prose with an empty `repair.accepted`. Three packages plus a durable trial record. No new `WarningCode`, tool, argument, default, or advertised-schema change; the undated default provider set is disclosed, not changed. Closed; see `plans/closure/agentic-retrieval-integrity/074-status.md`. |
| M075 — audit revision-header accuracy and cutoff-recovery discoverability | invariant (agent-facing recovery contract; planning record accuracy) | `plans/implementation/agentic-retrieval-integrity/075-audit-revision-header-accuracy-and-cutoff-recovery-discoverability.md` | interface M073 (closed); interface M074 (closed); interface ADR-0020 (accepted) | Registered from the 2026-12-02 follow-up. The workstream audit's header claims revision 9 while `## Revision 10` and `## Revision 11` exist, and no guard compares a header with its own section list; the requested silent manual-cutoff capability is already the advertised `cutoff_override` (`date`, `precision`, `source`, `reason`), so a hidden duplicate is declined and the delivered work is the recovery hint on `no_cutoff_resolved`, which today names the state but never the argument. A manual cutoff does not create dated evidence, so it cannot resolve `no_dated_sources` when no selected card declares a timestamp; it does convert `no_cutoff_resolved` into deltas whenever a selected card declares one, even when its provider advertises no `result_timestamps`, and the comparison is then marked unverified. Three packages plus the audit-revision guard and one authorised M010 fixture re-pin; no new tool, argument (advertised or hidden), `WarningCode`, default, or advertised-schema change. Closed; see `plans/closure/agentic-retrieval-integrity/075-status.md`. |
| M076 — document-declared publication dates | capability (evidence dating; bounded fetch extraction) | `plans/implementation/agentic-retrieval-integrity/076-document-declared-publication-dates.md` | interface M074 (closed); interface ADR-0020 (accepted); interface ADR-0006 (keyless HTML engines) | The evidence axis has one source, `card.metadata.published_at`, so a default keyless brief reports `no_dated_sources` while the model axis is covered by 129 published values and a ladder over models.dev facts. Five packages: a bounded static head scan for JSON-LD `datePublished` and `article:published_time`, the plumbing to `FetchedEvidence`, dating a candidate from the document when the provider is silent, a response-side `date_source` of `provider_index` or `document_metadata` on every delta, and a coverage measurement before any claim that the empty state improved. No prose, slug, or relative-date inference, no JavaScript, no new tool, argument, provider, default, or `WarningCode`; the advertised schema and the pinned fingerprints are unchanged because `deltas` is advertised as an unconstrained array. `dateModified` and `Last-Modified` are deferred, because a modification time is not a publication event. Closed; see `plans/closure/agentic-retrieval-integrity/076-status.md`. |
| M077 — fetch document identity and render escalation | invariant (agent-facing contract; fetch signalling precision) plus polish (documentation) | `plans/implementation/agentic-retrieval-integrity/077-fetch-document-identity-and-render-escalation.md` | interface M068 (closed); interface M069 (closed); interface M071 (closed); interface ADR-0006 (accepted) | The 2026-12-03 site and social-fetch surveys found three misdescribed outcomes. A genuine page carries `fetch_challenge_page` while its extract matches its render byte for byte, so a caller filtering on the code discards a valid document; an Amazon consent wall and the Reddit www shell return HTTP 200 shells with no named non-document signal while `old.reddit.com` and `youtube.com` receive `render_suspected` in the same run; and rendering `npmjs.com` reports `browser_manual_interaction_required` where the static extract succeeds, so `render: browser` is an escalation rather than a default. Four packages: captured fixtures and a green baseline pin, challenge precision, a recorded decision gate allowing at most one new `WarningCode`, and the item-level `isError`/`ok`/`error` contract with the render-escalation guidance. No crawler, no circumvention, no new tool, argument, provider, default, or advertised-schema key, and no benchmark work. |
| M078 — Anubis solve wall-clock budget and projection truth | invariant (corrective to M044 and M045) | `plans/implementation/agentic-retrieval-integrity/078-anubis-solve-wall-clock-and-projection-truth.md` | interface M044 (closed); interface M045 (closed); interface ADR-0009 (accepted); interface ADR-0019 (accepted) | A cold difficulty-6 Startpage solve succeeds 1/3: the 10 s challenge ceiling binds before the 15 s request deadline, and the projection admits the challenge at 130 ns per candidate while the ledger measures ~354 ns. Raises the ceiling so the request deadline binds, recalibrates the projection, and corrects two stale passages. No change to `search.timeout_ms`, `max_difficulty`, `max_attempts`, the method set, the M021 split, or the fetch path |

M001–M005 are closed at `c9912fc0e4824c4ec6b1231be2057fb4cd0ba8ab` (baseline `cd81f4d`). Each closure record in
`plans/closure/agentic-retrieval-integrity/` records the implementation evidence, and the closure
commit carries the records, roadmap status, and registry rows together. M004's lane is the accepted
measurement gate, and M005's derived-intent reranking is applied on recorded tier-1 evidence rather
than assumed.

M006–M009 are now planned. M006 and M007 build on M004's measurement lane and M005's derived
intent. M009's blocking question is resolved: rmcp 3.9.0 ships the Tasks runtime
(`TaskManager`, `ServerHandler::get_task`/`update_task`/`cancel_task`, `CallToolResponse::Task`,
`ServerCapabilitiesBuilder::enable_tasks`) and `Peer<RoleServer>::notify_progress`, so the
milestone plans both a core-protocol progress path and a Tasks path gated on client capability,
with a self-describing cursor that needs no negotiation.

## 7. Cross-cutting concerns

- **Protocol and schema:** additive fields only. A new advertised value (for example an error class) must be documented where the existing taxonomy is documented and must not change existing wire strings.
- **Cache correctness:** any new cache dimension must be justified and must not weaken SSRF, redirect, origin, profile, content, or sanitization policy. Partial or deadline-interrupted results are never cached.
- **Bounds:** every new surface (cache entries, fixtures, excerpt budget, cursor payload) needs an explicit byte or count cap and a saturation test.
- **Fixtures and licensing:** captured HTML fixtures are third-party markup; keep them small, redacted of identifiers, and limited to what the parser needs. Snapshot corpora store titles, URLs, and rank only, never page bodies.
- **Documentation:** scraper-first status is stated in `architecture/engines.md` and surfaced as a pointer from `AGENTS.md` and the `skills/` entries. Do not restate the rule in several places.

## 8. Risks and deferred work

Upstream HTML drift is continuous; the fidelity contract reduces the blast radius but does not remove maintenance. Captured fixtures go stale by design and need a refresh path. Markdown negotiation depends on origin cooperation and may reduce table fidelity for some pages. Search caching risks serving stale results to a freshness-sensitive caller if the TTL is unbounded. Intent routing can regress exact queries if precedence is wrong. Advertisement presets can strand a model that needs a hidden tool if `next_actions` are not filtered. The Tasks extension may not be available through the current rmcp version.

Deferred without a plan: answer synthesis, embeddings, semantic local code search, recursive crawling, OCR, proxy rotation. ADR-0019 authorizes a default-on solver and a wider member set; M044 now implements the default-on solver, while the wider member set still has no milestone. Also deferred: the `make-challenge` refresh endpoint (a page re-fetch is sufficient), a rule-hash-keyed cookie cache (eviction already bounds the waste), and cross-origin or later-hop fetch cookies (the one-replay rule stays). Under ADR-0017's proposed decision two further items are recorded as deferred rather than undecided. ADR-0019 now authorizes Anubis `argon2id` and `hashx`, ALTCHA's wider digest set, browser challenge completion, and browser-like identity; M045 implements browser challenge completion and browser-like identity, while both Anubis WASM methods still report `unsupported scheme`. Upstream v1.28.2 (2026-10-23) ships them disabled by default while stating intent to enable them later, and no live deployment was observed publishing either, so demand is unproven; per-member cost evidence is still owed. Moving the solver into `src/core` is deferred until a consumer appears outside the MCP tool and CLI surfaces, because `core` is the pure, HTTP-free foundation and the solver needs transport. The 2026-11-19 review also recorded a capability-concentration risk without registering a milestone: `web_search`, `repo_search`, `security_search`, and `research_search` share the same keyless HTML engines, so a simultaneous block, rate-limit, or parse shift yields zero results on all of them. Failure reporting stays honest; a native fallback beyond the enabled advisory providers is deferred.

## 9. Closure and status

Each milestone needs its own `plans/closure/agentic-retrieval-integrity/NNN-status.md` recording implementation SHA, tests and outputs, measured deltas, unchanged safety evidence, failures, and residual risk. All five records exist and name implementation candidate `c9912fc0e4824c4ec6b1231be2057fb4cd0ba8ab`; the closure commit carries the records, roadmap status, and registry rows together. The roadmap may only mark a milestone closed when its closure record exists and the registry row is updated in the same commit. No milestone is pre-closed. M001 is corrective: it references the scraper behaviour observed at baseline and must record why the existing verification did not catch it. M006–M012, M013, and M016 are implemented and carry closure records; M022 is a fetch-path corrective with its own record. Each closes only through its own record,
and M012's fixture came from a solved session rather than a guessed page shape — which is what
exposed M011's mandatory-`redir` defect.

- M006 is `closed` via M017: the tier-1 lane measures the shipped default provider set for all
  seven disclosed intents, no case regresses, the `security-nvd-first` control is detected, and
  `intent_mode` therefore ships `apply`. Evidence: `plans/closure/agentic-retrieval-integrity/006-status.md`.
- M007–M012 are `closed`: implementation, docs, evidence, closure records, this status, and the
  registry rows all landed in a single closure commit.
- M014 is `closed` under the M030 path-1 decision: reuse is bounded by a usable upstream-published
  `Max-Age`/`Expires` and `cookie_ttl_seconds`; malformed/expired cookies disable reuse, rejected
  cookies are evicted, and `doctor` warns when routed egress meets reuse. The Startpage post-expiry
  run demonstrates safe expiry handling; it is not evidence of fewer solves. The planned solve-count
  comparison was not run and no reduction is claimed. Mojeek published no lifetime and keeps its
  existing ceiling fallback. Evidence: `plans/closure/agentic-retrieval-integrity/014-status.md`
  and `plans/closure/agentic-retrieval-integrity/030-status.md`.
- M029 is `closed` on implementation candidate `3416da6231702dcabc22b2c8e32e94dd88cb20e4`: the nine-tool schema, legacy MCP aliases, mixed web/workspace HTTP execution, schema reduction, pinned Rust 1.89 `make check`, `make docs-check`, and installed-wheel tests pass. The exact-SHA evidence, plan, roadmap, and registry status updates landed in the closure commit. Evidence: `plans/closure/agentic-retrieval-integrity/029-status.md`.
- M031 is `closed` on implementation candidate `7f7219beca61bce2247e7cf9bbaad8ef141467b6`: the bounded Anubis solve moved into the shared `src/challenge_replay/` module, the remote `repo_fetch` path and the CLI `eggsearch fetch` command now attempt a bounded solve and one replay, the recorded `batch_fetch` residual is proven by a behavioral test and its stale documentation corrected, and two static guards keep the fetch layer free of the solver and keep one shared implementation. Pinned Rust 1.89 `make check` passed with 85 suites and 6,374 tests, `make docs-check` passed, and the packaging and planning contracts passed. Fetch-path solves now record under the ledger label `fetch`. Evidence: `plans/closure/agentic-retrieval-integrity/031-status.md`.
- M032 is `closed` on implementation candidate `421d4b2bbb81f22d3e74be1f7f3ff22a5d63c54e`: the shared `src/challenge_replay/` module gained an ALTCHA branch beside the Anubis one, so a general fetch that meets a published ALTCHA PBKDF2 wall attempts one bounded solve and one replay on the MCP web family, the remote `repo_fetch` path, and the CLI. The new `src/challenge_replay/altcha.rs` derives the challenge document and the verification endpoint from the page's own widget publication, same-origin only, and refuses a cross-origin, scheme-changing, credentialed, query-bearing, over-long, or off-shape endpoint before any request is issued. One ALTCHA solve implementation serves the engine side and the fetch side; a published PBKDF2 `cost` above the solver's ceiling is refused as malformed rather than started, because the cost is the work factor of one counter iteration. Two static guards keep the ownership and the same-origin gate, and a property test proves a derived endpoint is never cross-origin. Pinned Rust 1.89 `make check` passed with 85 suites and 6,399 tests, `make docs-check` passed, and the packaging and planning contracts passed. Evidence: `plans/closure/agentic-retrieval-integrity/032-status.md`.
- M033 is `closed` on implementation candidate `5a98682bda4a68ec55dc9e28409fd8269d1f284d`: the shared `src/challenge_replay/` module gained a process-local, origin-keyed pass-cookie cache, so a second challenged fetch to the same origin replays the stored pair set and performs no solve, on the MCP web family, the remote `repo_fetch` path, and the CLI. The reuse window is M014's unchanged rule — the upstream-published lifetime clamped by `cookie_ttl_seconds` — and the cache is bounded to 32 origins and 64 KiB, is never written to disk, and evicts a pair set the upstream rejects. A fetch that crossed an origin stores nothing and reuses nothing, because the issuing origin cannot be established without following the redirect. A new static guard keeps the cache single-owner and disk-free, and the `doctor` egress warning now names the fetch path without adding a warning. Pinned Rust 1.89 `make check` passed with 85 suites and 6,420 tests, `make docs-check` passed, and the packaging and planning contracts passed. Evidence: `plans/closure/agentic-retrieval-integrity/033-status.md`.
- M030 is `closed`: the user selected path 1, re-scoping only M014's solve-count-reduction clause to expiry safety. Existing deterministic tests and the recorded Startpage expiry-boundary observation satisfy the replacement criterion; Mojeek's no-lifetime fallback is unchanged. Solve-count reduction remains unproven. The closure record, plan, roadmap, and registry carry this disposition together. Evidence: `plans/archive/implementation/agentic-retrieval-integrity/030-m014-solve-count-acceptance-reconciliation.md` and `plans/closure/agentic-retrieval-integrity/030-status.md`.
- M035 is `closed` on implementation candidate `55180790c6dc5dbb2ce0d94c186ef88cd7584f48`: under
  `policy = auto` the solver runs before the browser, so a solvable wall no longer reaches Chrome;
  a script-driven wall is completed by polling live `classify_response` instead of four title
  substrings; a wall that does not resolve is returned with `manual_interaction_required: true`
  and a `fetch_challenge_page` warning rather than as a bare document; and
  `provider_status.challenge_solver.providers.<label>` gains a `browser_completions` count. Pinned
  Rust 1.89 `make check` passed with 85 suites and 6,430 tests, `make docs-check` passed, and the
  packaging and planning contracts passed. The polling loop inside a real render is not in the
  default gate. Evidence: `plans/closure/agentic-retrieval-integrity/035-status.md`.
- M036 is `closed` on implementation candidate `76c1156a2c5418d4b9dab4493eddd9232bdd7b8a`
  (pre-commit fingerprint `103dbdf2…` over parent `6146341`): the
  unified `fetch` envelope charges a repo item by readable text plus bounded metadata instead of its
  serialized JSON, clips text before it omits an item, marks an omitted item `ok: false` with
  `response: null`, a budget error, and one structured warning, and names the missing field for an
  incomplete locator. Live probes: the 10,574-character rustfmt README returns at the default
  50,000 budget (10,863 measured characters) where it was omitted before, and an eight-line
  `std/src/lib.rs` slice returns 712 measured characters. Pinned Rust 1.89 `make check` passed
  with 85 suites and 6,445 tests, and `make docs-check` passed. Evidence:
  `plans/closure/agentic-retrieval-integrity/036-status.md`.
- M037 is `closed` on the same implementation candidate: the source-role bonus ranks candidates but no longer
  admits them, so a file needs a query, path/file, content, or symbol match; a no-match query in a
  non-empty workspace returns zero local cards with `local_search_completed_no_matches`; a
  remote-scoped request includes local results only with explicit `include_local: true`; and
  `local_search_truncated` means the result was actually truncated. Live probes: the nonsense query
  returns zero cards with the no-match warning (five README cards before), the scoped `VecDeque`
  request returns nine remote results and zero local cards, and content-only recall remains bounded
  by path/role candidate generation, recorded as residual risk. Pinned Rust 1.89 `make check`
  passed with 85 suites and 6,445 tests. Evidence:
  `plans/closure/agentic-retrieval-integrity/037-status.md`.
- M038 is `closed` on the same implementation candidate: an identifier-bearing `security_search` request with no
  explicit `providers` adds every provider the configuration already enables and that advertises
  native advisory lookup, so an enabled OSV answers a CVE query by default; explicit lists stay
  authoritative; `native_advisory_search_unavailable` and `severity_unavailable` describe what
  actually happened; and a native vulnerability carries an optional sanitized summary bounded to
  500 characters. Live probes: the default CVE query selected `osv` and returned one `critical`
  advisory (CVSS 10.0) with a summary and neither misleading warning; an explicit
  `providers: ["duckduckgo"]` stayed authoritative; a configuration with OSV disabled reported the
  provider as disabled. The additive field grows the pinned advertisement by 37 bytes (69,932 total,
  fingerprint `517d279f73742d36`; compact unchanged). Pinned Rust 1.89 `make check` passed with 85
  suites and 6,445 tests. Evidence:
  `plans/closure/agentic-retrieval-integrity/038-status.md`.
- M039 and M040 are `closed` on implementation candidate
  `10ed7ed08ac47d80e39ca676ea157ecf0728518c`. M039 bounds the emitted fetch payload: the
  three-item probe fell from 186,812 bytes to 37,313 measured characters while the requested
  text stayed intact, and structural drops are marked and warned. M040 adds the bounded local
  second pass: `has_relevance` went from 0 to 4 cards, a symbol hint found `src/process.rs:12`
  without a path hint, and a true miss reports no-match without truncation. Pinned Rust 1.89
  `make check` passed with 85 suites and 6,453 tests. Evidence:
  `plans/closure/agentic-retrieval-integrity/039-status.md` and
  `plans/closure/agentic-retrieval-integrity/040-status.md`.
- M041 and M042 are `closed` on implementation candidate
  `380a55cd7ea7c0b37dc6eff53851926e96e894d0`. M041 resolves a linked git worktree's remote
  identity through the shared `commondir` configuration, so `repo_fetch` with `prefer_local`
  returned the local copy instead of a silent remote fetch, and a skipped local copy is now
  stated; the normal clone is unchanged. M042 makes a malformed `fetch` item name the accepted
  web and repo shapes instead of a serde untagged-enum detail that named a private Rust type.
  Pinned Rust 1.89 `make check` and `make docs-check` passed. Evidence:
  `plans/closure/agentic-retrieval-integrity/041-status.md` and
  `plans/closure/agentic-retrieval-integrity/042-status.md`.
- M015 is `closed`: `provider_status` always reports a bounded `challenge_solver` block with a fixed
  ten-key refusal vocabulary, cookie hits/misses, and the last attempt's candidates and wall time.
  Evidence: `plans/closure/agentic-retrieval-integrity/015-status.md`.
- M023 is `closed`: with `[search.challenge]` enabled, `web_fetch` solves a detected Anubis
  challenge once and replays with `spchal-auth`, returning the real document; the Startpage SERP
  was fetched live in 2.32 s with no challenge warning. Evidence:
  `plans/closure/agentic-retrieval-integrity/023-status.md`.
- M024–M028 are `closed`. M024 makes pass-cookie identity opaque: the solver replays every
  non-deletion pair the pass response set and derives the reuse window from the longest published
  lifetime, so `spchal-auth`, `techaro.lol-anubis-auth`, and dynamic-suffix names work without a
  source or configuration change. M025 makes the `metarefresh` presentation optional and echoes
  `randomData`. M026 parses and bounds `challenge.extensions` and refuses any list it cannot perform,
  with no extension authorized. M027 implements `css-load` under the accepted ADR-0012 as one
  bounded same-origin GET. M028 implements WASM `sha256` under the accepted ADR-0013 with bit
  difficulty mapped by `ceil(bits / 4)`. Evidence:
  `plans/closure/agentic-retrieval-integrity/024-status.md`–`028-status.md`. The v1.28.3
  `anubis.techaro.lol` observation confirmed `randomData`, the optional presentation, `extensions:
  null`, and a dynamic-suffix clearance cookie; `css-load` and `sha256` have no observed deployment
  and are recorded as synthetic-only.
- M013 and M016 are `closed`: the solver now follows ADR-0010's published method registry
  (`slow` as the `fast` alias, `metarefresh`, base prefix, spent refusal, pre-flight cost
  projection, and origin-validated `redir`).
- M022 is `closed`: the plain HTTP fetch path classifies Anubis, ALTCHA, interactive, and
  verification challenge pages, marks them with `manual_interaction_required` and one
  `fetch_challenge_page` warning, and lets `render: "auto"` escalate a detected wall.
- M017 is `closed`: the shipped default provider set is measured in the tier-1 lane, no case
  regresses, the negative control is detected, `intent_mode` ships `apply`, and M006's named
  condition is discharged. The keyword-query allowlist excludes `rustsec` and reports
  `keyword_unsupported`. Evidence: `plans/closure/agentic-retrieval-integrity/017-status.md`.
- M018 is `closed` by discharge: M020 under ADR-0011 replaced its page-packing mechanism and
  emitted the two labelling contracts (`focus_scope`, `aggregate_scope`/`total_groups`/
  `returned_groups`). Evidence: `plans/closure/agentic-retrieval-integrity/018-status.md`.
- M019–M020 restructure fetch addressing under ADR-0011. They supersede the opaque replay cursor
  from M009 in part and the page-budget mechanism from M018 in part: the cursor was unreleased, so
  this is a replacement rather than a deprecation, and M018's `focus_scope`/`aggregate_scope`
  labelling survives while its chunk-packing mechanism is replaced by offset windows.
- M019 is `closed`: extraction runs at the document budget while `max_chars` bounds only the
  returned window, truncation reports document versus window facts separately, and HTML derived
  entries are shared across caller windows. Evidence:
  `plans/closure/agentic-retrieval-integrity/019-status.md`.
- M020 is `closed`: offset addressing and the cursor retirement landed, and
  `plans/closure/agentic-retrieval-integrity/020-status.md` carries the evidence and the discharged
  condition. The condition was recorded as `text_total` being document-scoped only for HTML and
  browser-rendered documents, with PDF and non-HTML bodies bounded by the caller window; M021's
  measurements showed the PDF half was recorded wrongly (PDF blocks are bounded by `PdfLimits` and
  its chunk is built from all blocks, so a six-page fixture reports `text_total` 12,599 against a
  12,000 window) and the non-HTML half was real.
- M021 is `closed`: it renders the non-HTML block set from the document-bounded text, so
  `text_total`, `next_offset` and offset windows mean the same for `text/plain`, CSV, code,
  notebooks and markdown source as for HTML, and an addressed read no longer claims completeness
  while text is unreachable. Evidence: `plans/closure/agentic-retrieval-integrity/021-status.md`.
  That record also carries the PDF findings this work exposed — flag conflation, the hardcoded
  `chunk_0`, the silent `max_pages` cut, and the whole-chunk-per-window payload — which belong to
  the PDF ingestion subsystem, whose ready M005 must be reconciled with it.
- M013–M018 were registered corrective and extension work from the 2026-11-12 live review.
  ADR-0010 is accepted; M013 (published-registry coverage, fail-fast projection, and the
  prefix/spent/`redir` conformance corrections) and M016 (`metarefresh`) are now closed, while
  M014, M015, M017, and M018 remain `ready`. Every method still lands through its own plan with
  fixtures and budget tests; coverage does not inherit permission from the registry.
- Two plan targets were found unreachable during implementation and are recorded rather than
  restated: M008's compact `minimal` preset is 66% of compact `full` rather than under half (the
  remainder is mandatory schema envelope), and M011's difficulty-6 opt-in requires raising
  `max_attempts` alongside `max_difficulty` and the timeouts because the shipped attempt default
  matches the shipped difficulty ceiling of 5.
- M047 and M048 are `closed` on implementation candidate
  `9528d4131591392c0d9f6ec5f0422903e4b7815b`; both closure records cite hosted CI run `45127251813`.
  Evidence: `plans/closure/agentic-retrieval-integrity/047-status.md` and
  `plans/closure/agentic-retrieval-integrity/048-status.md`.
- M050 is `closed` on implementation candidate
  `79ea653a124916de696637adda8ed95798153715`: a live sweep found that
  `repo_fetch` reported upstream failures as JSON-RPC internal errors,
  `repo_map` ignored its documented optional `host`, and the `repo_map`
  finalizer discarded specific forge-failure warnings. All three are fixed with
  three regression tests; the advertised surface grew by 30 bytes for the
  documented host default. Evidence:
  `plans/closure/agentic-retrieval-integrity/050-status.md`.
- M051 is `closed` on the working tree applied to `8fe39cd`: eight bounded
  reliability packages (probe budget and health isolation, cold challenge-solve
  contract, `Retry-After` cooldowns, short JavaScript-gate escalation,
  parse-failure fingerprints, `repo_map` warning consistency, field-level
  `[search]` defaults, and a release-mode live target) landed without changing
  the tool inventory, aliases, argument set, default provider set, or the pinned
  MCP schema surface. Evidence:
  `plans/closure/agentic-retrieval-integrity/051-status.md`.
- M052 is `closed` on commit `02c4163`: one `goal` vocabulary across the three
  search tools, `next_actions` on every tool that suggests a follow-up, follow-up
  templates that carry the values the response already knows,
  and one advertised-fingerprint re-pin (`3fa97faac725dc97` → `678e2a042ab5b39b`,
  33,850 → 33,983 bytes) for the `repo_map` field and the corrected `probe`
  description. No tool, alias, argument, provider, or default-set change. Evidence:
  `plans/closure/agentic-retrieval-integrity/052-status.md`.
- M053 is `ready` as a new corrective plan for the two P2 pointer-binding findings recorded in the M052 closure audit; M052 remains closed and no implementation is included in the plan registration. See `plans/implementation/agentic-retrieval-integrity/053-executable-follow-up-pointer-binding-correctives.md`.
- M054 is `active` (partial implementation) from the 2026-11-26 live stdio trial on `b04e996` (release build 0.4.5): a
  single `fetch` item larger than `brief_max_chars` is dropped silently, so the `compact`
  schema profile returns no fetched content for any item above that budget; default-detail search responses are
  40–65 KB; and one `fetch` item is emitted as up to 4.1× copies of its readable text.
  The plan authorises no implementation; findings outside the MCP contract (trust
  classification, local snippet actionability, browser process cleanup, and PDF ligature
  normalisation) are recorded in its appendix for separate registration. The trial's
  second pass added PDF and browser-rendered fetches and every non-default build variant,
  which produced F9–F14 and WP8. See
  `plans/implementation/agentic-retrieval-integrity/054-agent-facing-payload-economy-correctives.md`.
- M055 was `active` (partial implementation) during the same 2026-11-26 trial, second pass: default extraction keeps
  only block-level content, so body copy rendered in `div`/`span` disappears silently
  (a deterministic fixture loses its card text and `quotes.toscrape.com` returns 115 chars
  for a page with 10 quote blocks); `include_selectors` matched 25 `lobste.rs` anchors and
  returned 0 chars; and browser transport returns a 404 page as `ok: true`. M054 remains
  the payload/schema/error programme; M055 owns extraction completeness and render-path
  status. See
  `plans/implementation/agentic-retrieval-integrity/055-fetch-extraction-completeness-correctives.md`.
- M056 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/056-status.md`): live-surface diagnostic-honesty correctives from the 2026-11-27 live trial (near-miss cutoff repair hint, timestamp-provider warning, `transport` field wording, reserved-hostname error distinction, keyless degradation runbook). Evidence and acceptance gates:
  `plans/implementation/agentic-retrieval-integrity/056-live-surface-diagnostic-honesty-correctives.md`.
- M057 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/057-status.md`): the corrective plan for the five findings recorded by the post-closure audit of M056 at `99b2532`; M056 remains closed. See `plans/implementation/agentic-retrieval-integrity/057-m056-audit-follow-up-correctives.md`.
- M059 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/059-status.md`): the 2026-12-01 comparison against `Belluxx/sharp-search` found that the fetch path decided a refusal from the status code alone because `src/fetch/client.rs:559-561` discarded every non-2xx body, so a `403` wall could not be classified or escalated while M049 already read the body on the engine path. A bounded 8 KiB prefix is now read and classified as a challenge, a block, or nothing; a markerless `403` stays byte-identical and `402`/`404` are never read. No new `FetchErrorKind`. See `plans/implementation/agentic-retrieval-integrity/059-fetch-path-wall-classification-and-escalation-inputs.md`.
- M060 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/060-status.md`): the measurement prerequisite now exists as an opt-in `live-smoke` suite over a nine-entry table covering five systems, with per-system and overall scores and reports refused inside the repository. The 2026-12-01 baseline is 7/9 from an unclassified egress, stable across three runs; PerimeterX is unmeasured. A diagnostic, never a gate. See `plans/implementation/agentic-retrieval-integrity/060-bot-challenge-conformance-sweep.md`.
- M061 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/061-status.md`): a bounded literal-scanner pass relocates `$RC`/`$RS` placeholders before the content-root walk, so a streamed page yields its paragraphs and a control page stays byte-identical. `renderer_version` moved 6 → 7. Interface M055, which owned the remaining extractor gaps until it closed on 2026-12-01. See `plans/implementation/agentic-retrieval-integrity/061-react-streamed-placeholder-extraction.md`.
- ADR-0028 is `accepted` (2026-12-01, by maintainer instruction): TLS identity stays eggfetch's decision under ADR-0002, answering the question ADR-0019 alternative 6 deferred. The acceptance is a status transition only — no tier is adopted, no `plans/000-long-term-specification.md` §4 transport capability is amended, and no behaviour changed. The record states HTTP/2 ALPN as protocol currency on measurement, permits a partial named profile default-off, and rejects BoringSSL impersonation for the current release trains.
- M062 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/062-status.md`): WP1's loopback ClientHello capture reproduces the recorded observation and WP4 documents the operator posture. WP2 was measured and declined — the h2 build scored 6/9, 7/9, 6/9 against a 7/9 baseline, so the gate was not satisfied, `Cargo.toml` and `Cargo.lock` were reverted, and the `http/1.1` default stands as the recorded outcome rather than a silent default. WP3 is not started and waits on a named eggfetch profile API. See `plans/implementation/agentic-retrieval-integrity/062-client-tls-posture-protocol-currency-and-impersonation-boundary.md`.
- The workstream audit of 2026-12-01 is `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md`: revision 7 recorded all sixty-seven registered milestones closed, with no label left `conditionally closed` and nothing `ready`. Revision 8, the post-closure audit of M060–M067, found four defects that extend delivered requirements and registered M068–M070 as `ready` without reopening a closed milestone. Revision 9 recorded M068, M069, and M070 closed against the corrective pass that delivered them, and restored the invariant revision 7 established: at revision 9 all seventy registered milestones were closed and nothing was `ready`. Revision 10, the 2026-12-02 post-closure review of M068–M070, found thirteen defects that extend delivered requirements and registered M071–M073 as `ready` without reopening a closed milestone; at that point the workstream was `active` with three milestones `ready`. Revision 11 records M001–M073 `closed`, the workstream `closed`, and nothing `ready`.
- M068 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/068-status.md`): the warning table is twelve reachable entries keyed off producer constants, the matcher matches what producers emit, and the trust advisory publishes `untrusted_external_content` at `severity: warning`.
- M069 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/069-status.md`): `render_suspected` fires on the script-mounted page that motivated it and not on a complete page of comparable size, and M064's record measures extracted text rather than the framed payload.
- M070 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/070-status.md`): the stale labels are retired, M063's record states one count and its rule, and M066's recorded sweep command is a loop that produces the three files it names.
- M071 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/071-status.md`): the injection-marker fact is typed from one producer constant across the HTTP and browser paths, and a producer-side guard keeps every warning typed or explicitly allowlisted.
- M072 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/072-status.md`): the extraction signal's own description is accurate, and the two fixtures it is measured on are pinned by bytes, script count, and digest.
- M073 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/073-status.md`): the last stale dependency line is retired, the workstream's status word follows the written rule, and a guard compares each plan's status header against its own closure record.
- M074 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/074-status.md`): the aggregate-deadline branch is never reported as a provider failure and the failure payload keeps the resolved `model_resolution`; a partial `trust_markers` object falls back to defaults instead of failing one field at a time; and a rejected `fetch` item shape publishes the shapes it accepts. A durable seven-turn trial record covers all nine advertised tools.
- M075 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/075-status.md`): the audit header's revision claim equals the highest `## Revision` section behind a guard that fails naming both numbers, and the `no_cutoff_resolved` warning names `cutoff_override` with `date`, `precision`, `source`, and `reason` instead of only naming the state.
- M076 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/076-status.md`): a page-declared publication date can date a candidate when the provider declares none, and every delta states whether its date came from `provider_index` or `document_metadata`. The measured rate is retained at `~/eggsearch-evidence/2026-12-02/m076/`; it is low — three of eighteen fetched pages declared a usable date — so no claim is made that `no_dated_sources` is resolved.
- M077 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/077-status.md`): challenge labelling is an extraction floor plus a visible-interactive-instruction exception and a proof-of-work-container exception, so the page whose extract matched its render no longer carries `fetch_challenge_page` at an unchanged 1,754 characters; the Amazon consent gate and the Reddit www shell carry the new `fetch_interstitial_page`; and Quora, the rendered Reddit humanity check, the Cloudflare wall, and the Anubis/ALTCHA fixtures keep `fetch_challenge_page`. Before state retained at `~/eggsearch-evidence/2026-12-03/site-survey/` and `~/eggsearch-evidence/2026-12-03/social-fetch/`; after state at `~/eggsearch-evidence/2026-12-03/m077/m077.json` (probe `20261203T171941Z`) and `~/eggsearch-evidence/2026-12-03/m077/npm.json` (probe `20261203T171437Z`).
- M063 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/063-status.md`): the default response detail is now `compact`, a fetch item publishes its body once, a card publishes one identifier, and the warning list publishes one warning per fact. The condition its label named was delivered by M065 and M067, and the label was lifted on 2026-12-01.
- M064 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/064-status.md`): a property test proves no text node is emitted twice over a randomly nested tree, a script-gated page under `auto` reports `render_suspected` naming `render: "browser"`, and the browser and HTTP transports classify the same `404` identically.
- M049 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/049-status.md`): the Mojeek engine reads a non-success body inside its existing bound, so the captured network refusal reports `blocked` naming the marker and `HTTP 403` instead of `http_status`, and the block page never reaches the solver. The refusal is not user-agent-wide and not network-wide, so the shipped identity was not changed and no provider, default, or credential was added.
- M053 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/053-status.md`): the applicability pointer now carries the request's package and ecosystem and omits the query it would have to invent, and it is published only for a complete package locator; the single-source repository pointer binds its own card's structured code path and never borrows one from another card or a multi-source action.
- M054 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/054-status.md`): WP0, WP2, WP3, WP4, WP5, WP6, and WP7 landed, with one authorised advertised-fingerprint re-pin. The condition its label named was delivered by M063, M065, and M067, and the label was lifted on 2026-12-01.
- M055 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/055-status.md`): WP0, WP1, WP3, and WP4 landed, so container and inline body text is emitted, a selector root of any element type produces blocks, the browser transport classifies a non-success status, and `representation` names the content class. M064 delivered the remainder — the `render_suspected` signal, the duplicate-emission property, the browser parity test, and the live record retained at `~/eggsearch-evidence/2026-12-01/m064/` — and the label was lifted on 2026-12-01; the record's ratio column is extracted-to-raw and is recorded as a deviation.
- M058 is `closed` (closure: `plans/closure/agentic-retrieval-integrity/058-status.md`): a container document's snapshot comparison prefers its parts over an empty block list, the observed Startpage block page reports `blocked` rather than a structural parse failure, and a terminal task carries no `statusMessage`.

## 10. Recorded decisions

These shapes are decided for this workstream. Changing one requires a new milestone or an explicit superseding decision, not a silent deviation.

1. **Scrapers are first-class.** ADR-0006 governs. Reliability work targets parser fidelity, fixtures, and classification; it never replaces a keyless engine with an API or labels it legacy.
2. **Measurement before policy.** Candidate snapshots are tiered: a committed structured-synthetic set as the CI gate, a small committed recorded-real set with provenance, and a larger live-recorded set generated into `target/snapshots/` for release qualification. Only the first two are tracked. A harness that cannot detect a seeded regression is rejected.
3. **Defaults follow the happy path.** Markdown negotiation is default-on with a bounded single fallback, not an opt-in flag. Intent derivation runs without a new required argument and becomes behaviour-affecting only after snapshot non-regression.
4. **Advertisement is the canonical tool surface; hidden tools remain callable.** M008's preset rule still applies to the tools it filters. M029 under ADR-0016 is the narrow exception to its historical ten-tool/no-removal assumption: the canonical inventory replaces the two advertised fetch names with `fetch`, while the old names remain callable aliases but never appear in `tools/list`, canonical metadata, or `next_actions`. No further inventory change is authorized by this exception.
5. **No objective argument.** Retrieval goal is derived deterministically from the query with fixed precedence and reported reasons; callers are never required to state it.
6. **Challenges are solved under bounds, not delegated.** ADR-0009 governs, with method coverage and the cost policy extended by ADR-0010 (see decision 7). Only published, evaluated challenge methods are solvable, only when the operator enables it, and only inside the difficulty, attempt, wall-clock, and solve-rate ceilings. The difficulty ceiling is operator configuration, not a hardcoded engine constant, so the cost/availability trade is explicit. Unsolved, unsupported, and budget-exhausted challenges stay `blocked`; interactive CAPTCHA, OCR, solving services, proxy rotation, user-agent spoofing, and retry widening stay prohibited.

7. **Solver coverage follows the published registry; cost is the control.** ADR-0010 governs.
   Every challenge method a supported deployment publishes is in scope once it has been evaluated
   against the prohibition list — `fast`, `slow` as an alias of `fast`, `preact`, and
   `metarefresh` — because refusing a method by name produces a false `unsupported scheme`. The
   nonce search stays single-threaded deliberately: a Rust solver already pays roughly 1/300th of
   the browser cost Anubis budgeted for, so the operator ceiling must remain the binding control on
   solve rate. Changing either half of that requires a superseding ADR, not a milestone.

8. **Documents are addressed by offsets; collections by index.** ADR-0011 governs. Reading a
   fetched document re-specifies the original request with `offset`/`limit`, with the plan key
   derived server-side and never echoed, so random access costs one call and no opaque state is
   carried. The classic objection to offset pagination — skipping and duplicating under concurrent
   mutation — does not apply, because a fetched document is immutable for its cache TTL and
   content-addressed by an FNV-1a hash that is already part of the cache key. `chunk_id` remains the
   citation address; offsets are the reading address. `text_total` must be truthful, so the document
   is extracted at the internal budget rather than the caller's window.

9. **Pass-cookie identity is opaque; extensions and methods are named, not inherited.** A clearance
   cookie is replayed and cached as the pair(s) the pass-challenge response published, never by a
   hardcoded name. A non-empty extension list fails closed unless an accepted ADR names the
   extension; ADR-0012 proposes `css-load` only, and ADR-0013 proposes WASM `sha256` only.
   `headless`/BotStopper, `argon2id`, and `hashx` remain outside the permitted set until their own
   evaluation.

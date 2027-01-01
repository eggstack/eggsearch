# M004 — Cycle 4 cross-subsystem defect correctives

Status: active
Date: 2026-12-31
Owner: repository bug-hunt maintainers
Subsystem: repository bug hunt
Planning baseline: `fc20ec1ac600f037bfb4c5209570dd93e825275a` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why active and not proposed: cycle-4 interrogation confirmed 45 concrete defects
(C4-F1–C4-F45) against the baseline source through five disjoint read-only
audits (fetch content/PDF, fetch transport/browser, MCP tools/CLI/startup, core
data/caches, and meta engines/workflows). All have deterministic expected
behavior, reproducible code paths, and no policy choice or external dependency
blocking the fix. The temporary interrogation file `bugs.md` is deleted once
this plan absorbs the inventory below.

## Source roadmap and milestone

`plans/subsystems/repository-bug-hunt-roadmap.md` (active). This is M004. The
corrective work spans existing closed subsystem areas without reopening their
plans or roadmaps.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 (stable MCP contract), §4 (trust and
  safety bounds), §6 (distribution and operations), and §9 (verification gates).
- `plans/001-terminology-and-domain-model.md` §§1 and 3 (typed evidence
  semantics, availability, and applicability distinctions).
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0002 (eggfetch transport ownership; no transport changes here).
- ADR-0004 (typed dependency evidence semantics).
- ADR-0006 (deterministic retrieval/identity and ordering).
- ADR-0014 (browser artifact/render bounds).
- ADR-0018 (challenge pass-cookie reuse bounds).
- ADR-0022 (nine-tool MCP surface and response contract).
- ADR-0030 (browser backend/resource posture).

## Primary class

Invariant. The fixes correct parser, render, solver-replay, cache, lifecycle,
scheduler, timeout, provenance, ranking-bound, configuration, and provider
wire-shape truth so malformed, duplicate, redirected, cancelled, or boundary
inputs cannot silently drop, duplicate, misclassify, misattribute, stall, or
misplace work.

## Current implementation evidence at `fc20ec1`

Cycle-4 interrogation inspected the owning modules, their tests, and the
architecture contracts. Findings were confirmed by source tracing, focused
existing tests, mock-server conformance checks, read-only probes against the
baseline library, and upstream API documentation for GitHub Releases,
Sourcegraph streaming search, and Gitea search endpoints. Existing tests miss
these cases because they encode the wrong upstream fixtures, assert local shapes
or two-item boundaries, or never exercise the fallback/error paths. The defect
inventory below records each exact source location, observed behavior, and
required outcome.

## Defect inventory and required corrections

| ID | Location | Defect and required correction |
|---|---|---|
| C4-F1 | `src/fetch/render/streaming.rs:154-196,220` | Streaming `$RC` fallback range includes the content node it just placed, so the detach loop removes the streamed content. Skip the placed content node while detaching fallback nodes; regress a fixture where content id `S:0` is nested in the fallback div. |
| C4-F2 | `src/fetch/pdf_stream.rs:543-551,76-80` | PDF predictor row size uses floor arithmetic instead of `ceil(columns * colors * max(1, bits) / 8)`, falsely refusing or under-checking rows. Match lopdf allocation; unit-test 4-bit and 12-bit rows at the budget boundary. |
| C4-F3 | `src/fetch/pdf.rs:743,758-779` | Total-character cutoff emits an unsanitized raw block, skips the `Page N` outline entry and `PdfPageMetadata`, and fails to update `total_chars`. Sanitize bounded text, update totals, and emit outline/metadata for the partial page; regress a two-page PDF with a control char. |
| C4-F4 | `src/fetch/render/markdown_source.rs:97-120,321-340` | Markdown headings drop inline code because `Event::Code` has no heading branch, and code-only headings vanish when heading text is empty. Preserve inline code in heading text/outline for both cases. |
| C4-F5 | `src/fetch/render/blocks.rs:565-566,907-932` | HTML table cells ignore Markdown mode and base URL because `render_table_text` passes `markdown=false` and empty base. Thread markdown/base URL into table rendering so links and inline code render correctly. |
| C4-F6 | `src/fetch/pdf.rs:292-369` | PDF page labels carry prior prefix/style/start across independent label dictionaries instead of fresh per-dictionary defaults; absent `/S` must omit the numeric suffix. Follow ISO 32000-1 Table 159 and regress a mixed `/Nums` dictionary. |
| C4-F7 | `src/fetch/extract.rs:51-66` | Link collection sets `truncated` for a rejected 101st href before validation, reporting cap truncation when no admissible link was dropped. Only set truncation after an otherwise-admissible link exceeds the cap; regress invalid and oversized 101st links. |
| C4-F8 | `src/fetch/span.rs:917-964` | YAML span expansion treats a prior sibling at equal indent as the enclosing key, including the sibling's child lines. Find the nearest preceding ancestor with lower indent; regress a top-level key following a nested sibling. |
| C4-F9 | `src/fetch/span.rs:855-883,125` | Markdown section expansion treats non-heading targets as a level-6 heading and matches `#` lines inside fenced code. Expand body lines to the enclosing ATX heading and ignore headings inside fences; keep existing heading tests. |
| C4-F10 | `src/fetch/pdf.rs:473,634,888-895` | PDF outline truncation is inferred from `len >= MAX_OUTLINE_ENTRIES`, so exactly 200 entries warn. Track actual omission (201st entry or depth omission); regress 200 vs 201 entries. |
| C4-F11 | `src/fetch/render/blocks.rs:907-926` | Nested HTML tables duplicate inner `tr` rows into the outer table because `table.select("tr")` selects descendants. Select only rows owned by the current table; regress outer/inner table rendering. |
| C4-F12 | `src/fetch/browser/lifecycle.rs:100,259-276,512-545` | Planned `Idle`/`SessionCap` teardown increments `restarts`, permanently disabling rendering after a second planned relaunch. Reset planned-teardown restart state while preserving failed-launch retry limits and existing restart-budget tests. |
| C4-F13 | `src/challenge_replay/mod.rs:97-104,144-170,181-226`; `altcha.rs:109-170`; `src/fetch/client.rs:239-270` | Challenge/cached replay ignores the remaining call deadline; `fetch_with_cookie` and post-solve replay use full timeout. Bound every replay by remaining deadline, preserve the original response on expiry, and issue no request after expiry. |
| C4-F14 | `src/challenge_replay/mod.rs:49-70,166,218`; `altcha.rs:168` | `response_challenge` calls `detect_html` with `text=""`, bypassing the 200-char readable-text floor. Derive readable text from extracted/raw content before detection; regress a substantial document with markup markers. |
| C4-F15 | `src/fetch/browser/navigate.rs:331-362` | Browser interceptor caches hostname allow decisions, skipping per-request DNS revalidation. Validate every intercepted request as documented; regress a host whose second resolution is loopback. |
| C4-F16 | `src/fetch/origin.rs:435-447`; `src/mcp/tools/web_fetch.rs:1155-1174,1188-1204` | Fetch timeouts render `timeout after ...ms` and classify as non-retryable because `classify_network_error` lacks timeout matching, disabling retries and circuit accounting. Classify timeouts as retryable; regress retry attempt count and circuit opening. |
| C4-F17 | `src/fetch/client.rs:2102-2127` | Conditional revalidation caps PDFs/documents at generic `max_bytes` instead of representation-aware `body_cap(is_pdf, is_document)`. Use the response/cached representation cap; regress a stale PDF larger than `max_bytes` but within `pdf_max_bytes`. |
| C4-F18 | `src/fetch/browser/navigate.rs:410-434` | Iframe Document responses overwrite the main document status/content-type. Compare `event.frame_id` to the main frame and ignore non-main-frame Document events; regress main 200 plus iframe 404. |
| C4-F19 | `src/fetch/client.rs:465-485,2073-2093`; `src/fetch/cache.rs:160-214` | Duplicate `Cache-Control`/`Vary` header lines collapse in a HashMap, losing `no-store` or `*`. Collect repeated list-valued headers by comma-joining before policy parsing; regress duplicate headers. |
| C4-F20 | `src/fetch/cache.rs:464-474,713-720`; `src/mcp/tools/web_fetch.rs:1336-1416` | Raw cache entries for redirected responses are unreachable because `get_raw` rejects a final URL that differs from the requested URL key. Return entries by requested key and preserve final URL/redirect count for base reconstruction; regress a 302-to-200 cache hit. |
| C4-F21 | `src/fetch/client.rs:1947-2131`; `src/mcp/tools/web_fetch.rs:668-688,892-901` | Conditional revalidation bypasses origin permits and circuit accounting. Pass the origin controller into `fetch_conditional`, hold at most one permit for the current hop origin, and record success/failure; regress serialization and circuit opening. |
| C4-F22 | `src/fetch/browser/navigate.rs:158-160,627-635` | Screenshot capture uses the already-consumed navigation budget, leaving zero timeout after successful post-load waits. Give screenshot capture its own positive timeout; regress `post_load_wait_ms >= navigation_timeout_ms`. |
| C4-F23 | `src/mcp/tools/web_fetch.rs:277-299`; `batch_fetch.rs:56-65,605-608`; `batch_fetch_item.rs:104-106` | Longer `timeout_ms` overrides are discarded by `*ms < config` filters. Honor longer overrides for non-addressed fetches via the widened client, while addressed offset/limit reads stay capped at `min(caller, config)`; regress web and batch paths. |
| C4-F24 | `src/mcp/tools/batch_fetch_item.rs:202-215`; `src/mcp/tools/repo_fetch.rs:370-394` | Batch repo items bypass the prepared batch fetch client and adjust/timeout per item. Pass the prepared client and effective timeout into the repo-fetch path while keeping standalone behavior; regress batch client reuse and addressed cap. |
| C4-F25 | `src/commands/browser_profiles.rs:10-24,68,100-113` | `browser-profiles inspect` calls `discover_headed_browser(None, None)` and ignores configured executable/headed_executable. Use configured browser slots like login/MCP paths; regress a fake configured executable. |
| C4-F26 | `src/startup.rs:648-650` | `croncheck` post-lock recheck treats every non-`Refused` health state as success, accepting `Timeout`, `Malformed`, `WrongService`, `NonReady`, and `Error`. Treat only `Healthy` as ready, `Refused` as spawnable, and ambiguous states as errors; table-test the helper. |
| C4-F27 | `src/core/identity/canonicalize.rs:16-38,47,59,65-69` | `canonicalize_url` splits authority at the first slash even when it appears inside a query or fragment, lowercasing query text and misplacing the fragment/root slash. Split authority at the earliest of `/`, `?`, `#`, preserve query case, drop fragments, and emit the canonical root slash. |
| C4-F28 | `src/core/evidence_postprocess.rs:334-372`; `src/core/conflict.rs:511-558` | Repository mutable-vs-pinned conflicts are appended twice with identical IDs, consuming two `MAX_CONFLICTS` slots. Deduplicate by conflict ID before truncation; regress single unique conflict for the repository fixture. |
| C4-F29 | `src/core/knowledge_delta.rs:1079-1142` | Operator cutoff entries are shadowed by raw-alias catalog/table matches because resolution returns per candidate instead of applying caller > operator > provider_official > models_dev > openrouter across all candidates. Restructure resolution passes and regress the two alias/operator cases. |
| C4-F30 | `src/core/repo_map.rs:587-589,653-676,690,707-714,810-813` | Nested important files compare full paths instead of basenames and fall through to `Unknown`. Classify the listed path-independent files by lower basename while keeping path-specific `.github`/`.circleci`/etc. checks; regress nested paths. |
| C4-F31 | `src/core/repo_fetch.rs:336-407` | Forge URL builders interpolate owner/repo/ref/path without percent-encoding, so `#`, `?`, `%` change URL meaning. Encode per segment preserving separators; extend property/fixture tests with reserved characters. |
| C4-F32 | `src/core/config.rs:1282-1295,1315-1339,1153-1224,1897-2014` | Provider resolution ignores the SearXNG availability gate (`provider_is_available`), routing an enabled-but-unavailable searxng. Add availability checks to default/explicit/profile resolution per the documented provider gates; regress explicit error and profile degradation. |
| C4-F33 | `src/meta/engines/github_releases.rs:16-20,78-89`; `tests/engine_api_conformance.rs:81-83` | GitHub Releases decoder expects `{"items":[...]}` but the API returns a top-level array. Deserialize an array and update conformance/unit fixtures. |
| C4-F34 | `src/meta/engines/sourcegraph.rs:10,13-38,52-119` | Sourcegraph calls nonexistent `/.api/search/json?query=...` with `Accept: application/json` and the wrong schema. Use the documented SSE `/.api/search/stream?q=...&v=V3&display=...` with `Accept: text/event-stream` and map `event: matches` fields (`repository` string, `lineMatches`, `language`); regress with an SSE fixture. |
| C4-F35 | `src/meta/engines/gitea_code.rs:16-25,61-64`; `gitea_issues.rs:19-29,69-73`; `tests/engine_api_conformance.rs:140,156` | Gitea engines call nonexistent `/api/v1/search` and expect a `data/scope/result` wrapper. Code search is `/api/v1/search/code` returning `{items:[{path,html_url,repository,language}]}`; issue search is `/api/v1/repos/issues/search` returning an array of Issue with `html_url`, object labels, `number`, and optional `pull_request`. Update endpoints, decoders, metadata derivation, and fixtures. |
| C4-F36 | `src/meta/adapter/mod.rs:58-68`; `dispatch/types.rs:10-33`; `dispatch/execution.rs:213-220`; `adapter/research.rs:58-65`; `repo.rs:130-145`; `security.rs:35-48`; `research_planner.rs:75-90`; `core/repo_search.rs:280`; `core/security.rs:1407` | Workflow dispatch rebuilds `EngineSearchRequest::simple` and drops `intent`/`freshness` for research, repo, and security. Thread both fields through `PlannedSubquery`/`DispatchJob`, populate research per-subquery values, repo freshness, and Security intent/freshness; regress with a capturing engine. |
| C4-F37 | `src/meta/engines/nvd.rs:103-112,437-447` | NVD CPE version ranges omit `versionStartExcluding` and `versionEndIncluding`. Model and format all four bounds correctly; unit-test single and combined combinations. |
| C4-F38 | `src/meta/security_search.rs:890-893`; `src/meta/engines/kev.rs:15-16,95-126` | KEV enrichment calls a fixed 120-second catalog lookup independent of the request deadline. Bound KEV lookup/catalog fetch by the remaining request deadline and record an interrupted/timeout attempt; regress with a delayed mock catalog. |
| C4-F39 | `src/meta/adapter/repo.rs:540-557`; `src/meta/adapter/advisory.rs:140-155,243-253` | Repo security-context advisory lookup uses `self.global_timeout` instead of `req.timeout_ms`. Pass the effective request timeout into the scoped lookup; regress with a slow advisory provider. |
| C4-F40 | `src/meta/adapter/repo.rs:540-557`; `src/meta/adapter/advisory.rs:63-67,243-253` | Repo security-context lookup passes an empty allowed-provider list, querying all advisory engines despite explicit `req.providers`. Scope the lookup to `req.providers` (empty means all enabled); regress with two advisory engines and an explicit selection. |
| C4-F41 | `src/meta/security_search.rs:565-573,610,674-680,812-821` | `security_search` starts a fresh full timeout for the native advisory phase after web dispatch. Compute one request deadline at entry and share its remaining budget across web dispatch, native lookups, and KEV; regress a slow web phase leaving native work interrupted. |
| C4-F42 | `src/core/repo_search.rs:269-271,560-563`; `src/meta/repo_planner.rs:119-128`; `src/meta/adapter/repo.rs:130-145` | `include_pull_requests` has no production caller; the issues lane is gated only by `include_issues_enabled()` and returns both kinds. Build the lane when either flag is enabled and filter issue/pull-request results independently; regress all four flag combinations. |
| C4-F43 | `src/meta/adapter/normalization.rs:498-499,547-552,571-579`; `src/meta/repo_grouping.rs:190-311`; `architecture/meta.md:204` | Documented 30% rerank boost caps are exceeded: Security intent plus freshness reaches 40%, and repo-hint/kind/quality boosts sum to 78%. Clamp each card's total boost to at most 30% of max base; regress both score ceilings. |
| C4-F44 | `src/meta/package_resolver.rs:199-207` | PyPI ReadTheDocs fallback emits `https://{name}-readthedocs-io.readthedocs.io/en/stable/` with a spurious label. Emit `https://{slug}.readthedocs.io/en/stable/` with underscores normalized; regress a package lacking a Documentation URL. |
| C4-F45 | `src/meta/engines/github_issues.rs:96-104` | PR detection uses `html_url.contains("/pull/")`, misclassifying issues in a repository named `pull`. Require the API `pull_request` object or a real `/{owner}/{repo}/pull/{number}` path segment; regress both URLs. |

## Non-goals

- No change to MCP tool names, advertised descriptions/schema byte counts,
  provider inventory, routing policy, fetch safety policy, or deterministic
  content-derived ID semantics beyond the corrections above. The only
  behavioral ranking change is enforcing the already-documented 30% cap.
- No new dependencies, no production `reqwest`, and no live-network requirement
  in tests.
- No reopening or amendment of closed subsystem plans/roadmaps; closure is a
  new record under `plans/closure/bug-hunt/`.

## Invariants that cannot regress

- Renderers, PDF extractors, span selection, link collection, and Markdown/YAML
  expansion never silently lose, duplicate, mis-sanitize, or misreport source
  content; PDF page labels/outlines obey ISO 32000-1 bounds.
- Fetch transport, cache, challenge replay, and browser lifecycle respect call
  deadlines, per-hop origin permits/circuits, redirected raw-cache entries,
  representation caps, duplicate headers, per-request DNS validation, and
  main-frame document identity.
- MCP/batch/client timeout overrides honor the documented longer-override rule
  for non-addressed reads and the min cap for addressed reads; batch repo items
  reuse the prepared client; startup health decisions distinguish ready,
  refused, and ambiguous states.
- Core identity, conflict dedup, cutoff precedence, repo-map classification,
  forge URL encoding, and provider availability match their documented
  contracts.
- Meta engines decode the actual upstream wire formats (GitHub releases,
  Sourcegraph SSE, Gitea code/issues), propagate workflow intent/freshness,
  retain all NVD range bounds, honor security/repo deadlines and provider
  selection, respect repo issue/PR flags, enforce the 30% boost cap, and
  classify GitHub PR URLs correctly.
- Existing tool surface pins, warning/provider inventories, docs guards, style
  ratchets, and keyless tests stay green; canonical `make check` and
  `packaging/check-planning-consistency.py` pass on the closing tree.

## Work packages

1. **WP1 — Fetch content, rendering, PDF, and spans (C4-F1–C4-F11).**
   Fix streaming `$RC` fallback detachment, PDF predictor/total-cutoff/page-label/
   outline-boundary behavior, Markdown heading inline code, HTML table markdown/
   base URL and nested-table ownership, link truncation truth, and YAML/Markdown
   span expansion. Add focused unit tests in the owning modules.
2. **WP2 — Fetch transport, cache, challenge replay, and browser (C4-F12–C4-F22).**
   Reset planned browser teardown restart state; bound challenge/cached replay by
   the remaining deadline; apply the readable-text floor; validate DNS per
   intercepted request; classify timeout failures as retryable; use
   representation-aware conditional caps, main-frame status capture, duplicate
   header joining, reachable redirected raw-cache entries, per-hop origin
   permit/circuit accounting for revalidation, and a dedicated screenshot
   timeout. Update architecture docs where behavior is currently misdescribed.
3. **WP3 — MCP, CLI, and startup (C4-F23–C4-F26).**
   Honor longer non-addressed timeout overrides on web/batch/canonical fetch;
   share the prepared batch client/effective timeout with repo items; use
   configured browser slots in `browser-profiles inspect`; make croncheck's
   post-lock decision accept only Healthy/Refused and reject ambiguous states.
   Add mock/unit regressions.
4. **WP4 — Core, config, identity, repository metadata (C4-F27–C4-F32).**
   Fix URL authority splitting; deduplicate repository conflicts by ID; enforce
   cutoff source precedence across all candidates; classify nested important
   files by basename; percent-encode forge URL components; apply the SearXNG
   availability gate in provider resolution. Add unit/property/config tests.
5. **WP5 — Meta engines and workflows (C4-F33–C4-F45).**
   Correct GitHub Releases, Sourcegraph SSE, and Gitea code/issues wire formats;
   thread workflow intent/freshness through dispatch; model all four NVD CPE
   bounds; enforce KEV and native-advisory deadlines; scope repo advisory
   lookups by request timeout and providers; honor `include_pull_requests`;
   clamp rerank boosts to 30%; fix the PyPI ReadTheDocs fallback hostname; fix
   GitHub PR URL detection. Update conformance fixtures/tests and affected docs.
6. **WP6 — Integration, docs, inventory, gate, and closure.**
   Run focused unit and integration suites, `cargo fmt`, clippy, style-ratchet
   checks, and test-list measurements; update affected architecture/docs and
   `architecture/test-inventory.md` (and `CHANGELOG.md` under Unreleased
   `### Fixed`); run canonical `make check` with retained evidence; write
   `plans/closure/bug-hunt/004-status.md` mapping every C4-F1–C4-F45 to its
   change and test; update plan/roadmap/registry to closed together; run
   `python3 packaging/check-planning-consistency.py` and the final gate on the
   closing tree; then commit and push to `origin/release/v0.4.5`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test engine_api_conformance
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test research_workflow
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test style_conformance
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo clippy --locked --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

## Acceptance criteria

1. All 45 findings C4-F1–C4-F45 are fixed with regression tests that fail on the
   baseline behavior and pass after the change; no finding is silently dropped.
2. No advertised tool/schema/provider change beyond the corrections above, no
   new dependency, and no test requires network or credentials.
3. Updated architecture/docs and test inventory agree with the code; closure
   record maps each finding to its change and test.
4. Canonical `make check` passes on the exact closing tree (`GATE_EXIT: 0`) and
   `python3 packaging/check-planning-consistency.py` reports ok.
5. Plan, roadmap, registry, and closure records are updated consistently and the
   closing commit is pushed to `release/v0.4.5`.

## Required closure evidence

- Implementation commit SHA and closing tree SHA.
- Retained focused-suite and canonical-gate logs under
  `~/eggsearch-evidence/2026-12-24/m001-bughunt/` with `GATE_EXIT: 0`.
- Test-list totals measured after the added tests and reflected in
  `architecture/test-inventory.md`.
- Per-finding change/test mapping and any deviations from the planned fix
  directions recorded in `plans/closure/bug-hunt/004-status.md`.

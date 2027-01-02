# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `eggsearch integrate` is now a table-driven 27-harness adapter registry with explicit `--scope user|project`, per-adapter strategy selection, honest harness readback (`confirmed`, `unavailable`, `not_run`, `mismatch`) kept separate from server verification, and additive report/summary fields. The seven existing ids, invocations, and JSON fields remain; strict JSON is the only directly written format with atomic backup, Cursor entries carry `type: "stdio"` over the shared `.cursor/mcp.json`, and OpenCode detects v1/v2 and refuses JSONC direct edits. Installers add `--integrate <harness>` and `-Integrate <harness>`, invoking the installed binary by absolute path and preserving it on integration failure.

- Anonymous browser rendering can be served by a headless-only `chrome-headless-shell`. Rendering now resolves two executables: a render slot, which prefers a headless-only build when the host provides one and accepts `[fetch.browser].executable`, and a headed slot, which serves `browser-login` and persistent profiles through the new optional `[fetch.browser].headed_executable`. A Chrome-only host is unchanged; a host with only the shell renders anonymously and refuses profile work with a named `browser_unavailable` reason and no profile. `provider_status.browser_capabilities` names both slots and whether each is headless-only. Measured anonymous peak process-tree RSS on the fixed fixture set is recorded in the milestone closure.

- `[fetch.browser].resource_policy` and `[fetch.browser].js_heap_mb` bound what an anonymous render fetches and how large its JavaScript heap may grow. `text_only` fails image, media, and font subrequests before the SSRF check and counts them per type; the document, stylesheets, scripts, `XHR`, `Fetch`, and `WebSocket` are never blocked, and profile-scoped renders always use `full`. The default stays `full` until a corpus text comparison supports a flip.

- `knowledge_brief` can date evidence from the page itself. The provider's index timestamp remains the first source, but a candidate card with no provider timestamp is now dated from an article-scoped declaration in the document the brief already fetched: JSON-LD `datePublished` or an `article:published_time` / `og:article:published_time` meta value. Every delta states `date_source`, `provider_index` or `document_metadata`, so an agent can tell a provider timestamp from a claim the page makes about itself. Prose, URL slugs, relative strings, and `<time datetime>` are still refused, two disagreeing declarations keep the delta `conflicted`, and document-dated evidence is never written to the index. The `fetch` payload carries the bounded `document.declared_dates` list it was read from. Coverage adds a `document_dates` block. This does not resolve `no_dated_sources` under the shipped keyless defaults: a retained sample of twenty pages found three declaring a usable date.

- Two opt-in diagnostic lanes, neither of which is part of `make check` or CI. `bot_challenge_sweep` measures per-system bot-wall coverage through the shipped fetch path from your own egress and reports it outside the repository; `tls_client_hello_capture` records what this client's TLS handshake actually offers, so a transport claim has a reproducible capture behind it. Run them with `make bot-challenge-sweep` and the `live-smoke` test targets.

- `docs/transport-posture.md` records what eggsearch presents on the wire and why an origin may refuse it for reasons unrelated to the transport. No TLS profile ships by default, and none can be configured today.

### Fixed

- Cross-subsystem URL, config, startup, and tool-contract correctives. Codeberg, Gitea, and Forgejo `repo_fetch` permalinks and the shared forge raw/blob builders percent-encode reserved path segments so `#`, `?`, `%`, and spaces do not truncate or misroute fetches. A disabled browser now resolves to HTTP-only CLI fetch even when `policy = "browser"` is configured, while an enabled explicit request still reports `browser_not_compiled_in`. `knowledge_brief` resolves its default evidence-index directory from the active `--config` file (`config_path` is runtime-only and never serialized). Cron state files prefer the platform state directory (`XDG_STATE_HOME`/`~/.local/state` on Linux) before the data directory. The advertised `goal` enums for `repo_search`, `research_search`, and `security_search` now list the complete runtime-accepted vocabularies, with the advertised-surface pins and docs re-measured to match.

- Cross-subsystem search and forge correctness now holds at the edges. Version suffix ranks and advisory/range fallback evaluation are order-independent, dependency requirement continuations and clamped source lines preserve entries, generic result ordering is deterministic, forge truncation warnings and summaries reflect pagination, Go module paths escape uppercase and reserved segments, GitLab blob URLs derive from the project path, Brave prefers `page_age`, DuckDuckGo treats blocked bodies as blocked, academic limits clamp, manifest inference maps extensions, and repository scope is enforced per engine (native GitHub/GitLab/Firecrawl handling, Gitea local filtering and qualified queries, dispatcher qualification otherwise) without changing the advertised capability matrix. Anubis accepts verification cookies only from a successful or redirecting response.

- Dynamic fetch now derives code-host proxy routes from the rewritten URL, revalidates browser final URLs and fails closed when browser response capture is unavailable, keeps browser cache identity and captured cache headers, excludes challenge and consent-gate pages from caching, and bounds snapshot storage for every representation class with schema overhead and near-cap projected pruning. Cache freshness is scope- and age-aware (`s-maxage` for shared entries, `Age`/`Date` apparent age, refreshed 304 headers), crash cleanup removes only the crashed launch directory, and profile metadata validates directory ids.

- PDF, Markdown, renderers, classification, and charset parsing are bounded and sanitized. PDF outline traversal has an independent visited-node budget and walks siblings iteratively, outline titles and page-label prefixes strip control/bidi characters and are bounded, generated labels cap pages and total characters, and per-page/total budgets and `extracted_chars` count post-sanitization bounded text. Markdown block line ranges come from parser source offsets across blank lines, fenced code, tables, and HTML blocks; HTML/XHTML content types classify case-insensitively through a shared predicate; CSV and notebook row/cell caps and budget cuts set both truncation flags; and `charset` parameters parse case-insensitively with unquoting and validation.

- Security applicability and version comparison now preserve explicit uncertainty and boundary semantics. OSV conversion maps `last_affected` as an inclusive `<=` upper bound and `limit` as exclusive `<` with a matching patched range; an advisory `last_affected` list miss falls through to the affected range instead of short-circuiting to not affected (an unparseable range stays `Unknown`, and a list-only miss stays `NotAffected`); semver-like parsing requires all-numeric core segments, ranks inline and hyphenated pre-release/development suffixes below release and post-release suffixes above it, returns `Unknown` for unsupported `^`/`~` range syntax, and ranks known Maven qualifiers with numeric suffixes below release while unknown qualifiers keep lexical tie-breaking; security applicability diagnostics reserve the budget-note slot and a zero diagnostic budget clears diagnostics; and document-declared publication dates are bounded at their declared precision so a day-precision future date later in the month cannot date evidence.

- Package metadata engines and dependency-file parsers no longer misclassify edge-case inputs. npm repository URLs normalize a leading `git+` and trailing `.git` independently; npm queries parse scoped and unscoped `name@version`, `version:`, and `v:` forms; three-part Maven coordinates treat the final segment as the version regardless of leading digits; npm v1 reports top-level dependencies as `Direct` and nested entries as `Transitive`, emits `dependency_parse_partial` when the nesting cap truncates nested dependencies, marks nested duplicate copies transitive, and uses declared workspace names; dotnet version text does not leak between `PackageReference` entries; Dockerfile aliases chain through known stages; Yarn Berry splits resolutions at the package separator and classifies `git+*` protocols; pnpm extracts only the integrity field and requires an exact importer/package version match after stripping peer suffixes in v6 and v9; Python `==` pins allow whitespace after the operator.

- Local symbol extraction, platform detection, config validation, and startup diagnostics handle real-world inputs. Rust impl targets strip generics and `where` clauses, functions parse `const`/`async`/`unsafe`/`extern` qualifiers, `cfg(test)` attribute state resets after the module, and multi-dot files keep the full stem for related hints; the `arm` architecture alias resolves as `armv7` for host target detection; live-mode validation counts a configured SearXNG instance; systemd reports running and degraded states as active and a Vixie `no crontab` diagnostic is treated as empty; browser-login's disabled hint names `[fetch.browser.persistent_profiles]`; and `AppConfig::validate()` enforces the documented browser startup, navigation, post-load, verification, request, DOM, and concurrency maxima, mirrored by `docs/config.md`.

- A degraded `batch_fetch` item no longer carries a contradictory `batch_total_budget_exhausted` notice. `batch_payload_budget_degraded` now names the item's `item allowance` instead of a pre-degradation remaining-budget figure, `batch_total_budget_exhausted` is emitted for an omitted, failed, or budget-skipped item or a batch that reaches the aggregate limit without a degraded item, and skipped-item notices report the actual remaining allowance.

- The default `forge_tree_truncated` recommended action no longer blames the provider for a limit eggsearch applied. It now states that the tree listing was truncated and results may be incomplete, which covers both the local entry limit and provider truncation.

- Brief projection now keeps a sole focused item when its `document.outline` can be trimmed to fit. The budget measurement includes the final count fields and recomputed fetch character counts; retained items' `document.outline` arrays are trimmed from the tail before any primary record is omitted, and the 512-character notice reserve is applied only when the caller budget can hold both the reserve and the text floor. Omission-warning helpers create missing `warnings`/`structured_warnings` arrays (raw `fetch` payloads omit empty arrays) and roll both views back together when over budget, and warning clipping collapses only a leading lowercase `code: ` token: free-form notices keep their text up to the 96-character clamp, with the matching structured warning message aligned across reprojection.

- Strict semantic validation now carries field-scoped repair metadata instead of an empty repair. Documented enum, freshness, workflow, include, severity, ecosystem, and symbol-kind rejections from the strict parsers and legacy producers return `invalid_semantic_value` with the rejected field and canonical accepted vocabulary in `field`/`accepted` and `repair`; canonical goal/workflow and include/source conflicts return `conflicting_arguments` naming the field to align; batch-wrapped item failures preserve the inner field; unknown code hosts keep `provider_unavailable` while naming `host`; and legacy validation messages gained matching repair rules for freshness, source-type bounds, focus/extract-mode, render policy, repo-map providers, repo-slash, owner/repo, and range messages with `item N:` or `invalid request:` prefixes. Advertised schemas and accepted parsing behavior are unchanged.

- `security_search` package lookups now reach OSV under the spelling OSV accepts. `normalize_ecosystem` kept a lower/display spelling and passed it unchanged into the OSV adapter, so every accepted ecosystem except `npm` failed with HTTP 400 while reporting zero advisories and a `version_mismatch` warning; the ten advertised values and their documented aliases are now normalized case-insensitively, unknown values are rejected before dispatch with `invalid_semantic_value`, `field: ecosystem`, and the accepted vocabulary, and mapped ecosystems are dispatched under `PackageEcosystem::osv_ecosystem()`. `oci` and `github_actions` skip the package advisory lookup with `package_security_skipped` and make no mismatch claim. `version_mismatch` is now emitted only after at least one package provider completed successfully; when every lookup failed, was interrupted, or was skipped, `package_security_lookup_failed` states that version-specific advisory status is unknown.

- A browser that is installed but whose version probe fails is no longer reported as an absent browser. The probe collapsed a spawn failure, a timeout, and a truncated version string into one "not a browser" verdict and skipped the candidate silently, so the render slot reported `NotFound` and an operator with a working Chrome was told to install a browser they already had. The version probe now runs without a new process session, so it no longer needs the `fork()` that the session setup forces and that fails under memory pressure; a spawn that still fails is retried a bounded number of times, and the captured operating-system error is reported with it. A probe failure is its own named outcome, distinct from an absent browser, and `provider_status.browser_capabilities` names it. The browser launch itself keeps its process-group kill.

- Browser discovery resolves the Chrome for Testing layouts and the Playwright and Puppeteer caches, and classifies a candidate by the executable it actually points at. The fixed-path tables missed the Chrome for Testing directories, so an archive unpacked outside `PATH` resolved no browser at all, and the family was read from the file name, so a headless-only shell reached through a `chromium`-shaped symlink was offered as the headed browser and the headed slot's guarantee did not hold. Only the candidate locations widen and every new candidate is appended after the existing ones, so the documented resolution order is unchanged and the render slot still prefers a full Chrome over a headless shell. The two absence reasons now say what is missing — the render slot names the shell remedy and the headed slot says that a headless shell cannot run headed — and a hermetic CI lane proves the neither-present host.

- Two writers no longer collide on the knowledge-delta evidence index. `EvidenceIndex::open` set a 500 ms busy timeout under a rollback journal, so a legitimate second writer failed after half a second and the failure surfaced as a generic error rather than as a busy condition. The index now opens with a five-second busy timeout, retries a busy open once, and reports a busy index as its own error kind. Under eleven gigabytes of allocation pressure the index suite fails zero of ten runs, against nine of ten before.

- A page that uses React's streaming server rendering now extracts its body text. The content is in the HTML but arrives behind a placeholder that an inline script relocates, so the extractor returned only the loading skeleton. A bounded pass now reads the inline script, finds the `$RC`/`$RS` relocation calls, and places the streamed nodes before the content-root walk. No JavaScript is executed and no browser is required.

- A refusal served with a non-success status is classified instead of being reported as a bare status code. The fetch path read the status and discarded the body, so a bot wall that arrived as `403` — the usual refusal shape for Cloudflare, DataDome, PerimeterX, and Akamai — was neither classified nor escalatable, even with a browser installed. A bounded 8 KiB prefix of an HTML `202`, `403`, `405`, or `429` body is now classified before the error is built: a challenge-bearing `403` escalates once under `render: "auto"` and serves the document, a network refusal reports `blocked` and never launches a browser, and an unclassified `403` is byte-identical to before (`http_status: HTTP error: 403`). `402` and `404` are unchanged and the wire code stays `http_status`.
- `challenge-platform` and `cf-chl` name a script-completed wall, not an interactive one. Cloudflare emits `challenge-platform` on its non-interactive JavaScript challenge as well as on the Turnstile widget, so a Cloudflare page classified as interactive and was never waited on. The marker now names a shell the browser clears by running JavaScript, while a widget marker (`cf-turnstile`, `g-recaptcha`, `h-captcha`, `hcaptcha.com`, `recaptcha/api`) still names a wall that needs a human. The two fetch-side classifiers share one marker table, so they can no longer disagree.

- Numeric request-range rejections now name the request field and accepted interval in the repair metadata.
- `knowledge_brief` reports conflicted catalog rows as `unresolved_conflict` and provides bounded candidates for unmatched model IDs; listed IDs normalize case, separators, provider prefixes, leading `~`, and trailing `:free`.
- `knowledge_brief` now names the providers its own retrieval deadline cut. The brief rebuilt its attempt ledger from the provider lists instead of reading the fan-out's, so every attempt the aggregate deadline interrupted was recorded as a provider timeout and `deadline_interrupted_count` stayed at zero while the brief's deadline warning said the budget was spent. It now reads the fan-out's attempt rows: an attempt the deadline cut is recorded as `interrupted_by_deadline` and keeps `error_class: timeout`, while a provider that raises its own timeout stays `timed_out` and a rate limit, a blocked page, or a parse failure keeps its own outcome. A brief whose every selected provider was cut and none answered reports `retrieval_deadline_exhausted` instead of `retrieval_failed`, because the retrieval budget ended the retrieval rather than the providers failing; a retrieval in which one provider completed keeps the reason it had.

- `knowledge_brief` resolves a model id whose case differs from the catalog's spelling. The advertised case normalization was false for the 19 mixed-case ids in the bundled catalog: a normalized candidate could only ever match a row already stored in lowercase, so `MiniMax-M2` resolved but `minimax-m2` and `MINIMAX-M2` did not. Both lookup surfaces — the catalog entry surface and the bundled cutoff table — now take an exact id or alias first and a case-folded key only when that key names exactly one row, so a published cutoff is no longer lost to a spelling difference. A folded key that names two or more rows is ambiguous: it resolves to neither, and the response reports `unknown` with the colliding spellings as candidates instead of picking one, so an ambiguous id can neither rescue a conflicted row nor shadow a published one. The bundled catalog is unchanged.

- `web_fetch` describes its `limit` as a character window again. The rejection said an addressed window is a half-open item range, which is the collection tool's vocabulary, while `web_fetch` addresses characters; the clause now reads `limit must be > 0; an addressed window is a half-open character range`. The three window vocabularies — a collection item window, `web_fetch`'s character window, and a web item's inner document window — are now asserted together, and `docs/tool-matrix.md` lists exactly the eight request properties the schema guard exempts.

- `knowledge_brief` reports a caller-supplied cutoff with its own provenance. A caller override was recorded as `published`, so a response could not tell a cutoff the caller asserted from one the catalog published. The basis now serializes as `caller_override`, keeps `confidence: unknown`, and keeps `provider_official: false`, so an asserted cutoff is never read as an official one.

- `knowledge_brief`'s advertised `model_id` description no longer promises more normalization than the resolver performs. It now names the accepted spellings — trimming, case folding, `.` and `-` separator folding, a leading `~`, a trailing `:free`, and a provider prefix before `/` — states that a space- or underscore-separated spelling does not resolve, and points at the near-miss candidates and at `cutoff_override`.

- The `knowledge_brief` coverage fields `no_temporal_claim` and `not_evidence_of_absence` are now defined in the evidence-workflow architecture notes, so a brief that reports a claim or the absence of one states what each field means.

- The advertised output envelopes now name the fields the handlers actually emit. Seven envelopes advertised properties that never arrived — group-shaped tools declared `results` but return `groups`, `build_evidence_bundle` declared `fetches` and `warnings` but returns `fetched_items`, and `repo_map` declared `structure_truncated` but returns `projection_entries_truncated` — while about thirty returned properties were never advertised. Every envelope now names its emitted fields, and a contract test fails when an advertised property is neither emitted nor explicitly conditional.

- Five request knobs are now described with their accepted values. `repo_search.goal`, `research_search.goal`, `security_search.goal`, `research_search.research_domain`, and `provider_status.response_detail` advertised an enum and nothing else; each description now names the values it accepts. The three goal vocabularies stay tool-specific.

- `research_search` always reports its paging metadata. `aggregate_scope`, `total_groups`, and `returned_groups` were emitted only for an addressed page, so a default response carried no aggregate counts. All three are present on every response now, and `group_from` and `next_offset` stay conditional on an addressed page that has another group.

- `knowledge_brief`'s `related_topics` description said the flag only reads indexed topics, but it also refreshes live retrieval under the selected mode; the description says so.

- Five rejected requests now name the field to change and the values that are accepted. An overlapping `include_domains`/`exclude_domains` request names both fields, a `security_search` request with a package but no ecosystem names `ecosystem` and lists the ten accepted ecosystems, an empty `build_evidence_bundle` names `sources` and `fetches`, `knowledge_brief` with `retain` but no enabled index names `retain`, and a fetch item with a non-HTTP scheme names `url` and the two accepted schemes. The stable error codes are unchanged, and a `security_search` request with an empty query and no package still points at `query`.

- `repo_search`'s text fallback is scoped to the requested repository. When no native code-search provider is available, the adapter ran an unqualified text query and warned only that the hints were not enforced. Each subquery now carries the resolved `owner/repo` qualifier when the request resolved one, and the warning states whether the query was qualified.

- A `repo_fetch` 404 now names the locator it failed on. The message was a bare `HTTP error: 404`; it now names the forge, `owner/repo@ref:path`, and points at `repo_map` for valid-path discovery.

- A total `web_search` failure now publishes the diagnostics it had already computed. The failure returned a 285-byte `upstream_failed` message and discarded the per-provider failures, the warning arrays, the routing decision, and the recovery actions the handler had built one statement earlier, while the three workflow tools publish a degraded envelope. The failure now carries the queried providers, each provider failure with its error class, the warning arrays, the trust markers, the routing decision, and the recovery actions through the existing error-data seam, and the action list always carries at least one step. The error code, the error status, and the message text do not move.

- A repository workflow with no native provider now publishes a recovery step that works. It published only actions that needed the same provider set that had just failed, although `repo_map`, `repo_fetch`, and the repository-item `fetch` all succeed in that configuration. A repository search whose selected engines carry no native code, issue, or release capability now publishes a repository-orientation action and a repository-locator read action ahead of the gap-driven actions, and the `repo_search` description names the condition under which native issue, release, and package search is unavailable.

- A 2xx response that is not a result page is now reported as a block, not as a parse failure. The search path returned every 2xx body before any classification ran, so an interstitial reached the parser and was published as a structural break, which reported a refusal and a genuine page-shape change the same way. A 2xx body with no result container whose document title does not echo the query is now a `blocked` outcome that names the missing container and the title; a body whose title echoes the query keeps the structural-break outcome, so a real markup drift is never reported as a block.

- An advisory identifier is no longer forced into one spelling before the lookup. A GHSA identifier was uppercased and then queried against a case-sensitive path, where the lowercase spelling served the record and the uppercased one did not, so both spellings returned no advisories. The provider now receives the spelling the caller supplied and retries the upstream-served spelling on a miss inside the same lookup budget, the published identifier carries the spelling that resolved, and the caller's spelling travels beside it when the two differ. An identifier that resolves to nothing is reported by a warning that names the identifier and the upstream outcome instead of only `severity_unavailable`.

- A `security_search` query now names the kind of identifier it was given, and a `kev` of `null` names its cause. A GHSA-only query reported `query_kind: cve`, and a `kev` of `null` was published across four distinct causes with no reason at all. The query kind now names GHSA, OSV, and RustSec beside the existing kinds; `kev` keeps its type and its `true`/`false` meanings, and a `null` gains a sibling `kev_status` that distinguishes not requested, no CVE-shaped identifier, lookup did not run, and lookup failed.

- `knowledge_brief` now publishes one canonical model id. `model_resolution.model_id` republished the caller's raw argument on the resolved branch and the canonical catalog id on the `no_published_cutoff` branch, so the same input yielded a different id under different cutoff policies, and a whitespace-padded input republished verbatim. `model_id` is now the canonical catalog id of the matched row on every branch, and the caller's supplied id travels in its own `supplied_model_id` field, sanitized and trimmed.

- The three `web_search` request knobs now describe themselves. `freshness`, `intent`, and `safe_search` carried no property-site description while every other advertised property of every tool did, and the guard that checked the request properties inspected nine `fetch` properties plus `response_detail` alone. Each knob now names its accepted values, the `freshness` clause states that it is exclusive with `date_range`, and the guard walks every advertised request property of every advertised tool instead of a fixed list.

- The compact schema profile no longer rejects arguments it projects out of the advertisement. `[mcp].schema_profile = "compact"` rewrites each advertised `inputSchema` to a compact allow-list, and the unknown-field boundary read that projected copy, so a projected-away argument was refused as an unknown field before dispatch: under the compact profile `knowledge_brief` rejected `model_id`, `max_items`, and `cutoff_override`, `security_search` rejected `cve_id`, `ghsa_id`, `osv_id`, `rustsec_id`, and `severity_min`, `repo_search` rejected `symbol`, `path`, and `max_results`, `repo_map` rejected `max_entries` and `include_ci`, and `research_search` rejected `max_results` — five of the nine advertised tools refused an argument their own description names. The boundary now derives the accepted set from the tool's own argument schema unioned with the hidden argument keys, so a presentation profile cannot narrow what the interface accepts. An argument that no argument struct declares is still rejected as an unknown field, in every profile and under every preset, and the advertised bytes do not move.

- The advertised descriptions now state the real request contract. `security_search` claimed that a `package` alone was enough while the code requires its `ecosystem`; `provider_status` promised a diagnostic detail that no argument carries; the advertised `ecosystem` property was one word with no values; `knowledge_brief`'s `model_id` description carried another argument's text; and the crate-level inventory named `repo_fetch` as canonical, omitted `knowledge_brief`, and counted two aliases instead of three. The descriptions now name the arguments and values that carry the behaviour, the ecosystem vocabulary is derived from the repair envelope so it cannot drift, the near-miss cutoff keys are described as rejected rather than usable, and the inventory names the nine canonical tools and the three aliases. The truthful text costs 204 bytes in the full advertisement (36,294 to 36,498) and 37 in the compact one (21,734 to 21,771), so the three ratchets that the text outgrew were re-derived to the measured value plus the same small headroom the previous ceilings used; hosts cache by fingerprint plus server version, so refresh the cached surface.

- A `knowledge_brief` retain that retained nothing now says so. The request was honoured by writing nothing and the response said nothing, so a caller believed evidence had been indexed; the indexability rule was also written as a closed list of three `cache_status` names against a vocabulary of four, so a `not_cacheable` page fell through an unmatched name. The rule now derives from the fetch layer's own vocabulary — `CacheStatus::is_storable()` — and a page the fetch layer may not store is still never indexed. A retain publishes a top-level `retain` object with `requested`, `retained`, `skipped`, and `skipped_reasons` (`expanded_delta`, `provenance_not_live_checked`, `evidence_not_cacheable`, `document_date_source`), and a retain that wrote nothing emits `knowledge_brief_nothing_retained: ...`. The `index_not_seeded` advice is conditional: a caller that already retained is told what happened and what to do next instead of being told to repeat the step it already took.

- Advisory and scholarly engines now match the upstream wire contract. GitHub Advisory list endpoints parse top-level advisory arrays; package lookups map the eggsearch ecosystem to GitHub's name and send separate `ecosystem` and `affects` parameters; and multi-token keyword queries return `Unsupported` instead of sending prose as `affects`. RustSec lookups use OSV's structured `GET /v1/vulns/{id}` endpoint (404 is empty) while preserving RustSec provenance. CISA KEV's `CVE-` prefix check is multibyte-safe. Semantic Scholar maps camelCase `paperId`, `externalIds`, `abstract`, `citationCount`, and `openAccessPdf`, Crossref maps hyphenated `container-title`, `abstract`, `date-parts`, and `content-type`, and HN Algolia's inclusive end date covers the full UTC end day.

- `knowledge_brief` retention planning runs over the selected delta set before output budgeting, so selected candidates omitted by `max_chars` or `max_items` are still retained and counted instead of vanishing from `retained + skipped` or producing a false no-candidate warning. Selection-stage skipped-provider attempts carry the owning request's query fingerprint (the effective selector query for `security_search`) instead of a provider-ID hash.

- Fetch extraction, rendering, and bounds report content truthfully. ISO date-prefix parsing checks UTF-8 boundaries; PDF stream budget scanning measures `ASCIIHexDecode` and `RunLengthDecode` and refuses `BrotliDecode` like `LZWDecode`; PDF image quality resolves inherited page `/Resources` and counts only image XObjects; plaintext, code, and diff renderers set truncation flags only when content is omitted; single-bound line ranges select start-to-EOF or line-1-to-end; nested Markdown lists emit each item once in order; EPUB manifest hrefs percent-decode before archive lookup; `.tsv` detection, Node shebang classification, source-extension derivation, and redirect `max_url_len` enforcement inspect the parsed URL path, interpreter token, final path segment, and every hop.

- Fetch extraction, rendering, and document classification preserve content and budgets. PDF keyword scanning skips `%` comments and literal/hex strings so a commented `stream` cannot consume the stream budget; Markdown renders raw HTML blocks and inline HTML instead of dropping them, keeps list-item text and nested/block children in source order without duplicating nested lists or joining words across `<br>`/blockquote boundaries, and notebook cells accept both string and string-array `source` forms; explicit span-range expansion never shrinks the requested bounds while Python indentation expansion finds a lower-indent `def`/`class` header; and `application/tsv` is recognized as tab-delimited in both TSV helpers.

- Challenge replay, solver budgets, browser cancellation, address classification, config validation, and Anubis projection reasons match their contracts. Cross-origin challenge responses replay at the issuer `final_url` and store nothing; ALTCHA endpoint GET/POST disable redirects and charge the remaining solve budget; browser profile locks use persistent std `File::try_lock`/`unlock` across platforms instead of unlinking; render-future drops still run render accounting and clean up page/context/tasks without releasing concurrency permits early; IPv6 site-local and NAT64 prefixes classify as private or by embedded IPv4; zero browser global/per-origin concurrency is rejected by both validators; and Anubis projection refusals carry distinct attempt-ceiling, wall-clock, and malformed-parameter reasons.

- Workspace `repo_fetch`, startup cron, CLI provider status, code context, and batch pre-validation now report the same state as their remote or combined paths. Workspace text and PDF line ranges beyond EOF emit the clamp warning and set `truncated`; `croncheck` creates its state directory and uses a persistent std advisory lock; cron uninstall stops an owned process before editing crontab and treats missing or stale PID records as absent; repo code context is computed from full source with absolute line numbers (including bare line-start `fn` symbols); the CLI `providers` command shares the MCP local-workspace routable patch; and batch validation messages use request-global item indices.

- Core quality, repo classification/query parsing, retrieval summaries, focus, timestamps, and local eligibility handle edge cases consistently. Freshness metadata falls back through issue/release/vulnerability timestamps to generic `published_at`; `Gemfile.lock` classifies in the lockfile branch at any path; duplicate recognized `key:value` hints no longer leak into residual queries; `NotApplicable` roles are excluded from attempted roles while legacy fallback success dimensions are explicitly `Satisfied`; focus lowercasing is Unicode-aware; `parse_result_timestamp` preserves sub-millisecond precision; and local eligibility checks root-relative components after relativizing paths under the configured root.

- GitLab forge adapters, evidence bundling, web-search accounting, fetch suggestions, dispatch deadlines, and domain diversity share one contract. GitLab code/issues/releases pass `repo_scope` as the URL-encoded project path; evidence-bundle fetch caps run before source linking, clip every remaining item to `max_total_chars`, and reconcile sources/links with the retained fetch set; web-search attempts record `LimitReachedUnknown` at `candidate_limit`; complementary suggested fetches rank after scored priorities so capped projections retain scored suggestions; deadline summaries count only never-started subqueries as skipped so completed-plus-pending subqueries report partial completion; and `extract_domain` normalizes host case and default ports for diversity caps.

- Fetch extraction, rendering, PDF, and span selection preserve source content and bounds. Streaming `$RC` relocation detaches fallback nodes without removing the placed content; PDF predictor row sizing uses ceiling arithmetic, total-character cutoffs sanitize the partial page while emitting its outline entry, metadata, and totals, page labels reset per label dictionary with an absent `/S` omitting the numeric suffix, and outline truncation warns only on an actual omission; Markdown headings preserve inline code (including code-only headings), HTML tables honor Markdown mode/base URL and nested tables own only their rows, link truncation is set only when an admissible link is dropped, and YAML/Markdown span expansion finds the correct enclosing sibling and ignores `#` lines inside code fences.

- Fetch transport, cache, challenge replay, and browser lifecycle honor deadlines and representation caps. Planned browser teardown resets its restart state; challenge and cached replay requests are bounded by the remaining call deadline, and challenge detection uses extracted readable text for the 200-character floor; the browser interceptor revalidates DNS on every request and ignores non-main-frame Document events; timeouts classify as retryable; conditional revalidation uses representation-aware body caps, joins repeated `Cache-Control`/`Vary` header lines, reaches redirected raw-cache entries, and holds per-hop origin permits/circuits; and screenshot capture gets its own positive timeout.

- MCP, CLI, and startup paths honor configured values and runtime state. Longer non-addressed timeout overrides apply to web and batch fetches while addressed offset/limit reads stay capped at `min(caller, config)`; batch repo items reuse the prepared client and effective timeout; `browser-profiles inspect` resolves configured browser slots; and `croncheck`'s post-lock recheck accepts only `Healthy` as ready, treats `Refused` as spawnable, and errors on ambiguous states.

- Core identity, conflict deduplication, cutoff precedence, repo metadata, forge URLs, and provider resolution match their contracts. URL canonicalization splits authority at the earliest `/`, `?`, or `#` while preserving query case and dropping fragments; repository mutable-vs-pinned conflicts deduplicate by ID before truncation; cutoff sources resolve caller > operator > provider_official > models_dev > openrouter across all candidates; nested important files classify by lower basename; forge URL builders percent-encode each path segment; and provider resolution applies the SearXNG availability gate.

- Meta engines and workflows decode upstream wire formats and share deadlines and request scope. GitHub Releases parses a top-level array, Sourcegraph streams SSE `/.api/search/stream` `event: matches` records, Gitea code/issues use `/api/v1/search/code` and `/api/v1/repos/issues/search`, GitHub PR URLs require a real `/pull/<number>` segment or API `pull_request`, and NVD preserves all four CPE version bounds; workflow dispatch carries subquery intent and freshness; KEV lookups are bounded by the request deadline, repo advisory lookups scope to requested providers and effective timeout, security search shares one request deadline, `include_pull_requests` builds and filters the issues lane independently, rerank boosts are clamped to 30% of the max base score, and the PyPI ReadTheDocs fallback normalizes underscores to hyphens.

### Changed

- `knowledge_brief` now divides its retrieval share across the remaining subquery waves rather than per provider attempt. One wave is one subquery's parallel provider fan-out, so a four-subquery plan at the default 15,000 ms budget gives each wave a 2,812 ms window instead of 562 ms; the dated-evidence reserve, split warning, and 250 ms/5,000 ms attempt bounds are unchanged. The 5,000 ms ceiling stays: it binds only at one or two waves, binding at a 6,250 ms or 1,250 ms residual of the 11,250 ms retrieval share, and the shipped planner emits at most four waves.

- The `fetch` aggregate-budget guard now measures the per-item minimum needed to render actual content and rejects an under-budget first item with a repairable `max_total_chars` error, rather than silently omitting it; obtaining that minimum requires the fetch first. `document.text_chars_returned` counts clipped body characters. `cutoff_override.date` states and repairs the `YYYY-MM-DD` (`day`), `YYYY-MM` (`month`), and `YYYY` (`year`) spellings. The measured `tools/list` surface was 34,051 bytes (SHA-256 `aaf14ce589133ecfcc5154e230d5eac8ee3b50bf7f8659653d3f7182c92796f4`).

- The derived-cache `renderer_version` moves from 7 to 8, because the derived document now carries the declared-publication-date list. Cached derived entries are invalidated once and re-derived on the next fetch; an unchanged page re-derives to identical text.

- The derived-cache `renderer_version` moves from 6 to 7, because the extraction output changes for a streamed page. Cached derived entries are invalidated once and re-derived on the next fetch; an unchanged page re-derives to identical text.

- Two follow-up pointers are now executable. A `security_search` applicability pointer carried `query: "<package>"` and left `ecosystem` and `version` as unresolved placeholders, so the follow-up could not be called; it now carries the request's `package` and `ecosystem` — the pair that identifies a package — plus `version` when the request named one, and is published only when that locator is complete. A single-source `repo_search` pointer kept `path: "<path>"` even when its own result card carried a known file path; it now binds that path from the card's structured code metadata, and never takes a path from a different card or from a multi-source action.

- `fetch` site inventories now report `sitemap_read_truncated` and `counts.sitemap_documents_truncated` when a sitemap read hits the 64 KiB cap before a scoped sitemap candidate is admitted; the item warning is `site_map_sitemap_read_truncated`. Aggregate character budgets shorten web text, repo lines, and document parts instead of dropping them, record `content_truncated_to_budget`, and omit an item with `batch_total_budget_exhausted` only when no content can remain. Requested links count against and are cut to the remaining item character allowance, with `links_truncated_reason` distinguishing `budget` from `max_links`; a below-floor `max_total_chars` is an `invalid_semantic_value` naming the requested value and measured minimum.

- `web_search.warnings` changes from strings to `{provider_id, message}` objects, with `_system` for tool-generated warnings; `code_span.confidence` and `code_span.selection_kind` serialize in the same snake_case form as `selected_span` without changing their values; `cutoff_override.precision` is advertised as `day`, `month`, `year`, or `unknown`; and `cache_only_miss` keeps its code in `code` and `structured_warnings` without repeating the code prefix in the item message. Repair hints now identify the field to change and list known accepted intent/precision vocabularies and the tagged item shapes accepted by legacy `batch_fetch.urls`.

- When live search and an evidence fetcher are available and the budget can accommodate a reserve, `knowledge_brief` reserves part of its aggregate budget for a dated-evidence fetch; each retrieval attempt is capped and deadline warnings report the split or state that the full budget remained with retrieval.
- The projected `build_evidence_bundle` schema now describes the `sources` and `fetches` arrays within the unchanged advertised-surface ceiling.

- An addressed `web_fetch` response no longer carries the full document body. At the `compact` and `standard` projections a request with a text window returned the windowed text and the whole `document.blocks` array as well, so a 400-character answer cost 28,042 payload characters. The reduced projections now drop the duplicated body, and the same request costs 4,210. `diagnostic` keeps every block, and an unaddressed fetch is unchanged.

- The Anubis solve ceiling doubles to 20,000 ms. `[search.challenge].timeout_ms` defaulted to 10,000 ms, which cut a difficulty-6 solve short at the challenge sizes measured here: five cold Startpage solves took 2,206 ms to 10,695 ms, and the slowest exceeded the old ceiling. The request deadline still binds first, and the solver methods, difficulty, attempt, and cookie defaults are unchanged.

- The Anubis cost model is recalibrated against measured solves. The projection constant came from an older difficulty-6 measurement and under-estimated the wall clock. Five cold release solves measured 86,344,279 candidates in 30,404 ms, or 352.13 ns per candidate, so the constant moves from 130 ns to 353 ns and the difficulty-6 projection from 2,181 ms to 5,922 ms — 2.6% under the measured mean.

- The documented challenge defaults and the Startpage notes now match the code. The configuration reference still stated a 10,000 ms solve ceiling, and the architecture notes still claimed Startpage needs a JSON-payload parser the shipped code does not use.

- The advertised `tools/list` surface is re-pinned: the measured full-preset surface is 36,299 bytes (SHA-256 `a7a863518e1ffe3fc9a01488e25951d44ff64c58afd09224ba61b7c755ac0892`, fingerprint `b6efee129a80ac32`), and the compact profile is 21,734 bytes (fingerprint `f32e9623e23dd93d`). The growth is the corrected output envelopes, the five newly described request knobs, and the always-present `research_search` paging metadata — 2,249 bytes over the previous baseline, which is more than the change was scoped to allow, so the size ratchets were raised to the measured values. Hosts cache by fingerprint plus server version, so refresh the cached surface.

- The advertised `tools/list` surface is re-pinned again: the measured full-preset surface is 36,294 bytes (SHA-256 `5ad362f329dfe04de315bfb7377c9019fd33ed3904a265f949423f1f74588801`, fingerprint `301a60a24579e937`), down 5 bytes from 36,299, and the compact profile is unchanged at 21,734 bytes (fingerprint `f32e9623e23dd93d`). The movement is the `repo_search` clause that names the absent-native-provider condition, the three `web_search` knob descriptions, and the three advertised schema definitions that lost their type-level prose to stay inside the pinned ceiling. Hosts cache by fingerprint plus server version, so refresh the cached surface.

- The advertised `tools/list` surface is pinned for the release candidate: the measured full-preset surface is 37,570 bytes (SHA-256 `46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716`, fingerprint `cfa91044d170ebf7`), and the compact profile is 22,111 bytes (fingerprint `1e3afd9a8970f6e2`). This supersedes the interim re-pins above and reflects the final request and response descriptions. Hosts cache by fingerprint plus server version, so refresh the cached surface.

## [0.4.5] - 2026-11-30

### Fixed

- `fetch` under `brief` — and therefore under the `compact` schema-profile default — could clip an oversized item out of existence: a single item larger than the brief budget returned `results: []`, `returned_count: 0`, `omitted_count: 0`, and no warning while `fetched` was 1. Brief now clips text down to a usable floor and keeps the record; an omission that does happen is counted and named in `warnings` within the same budget. Projecting an already-projected value no longer resets `omitted_count`, and `chars_returned` / `total_chars_returned` describe the text actually returned. An omission also emits a typed `fetch_content_truncated` entry in `structured_warnings` when it fits, and 512 characters are reserved for the notice before any record is removed, so the omission warning itself is never dropped to satisfy the budget.
- HTML extraction emits body copy that is not inside a block element. A container such as `div class="card"` holding `span`s now produces paragraph blocks, so a page that renders its body copy in `div`/`span` no longer returns headings and sidebar text only. `include_selectors` roots of any element type (`span`, `a`, `li`, `div`) return their text, and a selector that matches but yields no text reports `selector_no_blocks` instead of reading as success. `extraction_sparse` is evaluated only for unscoped extraction, so an include selector that returns a deliberate fraction of the page is not reported as a structural break.
- The browser transport classifies the captured final status before extraction, so a non-2xx page is a failed item carrying the same `http_status` error shape the HTTP transport produces, instead of `ok: true` with the error document's text. A challenge that resolves to content keeps precedence and still returns its document.
- Fetch failures are classified by cause. A capability miss (`pdf_not_compiled_in`, `pdf_disabled`, `document_disabled`, browser unavailable) and a caller error (`pdf_page_out_of_range`, `pdf_page_spec_invalid`, `pdf_page_cap_exceeded`, an invalid or unsupported URL) no longer carry the `upstream_failed` code; genuine upstream failures still do. A container document on a build without `documents` names the rebuild in its hint, and an HTTP status error no longer repeats itself as `HTTP error: 404 HTTP 404`.
- `provider_status` gained a `response_detail` switch. `brief` and `compact` return a bounded view (the per-provider capability matrix collapses to id and routability, `health` is omitted, challenge-solver providers are counted) asserted under 6,000 characters; the default payload is unchanged so the diagnostic contract still holds. `response_detail: "compact"` is labelled `compact`, not `brief`.
- `provider_status.recipe_detail` advertises the `summary` default its behaviour already applied.
- Stdio log hygiene: the default filter directive targets `chromiumoxide::handler`, where the websocket warning is actually emitted, and it is appended to `RUST_LOG` instead of being replaced, so a host that sets `RUST_LOG` no longer loses the suppression.
- Wire hygiene: sentinel frames no longer wrap a body in extra blank lines, a source card's `score` is published to four decimals, `completion_confidence` is published as its exact `f32` rather than the widened `f64` expansion, and a timestamp keeps its source precision instead of gaining a nanosecond tail.
- `knowledge_brief` rejects near-miss cutoff fields (`cutoff`, `knowledge_cutoff`, `cutoff_date`) with a repairable `invalid_semantic_value` naming `cutoff_override` and its four required subfields, instead of silently dropping them and reporting `no_cutoff_resolved`.
- `knowledge_brief` warns `knowledge_brief_cutoff_unverifiable_no_timestamp_providers` when a cutoff resolves but no selected provider advertises `result_timestamps`, so undated coverage names its cause.
- Reserved non-resolvable hostnames (`.invalid`, `.test`, `.localhost`) fail closed pre-DNS with `reserved hostname can never resolve` instead of reading as a private-network policy block; private-network rejections are unchanged.
- `knowledge_brief` treats a present-but-null `cutoff`, `knowledge_cutoff`, or `cutoff_date` as an omitted field instead of rejecting it as a near-miss, so a serializer that emits an unset optional member as JSON null no longer fails the call. Every non-null near-miss value is still rejected with the same repair hint.
- Browser interception applies the reserved-hostname classifier before DNS, so `.invalid`, `.test`, and `.localhost` names fail closed in the render path too. Trailing-dot fully-qualified names classify exactly like their canonical spelling in both the fetch validator and the browser path, and both paths share one classifier rather than separate suffix lists.
- A blocked redirect preserves the validator's reason verbatim under `redirect_target_blocked`, so a reserved or private target no longer reports as `private network: …`; the embedded-credentials arm keeps its `credentials: ` prefix.
- `snapshot.compare` reports real changes for a container document. Container documents (CSV/TSV, DOCX, XLSX, PPTX, EPUB) carry their text in `parts` and leave `blocks` empty, so the comparison projected an empty string, hashed the empty string, and returned `same` with `chars_added: 0` and no hunks for every document, including one whose bytes had changed. The projection now uses the part texts joined with a blank line when `blocks` is empty, keeps the blocks path for HTML, PDF, and markdown, and reports `snapshot_content_unavailable` rather than storing an empty baseline when a document has no comparable text. A stored empty baseline is not migrated: the next fetch of that URL stores real text and reports `changed` once.
- Startpage's block page reports `blocked` instead of a structural `parse_error`. A `Startpage Blocked` page matched no declared marker, so it was classified as a drifted result container and reported as a parser defect; it is now a declared block marker. The Anubis selectors are the only markers that start a challenge solve, so a generic block page never enters the solver.
- A completed or cancelled deferred task no longer reports `statusMessage: "working"`. The message was seeded at spawn and never rewritten, so a task that had reached a terminal state still advertised a working state. No message is seeded now; a task reports only a phase message that its operation publishes.

### Added

- `WebFetchResponse.representation` distinguishes `pdf_text` and `document` alongside `html` and `markdown`, so a caller can tell extracted PDF text or container-document text from HTML. CSV reports `document` as well.
- The `extraction_sparse` and `selector_no_blocks` warning codes report a reduced extraction instead of leaving it to read as success.

### Changed

- Container-document extraction (DOCX, XLSX, PPTX, EPUB, CSV/TSV) is now part of the default feature set of every published binary and the Python wheel. `[fetch].documents_enabled` remains the operator switch; a CSV URL now returns a `document` object instead of the previous table preview.

- The advertised `tools/list` surface is re-pinned: full+full fingerprint `678e2a042ab5b39b` (33,983 bytes) becomes `d7968115e378f708` (34,226 bytes, +243), and the compact profile becomes `4922171e414dc480` (22,405 bytes). The growth is the three selector-honest descriptions that now state the accepted forms for `repo_search`, `repo_map`, and `security_search`, plus the corrected `provider_status` disclaimer; `fetch.items` gained a description too. A byte reduction was not achieved. Hosts cache by fingerprint plus server version, so refresh the cached surface.

- `repo_map` now publishes `next_actions` alongside `suggested_fetches`. Each entry is an executable `fetch` call carrying the repo item the suggestion already resolved, so a caller never reconstructs a locator, and `suggested_fetches` stays populated as a typed convenience.
- The advertised `tools/list` fingerprint is re-pinned from `3fa97faac725dc97` (33,850 bytes) to `678e2a042ab5b39b` (33,983 bytes) for the `repo_map` follow-up field and the corrected `provider_status` `probe` description. Hosts cache by fingerprint plus server version, so refresh the cached surface.

### Fixed

- `repo_search` `goal` accepts the workflow spellings the other search tools already honoured (`security_review`, `repository_architecture`, `version_migration`, and the rest), so a goal learned on one search tool no longer fails on another. The advertised enum remains the ten short spellings.
- Follow-up templates bind the values the response already knows: a `repo_search` action now carries the request's `owner`, `repo`, and `query`, and `web_search`'s single-candidate action carries the source URL. A multi-candidate action keeps its placeholder because the choice is the caller's.
- `knowledge_brief`'s `fetch` follow-up now carries the `items` envelope the tool accepts instead of a bare `url` it rejects, and its `research_search` follow-up carries the request topic instead of an empty template. Both now pass through `sanitize_next_actions`.
- The advertised `provider_status` `probe` description no longer says probes update advisory health state. It states that probes follow `[search].timeout_ms` and never write routing health or start a cooldown, matching the implementation.

### Fixed

- `repo_fetch` reports an upstream fetch failure as a repairable `upstream_failed` tool error instead of a JSON-RPC internal error, so a missing file or a timeout carries the stable error code and stays distinguishable from a server fault. The canonical `fetch` repo item already behaved this way.
- `repo_map` applies the same omitted-host default as `repo_fetch`: without `host` it tries GitHub under live dispatch instead of returning an empty fallback map, and the off-mode local-only path still performs no remote lookup. A failed forge lookup now keeps its specific structured warning (`forge_rate_limited`, `forge_auth_required`, `repo_ref_not_found`); the finalizer previously overwrote those warnings with the generic fallback notice. A specific forge failure also replaces, rather than accompanies, the fallback map's generic `no_native_tree_provider` notice, so one failure has one explanation.
- Live provider probes no longer write routing health. A probe reports success, failure class, and latency only, so three diagnostic timeouts can no longer degrade a provider or start a cooldown. The per-provider probe deadline now follows `[search].timeout_ms` instead of a fixed 5 seconds, so a healthy provider that happens to answer between 5 and 8 seconds is no longer reported as a probe timeout at the default budget.
- `render: "auto"` escalates a short page (under 200 rendered characters) that explicitly instructs the reader to enable JavaScript or use a headless browser. A longer documentation page that merely mentions JavaScript stays on the HTTP path, and an interactive challenge keeps precedence over the new marker.
- An HTML parse failure now appends a bounded fingerprint to its reason: the sanitized page `<title>` (at most 80 characters) and a 16-hex digest of the canonical node tree. Drift is diagnosable from one log line without echoing page body text.
- A partial `[search]` table inherits the built-in field defaults, so a documented snippet that sets only `timeout_ms` or only `[search.routing]` loads standalone. An explicitly present empty `[search.providers]` table is never repopulated and still fails validation in live mode.
- Batch fetch budgets now measure each item after its selected response-detail projection, and `payload_chars` / `total_payload_chars` match the returned projected payloads. Web document structure degrades before text clipping or omission, under the existing aggregate cap and envelope-overhead exclusion.
- HTML extraction preserves source whitespace around inline text, links, and code in text and Markdown output. Repeated whitespace still normalizes, but words are not merged and no spaces are invented when absent from the source.

### Added

- A `429` response that carries `Retry-After` starts a provider cooldown matching the header, clamped to 300 seconds, instead of waiting for the third consecutive failure and the 60-second class default. The hint is parsed once by the shared fetch parser and carried on `EngineError::RateLimited`; an absent or malformed header keeps the existing threshold behavior.
- `make live-release-smoke` runs the ignored MCP smoke on an optimized build. Challenge-solver and proof-of-work timings are only meaningful there; debug-build timings are documented as a wiring check only.

- The Python wheel now compiles browser rendering alongside PDF extraction, so a
  `pip install eggsearch` consumer gets the same capability as the released
  binary. A system Chrome or Chromium is discovered at runtime and is never
  bundled. A host without one still installs, imports, searches, and fetches: an
  explicit browser request returns `browser_unavailable` naming the cause, and
  an automatic one returns the HTTP result with a `browser_unavailable`
  warning.

- `web_fetch`, `batch_fetch` web items, the unified `fetch` tool, and CLI `eggsearch fetch` now
  reach a browser-gated origin for the same reason `web_search` already did. A `429` or `5xx` from
  such an origin escalates once to the shipped browser render under `render: "auto"` instead of
  returning `http_status`; a rendered document replaces the error only when the render ended on
  `2xx`/`3xx` or completed a recognised wall, so a genuine `5xx` outage still errors and says so.
  Under auto a gated status is not retried, `401`/`402`/`403`/`404` never render, and an origin
  the browser served is not charged to the HTTP circuit breaker. CLI `eggsearch fetch` honours
  `[fetch.browser].policy` (`auto` by default) with no new flag.

- `brave` and `yahoo` return results when the origin gates access on browser execution. Both
  engines keep the HTTP request as the first attempt and fall back once, inside the same request
  deadline, to the shipped browser render when that attempt is blocked or answered with `429`/
  `5xx`: Yahoo's empty `500` to a client that announces a headless browser becomes the results
  page, and Brave's proof-of-work wall is completed by clicking the page's own `Verify` control.
  The rendered DOM goes through each provider's existing parser, so the four-outcome contract is
  unchanged. Without the `browser` feature, a discovered browser, or `[fetch.browser].enabled`,
  the provider reports the HTTP failure exactly as before. A browser-gated search costs one render
  (seconds, not milliseconds), bounded by the request deadline.
- The launched browser presents the identity of the Chrome build it actually is instead of
  `HeadlessChrome/…`, and browser flags reach Chromium as key/value pairs. A literal
  `--key=value` argument was previously emitted as `----key=value` and silently ignored, so
  `--user-data-dir` and the autoplay policy never reached the process.

- `knowledge_brief` resolves model cutoffs from a bundled, source-verified catalog that now
  covers 11 models across OpenAI, Anthropic, and xAI instead of a single row, and reports
  `model_resolution.catalog_as_of` so a stale catalog is visible. Every shipped row carries the
  vendor page it was read from and the date it was verified; a model whose vendor publishes no
  cutoff stays explicitly unresolved rather than guessed. The manifest is validated against the
  bundled snapshot, so an alias collision, a precision mismatch, or a row missing from either
  side fails a test. Operator and caller overrides keep precedence.
- The local evidence index now reports `coverage.index_status: disabled` when a request asks to
  read or retain while the index is switched off, instead of reusing `offline` for both, and a
  disabled request never opens or creates the database. An `index` refresh that emits nothing
  separates `index_not_seeded` from `index_stale` and from a genuine
  `no_matching_index_hits`, so an operator can tell an empty index from an expired one.
- `knowledge_brief` coverage now accounts for selected cards as dated/undated and cutoff-relative,
  reports selected providers that advertise result timestamps, and explains empty delta sets with
  reason-specific warnings. Dates remain provider-declared publication timestamps only; prose,
  snippets, and fetched HTML are not used to infer them. Retained excerpts prefer heading-marked
  chunks over leading site chrome and mark possible residual chrome when heading metadata is absent.
  Index permission warnings identify the rejected directory, its current mode, and the required
  `0700` mode.
- `security_search` selects every provider that configuration already enables and that
  advertises native advisory lookup for identifier-bearing requests (`cve_id`, `ghsa_id`,
  `osv_id`, `rustsec_id`, or `package`), so an enabled OSV provider answers a CVE query by
  default instead of being silently skipped. An explicit `providers` list is unchanged and
  stays authoritative; no provider is enabled by the code and `default_providers` is
  untouched. A native vulnerability now carries an optional `summary` (sanitized as external
  untrusted text and bounded to 500 characters, omitted when the provider publishes none), so
  the response can say what an advisory is without a second fetch. The
  `native_advisory_search_unavailable` warning appears only when no enabled provider
  advertises a native operation, `severity_unavailable` appears only when no returned
  vulnerability carries severity, and a provider-operation budget skip names its cap.
- A pass cookie the fetch path is issued is now reused for a later fetch to the same origin
  instead of being solved again every time. The cache is process-local and keyed by origin
  (scheme, host, effective port), holds at most 32 origins and 64 KiB, and is never written to
  disk. The window is the lifetime the upstream published, clamped by `cookie_ttl_seconds`, so
  `0` still disables reuse and a malformed, zero, or already-expired lifetime stores nothing. A
  fetch that crossed an origin stores nothing and reuses nothing. A pair set the upstream
  rejects is evicted, and the same call then solves the challenge it was already holding and
  replays once with the freshly issued pair set, so a stale pair set costs no second fetch. A
  transport error or a non-2xx status is not a refusal: the stored pair set is kept and no solve is
  attempted. One fetch call still performs at most one solve and one replay; a reused pair set
  performs no solve at all, and a refused pair set is presented at most once. No tool, argument,
  schema, or configuration key changes.
- `web_fetch` and `batch_fetch` web items accept opt-in `include_screenshot` to capture a bounded 1280×720 viewport PNG (maximum 4 MiB) as native MCP image content. Structured JSON remains unchanged; recognized PDF responses are skipped, screenshot requests bypass caches, and screenshot-bearing batches run synchronously with images associated by original item index and label.
- `batch_fetch` web items accept the same PDF page-selection options as `web_fetch`, with page syntax prevalidated before item fetching. `repo_fetch` extracts explicitly named PDFs under configured local workspace roots by extension or `%PDF-` prefix, under `[local].pdf_max_file_bytes` and the existing PDF feature/config gates; PDFs remain excluded from local indexing and repo maps.
- `batch_fetch` web items accept `pdf`, `render`, and `browser_profile` with the same routing and cache semantics as `web_fetch`; repo items accept `symbol`, `symbol_kind`, `match_text`, `expand_to_block`, `max_block_lines`, and `prefer_local`. Host-local scope metadata now restricts batch workspace items to the same authorized view as `repo_fetch`. Item order, per-item failures, stable IDs, budgets, and telemetry are unchanged.
- `web_fetch` accepts the field names used by the reference MCP fetch server and common
  search/fetch servers as compatibility aliases: `max_length` for `max_chars`, `start_index` for
  `offset`, and `question` or `prompt` for `focus`. Aliases are wire-level spellings, not separate
  schema properties; each canonical field's description names its alias, and sending both spellings
  is a duplicate-field invalid-arguments error rather than a silent precedence rule. Validation,
  budgets, and response shape are unchanged.
- Pass-cookie reuse now follows the lifetime each upstream publishes. `Max-Age` (which wins over
  `Expires`) and `Expires` are parsed once by `src/meta/challenge/cookie.rs` and clamped by
  `cookie_ttl_seconds`, so a short-lived cookie is no longer replayed after it died and a
  long-lived one is still capped by the operator ceiling. A malformed attribute, `Max-Age=0`, or a
  past expiry stores nothing, `cookie_ttl_seconds = 0` still disables reuse, and a cookie the
  upstream rejects on replay is evicted so the next search re-solves. `eggsearch doctor` warns when
  `[egress]` is routed and reuse is enabled, because a token bound to the client's egress address
  is re-challenged when the exit address changes.
- `provider_status` reports a `challenge_solver` block on every call: process-lifetime
  per-provider solve and refusal counters (a fixed ten-key vocabulary including `already spent`
  and `unsafe base prefix`), pass-cookie cache hits and misses, and the last attempt's candidate
  count and bounded-computation milliseconds. The block is emitted when the solver is disabled
  too, `enabled` reflects configuration, no cookie value or challenge parameter enters it, and the
  counters reset on restart.
- Intent-aware provider routing now ships `[search.routing].intent_mode = "apply"` on measured
  tier-1 evidence: the snapshot lane covers the shipped default provider set for every intent with
  a preference row, specialists enter the candidate set, and the security negative control detects
  a forced distractor. Routing stays add-only and bounded by `max_extra_providers`; Mode Off is
  unchanged. `rustsec` is never routed for a keyword query and is reported as
  `keyword_unsupported` instead of as a capability gap.
- Keyless HTML scrapers (`brave`, `duckduckgo`, `mojeek`, `startpage`, `yahoo`)
  now distinguish parsed results, an explicit empty state, a structural break
  (`parse_error`), and a block or challenge page (`error_class: blocked`)
  instead of reporting every non-result as absence. Captured fixtures live under
  `tests/fixtures/engines/`, and `provider_status` reports a per-provider
  `parse_shape` (`ok`, `empty`, `shifted`).
- `web_search` results are cached for `[search].cache_ttl_seconds` (default
  300) with `[search].cache_max_entries` (default 128) and single-flight
  coalescing. Partial or deadline-interrupted fan-outs are never cached, and a
  cache hit records no provider health evidence. `provider_status` exposes a
  `search_cache` counter block.
- Fetches request `text/markdown` ahead of `text/html` by default and fall back
  once to HTML on 406/415 or an empty Markdown body. The representation is a
  cache dimension, `Vary: Accept` is honoured, and responses report
  `representation` plus origin token headers when present.
- `web_search` derives `intent` from the query when the caller omits it and
  reports `derived_intent` / `derived_intent_reasons`. Query text sent to
  providers is unchanged; an explicit `intent` remains authoritative.
- Bounded, opt-in challenge solving (ADR-0009). `[search.challenge]` gates a
  shared solver for published computational proof-of-work: ALTCHA
  (`PBKDF2/SHA-256`) for `mojeek` and Anubis `fast`/`preact` for `startpage`.
  Off by default; four ceilings apply (`max_difficulty`, `max_attempts`,
  `timeout_ms`, `cookie_ttl_seconds`), one solve per provider per request, and
  pass cookies stay in process memory. Interactive CAPTCHA, OCR, solving
  services, proxy rotation, and user-agent spoofing remain prohibited.
- `startpage` returns rows again: it reads the served React payload
  (`render.presenter.regions.mainline[]`) first and keeps the `div.result`
  selectors as a fallback. `mojeek` works again with challenge solving enabled.
- Intent-aware provider routing under `[search.routing]`. Routing only adds
  specialist providers for the derived intent (`code`, `issues`, `releases`,
  `security`, `news`), never removing or reordering a caller's choice.
  `intent_mode` ships `off` because the shipped default provider set is not yet
  measured by the snapshot lane.
- One response-level excerpt budget with deterministic redundancy suppression
  for `compact` and `brief` responses: `[mcp].excerpt_budget_chars` (default
  4000) plus additive `excerpt_economy` counts and per-card
  `excerpts_suppressed`.
- Advertisement presets: `[mcp].tool_preset` (`full`, `research`, `code`,
  `minimal`) filters `tools/list` while every tool stays callable, and
  `next_actions` are filtered to the active preset with drops counted in
  `next_actions_omitted`.
- Resumable pagination for `web_fetch`, `batch_fetch`, and `research_search`
  via a self-describing 512-byte `next_cursor` with no server-side state.
  Token-gated bounded progress reporting, and an opt-in `[mcp.tasks]` path for
  the MCP Tasks extension.
- **Anubis pass-cookie identity is opaque.** The solver no longer looks for `spchal-auth`: it takes
  every non-deletion pair the pass-challenge response set, drops empty values and deletion cookies,
  resolves duplicate names by the last value, replays the pairs joined with `; `, and derives the
  reuse window from the longest usable published lifetime, clamped by `cookie_ttl_seconds`.
  `spchal-auth` and `techaro.lol-anubis-auth` were observed live on 2026-11-13; both, and dynamic
  suffixes such as `techaro.lol-anubis-auth-347ddb4a`, now work without a source change, ALTCHA
  keeps its published `chllg` name in pair form (including the one-replay, no-cache `Max-Age=0`
  case), and there is no cookie-name configuration knob.
- **Anubis `metarefresh` no longer requires a `<meta>` element or a `challenge` field.** The echo
  token is `challenge.randomData` (a legacy `challenge` field is accepted only when `randomData` is
  absent), and the wait is the published meta-refresh or `Refresh:` header value, or
  `difficulty + 1` seconds when neither exists. The submission synthesizes
  `{origin}{base_prefix}/.within.website/x/cmd/anubis/api/pass-challenge?redir=<request URL>&challenge=<randomData>&id=<id>`,
  uses a published target only when it resolves same-origin, and never appends `result=`. Both
  presentations were observed on `anubis.techaro.lol` v1.28.3 on 2026-11-13: a `Refresh:` header
  only on one capture and a `<meta http-equiv="refresh">` element on another.
- **Anubis challenge extensions fail closed before any work.** `challenge.extensions` is parsed and
  bounded: absent, `null`, and `[]` are solvable, and a present list holds at most 8 names of 1–64
  bytes from ASCII alphanumerics, `-`, `_`, and `.`. A non-empty list naming anything this build
  does not support is refused before the difficulty ceiling, any wait, any hash, and any request,
  with `anubis challenge declares unsupported extensions [<names>]` recorded under the existing
  `unsupported scheme` key. No ledger key, `provider_status` field, configuration key, or tool
  changed, and `headless` or an unknown name performs zero requests.
- **Anubis `css-load` extension support (ADR-0012).** With `[search.challenge].enabled = true`, a
  challenge declaring `css-load` performs exactly one same-origin `GET` to
  `{origin}{base_prefix}/.within.website/x/cmd/anubis/ext/css-load/{uuid}` before the pass request:
  no cookie, no authorization header, redirects disabled, the remaining solve deadline, and a
  discarded 4 KiB body. A 2xx continues to the proof, while a non-2xx status, transport error,
  timeout, unsafe id, or cross-origin target refuses with `blocked` under `unsupported scheme` and
  zero pass requests. No deployment publishing `css-load` was observed on 2026-11-13, so the
  capability is synthetic-fixture verified only.
- **Anubis WASM `sha256` method support (ADR-0013).** A `u32` nonce is searched from zero and
  hashed as `SHA-256(data || nonce_bytes)` over the hex-decoded `randomData`, with the four nonce
  bytes little-endian when the last data byte is at least 128 and big-endian otherwise. Difficulty
  is leading zero **bits**, while `max_difficulty` stays measured in fast-equivalent nibbles: a
  challenge is admitted when `ceil(bits / 4) <= max_difficulty` (4 admits 16 bits and rejects 17; 6
  admits 24), projection uses `2^bits`, and 128 bits or more is refused before hashing. `argon2id`
  and `hashx` remain `unsupported scheme`, no dependency or WASM runtime was added, and no live
  `sha256` deployment was observed on 2026-11-13, so the method is synthetic-fixture verified only.

### Changed

- The advertised MCP inventory is nine tools. `fetch` is the only advertised repository
  read: a repo item carries the locator, ref, symbol, line range, and `prefer_local`
  controls that `repo_fetch` accepted, and mixed web/repo arrays still work. `repo_fetch`
  stays routed and callable with its unchanged request and response, and is now a
  compatibility alias alongside `web_fetch` and `batch_fetch`: absent from `tools/list`,
  presets, `next_actions`, and SDK discovery. Generated follow-ups name `fetch` and carry a
  repo item, so a suggestion never asks the caller to reconstruct a locator
  (ADR-0022).
- Advertised search vocabularies are now single-sourced. `goal` is advertised for
  `repo_search`, `research_search`, and `security_search`, and `research_domain` for
  `research_search`, from the same constants the parsers accept, identically in the full
  and compact profiles. Compact per-tool field allow-lists live with their argument types.
- The `build_evidence_bundle` input schema advertises a bounded passthrough shape for
  `sources` and `fetches` instead of inlining 39 transitive definitions. Nested metadata is
  accepted verbatim at runtime and bundle identity is unchanged; the tool definition drops
  from 40,152 to 2,578 bytes and the full advertisement from 72,368 to 31,511 bytes.
- `tests/tool_inventory_parity.rs` now asserts that the contract registry, core
  follow-up gate, presets, SDK discovery, documented preset table, and documented
  canonical list all agree, and that the compatibility aliases stay routed but
  undiscoverable.

- Computational challenge solving is now on by default, as ADR-0019 §4 specified:
  `[search.challenge].enabled` defaults to `true`, and the shipped ceilings cover the
  walls the supported upstreams serve today (`max_difficulty = 6`,
  `max_attempts = 20000000`, `timeout_ms = 10000`). A challenged `startpage` or
  `mojeek` request therefore returns results instead of `blocked` without operator
  configuration; `enabled = false` restores the previous behaviour. Interactive
  CAPTCHA, OCR, third-party solving, and every other prohibition in ADR-0009 are
  unchanged, and each solve still runs inside the call deadline with one solve per
  provider per reuse window.
- `fetch` now enforces `max_total_chars` against the emitted payload instead of
  the readable-text measure alone. Each item reports `payload_chars` (the
  serialized character count of its response value before projection) and the
  envelope reports `total_payload_chars`. Before any requested text is clipped, a
  repo item drops optional structure in a fixed order — `document.blocks` and
  `document.chunks`, then `document`, then `lines` — and records each removal in
  `degraded_fields` with one `batch_payload_budget_degraded` warning mapped to the
  existing `fetch_content_truncated` code. `chars_returned` keeps its readable
  meaning and `truncated` still means text was clipped; an item that cannot fit
  after the ladder remains a failed, omitted item. No tool, argument, or
  configuration default changes.
- Local workspace search continues past the path-ranked first window for content
  and symbol queries. When the first pass admits fewer than the requested
  results, one bounded second pass scans the remaining inventory in deterministic
  relative-path order, accelerated by a bounded `git grep` literal hint that only
  skips candidates (every match is still validated and read locally). It stops at
  the result cap, 512 files, 8 MiB, 1.5 seconds, or the request deadline, and a
  git failure falls back to the walk. A symbol hint can now find a definition
  without a path hint. `local_search_truncated` means a bound cut the scan short
  or returned matches were dropped; `local_search_completed_no_matches` now
  requires the scan to have completed. No tool, argument, schema, configuration
  key, or shipped default changes.
- Under `render: "auto"` the fetch path now runs the bounded challenge solver before any browser
  escalation, so a solvable Anubis or ALTCHA wall returns its document without launching Chrome.
  A wall the solver leaves unsolved is completed by the browser when one is available, and a wall
  that does not resolve inside `verification_wait_ms` is returned with
  `manual_interaction_required: true` and the `fetch_challenge_page` warning instead of as an
  unmarked document. Completion is decided by live `classify_response` over the rendered page
  rather than by four title substrings, and
  `provider_status.challenge_solver.providers.<label>` gains a `browser_completions` count. One
  solver attempt pair and one escalation per call still hold.
- Every tool now advertises all four static MCP behavior hints: `readOnlyHint: true`,
  `destructiveHint: false`, `idempotentHint: true`, and an accurate `openWorldHint` (`false` only
  for `provider_status` and `build_evidence_bundle`). The hints are explicit rather than relying on
  spec defaults and never vary by arguments.
- `web_search`'s description states that it returns source cards, never a synthesized answer, so an
  agent does not probe it for one.
- The post-dispatch selection sequence (RRF, conversion, domain filter,
  reranking, truncation) has one implementation in
  `src/meta/adapter/selection.rs`, shared by production and the offline
  candidate-snapshot benchmark. No ranking behaviour changed.
- Derived-intent reranking is applied on measured candidate-snapshot evidence
  (+0.136 recall@5, +0.176 nDCG@5, no regression).
- `brave` HTML scraping is default-routed: the shipped `default_providers` are
  `duckduckgo`, `brave`, and `yahoo`. `startpage` stays enabled and selectable
  but is no longer default-routed, because its upstream answers every
  non-browser request with an Anubis proof-of-work challenge.
- Fetch extraction is document-scoped: the page is extracted at the
  `[fetch].max_chars_cap` document budget and `max_chars` bounds only the
  returned text window. `document.document_truncated` is new and reports
  extraction stopping at the document budget; `document.text_truncated` now
  reports window clipping only. The derived extraction cache key is
  document-scoped for HTML, so callers with different windows share one entry
  (`renderer_version` 5).
- `web_fetch`, `batch_fetch`, and `research_search` replace the unreleased
  replay cursor with offset windows. `cursor` is removed and `offset`/`limit`
  select a half-open range over document characters, batch items, or non-empty
  result groups; `limit` defaults to the tool's window size and clamps to its
  ceiling. Addressed responses carry `text_from`/`text_to`/`text_total`/`doc_id`
  (`web_fetch`), `item_from`/`item_to`/`item_total` (`batch_fetch`), or
  `group_from` with `aggregate_scope`/`total_groups`/`returned_groups`
  (`research_search`), plus `next_offset` when more units remain and
  `focus_scope: "document"` for a focused addressed read. `next_cursor` and
  `cursor_status` are gone; `cursor_mismatch` is removed and `plan_mismatch` and
  `document_unavailable` are added.
- **PDF extraction and browser rendering ship in default builds.**
  `default = ["pdf", "browser"]`, so `[fetch].pdf_enabled` and
  `[fetch.browser].enabled` now default from the compiled-in feature state
  (`true` in a default build, `false` under `--no-default-features`) and
  `[fetch.browser].policy` defaults to `auto`. The configured policy is applied
  when the caller omits `render`; a per-call `render` overrides it. The default
  dependency graph reaches `reqwest` only transitively through `chromiumoxide`
  for loopback DevTools discovery; `src/` stays reqwest-free and `Cargo.toml`
  declares no direct dependency on it.
- **The shared browser has an enforced lifecycle.** `[fetch.browser].idle_timeout_ms`
  (default `90000`, minimum `5000`) closes the shared browser process after that
  idle interval with no render in flight, and `max_requests` (default `100`) is
  now enforced per session: reaching it closes the session and the next render
  relaunches. `provider_status.browser_capabilities.lifecycle` reports
  `resident`, `session_launches`, `renders`, `idle_teardowns`, and
  `session_cap_teardowns`, and is `null` when the feature is not compiled or
  browser rendering is disabled.
- **Browser failures are honest.** An explicit `render = "browser"` or
  `browser_profile` request returns `browser_not_compiled_in` when the feature is
  absent, `browser_disabled` when `[fetch.browser].enabled = false`, and
  `browser_unavailable` when no Chrome/Chromium is discovered, instead of
  silently performing an HTTP fetch. `render = "auto"` never errors: a page that
  warranted escalation but could not get it returns the HTTP document with the
  `browser_unavailable` structured warning and `browser_escalated: false`.
- **The Python wheel stays PDF-only.** `bindings/python/Cargo.toml` builds the
  crate with `default-features = false, features = ["pdf"]`, so the wheel carries
  PDF extraction and no browser rendering. Binary release assets are unchanged:
  seven binaries, seven checksums, and the same 19-file inventory.

### Fixed

- `fetch` now reports its accepted web and repo item shapes when an item carries a missing or
  unknown `type` tag, instead of a serde deserialization detail naming an internal Rust type. The
  accepted shapes, the existing per-field messages for a tagged item, and the advertised schema
  are unchanged.
- A checkout that is a linked git worktree now resolves its remote identity through the shared
  configuration named by the worktree's `commondir`, so `repo_fetch` with `prefer_local: true`
  returns the local copy instead of silently falling back to a remote fetch. When no local
  checkout matches, the remote result is still returned and the response states that the local
  copy was skipped and why.
- The unified `fetch` envelope charges a repo item for its readable text and bounded metadata
  instead of its whole serialized response. A repository file that `repo_fetch` returns at
  default settings is returnable through `fetch` at the default 50,000-character budget:
  oversized text is clipped with `truncated: true` before an item is omitted, and structural
  `document`/`lines` copies are not charged twice. An item that cannot fit even its locator
  and metadata is `ok: false` with `response: null`, `chars_returned: 0`, a
  `batch_total_budget_exhausted` error and warning, and it counts in `failed` and
  `telemetry.items_failed` instead of reporting an empty success. A fetch item missing a
  required locator field now names the field and the accepted shape instead of the
  untagged-enum deserialization message.
- Local `repo_search` admits a file only when the query, its path or file name, its content,
  or a requested symbol matches; source-role bonuses still rank candidates but no longer admit
  them, so a query that matches nothing in a non-empty workspace returns zero local cards with
  `local_search_completed_no_matches` instead of README inventory cards. A request that names
  a remote repository (`host`, `owner`, `repo`, `org`, or a resolved `repo:owner/name`
  token) adds local results only when `include_local: true` is explicit; an omitted value
  still includes them for unscoped requests, and `false` still suppresses them everywhere.
  `local_search_truncated` now means admitted matches were dropped or inventory truncation
  could have hidden a match, never candidate pruning alone.
- PDF pre-parse scanning resolves indirect `/Length` references from their object headers instead of refusing every filtered stream that uses them, so ordinary generated PDFs extract in default builds.
- `web_fetch` `render = "auto"` classifies JavaScript shells from document text rather than the sanitized framing text or the HTML source length, so escalation actually triggers on empty mount-point pages.


- `web_fetch` solves a published Anubis challenge when `[search.challenge]` is enabled and
  replays the request once with the pass cookie, returning the real document instead of the wall.
  Disabled, refused, or still-challenged pages keep the `fetch_challenge_page` marking.
- The Anubis solver now follows the published method registry (ADR-0010):
  `slow` is solved as the `fast` alias, `metarefresh` echoes the published
  token after the published wait, a non-empty `anubis_base_prefix` is honoured,
  an already-spent challenge is refused as `already spent`, and the expected
  `16^difficulty` cost is projected against `max_attempts` and the wall clock
  before any hashing. A published `redir` is accepted only when it is
  same-origin or a single-slash path, so the `preact` submission cannot send
  challenge cookies to a foreign origin.
- `web_fetch` recognises anti-bot challenge pages on the plain HTTP path
  (`fetch_challenge_page` plus `manual_interaction_required: true`) instead of
  returning an Anubis or ALTCHA wall as a short ordinary document, and
  `render: "auto"` now escalates those pages to the browser when one is
  available.
- `duckduckgo` skips sponsored containers (`result--ad`) instead of returning
  paid placements as organic results, and `startpage` classifies the Anubis
  challenge page (`#anubis_challenge`) as `blocked` instead of `parse_error`.
- The published crate and the Python sdist now carry every asset the library
  reads at compile time: the bundled knowledge-delta catalog and the
  release-target mirror were missing from `[package] include`, so `cargo
  package` verification and the extracted-sdist rebuild failed on a clean
  tarball. `packaging/check-packaged-assets.py` now compares
  `cargo package --list` against every `include_str!`/`include_bytes!` literal
  under `src/`.
- A challenge page served with a non-success status is classified as `blocked` instead
  of a transport failure. Brave answers its proof-of-work wall with HTTP 429 and an
  80 KiB challenge document; the engine previously reported `rate_limited` without
  reading the body. Every HTML engine now reads and classifies the body for any
  status, so the outcome names the challenge and the status, and a non-success
  body that matches no marker keeps `BadStatus`.
- A cold local `repo_search` no longer spends its whole request budget on the
  first inventory build: the scan deadline starts when that build finishes, and
  the build keeps its own 5-second git bound. A content-only query in a small
  checkout therefore returns its match on a loaded machine instead of an empty
  result labelled `local_search_timeout`. The second pass also skips its
  `git grep` hint when fewer than 32 candidates remain unscanned, since walking
  a small set costs less than one git spawn.

## [0.4.4] - 2026-10-19

### Added

- CodeGG-managed stdio requests can carry authenticated per-call local
  workspace scope for `repo_search`, `repo_fetch`, and `repo_map`. Each
  canonical root and indexing configuration gets an isolated bounded
  in-memory backend/inventory view. Invalid host metadata fails closed and
  never falls back to startup-configured roots; standalone requests without
  host metadata retain existing behavior.

### Fixed

- Local `repo_fetch` reads through the bounded descriptor-relative opener
  after path validation instead of reopening the canonical pathname. Local
  `repo_map` enrichment uses the same bounded safe reader for manifests,
  source files, and test files, and skips symlinked entries even when local
  search is configured to follow symlinks.

### Python distribution

- The native Python package was separately published to PyPI as
  `eggsearch==0.4.4` on 2026-10-28, with CPython 3.11–3.15 ABI3 wheels for
  Linux x86_64/aarch64, macOS x86_64/arm64, Windows x86_64, and experimental
  ARMv7 hard-float Linux.

## [0.4.3] - 2026-10-13

### Fixed

- `repo_search` in Mode Off now uses an explicit local-only dispatch authority.
  Provider engines, package-registry resolution, and package advisory lookup
  are skipped while configured local workspace search remains available.

- Error-query redaction no longer panics on ordinary compiler output. Local
  path matches were collected from an immutable snapshot but applied while
  indexing the mutating string, so every offset after the first replacement
  was stale and a second absolute path in the same message could slice out of
  bounds. Matches are now applied in a single cursor pass, which also keeps the
  URL guard reading the correct prefix so URLs later in the string survive
  redaction.
- A KEV lookup for a CVE that is *not* in the catalog no longer re-downloads
  the whole CISA catalog. The TTL freshness check was nested inside the
  cache-hit branch, so it only ran when the CVE was present; one
  `security_search` returning 20 vulnerabilities could fire 20 full catalog
  fetches inside a single tool call.
- `batch_fetch` returns results in input order. Skipped items were pushed
  during the spawn loop while wave results were appended after the `JoinSet`
  drained, which reversed the vector whenever the total character budget
  skipped an item, and mis-attributed every `focused_*` and `cache_*`
  telemetry counter to the wrong item.
- `detect_structured_conflicts` groups repositories in a `BTreeMap`, so the
  conflicts that survive the 20-entry cap no longer depend on `HashMap`
  iteration order and repeated identical calls return identical payloads.
- The `web_search` attempts ledger is emitted in `queried_ids` order instead
  of `JoinSet` completion order, matching the existing `providers_failed`
  handling, so `retrieval_summary.dimensions` is stable across runs with
  identical inputs and outcomes.
- Browser rendering is bounded. `[fetch.browser].global_concurrency` gates a
  process-wide semaphore and `OriginController::acquire_browser` caps
  concurrent renders per origin (sized by the tighter of
  `origin_browser_concurrency` and `browser.per_origin_concurrency`), acquired
  in `run_browser_fetch` before a browser is launched. Browser escalation runs
  before the direct-fetch retry loop, so concurrent `web_fetch` calls
  previously launched one Chromium each with no cap.
- `repo_map` hides `providers` from its advertised schema like the other three
  tools, and rejects a non-empty value instead of ignoring it. An agent
  targeting a self-hosted forge silently received another host's tree.
- PDF page specifications are deduplicated through a set rather than a linear
  `Vec::contains` scan, so a spec with many tokens no longer costs quadratic
  time on the async runtime thread before `max_pages` rejects it.
- `date_range_unenforced`, `language_unenforced`, `region_unenforced`, and
  `domain_filters_local` are now registered warning codes. The adapter
  emitted all four, but they fell through to `unknown_warning`, so agents
  could not distinguish "no provider enforces this" from an unclassified
  warning.
- `Config::save` writes atomically (staged temp file, then renamed) like every
  other config-writing path in the crate, so a crash mid-write cannot leave a
  truncated TOML file that fails to parse on the next start.
- The dependency finding-budget diagnostic is appended after the diagnostic
  count cap, so the note explaining *why* findings are missing is no longer
  the tail that `truncate` drops.
- `OriginPolicy`'s write-only `next_allowed_at` field is gone. Backoff delay
  was carried by the returned `OriginBackoffDecision` the caller sleeps on,
  so the field enforced nothing while reading like a cool-off gate.
- The invalid-`mode` repair hint names the rejected value once. A
  `.replace("invalid", mode)` over a literal containing `invalid` twice
  produced `"fancy mode 'fancy'"` for `mode: "fancy"`, asserting the rejected
  value was valid.
- `web_fetch` distinguishes a failed conditional revalidation from a non-304
  response. The error was discarded and the same origin was immediately
  re-requested unconditionally, amplifying the load a backoff was avoiding;
  the tool now serves the cached response and names the cause.
- U+061C (Arabic Letter Mark) is treated as unsafe by `strip_control_chars`
  and as evasive by the injection-marker scanner. It is `Bidi_Control` and
  directionally forceful but sat outside every range the other arms cover.
- Evidence-bundle text clipped to the remaining character budget is marked
  `truncated`. The `remaining == 0` branch already set the flag; the
  `remaining > 0` branch truncated the text and left it `false`, so consumers
  treated clipped text as verbatim evidence.
- A `date_range` with an empty bound now falls through to the relative
  `freshness` window in `exa` and `brave_api` instead of returning no date
  constraint at all.
- Cross-origin redirect chains no longer deadlock: the fetch loop holds at most
  one origin permit (the origin currently being contacted) instead of one per
  hop, and `OriginController::acquire_bounded` puts a deadline under the
  acquire so a limiter can never outlive the request budget. A chain that
  revisited a single cross-origin host consumed the whole per-origin semaphore
  (`http_concurrency` 2 by default) and blocked forever.
- `semantic_scholar` is no longer built twice when it is enabled in both
  `[search].providers` and `[search.api.semantic_scholar]`; the API-section
  entry now replaces the provider-section entry, as `sourcegraph` already did.
  Double registration queried the provider twice and double-weighted it in RRF.
- Disjoint advisory affected windows are no longer collapsed into one
  unsatisfiable intersection: `extract_advisory_ranges` emits one
  `AdvisoryRange` per window (combined as a union by `RangeMatch::combine`),
  and the OSV converter pairs each `introduced`…`fixed`/`limit` window into a
  single expression. A version inside a second window was previously reported
  `NotAffected`.
- The exact-fixed-version rule works for OSV data: `fixed_versions` is now
  sourced from `patched_versions` (bare versions) instead of `patched_ranges`
  (expressions such as `"<1.2.3"`), which could never compare equal to a
  version.
- `nvd` no longer advertises native freshness it does not enforce: the
  `keywordSearch` request carries no date parameter, so `supports_freshness`
  is `false` and the claim is locked by `provider_capability_contract`.
- A credential environment variable that is set but empty is reported as
  missing rather than configured, in `doctor` and in the adapter's
  configured-provider map, matching every other credential path.
- `package_resolver` reads registry responses through the shared bounded
  reader (`read_bounded_body`) instead of nine unbounded `.json()` calls.
- Non-hex credentials (`sk-…`, `ghp_…`, JWTs, `Authorization: Bearer …`) are
  redacted from provider-facing error queries, and URLs in error text are no
  longer mangled into a bare basename by the local-path redactor.
- `TruncationEvidence::LimitReachedUnknown` now fires when the provider fills
  the candidate budget (the exact-fit case where more results may exist), not
  only when it over-delivers.
- Repo reranking uses the shared total-ordering score comparator, so absent or
  non-finite scores cannot tie arbitrarily and break deterministic ordering.
- CSV/TSV rendering no longer overstates the row count at the 100-row cap, and
  counts tab-separated columns correctly (the TSV fixture now contains tabs).

## [0.4.2] - 2026-10-06

### Changed

- Release production is now owned by Eggpack. The seven public target
  names are unchanged, but a staged release now carries three additional
  producer-evidence assets alongside the historical 16: `release-manifest.json`
  (final-bytes evidence for the exact staged bytes), `install-exact.sh`, and
  `install-exact.ps1` (exact-release bootstraps rendered from the release
  manifest). The public friendly install surface is still `install.sh` /
  `install.ps1`; `releases/latest/download/install.sh` is unchanged.
- Draft staging is now fail-closed instead of clobbering: an absent asset is
  uploaded, a byte-identical asset is reused, and a differing or unexpected
  remote asset refuses the run. Published releases are never overwritten and
  no workflow publishes the GitHub Release; that remains a manual step.
- The Linux GNU binaries are now cross-built with Zig 0.14.1 and
  cargo-zigbuild 0.23.3 (previously Zig 0.13.0 / cargo-zigbuild 0.20.1).
  The documented glibc 2.17 floor is unchanged and is re-proven per target on
  the exact bytes before staging.
- ARMv7 keeps its runtime proof through a required product-owned validator
  that executes the candidate under a digest-pinned ARMv7 runtime; a failure
  there fails the whole release.

### Fixed

### Fixed

- Cross-origin redirect chains no longer deadlock: the fetch loop holds at most
  one origin permit (the origin currently being contacted) instead of one per
  hop, and `OriginController::acquire_bounded` puts a deadline under the
  acquire so a limiter can never outlive the request budget. A chain that
  revisited a single cross-origin host consumed the whole per-origin semaphore
  (`http_concurrency` 2 by default) and blocked forever.
- `semantic_scholar` is no longer built twice when it is enabled in both
  `[search].providers` and `[search.api.semantic_scholar]`; the API-section
  entry now replaces the provider-section entry, as `sourcegraph` already did.
  Double registration queried the provider twice and double-weighted it in RRF.
- Disjoint advisory affected windows are no longer collapsed into one
  unsatisfiable intersection: `extract_advisory_ranges` emits one
  `AdvisoryRange` per window (combined as a union by `RangeMatch::combine`),
  and the OSV converter pairs each `introduced`…`fixed`/`limit` window into a
  single expression. A version inside a second window was previously reported
  `NotAffected`.
- The exact-fixed-version rule works for OSV data: `fixed_versions` is now
  sourced from `patched_versions` (bare versions) instead of `patched_ranges`
  (expressions such as `"<1.2.3"`), which could never compare equal to a
  version.
- `nvd` no longer advertises native freshness it does not enforce: the
  `keywordSearch` request carries no date parameter, so `supports_freshness`
  is `false` and the claim is locked by `provider_capability_contract`.
- A credential environment variable that is set but empty is reported as
  missing rather than configured, in `doctor` and in the adapter's
  configured-provider map, matching every other credential path.
- `package_resolver` reads registry responses through the shared bounded
  reader (`read_bounded_body`) instead of nine unbounded `.json()` calls.
- Non-hex credentials (`sk-…`, `ghp_…`, JWTs, `Authorization: Bearer …`) are
  redacted from provider-facing error queries, and URLs in error text are no
  longer mangled into a bare basename by the local-path redactor.
- `TruncationEvidence::LimitReachedUnknown` now fires when the provider fills
  the candidate budget (the exact-fit case where more results may exist), not
  only when it over-delivers.
- Repo reranking uses the shared total-ordering score comparator, so absent or
  non-finite scores cannot tie arbitrarily and break deterministic ordering.
- CSV/TSV rendering no longer overstates the row count at the 100-row cap, and
  counts tab-separated columns correctly (the TSV fixture now contains tabs).

## [0.4.1] - 2026-10-02

### Fixed

- Repaired the release-workflow provenance-attestation step (`actions/attest`
  v3 to v4 SLSA-provenance mode with the documented `artifact-metadata: write`
  permission) that blocked binary publication of 0.4.0. The 0.4.0 CodeGG
  parity surface ships complete in this release; `v0.4.0` remains crate+tag
  only and is never revisited.

## [0.4.0] - 2026-10-02

### Changed

- Raised the minimum supported Rust version from 1.88 to 1.89.
- Consolidated all eggsearch-owned outbound HTTP behind `eggfetch-core`
  0.2.0 (`standard-http1` + `advanced-routing` + `redirects` + `tls-rustls`
  + `json` + `compression-gzip` + `compression-brotli`) and removed the
  direct `reqwest` dependency. The shared provider client, the single shared
  fetch client with per-hop pinned resolved routing, the updater, and the
  health probes use explicit total deadlines covering body streaming;
  `OriginController` remains the only retry/circuit authority. rmcp keeps
  its transitive reqwest-backed Streamable HTTP client transport.
  HTML scrape engines use automatic gzip/Brotli decompression.

### Added

- Opt-in credentialed general-search providers `serpapi` and `kagi`, both
  behind the existing `MetadataSearchAdapter` and outside `default_providers`.
  `serpapi` implements the current documented Google Search API contract with
  `engine=google` pinned explicitly, safe-search (`safe`), language (`hl`), and
  region (`gl`) mapped natively, and no extra SERP vertical, experimental mode,
  or guessed `tbs` value ever requested; the result budget is enforced by
  bounded local truncation because the engine documents no result-count
  parameter, and the query-parameter credential is attached only after the
  endpoint is accepted so it can never appear in an error string. `kagi`
  implements the current Search API v1 contract (`POST /api/v1/search`,
  `Authorization: Bearer`, `workflow: "search"`, only `data.search` parsed) with
  safe-search, freshness/date-range, region, domain filters, and result
  timestamps mapped natively; billed `extract`, account personalization, and the
  legacy v0 endpoint are never used, and quota responses are terminal
  provider-scoped failures with no retry. Kagi's API terms are compatible with a
  local, user-operated integration using the operator's own key, and that
  compatibility is enforced by not caching results and never amplifying a rate
  limit.
- Keyless source-specific search providers `wikipedia`, `arxiv`, `pubmed`,
  `hn_algolia`, and `github_repositories`, all behind the existing
  `MetadataSearchAdapter` and outside `default_providers` (provider inventory
  37 -> 42). arXiv Atom responses are parsed with the existing `quick-xml`
  reader and every call passes through one process-wide pacing gate that
  enforces the upstream "one request every three seconds, single connection"
  policy even under concurrency. `pubmed` and `github_repositories` accept
  optional operator keys (`NCBI_API_KEY`, `GITHUB_TOKEN`) that only raise
  upstream limits, and PubMed identifies itself truthfully as `eggsearch`
  with an optional `NCBI_API_EMAIL` contact identity rather than a fabricated
  address. `ProviderKind::StructuredApi` was added additively for the arXiv
  Atom contract; existing `provider_status.kind` wire values are unchanged.
- First binary-enabled release hardening: non-publishing seven-target
  qualification, exact release asset validation, installer contract tests, and
  release-tree preflight diagnostics.
- **CodeGG external-search parity contract, frozen for 0.4.0.** The provider
  inventory is 44 and every legacy CodeGG external-search hint now has either an
  exact eggsearch mapping or an explicit non-migration disposition.
  `docs/codegg-integration.md` and `architecture/codegg-contract.md` carry a
  *Downstream Retirement Contract* that a retiring harness can act on without
  reading eggsearch source: the migration matrix with its disposition classes
  (`routing` / `exact` / `renamed` / `equivalent` / `capability` / `retired`),
  the minimum qualifying version, the `provider_status` expectations, the
  explicit-provider failure semantics, and the prerequisites for removing
  `backend="builtin"` and `fallback_to_builtin`. CodeGG native wrappers remain
  the model-facing API; the stable surface is still exactly ten MCP tools, and
  no harness-specific field is added to the request or response schema.
  - `wikipedia`, `arxiv`, `pubmed`, `hn_algolia`, and `github_repositories`
    preserve the corresponding legacy sources; the legacy `github` repository
    hint maps to the renamed `github_repositories` id.
  - `serpapi` and `kagi` are preserved. Kagi is an **equivalent**, not an
    exact, mapping: eggsearch uses the current Search API v1 contract and the
    deprecated v0 endpoint is never used, so v0 field parity must not be
    assumed.
  - `google_news` is **retired with no replacement provider**. No current
    documented Google News search/RSS contract exists that eggsearch will
    import, so no provider id stands behind the hint and silent remapping to an
    unrelated news engine is forbidden. The news capability is preserved by
    `intent: "news"` on the providers that truthfully advertise native news
    support (`brave_api`, `tavily`), with an explicit `providers` array when
    source control is required.

### Fixed

- Loopback health probes and MCP HTTP integration verification now enforce
  their byte caps while streaming, so `Content-Length`-less (chunked) bodies
  are rejected instead of being buffered in full before the size check.
- Evidence-bundle fetch linking matches URLs by canonical form, so scheme and
  host stay case-insensitive while the path and query remain case-sensitive
  (`/A` and `/a` are no longer linked as the same resource). Repo locators
  compare `CodeHost` values directly instead of their `Debug` rendering.
- Intent/freshness reranking carries the documented `(score, title, url)`
  tiebreak explicitly, and non-finite scores rank last instead of collapsing
  into ties, keeping ranking order deterministic.
- An explicitly requested provider is never silently dropped. A provider that
  is known, enabled, and configured but has no engine in this build is now
  rejected with a typed `not_built` error instead of returning a successful
  response that claimed the provider had been queried while querying nothing.
  A required-credential provider whose environment variable is unset or empty
  is now reported as `missing_api_key` **naming the variable to populate**,
  rather than as a disabled provider whose suggested repair (a
  `[search.providers]` boolean) has no effect for API-key providers. The
  non-strict routing path now records a typed skip with `partial` set instead of
  accepting unroutable ids in silence.
- An all-selected-providers-failed search now reports the stable
  `upstream_failed` code instead of `internal_error`, which
  `docs/tool-matrix.md` reserves for genuine server faults.

## [0.3.9] - 2026-09-11

### Added

- Hardened the first binary-enabled release pipeline with qualification mode,
  exact target and asset contract checks, and deterministic installer tests.

- Binary-first release artifacts, checksums, and bootstrap installers for supported desktop and SBC targets.
- Binary-first `eggsearch update` and `update --check` commands. Updates use
  crates.io stable metadata, exact GitHub release assets, bounded SHA-256 and
  candidate identity verification, and exact-version Cargo fallback only for
  unsupported hosts or confirmed asset 404 responses.
- Persistent loopback-only Streamable HTTP MCP via `eggsearch mcp serve`, with
  typed bind/path options, rmcp 3.2.0 transport support, bounded `/healthz`
  readiness, request hardening, graceful shutdown, shared stdio/HTTP service
  construction, and native release smoke coverage.
- Persistent startup supervision via `startup install|instructions|status|uninstall`,
  `croncheck`, and `restart`. Auto selection covers active systemd, macOS
  launchd, Windows SCM, and cron fallback; manager definitions share one
  canonical runtime command, cron uses an identity-safe PID control seam, and
  updates restart only a previously healthy managed service.
- Agent/IDE integration via `eggsearch integrate` for CodeGG, Zed, Codex,
  Claude Code, VS Code, Cursor, and OpenCode. Registrations render by default,
  apply only with `--apply`, preserve unrelated settings, create backups for
  direct JSON edits, and verify MCP initialize plus the required tool set.

## [0.3.8] - 2026-09-04

### Added

- **Tavily search provider and workstream closure (phase 5).** Opt-in `tavily` engine (`POST https://api.tavily.com/search`, `Authorization: Bearer TAVILY_API_KEY`) using the provider-neutral request/evidence model. Stable `search_depth=basic` with `chunks_per_source` 1-3 derived from `excerpt_count`; native `topic` news routing, `time_range`/`start_date`/`end_date`, strict `include_domains`/`exclude_domains` (`include_domains_mode=filter`), `country` (ISO-to-name mapping, general topic only), `language` with `filter_by_language=true`, and boolean `safe_search` (`Off -> false`, `Moderate|Strict -> true` with `Strict` documented as approximate). Source `content` split on `[...]` into bounded `ProviderSnippet` excerpts with first chunk as snippet; `include_answer`, `include_raw_content`, `include_images`, and `auto_parameters` always false. No result timestamps claimed. Missing credentials stay provider-local; defaults/keyless baseline and MCP tool count unchanged. New `tests/tavily.rs` and `tests/phase5_closure.rs` suites (constraint matrix, determinism/budget, trust, CodeGG compatibility); docs, `architecture/` deep dives, skills, and provider inventories updated. Deferred extensions recorded as insufficient demonstrated need (no `site_map` tool, no Firecrawl Research Index integration).
- **Exa semantic search provider (phase 4).** Opt-in `exa` engine (`POST https://api.exa.ai/search`, `x-api-key: EXA_API_KEY`) for semantic/neural discovery alongside the HTML/SERP sources. Native `freshness`/exact date-range mapping to `startPublishedDate`/`endPublishedDate` (UTC day boundaries for exact ranges; UTC lower bound with omitted end for relative windows), native `includeDomains`/`excludeDomains`, and parseable `publishedDate` timestamps feeding freshness reranking. `contents: { highlights: true }` is sent only on `excerpt_count` demand; `highlights`/`highlightScores` become bounded `ProviderHighlight` excerpts with provider-local scores. Summaries, output schemas, system prompts, full text, subpages, and live crawl are never requested. Missing/invalid credentials stay provider-local; defaults/keyless baseline unchanged. New `tests/exa.rs` suite; docs (`provider-setup`, `config`, `agent-workflows`, `tool-matrix`, `safety`), `architecture/` deep dives, skills, and provider inventories updated.
- **Extractive evidence and fetch controls (phase 2).** `web_search` accepts opt-in `excerpt_count` (0-3); cards carry bounded source-derived `excerpts` (3 per card, 500 chars each, 1,200 total) merged deterministically across providers and sanitized through the trust pipeline, plus a generic `published_at` timestamp that feeds freshness reranking. Brave Search API sends `extra_snippets=true` only on excerpt demand and preserves parseable `age` timestamps. `web_fetch` gains deterministic query-focused `focus` reads (lexical chunk ranking, no extra traversal, additive output) and agent-visible cache controls (`cache_policy`, per-item on `batch_fetch`, plus tightening-only `max_cache_age_seconds`). HTTP 304 is now handled as revalidation rather than a redirect error in conditional fetches, and batch cache stores record `fetched_at` so batch hits work. New `tests/phase2_extract_fetch.rs` suite; docs (`tool-matrix`, `safety`, `provider-setup`, `agent-workflows`), `architecture/` deep dives, skills, and the CodeGG contract updated.

### Changed

- **Architecture docs consolidated into a single location.** All deep dives now live in `architecture/`; the seven unique cross-cutting documents (`codegg-contract.md`, `config.md`, `evidence-workflow.md`, `hardening.md`, `local-workspace.md`, `research.md`, `security.md`) moved from `docs/architecture/`, and eight stale duplicate copies (`overview`, `core`, `meta`, `engines`, `fetch`, `mcp`, `testing`, `commands`) were removed. `docs/architecture/` no longer exists. README and in-doc links updated; `tests/docs_keyless_contract.rs` reads the new path; `Cargo.toml` ships `architecture/**/*.md`.
- **AGENTS.md restructured as an index** into the `architecture/` deep dives with a topic-to-file table; provider-model wording corrected (33 vendored engine structs covering 34 registered provider IDs); exact verified test counts recorded (4,774 passed / 21 ignored with `--all-features`; 4,545 with `--features mock`).
- **Skills refreshed** (`skills/` canonical): architecture skill provider/profile lists corrected and deep-dive index added; dev skill gains `make bench-check`, non-exhaustive-test-table note, and fuzz-target count; release skill Makefile table gains `bench-check`; MCP skill points at the stable response contract.
- **`plans/` removed.** All ~100 phase/milestone/closure planning documents described work shipped through 0.3.7; history preserves them.
- **Docs accuracy fixes.** `docs/test-inventory.md` refreshed against a clean `--all-features` run (per-suite counts corrected, suite-group headers fixed); `docs/provider-setup.md` category count corrected to eight; stale `docs/architecture/` link targets repointed at `architecture/`.

## [0.3.7] - 2026-08-19

### Changed

- **README trimmed and detail offloaded to docs.** README reduced from 137 to 78 lines. PDF extraction, browser rendering, and browser profiles sections moved to new `docs/features.md`. README now links to individual docs for in-depth coverage. All links use relative paths for crates.io compatibility.

## [0.3.6] - 2026-08-15

## [0.3.5] - 2026-07-08

### Fixed

- **Fetch SSRF: `192.0.0.0/24` overblocking corrected.** The `is_blocked_v4` predicate previously blocked all of `192.0.0.0/16` instead of only the documented `192.0.0.0/24` IETF protocol assignment range. The fix adds an `o[2] == 0` check so only `192.0.0.0/24` and `192.0.2.0/24` (TEST-NET-1) are blocked; `192.0.3.1` and other routable addresses in the range are now correctly allowed. (`src/fetch/limits.rs`)
- **Fetch SSRF: removed dead `ipv4_to_u32` and `ipv4_in_cidr` helpers.** These unused private functions were marked `#[allow(dead_code)]` in the address-blocking predicate. Removed for clarity in a security-sensitive code path. (`src/fetch/limits.rs`)
- **Fetch SSRF: exact IPv4 and IPv6 boundary tests.** Added 3 new test sections (n1-n3 for IPv4, o1-o2 for IPv6) covering blocked and allowed addresses at every range boundary. Tests are offline and deterministic. (`tests/fetch_safety.rs`)
- **Rustdoc: fixed private-item link in `provider_diagnostics`.** Replaced a doc link to private `MAX_ERROR_MESSAGE_LEN` with its literal value (`512 chars`) to pass `rustdoc` warnings-as-errors. (`src/meta/provider_diagnostics.rs`)
- **Docs: fixed engine count** in `docs/architecture/meta.md` from 38 to 35 (matching actual vendored engine count).
- **Docs: fixed `health_view` scope description** in `docs/provider-setup.md` — health data is a top-level `health_views` map, not nested per provider.
- **Docs: fixed `skip_code` casing** in `docs/provider-setup.md` — `CooldownActive` corrected to `cooldown_active` to match serialized form.
- **Docs: added `quality_metadata`** to `provider_status` output descriptions in `docs/tool-matrix.md` and `docs/config.md`.
- **Clippy: fixed uninlined format args** in `src/meta/repo_mapper.rs:352` — `format!("{:?}", dir_kind)` changed to `format!("{dir_kind:?}")`.

### Changed

- **Architecture docs: SSRF description updated.** `docs/architecture/fetch.md` now references RFC 1918/6890, loopback, link-local, multicast, documentation ranges, and IPv6 equivalents with a cross-link to `docs/safety.md`, replacing the older narrower shorthand. (`docs/architecture/fetch.md`)

## [0.3.4] - 2026-07-03

### Fixed

- **CI: `web_fetch_structured_warnings_present` test no longer hits external endpoint.** The test now uses `httpmock::MockServer` instead of `httpbin.org`, eliminating 503 failures that blocked CI. (`src/mcp/tools.rs`)
- **CI: `cargo fmt` applied to all test files.** Many test files had formatting inconsistencies that failed `cargo fmt --check` in CI. (`tests/integration.rs`, `tests/schema_identity_registry.rs`, `tests/fetch_safety.rs`, `tests/security_applicability_corpus.rs`, `tests/security_applicability_phase8.rs`, `tests/research_evidence_corpus.rs`, `tests/recipes_next_actions.rs`, `tests/evidence_bundle_handoff.rs`)
- **API-only live mode now requires configured providers.** Config validation now checks that at least one API provider has a resolvable `api_key_env` environment variable, not just `enabled = true`. Deployments with all scrape providers disabled and only unconfigured API providers are now correctly rejected. (`src/core/config.rs`)
- **Fetch-layer warnings no longer misclassify as provider failure.** Unrecognized fetch warning strings now map to the new `FetchWarning` code instead of `ProviderFailed`. Unrecognized search warnings map to `UnknownWarning` instead of `ProviderFailed`. Recognized provider failure patterns (`[timeout]`, `[rate_limited]`) still map to the correct provider-specific codes. (`src/core/warning.rs`)
- **Dispatch executor preserves scheduling priority order.** The bounded parallel dispatcher now uses `Vec::remove()` instead of `swap_remove()` when starting pending jobs, preventing incidental queue reordering. Scheduling respects sorted priority except for intentional provider-capacity bypass. (`src/meta/dispatch.rs`)
- **Deterministic identity uses FNV-1a 64-bit instead of `DefaultHasher`.** Public stable IDs now use an explicit, documented FNV-1a 64-bit hash with a versioned input prefix (`eggsearch-id-v1\0`), removing dependency on stdlib hasher internals. Golden tests protect stable outputs. (`src/core/identity.rs`, `src/core/evidence_bundle.rs`)
- **Documentation examples validated against real MCP schemas.** Fixed `repo_search` examples that used nonexistent `intent` field, `research_search` examples with nonexistent `include_benchmarks` field, and `research_domain` values using PascalCase instead of snake_case. Added deserialization tests to prevent future schema drift. (`docs/agent-workflows.md`, `src/mcp/tools.rs`)
- **Critical: inverted `>=` in security applicability range evaluation.** The legacy `advisory_range::evaluate_range()` accepted versions *below* the floor for `>= X` clauses, producing false `affected` verdicts and false-negative `not_affected` verdicts. The corrected evaluator now uses the tri-state `RangeMatch` (`Affected | NotAffected | Unknown`) and exposes `evaluate_clause()` and `evaluate_range_expression()` as the public API. The legacy `(bool, reasons)` `version_in_ranges()` form is preserved for backward compatibility. (`src/meta/advisory_range.rs`)
- **Security applicability now preserves `Unknown` vs `NotAffected`.** A new internal `RangeMatch::combine()` collapses `NotAffected` to `Unknown` only when another range could not be evaluated, eliminating the silent false-negative path where unparseable range syntax was treated as `not_affected`. The `security_search` MCP tool now maps through the tri-state result so `applicability[].status` reflects `unknown` honestly. (`src/core/security_applicability.rs`, `src/meta/security_search.rs`)
- `version_compare::evaluate_semver_range` no longer treats an empty range string as `Some(true)`; empty input is now `None` (unknown) so callers don't silently accept degenerate ranges.
- `parse_requirements_txt` no longer extracts `>=`-style ranges as installed versions; only `==` pinned versions are kept, so version ranges are not treated as exact installed versions.
- `.github/workflows/ci.yml` adds `--locked` to the test and publish-check jobs (Cargo.lock is committed), grants minimal `contents: read` permissions, and documents its introduction.
- `web_fetch` now validates `timeout_ms > 0` and rejects zero with a clear error. (`src/mcp/tools.rs`)
- `security_search` provider routing now correctly respects profile-level provider selection. (`src/mcp/tools.rs`)

### Added

- **Deterministic cross-tool identity model** (`src/core/identity.rs`): canonical key structs (`SourceKey`, `FetchKey`, `SuggestedFetchKey`, `BatchFetchKey`) and deterministic ID generation functions (`compute_source_id`, `compute_fetch_id`, `compute_suggested_fetch_id`, `compute_batch_fetch_id`) using FNV-1a 64-bit with a versioned input prefix (`eggsearch-id-v1\0`). All tool output types now carry a `stable_id: Option<String>` field for deduplication and cross-referencing across tools. `SourceCard.stable_id` is populated in the adapter; fetch/suggested/batch IDs are populated at construction sites. Evidence bundle builder now delegates to the canonical identity functions. Backward compatible — the existing random UUID `id` field is preserved on `SourceCard`.
- **Code-aware fetch and repo evidence enhancements** (phase 6): `SourceRole` expanded with `Manifest`, `Lockfile`, `SecurityPolicy`, `Ci`, `Generated`, `Vendor` variants for finer-grained file classification. `CodeEvidence` gains `imports` field for top-level import extraction. New `CodeContext` type (`src/core/code_context.rs`) provides lightweight line-oriented extraction of imports and enclosing symbols for Rust, Python, TypeScript/JavaScript, and Go. `repo_fetch` responses now include `code_context` when fetching source files. Suggested fetches now include complementary hints (test files, examples, manifests) for implementation results. Evidence bundles detect missing complementary evidence (tests, examples, manifests, changelogs, security policies) as structured gaps.
- **Gitea/Forgejo configured-host wiring audit**: end-to-end audit with 16 new tests covering unconfigured-host fallback (`web_fetch` does not rewrite arbitrary Gitea-like URLs), configured-host URL construction (`repo_fetch` builds correct browser and raw URLs from `base_url`), Codeberg regression (still rewrites), and capability-flag conservatism (no `tree API` or `repo_map` overclaim).
- **OSV/RustSec affected/fixed range fixtures**: 7 new tests in `advisory_range.rs` covering introduced/fixed events, explicit affected version lists, RustSec patched/unaffected ranges, and unsupported `GIT` range forms.
- **Dependency parser malformed-input audit**: 9 new tests covering invalid lockfile JSON, broken XML, missing versions, YAML workflow `uses:` validation, and Dockerfile variable tags. Plus 3 confidence-semantics tests (`lockfile_yields_high_confidence`, `manifest_yields_high_confidence`, `version_range_not_treated_as_installed`).
- **`assess_version_applicability` regression suite**: `tests/security_applicability_regression.rs` with 19 tests directly exercising the tri-state evaluator to lock in the inverted-`>=` fix and the conservative `Unknown` collapse rules. Plus 5 corpus scenario stubs under `tests/corpus/scenarios/`.
- `tests/security_applicability_regression.rs` covers 19 boundary cases including operator-by-operator `>=`, `>`, `<=`, `<`, `=`, comma-separated intersections, known-then-unknown clause ordering, mixed multi-range outcomes, and the inverted-`>=` regression.
- **Neutral fallback warning codes** (`src/core/warning.rs`): `FetchWarning` for unrecognized fetch-layer warnings and `UnknownWarning` for unrecognized search warnings, replacing incorrect `ProviderFailed` fallback classification. Total warning codes: 58.
- **Refactored MCP argument parsing** (`src/mcp/tools.rs`): extracted `parse_code_host_arg()`, `parse_symbol_kind_arg()`, and `workspace_relative_path_arg()` helpers for cleaner code-host and workspace-host argument handling.

### Changed

- `src/meta/package_resolver.rs` module header now lists all 10 supported ecosystems (CratesIo, PyPI, npm, Go, Maven, NuGet, RubyGems, Packagist, OCI, GitHub Actions) and clarifies that resolution is metadata-only — no dependency solving, no artifact downloading. OCI/GitHub Actions are documented as exact-match only.
- `repo_search` tool description in `src/mcp/tools.rs` lists all 10 package ecosystems (previously only crates.io/PyPI/npm).
- MCP server instructions updated to document workspace host mode for `repo_fetch` (`src/mcp/server.rs`).
- `repo_fetch` documentation updated for workspace host mode (`docs/tool-matrix.md`).

## [0.3.3] - 2026-06-30

### Added

- `research_search` MCP tool for research-oriented multi-source evidence discovery with grouped source-card bundles, subquery transparency, evidence-quality classification, workflow scaffolding, and domain-diverse suggested fetches.
- `security_search` MCP tool for security-oriented retrieval with normalized vulnerability metadata, OSV native lookups, KEV outcome warnings, CWE parsing, source-quality tiering, defensive guidance, and grouped source cards.
- `repo_search` MCP tool for structured repository evidence discovery, search profiles, package-aware query planning, exact-error mode, grouped result bundles, suggested fetches, local workspace integration, and provider-selection telemetry.
- `repo_fetch` and `batch_fetch` MCP tools for bounded repository file retrieval and bounded multi-item fetches over explicit URLs or structured repo locators.
- Structured `web_fetch` document model with HTML blocks, Markdown rendering, code/diff/plain-text renderers, content-type detection, link classification, code-host fetch transforms, and opt-in PDF text extraction behind the `pdf` feature.
- Result-quality metadata on `SourceCard`, group quality summaries, and repo-search uncertainty summaries.
- `provider_status` capability discovery metadata: `server_capabilities`, `tool_capabilities`, `code_hosts`, and `quality_metadata`.
- Stable advisory warning prefixes for capability limits, security context, KEV outcomes, profile degradation, deadline interruptions, and local fetch constraints.
- Bounded parallel subquery dispatch for `repo_search`, `security_search`, and `research_search`. Each (subquery, provider) pair is a dispatch job sorted by priority and executed concurrently with per-provider concurrency limits (`max_concurrent_per_provider`, default 2). Results are sorted deterministically before aggregation. New module: `src/meta/dispatch.rs`.
- `security_search` now uses the parallel dispatcher with security-specific priority levels (advisory > vendor > defensive) instead of a single sequential web search.
- Partial provider failure accounting: a provider is only reported as failed if all its jobs fail; mixed success/failure is reported as a warning instead.
- Config fields `[search].multiquery_concurrency` (default 8) and `[search].multiquery_provider_concurrency` (default 2) for tuning parallel dispatch limits.

### Changed

- Provider capability flags now reflect what adapters actually forward rather than all features an upstream API may support.
- Intent/freshness reranking uses a bounded candidate pool larger than the final requested result count, while preserving generic-search behavior.
- Repo, research, and security grouped responses share grouping/truncation/quality-summary behavior.
- `repo_search` and `research_search` use a single request-level timeout instead of multiplying per-subquery timeouts.
- Security search orchestration, grouping, and suggested-fetch logic are split into dedicated `meta` modules for maintainability.
- README examples and capability documentation were refreshed for the current eight-tool MCP surface.
- Lockfile updated from `quinn-proto` 0.11.14 to 0.11.15 to address RUSTSEC-2026-0185.

### Fixed

- Exact-error redaction now applies consistently to provider-facing exact phrases as well as normalized query text.
- UTF-8-safe snippet truncation in `github_issues` and `github_releases` prevents panics on multibyte text.
- `MockEngine::search` now respects the requested `max_results`, preserving coverage for candidate-pool regressions.
- `candidate_pool_size` is config-aware and cannot panic when the effective result count exceeds the cap.
- Repo grouping no longer misclassifies filenames such as `contest.rs` as tests.
- Security grouping avoids false positives for short exploit markers such as `poc` and truncates consistently at `max_per_group = 0`.
- `web_fetch` JSON now includes `links_seen`, `links_truncated`, `trust_markers`, and `document` where applicable.
- PDF `metadata_only` no longer leaks body content, and PDF document metadata reports real fetch context.
- HTML outline entries are pruned after truncation, and sparse `main`/`article` roots fall back to `body`.
- Code, diff, and plain-text renderers enforce hard character bounds for oversized lines or paragraphs.
- README `batch_fetch` examples now use the tagged item schema accepted by the MCP tool, and `provider_status` docs include the current batch capability fields.

## [0.3.2] - 2026-06-07

### Changed
- Documentation cleanup pass before Codegg integration:
  - README: added "Search and fetch workflow" section distinguishing `web_search` (discovery) from `web_fetch` (explicit URL)
  - README: clarified `default_max_results` / `max_results_cap` / per-request `max_results` relationship and legacy `max_results` alias
  - README: tightened SSRF/DNS-rebinding claims; no longer claims "complete DNS-rebinding defense"
  - README: restructured "Search Engines" section to distinguish known IDs, enabled providers, and default providers; added build conditions for `searxng` and `brave_api`
  - `web_search` tool description now lists `brave_api` and marks `safe_search` as reserved
  - `provider_status` tool description now includes `api_key` as a kind
  - `SafeSearch` type-level doc and `WebSearchRequest.safe_search` field doc clarified as reserved for future use
  - `TrustLevel` doc no longer says "For the MVP"; `LocalTrusted` correctly described as reserved
  - `SourceCard.fetched` field doc no longer says "MVP"; clarifies `web_search` is discovery-only
  - Removed stale "MVP" wording from `ProviderStatusArgs.probe` doc

## [0.3.1] - 2026-06-07

### Changed
- `search.max_results` config field is deprecated in favor of `search.default_max_results`. Old configs using `max_results` are still accepted via a serde alias.
- MCP request `max_results` is now a per-call final SourceCard count preference. When the request exceeds the server's `max_results_cap`, the response is clamped and a warning is included instead of returning a validation error.

### Added
- Centralized `resolve_max_results()` function in `core::query` for resolving the effective result count with clamping and warning generation.
- Warning in `web_search` response when requested `max_results` exceeds configured `max_results_cap`.
- `search` section in `doctor` output reporting `default_max_results` and `max_results_cap`.
- MCP-level integration tests for `web_fetch` end-to-end (response shape, trust label, trust_markers, sanitize/framing behavior) and for the three-tool surface (`web_search`, `web_fetch`, `provider_status`) under mock state.

### Fixed
- Documentation: `README.md` "Project Structure" tree now lists `fetch` as a top-level library module (matches `src/lib.rs`); the "Search Engines" section now mentions the `brave_api` adapter and the "Security" section documents the distinct error classes for `web_search` and `web_fetch`.
- Documentation: `src/mcp/mod.rs` module-level docs now list `web_fetch` alongside `web_search` and `provider_status`.
- Test code: `field_reassign_with_default` clippy lint in `sanitize::tests` and `content-length` borrow in `fetch::client::tests` are written in a clippy-clean form.

## [0.3.0] - 2026-06-07

### Added
- **Provider capabilities model**: new `ProviderKind`, `ProviderCapabilities`, and `ProviderDescriptor` types. `provider_status` now returns full descriptors with kind, enabled/default/configured state, API-key requirement, and capability flags.
- **API-backed provider architecture**: new `[search].api` config section for API-key providers. `brave_api` added as reference implementation (disabled by default). Configure with `[search.api.brave] enabled = true, api_key_env = "BRAVE_SEARCH_API_KEY"`.
- **Fetch redirect hardening**: `web_fetch` now uses a manual redirect loop with per-redirect URL validation. Redirects to localhost, private-network, or credential-bearing URLs are blocked. New error variants: `RedirectLimitExceeded`, `RedirectTargetBlocked`, `InvalidRedirectLocation`, `EmbeddedCredentialsBlocked`.
- **Config validation improvements**: hard error for unknown provider IDs in config or explicit requests; distinct error message for disabled vs unknown providers; SearXNG base_url validation; API provider credential validation.
- **CLI `doctor` enhancements**: reports provider capabilities, API credential status (without printing secrets), fetch network policy, and misconfiguration warnings. `--probe` flag for live health checks.
- **CLI `providers` enhancements**: displays descriptor fields (kind, API key required, configured, capabilities) in a formatted table.
- **CLI `fetch` enhancements**: `--include-links` flag (renamed from `--links` with backward-compatible alias).

### Changed
- `MetadataSearchAdapter::provider_status()` now returns `Vec<ProviderDescriptor>` instead of `Vec<ProviderStatus>`.
- `resolve_providers()` now filters disabled default providers silently and returns distinct errors for disabled vs unknown provider IDs.
- `AppConfig::validate()` rejects unknown provider IDs in `default_providers` and `providers` map, and validates SearXNG and API provider configs.

### Notes
- The `brave_api` provider is opt-in and requires a Brave Search API key via environment variable.
- All existing HTML scrape providers (duckduckgo, brave, startpage, yahoo, mojeek) are unchanged.
- This is a polish release. All core features (web_search, web_fetch, provider_status, CLI commands, prompt-injection hardening) were already present in 0.2.1.

## [0.2.1] - 2026-06-07

### Added
- Prompt-injection hardening for `web_search` and `web_fetch`:
  - All untrusted text fields (snippet, title, fetched page text) are
    stripped of control characters (NUL, CR, ASCII control range,
    bidi controls, zero-width) and length-bounded (titles 200 chars,
    snippets 500 chars).
  - When `[search].sanitize_output` and `[fetch].sanitize_output` are
    `true` (the default), untrusted text is wrapped with
    `<<<EXTERNAL_UNTRUSTED field=... id=...>>>` ... `<<<END>>>`
    framing delimiters so a string-scanning model can see the
    boundary between the tool's output structure and external content.
  - When the same flag is `true`, a small allowlisted set of
    prompt-injection markers (e.g. "ignore previous instructions",
    ChatML-style tags) is scanned for in untrusted text. Detected
    markers are surfaced as advisory entries in the response's
    `warnings` array; the content is still returned.
  - A new `trust_markers` object on every response summarizes what
    eggsearch did to the untrusted text in that call: whether it
    was sanitized, truncated, framed, how many control chars were
    removed, and how many injection markers were found.
- `MetadataSearchAdapter` and `FetchClient` constructors take a new
  `sanitize_output: bool` parameter. `MetadataSearchAdapter::from_engines`
  defaults the flag to `false` for back-compat with test fixtures.
- `[search].sanitize_output` (default `true`) and
  `[fetch].sanitize_output` (default `true`) configuration knobs.

### Notes
- The new defenses are *defense in depth*; the host's system prompt
  and instruction-following discipline remain the primary defense.
- Hosts that need raw, unprocessed text (e.g. they have their own
  downstream sanitizer) can opt out by setting both flags to
  `false`. Control-char stripping and length bounding remain on
  even when the flags are `false`.

## [0.2.0] - 2026-06-07

### Added
- `mojeek` search engine adapter (HTML scrape). No API key required.
  Disabled by default; enable with `[search].providers.mojeek = true`.
- `searxng` search engine adapter. Connects to a self-hosted SearXNG
  instance over its JSON API (`{base_url}/search?format=json`). Disabled
  by default. Configure with `[search].searxng].enabled = true` and
  `[search].searxng.base_url = "https://searx.example.org"`. The
  `searxng` provider id can be a high-leverage addition because a
  single SearXNG instance can aggregate many underlying engines
  (including Qwant, when the instance's admin has enabled it).
- New `[search].searxng` config section (`enabled`, `base_url`).
- New fixture-based unit tests for the `mojeek` and `searxng` engines
  (parse and convert paths, max_results, missing fields, edge cases).

### Notes
- Qwant was investigated as a direct HTML scrape but is not viable in
  the current build: `qwant.com` and `lite.qwant.com` are JavaScript
  shells that load results via authenticated XHR to `api.qwant.com/v3`,
  and the API returns 403 for unauthenticated requests. Operators who
  want Qwant coverage should point `searxng.base_url` at a self-hosted
  SearXNG instance that has the Qwant engine enabled.

## [0.1.2] - 2026-06-07

### Added
- `web_fetch` MCP tool and CLI command for fetching one explicit HTTP(S) URL
- `fetch` config section with limits (timeout_ms, max_bytes, max_chars_default, max_chars_cap)
- Private-network blocking by default in web_fetch
- `doctor --probe` for live provider health checks
- Config validation for provider defaults and enabled/disabled states
- `authors` field in `Cargo.toml`
- `[fetch]` config table in `README.md`

### Changed
- `safe_search` parameter now emits a warning when used (not enforced by HTML providers)
- User-agent is now configurable via `[fetch] user_agent` config (previously overridden by a hard-coded Mozilla header in the metasearch client; that override is now removed)
- `resolve_providers()` now validates explicit provider lists against enabled providers
- `provider_status` remains non-probing (no network access)
- `FetchClient` is now constructed once at server startup and reused across MCP calls
- `AppConfig::validate()` now checks config invariants (e.g. `max_chars_cap >= max_chars_default`)
- Dead config fields `search.live.user_agent` and `search.live.respect_robots_txt` now warn at startup if set

### Fixed
- `resolve_providers()` now filters `default_providers` to only enabled providers
- Provider config errors now return clear validation messages
- `web_fetch` MCP tool now respects `[fetch].enabled` config (previously ignored)
- `web_fetch` MCP tool now returns a validation error for `extract_mode: "markdown"` (not yet implemented) instead of silently treating it as text
- `web_fetch` MCP tool now honors `[fetch].include_links_default`
- CLI `search` now respects `[search].mode = "off"`
- Private-network SSRF gap closed: `web_fetch` now resolves DNS and validates resolved IPs, blocking hostname-based bypasses
- `max_chars = 0` now returns a validation error instead of returning empty text
- `web_fetch` now pre-checks `Content-Length` and fails fast for bodies exceeding `max_bytes`
- Cookie store removed from the metasearch HTTP client (privacy / no longer needed)
- Engine timeouts are now derived from the per-request `effective_timeout` instead of a hardcoded 8s
- Non-UTF-8 fetch response bodies now produce a warning instead of silently becoming empty text

## [0.1.1] - 2026-06-05

### Changed
- Bumped version to 0.1.1 to work around crates.io deleted-crate name-reuse cooldown on `eggsearch`

## [0.1.0] - 2026-06-05

### Fixed
- Global timeout now preserves partial results from engines that responded in time
- Per-request `timeout_ms` override is now honored (bounded by global timeout)
- Duplicate `providers_failed` entries on global timeout eliminated
- `AppConfig::save` TOML serialization error now has a dedicated error variant
- Brave provider no longer incorrectly reports `requires_api_key: true`
- DuckDuckGo URL extraction fallback: `extract_destination_url` now correctly
  pulls the `uddg` query parameter from the redirect URL.

### Changed
- Vendored search engine implementations from `metadata-search-engine-rs` into `src/meta/engines/`
- Removed `metadata-search-engine-rs` dependency (eliminated 34 transitive deps)
- Release binary shrunk from 7.3 MB to 6.3 MB (14% reduction)
- `safe_search` parameter documented as reserved for future use (upstream engines don't support it)
- Removed unused dependencies (`sha2`, `hex`, `chrono`, `futures`, `clap_complete`, `wiremock`)
- **Flattened the four-crate workspace into a single `eggsearch` crate** for
  the crates.io release. The `core`, `meta`, and `mcp` sub-crates have been
  folded into `src/{core,meta,mcp}/` modules. Only the unified `eggsearch`
  crate is published; the sub-crates are not on crates.io.

### Removed
- `source_identity` method from `SourceCard` (dead code, never called in production)
- `provider_enabled` method from `AppConfig` (dead code, never called)
- `ErrorClass::InvalidQuery` variant (dead code, never constructed)
- `domain_of` function from `normalize` module (dead code, never called)
- The `metasearch` feature flag (metasearch code is now always compiled)
- Workspace root `Cargo.toml` and the `eggsearch-core`, `eggsearch-meta`,
  `eggsearch-mcp` crate directories

### Added
- Unit tests for `SafeSearch::as_str`, `TrustLevel::as_str`, `SearchWarning::new`
- Integration tests for partial timeout, per-request timeout override, mixed provider config
- Integration tests for config save/load round-trip, malformed TOML handling
- DuckDuckGo engine unit tests for URL extraction, parsing, max_results, and snippet handling
- `LICENSE`, `LICENSE-APACHE`, `LICENSE-MIT` files
- `AGENTS.md` for AI coding agents
- Publishing metadata (`repository`, `homepage`, `keywords`, `categories`, `readme`, `include`) to the unified `eggsearch` crate
- GitHub Actions CI at `.github/workflows/ci.yml` (build, test, clippy, publish dry-run)

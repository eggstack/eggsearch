# Test Inventory

Inventory of all hardening and regression test suites.

## Test Counts

| Feature Combo | Tests | Ignored |
|--------------|-------|---------|
| `--all-features` | 7653 | 32 |
| `--features mock` | 7599 | 6 |

Counts measured with `cargo test --locked <features> -- --list` and
`-- --list --ignored` on 2027-01-01. They are a snapshot of the candidate, not a
stable claim; re-measure at each closure rather than deriving them from a diff.

Ignored tests are live-network smoke tests (`corpus_runner`, `mcp_http` via `live-mcp-smoke` or `live-release-smoke`, `browser_live_smoke`, `native_forge_smoke`, `retrieval_quality`), the PDF fidelity recorder (`pdf_fidelity`), the opt-in bot-challenge conformance sweep (`bot_challenge_sweep`), the loopback ClientHello capture (`tls_client_hello_capture`), plus the opt-in live-model comparison (`tool_surface_live`) — they run only via explicit opt-in targets. `make live-release-smoke` builds the same `mcp_http` smoke with `--release`; challenge-solver and proof-of-work timings are only meaningful there.

`scripts/browser_memory_probe.py` (`make browser-memory-check`) is an opt-in maintainer probe for browser process-tree RSS and latency; it is never part of `check`, `ci`, or `release-check`.

## Behavioral & Workflow Contracts

| Suite | Feature Gate | Focus |
|-------|-------------|-------|
| `mcp_tools` | `mock` (mostly) | 82 tests: tool registration, input validation for all 10 tools, including the tagged fetch web/repo item schema, response shape, legacy-name rejection; opt-in screenshot PNG bounds, browser capability/conflict errors, image-out-of-JSON/cache behavior, and ordered batch image association; repair metadata for a rejected numeric request knob (the field to change and the accepted interval) and for the five planned rejection paths (overlapping domain lists, a package without an ecosystem, an empty evidence bundle, `retain` without an enabled index, and a non-HTTP fetch scheme); a total provider failure that publishes the computed per-provider failures, the warning arrays, the routing decision, and a recovery action through the error-data seam, and a fetch item error that states its code exactly once on the direct, batch, and repo paths while a rejected `urls` value names the tagged item shapes; and a shared derived cache entry serving two loopback URLs across HTML with blocks or empty blocks, plain text, Markdown, container parts, PDF, and browser, with hit title, description, text, part-title, and part-text frames, part character counts, addressed top-level `doc_id`, and `chunk_id` values equal to a fresh miss for the hit URL, sanitize-output true/false behavior, and unsanitized metadata kept unframed; URL-derived link resolution, `same_domain`/`link_kind`, link caps and over-long filtering, Markdown-mode inline link targets in text/blocks/chunks, `source_extension`/`detected_language`, header-derived metadata, and classification divergence recomputed for each hit URL and matching a fresh miss; and an empty query with only blank selector fields rejected with the query repair before any provider dispatch; and invalid domain entries and list limits, language, region, and `date_range` values repaired with the offending field and accepted shape |
| `web_search_integration` | `mock` (mostly) | 93 tests: web search validation, sanitization, intent reranking, excerpt bounds, explicit-provider unbuildable-id rejection, derived-intent reporting and applied reranking, search-result cache hit/miss/coalesce equivalence and partial-fan-out bypass, blocked-provider classification; a zero `max_results` rejected with its field and accepted interval; and the zero-card evidence state naming `no_matching_evidence_found`, `filters_excluded_all_candidates` with its pre/post-filter counts, `provider_failed`, and `deadline_prevented_completion`, with a one-card response carrying neither field; and the total-failure error `data` naming `provider_failed` for two failed providers and `deadline_prevented_completion` for the one provider the deadline cut; and an unknown-provider rejection carrying field `providers` with accepted IDs derived from the provider inventory; a provider returning candidate_limit results marks the attempt limit_reached_unknown |
| `engine_parse_conformance` | `mock` | Captured-fixture conformance for the five HTML scrapers: parsed rows, explicit empty state, block classification (including the two distinct Startpage block pages), a seeded-drift negative control that requires `parse_error` plus a stable, bounded title/body fingerprint, and a held interstitial fixture that requires `blocked` with the deciding result-page identity signal |
| `engine_api_conformance` | none | Table-driven conformance for the nine forge engines: 401/403/500 mapping, malformed-JSON `ParseFailed`, zero-result no-request, per-page limit, documented auth header, skipped invalid URLs, conversion cases per engine, GitHub Releases top-level arrays, Sourcegraph SSE `event: matches` decoding, Gitea `/api/v1/search/code` and `/api/v1/repos/issues/search` fixtures, and GitLab code/issues/releases repo_scope routing to project-scoped endpoints |
| `web_fetch_integration` | `mock` (mostly) | Fetch extraction, truncation, metadata-only mode, safety bounds, anti-bot challenge marking (`fetch_challenge_page` + `manual_interaction_required`), the extraction-floor challenge rule, consent-gate and empty-shell interstitial marking (`fetch_interstitial_page`), Anubis and ALTCHA solve-and-replay under `[search.challenge]`, fetch-side pass-cookie reuse, lifetime expiry, malformed-lifetime refusal, rejection eviction, in-call recovery from a refused pair set, and cross-origin isolation; plus auto-mode ordering (the solver owns a solvable wall and Chrome is never launched), unresolved-wall marking, interactive challenges staying manual, the deadline leaving no render time, the `browser_completions` counter, and the browser-gated status seam (a `429` and a `500` each escalate once, `402`/`404` never render, `http_only` never renders, a missing browser keeps the `http_status` error and names the unavailable escalation, a render that ends on `5xx` without a completed wall keeps the original error, and a served origin is not charged to the circuit breaker); plus the refusal-classification matrix (a challenge-bearing `403` escalates once and serves, a network-block `403` reports `blocked` with no browser launch, and a markerless `403` keeps the exact `http_status: HTTP error: 403` message); plus caller-budget bounds on text, HTML, PDF, and container text at every detail level, short documents returning whole without a truncation claim, page-by-page address coherence, declared publication dates carried on the fetched document, cross-origin challenge replay at the issuer final URL, ALTCHA endpoint redirect refusal, and ALTCHA requests charged to the remaining solve budget; plus longer non-addressed `timeout_ms` override widening with addressed reads staying capped, timeout retry and origin-circuit opening, and redirected responses served from cache with redirect metadata |
| `bot_challenge_sweep` | `live-smoke` (opt-in, `#[ignore]`) | Live bot-challenge conformance sweep through the shipped `web_fetch` path: one request per URL, four bounded workers, per-system and overall scores, bounded failure reasons, and a machine-readable report bundle written outside the repository. A diagnostic, never a gate and never in CI |
| `tls_client_hello_capture` | `live-smoke` (opt-in, `#[ignore]`) | Loopback ClientHello capture: binds an ephemeral loopback listener, drives the shipped fetch client at it, parses the hello, and records the ALPN list, the supported groups, the cipher-suite list, and the presence of GREASE and of a post-quantum group. A malformed or absent hello fails the test rather than reporting an empty capture. Evidence only, never a gate |
| `snapshot_change` | `mock` | Deterministic `new` → `same` → `changed` comparison of sanitized extracted text, including a container document whose text lives in `parts` rather than `blocks`, SQLite privacy inspection, brief projection, and disabled-store warning/no-file behavior |
| `documents` | `documents` (feature-off cases run without it) | Bounded container-document extraction for CSV/TSV, EPUB, DOCX, XLSX, and PPTX: format detection by content type, extension, and container introspection; deterministic part order and one-based part addressing; spreadsheet dates and locale-independent numbers; the `document_empty`/`document_malformed`/`document_unsupported`/`document_encrypted` outcomes; archive-entry, decompression, inflation-ratio, part, character, XML-depth, and cell bounds; feature-off parity for CSV and every container format; 11 cases with the feature and 3 without, including a DOCX with XML character references, an EPUB with a plain doctype, and delimiter-dense CSV refused at the cell bound |
| `site_map` | `mock` | 26 tests: bounded same-origin URL discovery as a `fetch` item: robots `Sitemap:` reading, declared and fallback sitemaps, one index level, duplicate collapse, query normalisation, malformed XML, gzip refusal, cross-origin refusal including a cross-origin redirect, the one-hop www-to-apex redirect followed within the same registrable domain and the refusal of a second host change, candidate admission accepting the entry origin or its `www.` twin at the same scheme and port, URL/XML-depth truncation, deterministic ordering, and zero fetch of discovered URLs; the sitemap read-cut disclosure (`sitemap_read_truncated` with `counts.sitemap_documents_truncated`); BOM-tolerant, root-tag-aware sitemap classification covering a BOM-prefixed XML sitemap, a BOM-prefixed text list, a comment-first text list, XML with a leading comment, a whitespace-only body counted as an empty document, malformed XML without a root, and a binary body |
| `provider_routing` | `mock` (mostly) | Provider routing, code-host rewrites, diagnostics, capability-skip telemetry, keyless source-provider routing/disabled-skip behavior, credentialed-provider opt-in/configured status reporting, explicit-provider rejection classification matrix (unknown/disabled/missing-credential/not-built), CodeGG parity qualification journeys, and compact/brief explicit `recipe_detail` equality, recipe key sets, and byte cost against standard while omitted/none stays recipe-free |
| `repo_workflow` | `mock` (mostly) | Repository evidence discovery end to end, a repository workflow whose selected engines carry no native repository capability publishing a working recovery action that names an advertised tool and validates against that tool's advertised schema, explicit `github_repositories` discovery journey, prefer_local linked-worktree local redirect with no remote fetch, no-match remote fallback with an explicit local-skip reason, `repo_fetch` upstream error classification, the shared 404 locator sentence the `repo_fetch` alias and the `fetch` repo item share, that sentence in full from the `http_status: HTTP error: 404; ` prefix, the canonical `github` rendering of a `gh` host spelling, and `repo_map` omitted-host and specific-over-generic warning behavior, and compact `repo_map` omits `root_entries` when every row is already in `entries` while standard keeps it; plus `repo_search` selector, package-pairing, and package-enrichment field preconditions (`version`, `version_requirement`, `package_namespace`) with field-scoped repairs, `repo_map` host-alias and blank owner/repo repairs, and paired, `compare_version`, and selector-absence controls, plus batch repo items reusing the prepared fetch client with the addressed timeout cap |
| `research_workflow` | `mock` (mostly) | Multi-source research discovery end to end, including workspace repo_fetch line-range clamp truncation and enclosing-symbol code context in remote and workspace sources |
| `knowledge_delta_brief` | `mock` | 85 tests: cutoff-aware `knowledge_brief`: publication-after-cutoff emission, unknown-model non-claim, rejected provider-official override, total provider failure, undated-provider diagnosis and capability reporting, date accounting and empty-state reasons including `retrieval_failed` for a zero-provider live call with a resolved cutoff, disabled/unseeded/stale/seeded index states, cold-start enable-seed-restart-reuse, catalog-as-of reporting from the generated table, excerpt selection without leading site chrome, no index open or file created on an ordinary live call, a release-dated model resolving to a derived cutoff with deltas after it, `published_only` reproducing the pre-ladder response, a repair hint for an unsupported `cutoff_policy`, a document-declared date dating an undated card while a provider timestamp keeps `provider_index`, disagreeing declarations staying conflicted, month/year precision spellings, exact date spellings with four-digit years `0001` to `9999` that reject trailing junk, signed or zero-year forms, and non-canonical day/month/year forms while trimming surrounding whitespace and accepting range boundaries, and repairable mismatched cutoff-date values; the unknown-cutoff wire accepting omitted, null, empty, or supplied dates beside day/month/year matching errors, malformed topic and cutoff repairs, nested field repairs, and unknown-field accepted lists excluding near-miss keys; the un-cacheable document-dated retain keeping `evidence_not_cacheable`, bounded fetch-failure warnings naming the internal source id and URL for dated deltas and undated candidates with a fetch-failure `nothing_retained` reason, and a successful no-date fetch still reporting no candidate; the aggregate budget split and per-attempt cap, the wave-share allocation across subquery fan-outs (a hanging provider cut at the wave share rather than the provider-attempt share, proportional multi-wave shares, reserve survival, and the late-wave minimum), the model-id spelling ladder, the conflicted status, and bounded candidate suggestions from hint-only dash spellings for space and underscore spellings that stay unresolved; per-provider cut attribution from the fan-out ledger, a cut attempt classified as `interrupted_by_deadline` while a provider-raised timeout stays `timed_out`, the all-cut `retrieval_deadline_exhausted` empty state beside the `no_dated_sources` control, the zero-selected-card `no_selected_sources` empty state, a `prefer_live` index rejection that keeps the warning from claiming no dated comparison, and the three-spelling model-id matrix with ambiguous case-fold refusal; the model-resolution matrix that pins the canonical catalog id beside the caller's supplied spelling on every resolution branch; the retain report that names the written and skipped counts with the reason, the nothing-retained warning, the seeding advice that differs for a caller who already retained, and the `index_not_seeded` advice that names only behaviour the call can have and has no unreachable arm, and the typed `structured_warnings` view that mirrors every string warning with one code, a severity, and an action where the fact has one, and the unopenable-index code whose message drops the shared prefix; the structured warning view keeping one entry per provider for matching failures; a live retain with no resolved cutoff reporting the neutral write rule rather than asking for another live refresh; and an undated caller override reporting `no_cutoff_resolved` ahead of the live deadline ledger |
| `knowledge_delta_index` | None | Local evidence index: precision preservation, partition isolation, private-body rollback, corrupt-file refusal, a second connection reading a committed batch, the actionable permission rejection that names the rejected directory and its required mode, the bounded concurrent-writer policy under a DELETE journal with its bounded busy retry, the two-process test whose failure message carries the captured child output, and fresh and schema-v1-rebuilt subject extraction that strips the external-untrusted frame while keeping spans relative to the stored field |
| `knowledge_delta_discovery` | `mock` | Source-backed omission fixture: an unnamed neighbor appears only when `related_topics` is set and an indexed edge cites it; generic text adds no expanded delta; framed stored titles and excerpts strip the untrusted frame before scanning while real subjects and stored-field spans survive |
| `knowledge_delta_catalog` | None | Bundled cutoff catalog: manifest/table field and index agreement, alias collisions, precision fidelity, resolver coverage for every verified row, unknown models, operator precedence including an operator `precision = unknown` entry resolving before the bundled snapshot, the rung truth table (policy, offset, confidence, and whether a rung may claim `after_cutoff`), conflict and no-fact non-resolution, `published_only` suppression, per-row fact provenance, publisher-tier admission and rejection, the eleven hand-verified rows staying frozen, no secondary row claiming vendor provenance, `deepseek-v4-pro` resolving to `unresolved_conflict`, the two `muse-spark-1.3` variants staying distinct, the 1,024-entry and 512 KB bounds, the generated documentation table matching the bundled table, case-folded model-id resolution with ambiguous keys refused on both lookup surfaces, and the bundled catalog's row count and digest staying pinned; operator overrides precede raw alias and catalog-fact matches |
| `knowledge_delta_quality` | `mock` | Frozen 88-case discovery corpus (`docs/knowledge-delta-evaluation.md`): direct-live, indexed-lexical, and indexed-expansion variants measured for expectation rate, gold recall, false temporal claims, duplicate yield, span coverage, payload budget, and deterministic replay, plus a per-rung ladder ablation with a counterfactual placement that proves the ablation detects false claims |
| `security_workflow` | `mock` (mostly) | Advisory retrieval, applicability assessment, safety handling, default identifier routing through an enabled native advisory provider, query-text identifier routing through an enabled native advisory provider with plain queries staying generic, conditional availability/severity warnings, and the bounded advisory summary; the caller's identifier spelling reaching the advisory provider, an identifier that resolves to nothing naming itself in a warning, and the two published KEV null causes, and a zero-card source-quality verdict that reports `no source cards were assessed` without the low-quality warning while a one-card verdict keeps its tier, reasons, and warning; a zero-vulnerability generic or identifier-miss response emitting no `severity_unavailable` while a non-empty severity-less vulnerability keeps it; package ecosystem alias normalization reaching OSV under the canonical spelling, unknown-ecosystem rejection with field-scoped repair and all ten accepted values, `oci`/`github_actions` skipping the lookup without `version_mismatch`, a failed package lookup reporting `package_security_lookup_failed` instead of `version_mismatch`, and a successful zero-result lookup retaining `version_mismatch` |
| `dependency_fixtures` | None | Realistic minimized lockfile fixtures per ecosystem/version (`tests/fixtures/dependency_evidence/`) |
| `pdf_fidelity` | `pdf` | Committed synthetic PDF corpus (8 cases, one per document class, 15,237 bytes): line-shape floors/ceilings, intact required words including U+FB00–FB06 ligature tokens, table-row adjacency, ordered passages, per-page classification and image counts, running-head repetition, outline count/depth; 116 baseline assertions and 15 recorded ADR-0008 target statuses; join-lines-and-strip-spaces negative control over 25 metric groups; 16 tests plus 1 ignored opt-in recorder into `target/pdf-corpus/`, including one that pins document-scoped chunks against window-bounded legacy text |
| `evidence_contract` | `mock` (mostly) | Batch fetch isolation, evidence packaging, bundle handoff shape |
| `corpus_runner` | `mock` | Multi-step workflow regression (`tests/corpus/scenarios/`) |
| `config_validation` | None | Config rules and validation, including `[search]` search-cache TTL/entry bounds, field-level `[search]` defaults for partial tables, the explicit-empty-provider-table rule, the strict operator cutoff-date spelling that trims surrounding whitespace, rejects trailing, signed or zero-year, or non-canonical forms, validates and resolves exact and trimmed spellings across the four-digit year range, and validates and resolves an operator `precision = unknown` entry with an empty date |
| `keyless_core` | None | Keyless-core runtime invariant |
| `local_workspace_integration` | `mock` | Local workspace search backend, local PDF extension/magic detection, size budget, feature/config gates, explicit empty outcome, trust/sanitization, non-PDF binary rejection, relevance admission (role bonuses never admit), scoped include_local, truncation meaning, second-pass content and symbol recall beyond the first candidate window, bounded git-hint versus walk parity, exhausted-versus-cut-short signalling, linked-worktree shared-remote identity parity with a normal clone, a content-only match found after a cold inventory build that consumed more than the request budget, timeout and file-cap outcomes that state the reason instead of claiming a completed no-match, workspace PDF line-range clamp truncation, and CLI `providers` reporting an enabled local workspace as routable |
| `inventory_freshness` | `mock` | Inventory lifecycle and freshness, including root-relative eligibility for paths under a root with skipped ancestor components |
| `retrieval_attempt_ledger` | None | Attempt ledger validation |
| `retrieval_quality` | `mock` (live observation and recorder ignored) | Synthetic versioned retrieval-quality corpus, URL aliases, incomplete judgments, precision/recall/MRR/nDCG, passage budget, source diversity, evidence/status metrics, deterministic fingerprint, candidate-snapshot replay through the production selection path (tier-1 synthetic, tier-2 recorded, tier-3 recorded into `target/snapshots/`), duplicate-slot/domain/authoritative-survival metrics, three seeded negative controls, derived-intent rollout gate, shipped-default-set routing gate (one case per disclosed intent, keyword-query admission predicate, re-pointed `security-nvd-first` negative control), opt-in bounded provider observations |
| `conflict_source_attribution` | None | Conflict source attribution, including repository mutable-vs-pinned conflict deduplication by ID |
| `bounded_command` | `mock` | Bounded git command execution (caps, timeout, termination) |
| `integrations_contract` | `mock` | 24 tests: read-only `integrate list --json` inventory across all 27 adapters with legacy fields and additive aliases/scopes/readback/strategies; preview matrix across declared scopes and both transports with additive report fields and no tree mutation; alias resolution, unknown id, unsupported scope, and `list --apply` rejection; path override precedence for `CLINE_MCP_SETTINGS_PATH`/`CLINE_DATA_DIR`/`CLINE_DIR`, `KILO_CONFIG_DIR` candidates, `MINIMAX_DATA_DIR`, `KIMI_CODE_HOME`, `JUNIE_HOME`, `OPENCLAW_CONFIG_PATH`/`OPENCLAW_STATE_DIR`/`OPENCLAW_HOME`/`OPENCLAW_PROFILE`, and Windsurf legacy/new selection; HTTP schema pins for every JSON target and Goose/Crush snippets; fixture-pinned native argv, `--no-probe` OpenClaw add, Kiro global/workspace mapping, Droid manual-only command, Grok shared config without native add; print-only preview and apply rejection for Zed, Kilo project, Copilot project, Roo user, Cline VS Code, Goose, and Crush with manual snippets/paths; strict JSON apply matrix for every JSON-applyable adapter/scope proving atomic write, no backup on new file, confirmed readback, idempotence, unrelated-key and permission preservation with backup for representatives, and malformed/non-object byte-identical preservation with no backup; MiniMax `env` preservation through alias `mcode`; OpenCode v1/v2, JSONC print-only, native priority and no-fallthrough; executable safety, CLI validation, and legacy text output; server verification failure reporting mutation path and backup; Grok shared Cursor config readback with source/shadowing warnings, missing/wrong entry mismatch failures, and unavailable/failed/malformed list handling; OpenClaw add/set/none capability drift, `--no-probe`, JSON fallback, malformed readback degradation, native failure no-fallthrough, and TOML print-only; Hermes bounded stdin prompt acknowledgement, future `--yes` detection, cancel failure with manual command, and readback truth; native failures do not fall through and readback states are truthful; Codex structured JSON/malformed/unrelated/failed readback, Claude documented-shape match and unrelated/bare/failed readback, and VS Code native flows including `code-insiders` availability in `integrate list`, invocation, and `code` preference; preview capability probes only bounded `--help` and an explicit ephemeral `--executable` rejected for HTTP preview/apply; OpenClaw strict-fallback detail carries only sanitized probe failure; OpenCode shape-aware native readback on fresh and strict JSON targets with missing-file/wrong/missing-entry/malformed mismatch and a native-created `opencode.jsonc` target reporting `unavailable` at the actual path; and same-stamp repeated strict JSON apply producing distinct `.bak.<stamp>` and `.bak.<stamp>.1` backups |
| `firecrawl_developer` | None | Developer-index adapter behavior |
| `native_security_attempts` | None | Native advisory attempt preservation and advisory summary mapping |
| `codegg_evidence_contract` | None | CodeGG evidence handoff shape |
| `browser_profiles` | `browser` | Browser profile management |
| `browser_transport` | `browser` | Browser transport orchestration, the two discovery slots, the explicit-path contract, and the headless-shell family rule |
| `browser_live_smoke` | `browser` (+ `live-smoke`, ignored) | Live browser smoke (opt-in only) |
| `static_guards` | None | 92 tests: ownership, layout, crate-wide unsafe, repo-wide process/shell, planning consistency, workflow wiring, forge policy/transport, dependency/workflow, policy guards, integration-test helper single definition, module-size ratchets (explicit ceilings plus an `src/**` sweep enforcing the ordinary 1600-line / 80 KB ceiling), credentialed-provider endpoint/parameter guards (Kagi v1-only, SerpApi no-extra-verticals/no-billed-extras), a code-derived `knowledge_brief` empty-state vocabulary guard that fails when a reason reaches the enum without the owning documentation (fail-closed), and a `cutoff_basis` value-set guard that derives its value set from the `CutoffBasis::as_str` arms in `src/core/knowledge_delta.rs`, pins the variant count, and fails when a code-derived value is absent from the tool-matrix sentence (fail-closed), and a KEV-status vocabulary guard that derives the `KevStatus` value set from the source enum, compares it with the serialized vocabulary, and fails when a code-derived value is absent from the tool matrix or the agent-workflow guide (fail-closed), an advertised-surface one-source-of-truth guard that names every affected pin site, a browser version-probe guard that pins the fork-free bounded probe and its retry bound, an ADR-0030 resolution-order guard, an evidence-index concurrency-policy guard, a Markdown-fragment-guard scope guard, a request-path guard that fails when the unknown-field boundary enumerates the whole tool inventory instead of resolving the one named tool, a closure-record figure guard that fails when a closure record states a line count that the repository file does not have, a document guard that fails when an operator or architecture document repeats the pre-correction headroom sentence, a closure-record count guard that fails when a defect summary's description and prose counts do not add up to the rows of its own defect table or the two records it owns disagree, a `knowledge_brief` tool-matrix guard that requires the live-retrieval qualification on the timestamp-warning sentence and rejects the unconditional form, a production enumeration-site guard that fails when the tool inventory is enumerated anywhere but at construction and in `routed_tool_names`, and three integration boundary guards: no new Node/JSONC/YAML/TOML parser dependency or parser API in `src/integrations/`, bounded-process helper routing for integration commands (only `bounded.rs` constructs `std::process::Command`, `execute.rs` has the single Tokio rmcp verification construction, and probes/readback use bounded helpers), and strict-JSON-only direct writes (`json_store.rs` is the only integration writer, rejects `.jsonc`, fsyncs, has no YAML/TOML handling, and is the only integration module allowed an exclusive `OpenOptions` backup), and an integration feature-gate/preview-probe documentation guard that requires `mock` at every documented site and rejects the removed absolute preview-probe claim (fail-closed), and an integration user-facing documentation truth-and-discoverability guard that rejects removed history phrases, derives the `integrate list` header and JSON fields from source, derives README Quickstart setup-command coverage and apply/print-only semantics from the adapter registry while rejecting the removed README harness matrix and pinning the mirrored Python README Quickstart, checks integrations-matrix scope/readback qualifiers and registry binary declarations, requires the HTTP workflow and links, and enforces one installer-semantics owner (fail-closed) |

Placement authority is the table in `architecture/testing.md`.

## Source-Module Unit Tests

Private-function coverage lives beside the module it exercises: at the bottom of the source
file, or in a `#[cfg(test)]` sibling module beside the module under test. These modules carry
contract guards that have no `tests/*.rs` suite of their own, so they are listed here.

| Module | Tests | Focus |
|--------|-------|-------|
| `src/mcp/server/tests.rs` | 12 | The unknown-field boundary: every declared argument is accepted in both schema profiles and all four tool presets, an undeclared argument is still refused everywhere, the accepted-argument set equals the router's own schema for every routed tool, and every advertised description — the tool description and every request property description — names only a callable argument, a canonical tool, or a documented value |
| `src/mcp/tools/security_search.rs` | 1 | The rendered `ecosystem` property description names exactly the accepted ecosystem vocabulary |
| `src/meta/knowledge_delta/execute/seeding_advice_tests.rs` | 4 | The `index_not_seeded` advice for each reachable state, with no unreachable arm |
| `src/meta/knowledge_delta/execute/operator_cutoff_tests.rs` | 5 | Operator unknown-precision cutoff resolution, provenance, origin-aware disposition and warning wording, and `published_only` suppression |
| `src/integrations/bounded.rs` | 6 | Bounded integration process helpers: stdin cap rejection and delivery, timeout termination, output-cap breach, sanitized nonzero failures, and display-only `shell_join` quoting |
| `src/integrations/common.rs` | 10 | Registry id/alias uniqueness and full-adapter preview coverage across transports, ephemeral executable rejection/acceptance, CodeGG stdio/HTTP shapes, native argv boundaries, and strict JSON malformed preservation/unrelated-key preservation/idempotence |

Counts are the module's own `#[test]` functions. `src/mcp/server/tests.rs` is the unit-test
module of `src/mcp/server.rs`; the `security_search` guard runs in that module's own
`#[cfg(test)]` block; the seeding-advice guards are a `#[cfg(test)]` sibling module of
`src/meta/knowledge_delta/execute.rs`.

## PDF Fidelity Corpus (`tests/fixtures/pdf/`)

| Document class | Case file | PDF bytes |
|----------------|-----------|----------:|
| `two_column` | `two_column_interleaved/arxiv_style_two_column.pdf` | 1,886 |
| `standards_table` | `standards_table/rfc_style_standards_table.pdf` | 3,489 |
| `clean_text` | `clean_text/single_column_notes.pdf` | 1,466 |
| `image_only` | `image_only/scanned_placeholder.pdf` | 774 |
| `encrypted` | `encrypted/locked_placeholder.pdf` | 903 |
| `malformed` | `malformed/truncated_catalog.pdf` | 48 |
| `cid_corrupt` | `cid_corrupt/garbled_codes.pdf` | 1,011 |
| `outline_heavy` | `outline_heavy/nested_outline.pdf` | 5,660 |
| **Total** | **8 cases** | **15,237** |

Every case is generated synthetically by this repository; no third-party document bytes are committed. `corpus.json` records the licence, page count, SHA-256, expected outcome, and a construction recipe per case. The suite asserts 116 baseline annotations and 15 recorded ADR-0008 target statuses (an improvement forces a manifest update), and the join-lines-and-strip-spaces negative control must be rejected by 25 declared metric groups, with the two-column case covering all five metric families plus running heads. Corpus budget: 3 MiB total and 1 MiB per case, asserted by the suite.

## Property Tests (19 suites)

| Suite | Feature Gate | Tests | Focus |
|-------|-------------|-------|-------|
| `property_sanitize` | None | 15 | strip_control_chars, bound_text, scan_injection_markers, frame |
| `property_identity` | None | 16 | source_id, canonicalize_url, cross-type collisions, Unicode normalization |
| `property_identity2` | None | 15 | fetch_id, suggested_fetch_id, batch_fetch_id, doc_id |
| `property_identity3` | None | 9 | chunk_id, code_span_id, locator_id |
| `property_excerpt_economy` | None | 5 | Excerpt budget monotonicity, deterministic shingle suppression, counter identity, termination |
| `property_fetch_limits` | None | 13 | validate_url: scheme, length, localhost, private IP; (feature `pdf`) the stream-scan total never exceeds its budget and extraction reports only the configured budget |
| `property_fetch_redirects` | None | 27 | validate_url: TLDs, IP ranges, ports, schemes |
| `property_fetch_url_edge` | None | 20 | URL scheme/path/length edge cases |
| `property_fetch_response` | None | 18 | FetchClient: credentials, metadata-only, text mode, max_chars, Content-Length, timeout, redirect limit, sanitization |
| `property_render_safety` | None | 16 | strip_control_chars, bound_text, frame, scan_injection_markers safety |
| `property_render_code` | None | 12 | render_code, render_diff, render_plaintext, render_csv |
| `property_render_metadata` | None | 11 | TrustMarkers merge, sanitization metadata consistency, outline-reference bounds |
| `property_local_fs` | None | 22 | Path joining, extensions, skip dirs, binary extensions, scoring |
| `property_local_fs_extended` | None | 35 | Symlinks, path traversal, hidden paths, root containment, permission denied |
| `property_forge_url` | None | 18 | Forge URL validation, credential rejection, loopback, private ranges, and percent-encoding of reserved characters in forge URL segments and paths |
| `property_conflict` | None | 24 | Conflict detection, entity scoping, source attribution |
| `property_retrieval` | None | 47 | Retrieval attempt ledger, absence kinds, truncation evidence, derived-intent determinism/bounds/reason-code shape |
| `property_dependency_parse` | None | 8 | Dispatch determinism, per-file budgets, identity/provenance invariants, line bounds, canonicalization |
| `property_knowledge_delta` | None | 11 | Cutoff comparison relations, date-accounting partition invariants, cutoff precision handling, and ladder soundness (an `after_cutoff` claim from an upper-bound rung sits strictly after the true cutoff, and a lower-bound rung labels every claim as estimated) |

## Fault Injection & Adversarial

| Suite | Feature Gate | Tests | Focus |
|-------|-------------|-------|-------|
| `dispatch_fault_injection` | `mock` | 34 | Provider failure, timeout, hang, health transitions, concurrency, panic, credentialed quota isolation (rate-limited class, cooldown threshold, auth vs quota classes) |
| `provider_probe_conformance` | `mock` | 23 | Shared probe service: success/skip/timeout/HTTP/parse/network/panic, probe-health isolation, search-budget derivation and override, explicit-after-degraded, bounded messages, descriptor source-of-truth |
| `adversarial_corpus` | None | 29 | Structural validation of adversarial corpus JSON files, plus (feature `pdf`) pre-parse decompression-bound bombs for content, object, xref and chained-filter streams, `/W` geometry and `LZWDecode` refusals, the `/FlateDecode`-then-unknown-filter chain, the `/Encrypt` with/without-password matrix, and a PDF stream keyword inside a `%` comment that must not bypass stream budgets |
| `provider_request_contract` | `mock` | 36 | Engine request migration, date/domain validation, Brave params/news endpoint, telemetry, legacy fixtures, automatic gzip/br advertisement, searxng wire compression, chunked gzip/Brotli bounded-body regression with transfer-shape control, decoded-body limits, compressed-response deadlines, keyless source-provider wire contracts (Wikipedia/HN/arXiv/PubMed/GitHub repositories) incl. arXiv pacing gate, credentialed-provider wire contracts (SerpApi pinned engine/no extra verticals/query-parameter credential; Kagi v1 POST + bearer + search-only collection, terminal quota), provider-scoped failures, credential redaction in every error path, and oversized-body rejection |
| `extract_fetch_contract` | `mock` (1 test) | 24 | Excerpt bounds/merge/sanitization, Brave excerpts/timestamps, focus ranking/caps/validation, cache policy/max-age/refresh/bypass, batch cache controls, markdown-first negotiation (Accept policy, cache-key isolation, bounded fallback, `Vary: Accept`, markdown link extraction, controlled A/B) |
| `batch_fetch_retrieval` | `mock` | 45 with PDF/browser; 40 without PDF/browser (documents on); 39 no-default | Mixed web/repo/workspace parity, request-level `max_chars_per_item` governing repository items in Diagnostic and default detail, per-URL PDF page validation/selection/cache isolation and metadata-only/HTML behavior, local workspace PDF parity, render/profile and cache controls, repo source selection and `prefer_local`, host-local-scope authorization, preflight, order/aggregate truncation, UTF-8 boundaries, focus, metadata-only rejection, failure isolation, locator safety, suggested-fetch round-trip, batch next-actions, per-item challenge marking, repo readable-text and emitted-payload budget accounting, per-item caller-budget bounds on HTML and container text, structural degradation markers, the repository item detail level selecting the `lines` array, and payload telemetry; the aggregate budget shortening content before dropping optional envelope fields, a provable pre-dispatch lower bound plus a post-dispatch measured minimum that renders content and rejects below-minimum budgets, clipped body-character accounting, a structurally degraded successful item emitting only `batch_payload_budget_degraded` with its `item allowance`, full text, `truncated: false`, and no `batch_total_budget_exhausted` notice, a requested link list charged against the item budget, and request-global pre-validation item indices across addressed windows |
| `provider_capability_contract` | None | 23 | Provider native-capability enforcement (brave_api/exa/tavily/firecrawl/serpapi/kagi), HTML-scraper none, domain-filter exclusivity, keyless source-provider inventory/keyless/default-exclusion/timestamp/freshness claims (incl. `nvd` freshness non-enforcement), credentialed-provider required-key posture/opt-in exclusion/engine-builder reachability with typed missing-key skips, `structured_api` exclusivity, AGENTS.md prose agreement |
| `provider_workstream_regression` | `mock` | 7 | Provider inventory (44 IDs), capability descriptors, constraint enforcement matrix, keyless vs optional-credential posture, URL dedup with stable IDs, Tavily sanitization, CodeGG backward-compatible deserialization |
| `egress_routing` | None (proxy composition under `egress`) | 35 | Egress config validation (incl. IPv6 literals), credential redaction, custom-dialer SSRF gate, deterministic HTTP/SOCKS/multi-hop composition, pool reuse, handshake cancellation/deadline, HTTPS TLS/SNI through CONNECT, gzip/Brotli decode with decoded-body limits, authenticated HTTP/SOCKS with credential non-forwarding, malformed-proxy fail-closed, routed redirects |
| `proxy_route_feasibility` | None (Eggress comparison under `egress`) | 11 (+1 with `egress`) | Loopback-only dynamic-proxy characterization: CONNECT authority and pinned-IP/Host/SNI behavior, HTTP forward and pin rejection, SOCKS5/SOCKS5H, authentication, proxy TLS, malformed route, timeout, pinned redirect, `NO_PROXY`, loopback refusal, handler-level pinned CONNECT and SOCKS5 targeting, proxy `407` mapping, redirect route-change refusal, and optional Eggress custom-dialer comparison |
| `fetch_proxy_route` | `mock` | 7 | `[fetch.proxy]` handler contract: `no_proxy` reporting for single and batch items, direct route metadata omission, `proxy_required` plaintext refusal before any direct request, unreachable-endpoint fail-closed, missing credentials before target lookup, `cache_only` under a proxy route, and the redacted `provider_status` proxy summary (requested at the `diagnostic` detail) without environment names |
| `snapshot_change` | `mock` | 8 | Persistent deterministic comparison across `new`/`same`/`changed`/`removed`, a container document's parts-backed text compared across a changed row, a metadata-only container document that refuses to store an empty baseline, sanitized storage and privacy, brief-projection retention, disabled and corrupt-store degradation, caller-key validation, and the no-store default |
| `documents` | `documents` (feature-off cases run without it) | 3 without the feature; 11 with it | Container-document extraction and outcome contract for CSV/TSV, EPUB, DOCX, XLSX, and PPTX, deterministic part order across repeated runs, the `documents_enabled` switch, the capability triad, and feature-off parity for CSV and container formats |

## Forge Adapter Tests (`tests/forge_adapter.rs`)

| Test | Focus |
|------|-------|
| `test_http_loopback_rejected` | HTTP loopback rejected by default |
| `test_http_private_address_rejected` | HTTP private address rejected by default |
| `test_https_private_dns_rejected_without_policy` | HTTPS private DNS rejected unless internal-forge enabled |
| `test_internal_forge_accepted` | Internal forge accepted when explicitly configured |
| `test_credential_bearing_http_rejected` | Credential-bearing HTTP rejected even with internal policy |
| `test_cross_origin_redirect_rejected` | Cross-origin redirect rejected |
| `test_ipv6_loopback_handled` | IPv6 loopback/private/documentation ranges handled |
| `test_nested_gitlab_namespaces_encoded` | Nested GitLab namespaces with slashes encoded |
| `test_gitea_without_base_url_reports_failure` | Gitea without base URL reports configuration failure |
| `test_resolved_ref_used_in_urls` | Resolved ref used correctly in URL construction |
| `test_nested_entries_preserved` | Nested repository maps preserve all entries within depth |

## Recipe Action Tests (`tests/recipes_next_actions.rs`)

| Test | Focus |
|------|-------|
| `next_action_template_keys_are_valid_for_target_tool` | Template keys match actual tool arg schemas |
| `research_evidence_gap_actions_have_evidence_gap_and_rationale` | All evidence gap actions populate evidence_gap and rationale |
| `every_recipe_step_tool_is_known_mcp_tool` | Recipe steps reference valid MCP tools |
| `next_action_tool_names_are_valid` | Next action tool names are in known list |
| `next_action_priorities_are_bounded` | Priority values within 1..=5 |
| `next_action_hints_capped_at_max` | Action count respects MAX_NEXT_ACTIONS |

## Adversarial Corpus (9 files, 271+ cases)

| File | Cases | Focus |
|------|-------|-------|
| `html_malformed.json` | 24 | Malformed HTML, deeply nested, broken attributes |
| `html_extended.json` | 31 | SVG, MathML, CDATA, template, noscript, prompt-injection markers |
| `structured_text.json` | 27 | JSON, JSONL, YAML, TOML, XML, CSV, diff, patch |
| `structured_text_extended.json` | 47 | Notebooks, reStructuredText, AsciiDoc, long lines |
| `url_edge_cases.json` | 31 | Scheme, path, length, malformed URL edge cases |
| `sanitize_edge_cases.json` | 19 | Control chars, framing, injection markers |
| `identity_edge_cases.json` | 16 | URL canonicalization, percent-encoding |
| `pdf_extended.json` | 28 | PDF magic bytes, encrypted, malformed xref, cyclic refs |
| `filesystem_extended.json` | 30 | Symlinks, path traversal, hidden paths, binary files |

## Fuzz Targets (23 registered targets)

Source of truth: `fuzz/Cargo.toml` [[bin]] entries.

| Target | Focus |
|--------|-------|
| `validate_url` | URL validation with default limits |
| `validate_redirect_target` | URL validation with permissive limits |
| `validate_redirect_chain` | Multi-hop redirect target sequences |
| `validate_content_type` | Content-type classification plus extraction with varying Content-Type |
| `chunk_boundary` | Bounded text splitting at various char boundaries |
| `mixed_utf8_extract` | HTML extraction from mixed UTF-8 and lossy bytes |
| `extract_content` | HTML extraction from strings |
| `extract_content_bytes` | HTML extraction from raw bytes |
| `strip_control_chars` | Control char stripping |
| `scan_injection_markers` | Injection marker scanning |
| `build_document_chunks` | Document chunking |
| `extract_pdf_text` | PDF text extraction |
| `canonicalize_url` | URL canonicalization via source_id |
| `sanitize_pipeline` | Full sanitize pipeline: strip → bound → scan |
| `bounded_response_reader` | Production bounded chunk-append logic (byte cap across streamed chunks) |
| `workflow_kind_parse` | Workflow kind parsing |
| `classify_absence` | Absence classification |
| `detect_entity_scoped_conflicts` | Entity-scoped conflict detection |
| `retrieval_failure_expansion` | Retrieval failure expansion across roles |
| `attempt_summary_generation` | Attempt summary generation |
| `workflow_resolution` | Workflow resolution |
| `research_role_mapping` | Research role mapping |
| `dependency_parse` | Typed dependency-evidence parsing (Cargo/npm/pip/Go/Maven/Gradle lockfile grammar) |

## Schema/Contract Tests (14 suites)

| Suite | Focus |
|-------|-------|
| `schema_identity_registry` | Identity function stability |
| `fetch_safety` | Fetch safety bounds |
| `security_applicability_corpus` | Security applicability pipeline |
| `security_applicability_contract` | Security applicability assessment contract |
| `mcp_http` | Loopback Streamable HTTP lifecycle, transport hardening, and compact-profile initialized `tools/list`; ignored `live-mcp-smoke` calls all canonical tools/aliases against public defaults, extracts a public PDF, and forces browser rendering with Cargo defaults on and no `mock`; `make live-release-smoke` reruns it with `--release` for solver timing |
| `security_applicability_regression` | Security applicability regression |
| `research_evidence_corpus` | Research evidence regression |
| `research_semantic_roles` | Research semantic role mapping |
| `recipes_next_actions` | Workflow hint generation |
| `evidence_bundle_handoff` | Evidence bundle packaging, including `trust_summary` source-only counts beside markers that fold both sources and fetched items, with deterministic bundle IDs |
| `evidence_integration` | Evidence integration pipeline |
| `structured_local_code_intelligence` | Structured local code intelligence (4-language fixtures, ranking, fallback, budgets, repo-map enrichment, and linked-worktree structured search preserving repository-relative paths) |
| `provider_capability_contract` | Provider native-capability enforcement contract |
| `egress_qualify_contract` | Egress qualification CI contract (exact target-set equality, per-target egress check, non-publishing, MSRV 1.89, route-seam trigger and symbol coverage) |

## Tool Consolidation Contracts (5 suites)

| Suite | Tests | Focus |
|-------|-------|-------|
| `mcp_tool_contract` | 34 | Canonical registry parity, sanitization, deterministic fingerprints, compact-profile size/all-name contract, the fetch canonical argument-property surface, the advertised output properties of all nine advertised tools, which the handlers emit or declare explicitly conditional, with mocked-forge and compact `repo_map` fixtures that emit `entries`, `important_files`, `commit_sha`, `tree_sha`, and `projection_entries_truncated`, and hermetic `fetch` and `web_search` fixtures; and the fourteen projected-argument probes that must stay callable in every schema profile |
| `mcp_schema_slimming` | 38 | Full/compact schema budgets and ceilings, batch per-target option advertisement, legacy-field acceptance, cross-profile goal/research_domain enum parity, the `repo_search` package-enrichment, pairing, and derived-ecosystem descriptions, the projected bundle array descriptions, the tool-matrix exemption sentence naming the exempt properties, and the five `response_detail` descriptions stating actual compact/brief link behavior and standard retrieval detail without claiming links |
| `mcp_2026_protocol` | 18 | Structured results, output schemas, repairable error contract, and field-scoped repair metadata for strict enums, freshness, includes, workflows, canonical conflicts, wrapped batch items, fetch/argument-envelope failures, and web_search freshness |
| `tool_inventory_parity` | 5 | One inventory across the contract registry, core follow-up gate, presets, SDK discovery, documented preset table, and documented canonical list; compatibility aliases stay routed but undiscoverable; the Python typed request surface covers every canonical input-schema property |
| `mcp_projection` | 71 | Brief/compact/standard/diagnostic projections: status, trust, security applicability summary and budget retention, provider and batch failure summaries, bounded failure details, repository/research reduction, character budgets, UTF-8 framing, intact over-800-character document extraction within budget, native advisory summary retention, payload budget fields retained, 15-task byte/retention trace, bundle identity; brief `next_actions` keep their executable fields, whole-file repository reads drop the duplicated `lines` array while spans keep it, and `structured_warnings` deduplicates by code, message, and sorted provider/result/source ids with an occurrence count while the `warnings` view deduplicates by provider and message without one, compact `repo_map` omits `root_entries` when every row is already in `entries` while keeping it when a root row sits outside `entries`, brief warning-code normalization stays `output_truncated: false` while truncating a code or content still sets it, brief fetch `chars_returned`/`total_chars_returned`/`telemetry.total_chars_returned` use the readable-text measure over projected items, brief retains requested structured content and nested truth markers, only true optional guidance and telemetry is dropped before any primary grouped record is omitted so dense grouped repo/research/security briefs retain their groups and protected truth markers (`routing_summary`, `suggested_fetches_omitted`, `next_actions_omitted`) with `output_truncated: true` and no omission warning when optional pruning fits, brief stops text clipping at the 512-character floor when the caller budget starts above it so retained warning messages and views stay non-empty even when protected evidence still exceeds the budget, tight-budget grouped/research/security/`repo_map` omission warnings keep both warning views in each tool's warning shape only after optional pruning is exhausted, raw fetch payloads without warning arrays gain a matched omission warning pair on omission and reprojection, focused outline-tail trimming retains a sole item on reprojection before any record omission while a fitting item keeps its complete outline, colon-containing free-form warning notices are truncated without splitting and stay aligned with their structured warning message, and a priority-capped suggested-fetch projection keeps scored suggestions ahead of complementary ones |

## Tool-Surface Evaluation (2 suites)

| Suite | Feature Gate | Tests | Focus |
|-------|-------------|-------|-------|
| `tool_surface_evaluation` | None | 5 | Labeled 43-fixture discovery corpus for full and compact profiles (top-1/recall@3/MRR), description/total/instructions/compact byte budgets, fingerprint determinism, forbidden-primary exclusion, synthetic next-action hydration mechanics |
| `tool_surface_live` | None (comparison `#[ignore]`d) | 1 (+1 ignored) | Layer 3 report contract (fingerprint, config, deltas); opt-in manual multi-model comparison via `EGGSEARCH_EVAL_MODEL` |

Corpus: `tests/fixtures/tool_surface/cases.json` (43 cases) with `README.md`
baseline (72906 per-tool serialized definition bytes, 1614 instruction bytes, 43/43 top-1; the
post-consolidation v0.3.9 figure was 73037 definition bytes before `repo_map`
stopped advertising `providers`). Re-run with `make eval-tool-surface`.

## Documentation Contract Tests (6 suites)

| Suite | Tests | Focus |
|-------|-------|-------|
| `docs_config_snippets` | 3 | TOML snippet validation, and the documented search-budget guard: every fenced `[search] timeout_ms` equals the shipped default unless the block is a pinned profile budget |
| `docs_provider_inventory` | 1 | Provider ID validation (code-derived from `KNOWN_PROVIDER_IDS`) |
| `docs_tool_names` | 5 | Tool name validation (code-derived from `src/mcp/server.rs`), the crate inventory that must name the nine canonical tools and the three callable aliases, and a stale tool-count phrase guard over the contract docs and architecture skill |
| `docs_safety_vocabulary` | 4 | Safety vocabulary validation |
| `docs_keyless_contract` | 9 | Keyless-core runtime contract |
| `docs_links` | 11 | Tracked Markdown fragment resolution against GitHub-style heading slugs; excludes untracked files and fails loudly when Git enumeration is unavailable |

## Comment House Style (1 suite)

| Suite | Tests | Focus |
|-------|-------|-------|
| `comment_house_style` | 5 | The comment house style enforced mechanically: no planning-artifact reference, no decorative separator, no append-only marker, a tree-wide and per-file ratchet on the comment corpus, and a seeded-violation self-check that proves each detector fires |

## Style Conformance (1 suite)

| Suite | Tests | Focus |
|-------|-------|-------|
| `style_conformance` | 5 | The production style contract enforced mechanically: no `todo!`, `unimplemented!`, or `dbg!` in production `src/`; no documentation-policy exemption in the stable native facade; a ratchet on the tree-wide exemption count and on the production counts of unwrap, expect, panic, subscript, and numeric-cast sites; and a seeded-violation self-check |

## Repository Hygiene

Deterministic `packaging/check-repo-hygiene.sh` runs in `make check` (`make hygiene`):

- forbidden transcript/log artifacts (`typescript`, `*.script`, coverage/profraw);
- ANSI escapes in unexpected root text artifacts;
- tracked build outputs (`target/`, `node_modules/`, etc.);
- oversized unexpected root blobs over 100 KiB (allowlist: `Cargo.lock`, `CHANGELOG.md`, `README.md`, `AGENTS.md`, `LICENSE`);
- tracked editor/temp files (`*.swp`, `*.bak`, `.DS_Store`).

`packaging/check-contract.sh` (part of `make check`) also runs
`packaging/check-packaged-assets.py`, which fails when an asset read by
`include_str!` or `include_bytes!` under `src/` is absent from
`cargo package --list`, so the published crate and the maturin sdist always
compile from the tarball they ship.

Feature-off document parity is part of `make check` through `make parity-check`,
which runs `cargo test --locked --no-default-features --test documents`. This lane
runs 3 feature-off cases; the suite runs 11 cases with `documents` enabled.

## CI Jobs

| Job | Duration | Feature Combos |
|-----|----------|----------------|
| `ci` | ~3min | fmt + clippy + no-default-features check + feature-off documents parity (`make parity-check`, 3 cases) + all-features tests + hygiene + packaging-check |
| `windows-portability` | ~4min | `cargo check --locked --all-features --target x86_64-pc-windows-msvc` on `windows-latest` with pinned Rust 1.89; routine PR/main sentinel so Windows cfg breakage cannot hide behind Linux-green CI |
| `python-native-qualification` | varies | Native wheel builds for five targets; exact abi3 qualification covers CPython 3.11–3.15 (25 smoke cells); native extension suite coverage is recorded separately below; extracted sdist offline rebuild and smoke; Cargo and Python dependency audits |

## Python Native Binding

| Suite | Runtime | Tests | Focus |
|-------|---------|-------|-------|
| `bindings/python/tests/test_native.py` | CPython 3.11–3.15; PyO3 extension | 28 (23 on release wheels; 5 debug-only barrier tests skip) | Ten-operation asyncio smoke, canonical schema/type coverage, typed method delegation and explicit null/false/empty preservation, async context manager, structured errors, Mode-Off local trust, bounded JSON conversion and invalid inputs, cycles, started-barrier cancellation with Rust drop/permit recovery, concurrent close with `client_closed` taxonomy, 32-call saturation and recovery, conversion-failure leak checks, sequential event-loop recovery, and default-config selection (`from_default_config`, explicit override, missing fallback, invalid TOML, token non-leak) |

Run from the repository root after installing the extension into an active
virtual environment:

```bash
maturin develop --manifest-path bindings/python/Cargo.toml --locked
python -m pytest -q bindings/python/tests
python -m compileall bindings/python/python/eggsearch
pyright bindings/python/python/eggsearch bindings/python/examples
```

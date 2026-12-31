# M003 — Cycle 3 cross-subsystem defect correctives

Status: active
Date: 2026-12-31
Owner: repository bug-hunt maintainers
Subsystem: repository bug hunt
Planning baseline: `2dbd9282768402d086020eb16b1da34dfb2ad7af` on `release/v0.4.5` (`eggsearch 0.4.5`)

Why active and not proposed: cycle-3 interrogation confirmed 38 concrete defects
(C3-F1–C3-F38) against the baseline source through five disjoint read-only
audits (fetch content/PDF, fetch transport/browser, MCP tools/CLI/startup, core
data/caches, and meta engines/workflows). All have deterministic expected
behavior, reproducible code paths, and no policy choice or external dependency
blocking the fix. The temporary interrogation file `bugs.md` is deleted once
this plan absorbs the inventory below.

## Source roadmap and milestone

`plans/subsystems/repository-bug-hunt-roadmap.md` (active). This is M003. The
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

Invariant. The fixes correct parser, render, solver-replay, lock, lifecycle,
scheduler, accounting, evidence-bundle, and safety-boundary truth so malformed,
duplicate, redirected, cancelled, or boundary inputs cannot silently drop,
duplicate, misclassify, misattribute, or stall work.

## Current implementation evidence at `2dbd928`

Cycle-3 interrogation inspected the owning modules, their tests, and the
architecture contracts. Findings were confirmed by source tracing, focused
existing tests, mock-server conformance checks, and read-only probes against
the baseline library. Existing tests miss these cases because they assert
local shapes, canonical inputs, or two-item boundaries instead of PDF
comments, raw HTML, nested lists, cross-origin redirects, cancelled futures,
duplicate hints, repro-scoped GitLab adapters, and three-item evidence budgets.
The defect inventory below records each exact source location, observed
behavior, and required outcome.

## Defect inventory and required corrections

| ID | Location | Defect and required correction |
|---|---|---|
| C3-F1 | `src/fetch/pdf_stream.rs:338-354,367-383` | PDF keyword scanning treats `stream` inside a `%` comment as a real stream keyword and skips the actual stream budget. Skip comments and literal/hex strings so a comment cannot masquerade as a stream header; add an adversarial corpus regression that fails on the baseline. |
| C3-F2 | `src/fetch/render/markdown_source.rs:227-228,288` | Raw HTML blocks and inline HTML events are dropped. Preserve `HtmlBlock` content as a raw block and keep inline HTML text in inline output. |
| C3-F3 | `src/fetch/render/blocks.rs:788,805` | `<li>` inline collection recursively includes nested lists, then renders the nested list again. Collect only the item's own inline text and render nested lists separately. |
| C3-F4 | `src/fetch/render/markdown_source.rs:117-133,180-183,250-251` | Block children inside a list item emit before item text and adjacent item text is word-joined. Flush or isolate item text around block-level events so blocks and item text keep source order. |
| C3-F5 | `src/fetch/render/notebook.rs:80-92` | A notebook cell whose `source` is a single JSON string is treated as empty and dropped. Accept both string and string-array source forms. |
| C3-F6 | `src/fetch/span.rs:167-170,669-734` | Explicit range expansion can shrink the requested range; Python indentation expansion fails to find a lower-indent `def`/`class` header and stops at same-indent lines. Union expanded bounds with the requested range and fix Python block discovery. |
| C3-F7 | `src/fetch/documents/extract.rs:241-258`, `src/fetch/detect.rs:515-526` | `application/tsv` is not recognized as tab-delimited, so rows with a comma in the header parse as comma CSV. Recognize `application/tsv` in both TSV helpers and test the comma-header case. |
| C3-F8 | `src/fetch/render/blocks.rs:584,648-690` | Inline collection joins words across `<br>` and blockquote paragraph boundaries. Insert boundary whitespace at `<br>` and block-level boundaries while preserving existing inline-tag boundary behavior. |
| C3-F9 | `src/challenge_replay/mod.rs:97-130,202`, `src/challenge_replay/altcha.rs:157`, `src/fetch/client.rs:379` | A cross-origin challenge response replays the issued pass cookie against the original URL, sending the issuer's cookie to the redirecting origin. For cross-origin responses replay at `response.final_url` (issuer) and store nothing; add a cross-origin integration regression. |
| C3-F10 | `src/challenge_replay/altcha.rs:122`, `src/meta/engines/mod.rs:965-987`, `src/meta/challenge/altcha.rs:247-263,316-325` | ALTCHA endpoint GET/POST inherit the solver client's redirect-following policy, unlike Anubis. Set a no-redirect policy on validated same-origin endpoint requests and test a redirect is not followed. |
| C3-F11 | `src/fetch/browser/profiles.rs:259-303,670` | `ProfileLock` is a no-op on Windows and unlinking the lock file on drop creates an inode race on Unix. Use Rust 1.89 std `File::try_lock`/`unlock` cross-platform and keep the lock file persistent; update the unsafe allow inventory and flock docs. |
| C3-F12 | `src/challenge_replay/altcha.rs:109-123`, `src/meta/challenge/altcha.rs:247-263,288-325` | ALTCHA challenge GET and verify POST each get the full timeout independently, ignoring the remaining solve/call deadline. Bound each request by `SolveBudget::remaining_time()` and refuse with `BOUND_WALL_CLOCK` before an expired request. |
| C3-F13 | `src/fetch/browser/navigate.rs:139-142,199-214,253`, `src/fetch/browser/lifecycle.rs:164-176` | Dropping the render future on timeout skips `finish_render` accounting and detaches interceptor/collector tasks and page/context cleanup. Add drop guards for render-finish accounting and task/page/context cleanup without releasing concurrency permits early. |
| C3-F14 | `src/fetch/limits.rs:82-118` | IPv6 site-local `fec0::/10` and NAT64 `64:ff9b::/96` / `64:ff9b:1::/48` classify as Public. Classify site-local and local-use NAT64 as Private and `64:ff9b::/96` by embedded IPv4. |
| C3-F15 | `src/core/config.rs:1739-1748`, `src/fetch/browser/types.rs:299-309`, `src/mcp/state.rs:233-238,318-328`, `src/fetch/origin.rs:173-190,326` | Zero browser global/per-origin concurrency passes validation and zero per-origin permits stall renders forever. Validate both fields are greater than zero in `AppConfig::validate` and `BrowserConfig::validate`; add config regression tests. |
| C3-F16 | `src/meta/challenge/anubis.rs:368-398,584-585`, `src/meta/challenge/ledger.rs:20-42` | Projection refusals for attempt ceiling, wall-clock ceiling, and unprojectable overflow are all recorded as `UnsafeBasePrefix`. Carry the typed reason (AttemptsExhausted, WallClockExhausted, MalformedParameters) into the ledger and update the projection tests. |
| C3-F17 | `src/mcp/tools/repo_fetch.rs:784-802,851,1089-1107,1195` | Workspace `repo_fetch` text and PDF paths discard line-range clamp truncation and emit no clamp warning, unlike the remote path. Compute requested-range clamping, emit a workspace clamp warning, and set `truncated`; add a workspace behavioral regression. |
| C3-F18 | `src/startup.rs:612-616,1325-1332` | `croncheck` opens `croncheck.lock` without creating the cron state directory, exiting ENOENT on a fresh state directory. Create the state directory before acquiring the lock and cover it with a helper test. |
| C3-F19 | `src/startup.rs:618-645` | An empty or unparseable lock record is treated as a live holder forever and a partial write leaks the lock file. Replace create-new/PID parsing with a persistent advisory std file lock; update `architecture/startup.md` and add contention/stale-content tests. |
| C3-F20 | `src/startup.rs:753-762,1057-1064` | Cron uninstall removes the crontab entry before failing when the PID record is missing or stale. Treat missing/stale records as no running process, stop first, and add a regression test for the absent/stale record helper. |
| C3-F21 | `src/mcp/tools/repo_fetch.rs:502-507,877-882`, `src/core/code_context.rs:136-168` | Code context is computed from sliced text with an absolute line number, so enclosing symbols resolve against the wrong lines. Compute context from the full source with the absolute target line (preserving sanitization) and extend remote/workspace regressions. |
| C3-F22 | `src/commands/providers.rs:11-15`, `src/mcp/tools/provider_status.rs:137-149` | CLI `providers` patches only enabled/configured for an enabled `local_workspace`, leaving `routable:false` and stale skip metadata. Share one patch helper that sets enabled/configured/routable and clears skip fields. |
| C3-F23 | `src/mcp/tools/batch_fetch.rs:290-295,351-567` | Pre-validation over the address window reports window-local indices in messages and repair hints. Use `window.from + i` for request-global item indices and add an offset regression. |
| C3-F24 | `src/core/quality.rs:432-455,526-540` | Freshness metadata selection ignores generic `SourceMetadata.published_at` and stops when structured metadata lacks its own timestamp. Add a fallback chain ending in `published_at` and regress a current generic timestamp. |
| C3-F25 | `src/core/repo_map.rs:589,695-714` | Mixed-case `"Gemfile.lock"` is compared to a lowercased path, so the lockfile branch is unreachable. Classify `gemfile.lock` by basename and add the classifier regression. |
| C3-F26 | `src/core/repo_query.rs:124-127,215-252` | Duplicate recognized key:value hints remain in `residual_query` because consumption compares only the final stored value. Consume every accepted recognized hint token while preserving malformed/unknown residual behavior. |
| C3-F27 | `src/core/retrieval_status.rs:194-197,229-235,269-270`, `src/core/evidence_postprocess.rs:137-159` | N/A-only roles count as attempted roles, and the legacy fallback marks successful provider dimensions as legacy absences, reporting zero complete roles and absence-only. Exclude NotApplicable from attempted roles and mark fallback success dimensions explicitly satisfied. |
| C3-F28 | `src/core/focus.rs:9-26,41` | Focus tokenization and phrase normalization use ASCII-only lowercasing for Unicode text. Use Unicode-aware lowercasing (ASCII fast path preserved) and add a non-ASCII case regression. |
| C3-F29 | `src/core/source_card.rs:254-269` | `parse_result_timestamp` formats non-millisecond inputs at millisecond precision, truncating sub-millisecond digits. Use `SecondsFormat::AutoSi` consistently and add a precision regression. |
| C3-F30 | `src/core/local.rs:418-449` | `is_eligible` scans ancestor components of an absolute path before relativizing to the root, rejecting paths whose root has a skipped ancestor component. Evaluate components on the root-relative path when under root and add the consistency regression. |
| C3-F31 | `src/meta/engines/gitlab_releases.rs:41-68`, `src/meta/engines/mod.rs:536-550` | `gitlab_releases` always calls the public wrapper with `project_id = None` and returns empty without I/O, ignoring `request.repo_scope`. Pass the repo-scope project path to the project releases endpoint and test the adapter path. |
| C3-F32 | `src/meta/engines/mod.rs:504-534`, `src/meta/engines/gitlab_code.rs:41-73`, `src/meta/engines/gitlab_issues.rs:42-67` | GitLab code and issues wrappers ignore `EngineSearchRequest.repo_scope` and hit global endpoints despite advertising repo filtering. Pass the repo scope to project-scoped endpoints and add a mock conformance regression. |
| C3-F33 | `src/meta/evidence_bundle.rs:306-337` | `apply_fetch_caps` breaks after the first item that exceeds `max_total_chars`, leaving all later fetch text untouched. Continue clipping remaining items to the shared budget and add a three-item regression. |
| C3-F34 | `src/meta/evidence_bundle.rs:47-58,311-313` | `source_links` are built before `max_fetched_items` truncation and `include_unfetched_sources: false` retains sources whose fetches were truncated. Reconcile sources and links with the retained fetch set and regress dangling links. |
| C3-F35 | `src/meta/adapter/web.rs:160-186,484-488` | Web-search attempts never set `TruncationEvidence::LimitReachedUnknown` when a provider saturates `candidate_limit`. Set the limit-reached-unknown evidence exactly as shared dispatch does and add an integration regression. |
| C3-F36 | `src/meta/suggested_fetches.rs:228,244-245,301-416`, `src/mcp/projection.rs:106-132` | Complementary fetch suggestions use `priority: 0` while ranked suggestions are 1-based, so projection sorts inferred suggestions ahead of scored ones. Rank complementary suggestions after scored priorities and regress capped projection order. |
| C3-F37 | `src/meta/dispatch/execution.rs:303-328,585-611` | Both deadline accounting arms classify a subquery with an already-completed job and a pending job as skipped instead of interrupted/partially completed. Count only never-started subqueries as skipped and add the scheduler regression. |
| C3-F38 | `src/meta/fetch_ranking.rs:441-447,861-881` | `extract_domain` returns raw case- and port-sensitive authority, letting the same host bypass `max_per_domain`. Normalize host case and default ports with the url parser and add a diversity regression. |

## Non-goals

- No change to MCP tool names, descriptions, schemas, provider inventory,
  routing policy, ranking policy, or fetch safety policy beyond the documented
  corrections above.
- No new dependencies, no production `reqwest`, and no live-network
  requirement in tests.
- No change to deterministic content-derived ID semantics.
- No reopening or amendment of closed subsystem plans/roadmaps; closure is a
  new record under `plans/closure/bug-hunt/`.

## Invariants that cannot regress

- Renderers and span selection never silently lose, duplicate, or reorder
  source content and never report truncation for fully returned content.
- Challenge pass cookies are replayed only to their issuing origin, solver
  endpoint requests stay on validated same-origin endpoints, and solve budget
  deadlines bind every request.
- File locks are exclusive cross-platform and never rely on lock-file unlink;
  cancelled browser renders still finish accounting and clean up tasks/pages.
- Evidence bundles honor all caps with consistent links and summaries; retrieval
  attempts and deadline statistics classify completed, partial, skipped, and
  not-applicable dimensions truthfully.
- Existing tool surface pins, warning/provider inventories, docs guards, style
  ratchets, and keyless tests stay green; canonical `make check` and
  `packaging/check-planning-consistency.py` pass on the closing tree.

## Work packages

1. **WP1 — Fetch content, rendering, spans, and document parsers (C3-F1–C3-F8).**
   Fix PDF comment-aware stream scanning; preserve raw HTML and inline HTML in
   Markdown rendering; de-duplicate nested HTML list text; keep list-item block
   ordering; accept string notebook sources; make explicit range expansion
   non-shrinking and Python-aware; recognize `application/tsv`; preserve
   `<br>` and blockquote paragraph boundaries. Add focused unit tests and the
   owning adversarial/fetch-safety/fetch-document regressions.
2. **WP2 — Challenge replay, browser locks/lifecycle, IPv6 policy, config, and
   Anubis ledger (C3-F9–C3-F16).** Replay cross-origin solves at the issuing
   origin; disable ALTCHA endpoint redirects; enforce solve deadlines across
   ALTCHA GET/solve/verify; replace libc flock with std file locks and keep the
   lock file; add cancellation drop guards for render accounting and
   tasks/page/context cleanup; classify IPv6 site-local/NAT64 prefixes; reject
   zero browser concurrency; record typed Anubis projection refusal reasons.
   Update static guards and hardening/fetch docs; add mock and unit regressions.
3. **WP3 — Repo fetch, startup/cron, CLI providers, and batch validation
   (C3-F17–C3-F23).** Surface workspace line-range clamp warnings and
   truncation; create the cron state directory and use a persistent std lock
   for croncheck; treat missing/stale PID records as absent on uninstall; compute
   repo code context from full source with absolute lines; share the
   local-workspace descriptor patch between CLI and MCP; report request-global
   batch validation indices. Update startup docs and add unit/behavioral
   regressions.
4. **WP4 — Core quality, repo map/query, retrieval summaries, focus, timestamps,
   and local eligibility (C3-F24–C3-F30).** Fall back to generic
   `published_at` for freshness; classify `Gemfile.lock`; remove duplicate
   recognized hints from residual queries; exclude N/A-only roles from attempted
   counts and fix legacy fallback success dimensions; make focus lowercasing
   Unicode-aware; preserve sub-millisecond timestamp precision; relativize
   absolute paths before eligibility component checks. Add inline and
   `tests/inventory_freshness.rs` regressions.
5. **WP5 — Meta engines, evidence bundle, web accounting, suggestions,
   dispatch deadline, and domain extraction (C3-F31–C3-F38).** Pass repo scope
   through GitLab code/issues/releases adapters; make evidence-bundle char and
   fetch caps consistent with links and unfetched-source retention; record
   candidate-limit saturation evidence on web attempts; rank complementary
   suggestions after scored candidates; classify completed-plus-pending
   subqueries as partial; normalize domains case- and default-port-insensitively.
   Add conformance, integration, dispatch, and evidence-bundle regressions.
6. **WP6 — Integration, docs, inventory, gate, and closure.** Run focused unit
   and integration suites, `cargo fmt`, clippy, test-list measurements, update
   affected architecture/docs and `architecture/test-inventory.md` (and
   `CHANGELOG.md` under Unreleased `### Fixed`), run canonical `make check` with
   retained evidence, write `plans/closure/bug-hunt/003-status.md` mapping every
   C3-F1–C3-F38 to its change and test, update plan/roadmap/registry to closed
   together, run `python3 packaging/check-planning-consistency.py` and the final
   gate on the closing tree, then commit and push to `origin/release/v0.4.5`.

## Verification commands

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --lib
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --bin eggsearch
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test adversarial_corpus
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test fetch_safety
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test engine_api_conformance
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test research_workflow
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test batch_fetch_retrieval
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo clippy --locked --all-targets --all-features -- -D warnings
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

## Acceptance criteria

1. All 38 findings C3-F1–C3-F38 are fixed with regression tests that fail on the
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
  directions recorded in `plans/closure/bug-hunt/003-status.md`.

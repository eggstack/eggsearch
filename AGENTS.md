# AGENTS.md

eggsearch is a lightweight MCP search/fetch server for AI agents (live metasearch with RRF dedup, bounded fetch, deterministic evidence bundles). Transports: client-owned `mcp stdio` or explicit loopback-only `mcp serve`.

Single library + binary crate, not a workspace. Stable contract is MCP tools (10) plus CLI, with a narrow native operation facade in `src/sdk.rs`; the remaining Rust module tree has no general semver library guarantee (see `src/lib.rs` and `architecture/python-library.md`). Dependency flow: `core <- meta <- mcp <- commands`; `challenge_replay` depends on `meta` and `fetch` and is used by `mcp` and `commands`; `fetch` remains independent of `meta`. Start with `src/lib.rs` (module map) and `architecture/overview.md` (component index); operator docs live in `docs/`.

## Build & verification

From project root. CI pins Rust 1.89 (`rust-version` in `Cargo.toml`); edition 2021.

```bash
make check  # canonical gate (= CI): fmt + clippy + no-default check + documents feature-off parity + all-features tests + hygiene + dependency-policy + packaging-check
make release-check  # check + docs + release build + publish dry-run
make bench-check  # compile-check the Criterion perf harness (characterization only, never a threshold); fuzz: make fuzz-smoke
```

Feature flags: `pdf`, `browser`, and `documents` are enabled by Cargo defaults; `mock` is the test-only engine harness (**required for integration/corpus tests**, and plain `cargo test` misses most of them); `egress` is opt-in and excluded from prebuilt/default binaries; `live-smoke` implies `mock`; `live-mcp-smoke` is the opt-in real MCP/network smoke that retains default `pdf`/`browser`/`documents` and does not enable `mock`. Both live smoke targets are ignored by default. Tests must pass keyless: CI blanks all credential env vars, so missing credentials are provider-scoped skips, never global failures. Tests must not require network.

```bash
cargo test --locked --features mock --test web_search_integration  # single suite
cargo test --locked --all-features --test dispatch_fault_injection
cargo test --locked --all-features --test tool_surface_live -- --ignored  # opt-in, needs EGGSEARCH_EVAL_MODEL
```

## Conventions

- **Comments:** keep only what the code cannot say; house style in `skills/eggsearch-dev/SKILL.md` § Code Style, enforced by `tests/comment_house_style.rs`. `cargo fmt` required (CI fails on `cargo fmt --check`).
- **Stable IDs are content-derived FNV-1a** (`src/core/identity.rs`). Never random UUIDs; never change ID semantics (breaks corpus regression + cross-tool dedup).
- **Keyless HTML scraping is first-class, not legacy.** The shipped default providers are HTML engines (ADR-0006). Upstream markup drift is a maintenance cost of the design, never a reason to replace, hide, or deprioritise a scraper in favour of an API. A parser that silently reports zero results when the page shape changed is a correctness defect, not a degraded mode. The required shape is four outcomes (results / explicit empty state / structural break / blocked page) enforced by `finalize_scrape()` and captured fixtures; a parser that returns empty rows on drift fails `tests/engine_parse_conformance.rs`. See `architecture/engines.md` § Scraper Fidelity.
- **Sanitize all untrusted text** through `src/core/sanitize.rs` / `sanitize_field()`.
- **Bound all untrusted I/O**: forge responses only via `read_bounded_body()` / `read_bounded_response()` / `read_with_budget()` (never bare `.text()`/`.bytes()`/`.json()`); bounded git execution via `run_bounded_command()` (process-group kill on timeout/cap breach).
- **No `reqwest` in production source** (guard-enforced): outbound HTTP goes through `eggfetch-core`; SSRF/retry/truncation policy stays in eggsearch. `egress` route is provider-upstreams only — dynamic fetch (`web_fetch`/`batch_fetch`/`repo_fetch`) stays direct, never falls back.
- Hygiene rejects tracked transcripts, ANSI dumps, build outputs, and stray root blobs — keep debug artifacts under `/tmp` or untracked.
- `commit_sha` comes from the resolved ref (`resolved_ref_name`), not the entry object SHA.
- `CacheScope::Profile` uses the opaque profile ID, never the display name. Invalid explicit browser path is `ExplicitPathInvalid` — do not fall back to auto-discovery.
- `integrate` prints by default; mutate only with `--apply` (atomic, backed up, `eggsearch` entry only). Never register `target/debug` binaries — require an installed executable or explicit `--executable`.
- Tool/probe inventories are code-derived (`tests/docs_tool_names.rs` from `src/mcp/server.rs`, `tests/docs_provider_inventory.rs` from `KNOWN_PROVIDER_IDS`): never invent tool-like or provider names in docs; keep prose in agreement with the code.
- Performance hot paths use shared immutable inventory/cache ownership and score/select candidates once; preserve deterministic tie ordering when changing selectors. Fetch timeout overrides reuse the shared transport for equal/shorter values and build one widened client for longer values; batch setup remains one adjustment per call.
- Direct Tokio features are explicitly qualified in `Cargo.toml`; rmcp `client` + `transport-child-process` are required for the `integrate --apply` stdio verification path. There is no rmcp Streamable HTTP *client* feature — `integrate --apply` HTTP verification is a hand-rolled `eggfetch-core` client (`src/integrations/http_verification.rs`).

## Where things go

Guard-enforced by `tests/static_guards.rs` (fail-closed; see `architecture/maintenance.md` for the ownership table):

- MCP tools call the `MetadataSearchAdapter`, never engines directly. New tools: dedicated module under `src/mcp/tools/` (shared validation in `common.rs`, goal/workflow resolution in `canonical.rs`), register in `src/mcp/server.rs` — exactly 9 advertised tools (plus three callable compatibility aliases) unless tool-matrix, docs contract tests, and CodeGG docs move in the same change.
- New engines implement `SearchEngine::search(&EngineSearchRequest)`; unsupported capabilities stay explicit (dispatch emits capability-skip attempts, never silent omissions). New providers also declare 24-flag `ProviderCapabilities`, add the ID to `KNOWN_PROVIDER_IDS`, document native-vs-local enforcement in `docs/provider-setup.md`, extend `tests/provider_capability_contract.rs`. Native enforcement: `brave_api` natively enforces safe-search, freshness/date-range, language, region, news; `exa` natively enforces freshness/date-range, domain filters, result timestamps; `tavily` natively enforces safe-search, freshness/date-range, language, region, domain filters, news; `serpapi` natively enforces safe-search, language, region; `kagi` natively enforces safe-search, freshness/date-range, region, domain filters, result timestamps. Domain filters are natively enforced only by providers advertising `supports_domain_filters` (currently `exa`, `kagi`, `tavily`); all other domain filtering is local approximation. `arxiv` is the only `ProviderKind::StructuredApi` provider (additive variant; existing wire values unchanged). Source of truth for native enforcement is `tests/provider_capability_contract.rs` (full matrix in `architecture/maintenance.md` § New engines and providers) — do not edit these claim strings to match prose preferences.
- Domain workflows (`repo`/`research`/`security`) share `WorkflowExecution`/`RetrievalAttemptSet`/`FetchCandidateBuilder` primitives but keep typed planners/grouping/builders — do not flatten into one generic workflow.
- Ordinary files must stay under 1,600 lines / 80 KB; larger modules carry explicit ratchet ceilings and next-slice notes in `architecture/maintenance.md`.

Conventions (kept in sync by discipline, not guards; see `architecture/maintenance.md` § Keep-in-sync lists):

- Release production is owned by Eggpack: `release/eggpack/` is the producer authority and `.github/workflows/release-eggpack.yml` is **generated** — never edit it by hand, regenerate it and prove it with `make producer-drift`. Keep in sync: `release/eggpack/` + `packaging/release-inputs.txt` + `packaging/expected_release_assets.py` + the packaging guards + egress qualification matrix + installers + updater + install docs (`make packaging-check`); `architecture/test-inventory.md` + `architecture/testing.md` + `skills/eggsearch-dev/SKILL.md` when adding/renaming suites. `CHANGELOG.md` entries are append-only history.
- New tests extend behavioral suites (`mcp_tools`, `web_search`/`web_fetch` integration, `provider_routing`, `provider_probe_conformance`, `repo`/`research`/`security` workflow, `evidence_contract`); packaging behavior belongs under `packaging/test-install.sh` and `packaging/test-install.ps1`; multi-step regressions go in `corpus_runner.rs`; pure functions get `proptest` files; provider failures go in `dispatch_fault_injection.rs`. Historical phase-suite names are retired; use behavioral suite names. Placement authority is the table in `architecture/testing.md`; per-suite counts live in `architecture/test-inventory.md`.
- Prefer a pointer to the owning `architecture/` section over restating a rule here. The code-derived inventory guards catch wrong tool/provider names, but nothing catches a rule or status sentence duplicated into this file — that duplication is what goes stale.

## Architecture index

Contributor deep dives live in `architecture/`; start at `overview.md`, then jump by task:

| Task | Read first |
|------|-----------|
| Add/change an MCP tool or response shape | `mcp.md`, `codegg-contract.md`, `evidence-workflow.md` |
| Add/change a provider or engine | `engines.md`, `meta.md`, `config.md` |
| Touch search orchestration, dispatch, RRF, grouping | `meta.md`, `evidence-workflow.md`, `research.md`, `security.md` |
| Touch fetch, cache, browser, or safety bounds | `fetch.md`, `hardening.md` |
| Touch config, CLI, integrations, service, update | `config.md`, `commands.md`, `integrations.md`, `startup.md`, `packaging.md` |
| Touch local workspace or repo map | `local-workspace.md`, `core.md` |
| Touch tests, fuzz, or benchmarks | `testing.md`, `hardening.md`, `build.md` |
| Plan, register, hand off, or close a milestone | `maintenance.md` § Plans registry, `plans/registry.md`, `plans/003-planning-process.md` |
| Extension rules, ownership, hygiene | `maintenance.md` |

## Skills

Canonical sources in `skills/` (mirrored via `.opencode/skills/` and `.agents/skills/`): `eggsearch-architecture` (crate layout, provider model, adapter), `eggsearch-dev` (commands, suites, pitfalls, doc sync), `eggsearch-mcp` (tool selection, workflows, evidence), `eggsearch-planning` (plans/ registry, status vocabulary, closure evidence), `eggsearch-release` (release process with `architecture/release.md`). Edit `skills/` only; never edit the mirror symlinks directly.

## Plans

`plans/` follows the registry convention (`plans/registry.md`, process in `plans/003-planning-process.md`, checklist in `skills/eggsearch-planning/SKILL.md`): ADRs in `adrs/`, roadmaps in `subsystems/`, handoffs in `implementation/`, gates in `closure/`, traceability in `archive/`. Do not create unregistered work; corrective work is a new plan, never a silent amendment. Read `plans/registry.md` for the active workstream before planning — do not rely on a summary of it, including this one.

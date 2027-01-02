# Configuration

The config file is optional. eggsearch reads it from a platform-specific
location:

- Linux: `$XDG_CONFIG_HOME/eggsearch/config.toml`, usually
  `~/.config/eggsearch/config.toml`
- macOS: `~/Library/Application Support/eggsearch/config.toml`
- Windows: `%APPDATA%\eggsearch\config.toml`

If no config file is found, built-in defaults apply.

Most users can leave the config file absent and use the built-in defaults. If
you want a complete starter file, see [Keyless Default](#keyless-default)
below. The following sections describe optional settings and advanced controls.

## MCP Tool Schema Profile

The server advertises the complete nine-tool schema by default. Direct clients
with tight model contexts can opt into a smaller advertisement in the same
config file:

```toml
[mcp]
schema_profile = "compact"
brief_max_chars = 8000
excerpt_budget_chars = 4000
tool_preset = "full"
```

Compact mode keeps all nine tool names and required inputs, trims optional
schema guidance, and omits `outputSchema` metadata. Runtime argument parsing
and tool behavior are unchanged; advanced accepted inputs can still be sent.
Omitted `response_detail` defaults to `brief` in the compact schema profile
and `compact` in the full schema profile; explicit `diagnostic`, `standard`,
`brief`, or `compact` calls override it. `brief_max_chars`
defaults to 8,000 and must be between 512 and 32,000. Brief output preserves
status, source identity, trust, critical warnings and security applicability;
when applicability records exceed the budget, per-state totals remain in
`applicability_summary`; omitted provider failures and batch member indexes
are also counted. When `brief_max_chars` starts above the 512-character
clipping floor, text clipping stops at 512 characters so warning messages and
warning views stay intact even when protected evidence still exceeds the
budget; a caller budget at or below 512 uses its own budget. The structured
result and text fallback are both brief.
Switch to `schema_profile = "full"` for complete
schema guidance and the compact-by-default response behavior.

`tool_preset` selects how many tools `tools/list` advertises. It defaults to
`full` and accepts `full`, `research`, `code`, or `minimal`; any other value is
a parse error naming the four accepted values. Resolution order is fixed:
contract metadata, then compact schema projection, then the preset filter.
`tool_preset` does not change the `response_detail` default, which is controlled
by `schema_profile`. The `full` preset with the full schema matches the
pre-capability advertisement.

| Preset | Tools advertised |
|--------|------------------|
| `full` | `build_evidence_bundle`, `fetch`, `knowledge_brief`, `provider_status`, `repo_map`, `repo_search`, `research_search`, `security_search`, `web_search` |
| `research` | `provider_status`, `web_search`, `knowledge_brief`, `research_search`, `fetch`, `build_evidence_bundle` |
| `code` | `provider_status`, `web_search`, `repo_search`, `repo_map`, `fetch`, `build_evidence_bundle` |
| `minimal` | `web_search`, `fetch`, `build_evidence_bundle` |

Hidden tools are hidden from `tools/list` only. They still execute when called
directly, their argument schemas are unchanged, and no tool is removed or
renamed. `next_actions` and the pointer lists `recommended_actions`, `steps`,
`fallbacks`, and `step_tools` are filtered to the active preset so a model is
never pointed at a tool it cannot see; each pointer drop is counted in the
additive `next_actions_omitted` total and, whenever any pointer drops, in the
additive `tool_pointers_omitted` breakdown (`next_actions` includes projection
drops and `recommended_actions`). Entries without a string tool name are
dropped and counted rather than rewritten. Compact presets reduce the
advertised schema while preserving the required tool definitions.

`excerpt_budget_chars` defaults to 4,000 and must be between 256 and 32,000.
It is one response-wide ceiling on card passage text, including `snippet` and
`excerpts[].text`. It is measured in serialized characters including the
`<<<EXTERNAL_UNTRUSTED …>>>` framing, not per card or in tokens. It applies to
`compact` and `brief` only; `standard` and `diagnostic`
responses are unchanged. Within the budget, passages whose normalized token
shingles overlap by at least 0.80 collapse to the earliest occurrence, so an
identical snippet repeated across results is not paid for twice. The response
reports the outcome in a top-level `excerpt_economy` object
(`budget_chars`, `considered_count`, `admitted_count`, `redundant_count`,
`over_budget_count`, `clipped_count`, `chars_before`, `chars_after`), and a
card whose passages were removed carries `excerpts_suppressed`. Suppression
never reorders results, changes a stable ID, or drops a whole result.

## Provider Requirements

All 44 built-in providers:

| Provider | Kind | Requires | Notes |
|----------|------|----------|-------|
| `duckduckgo` | html_scrape | none | Default generic provider |
| `brave` | html_scrape | none | Default generic provider |
| `startpage` | html_scrape | none | Selectable; the upstream Anubis proof-of-work wall is solved by default |
| `yahoo` | html_scrape | none | Default generic provider |
| `mojeek` | html_scrape | none | |
| `searxng` | json_api | `base_url` | Requires `[search.searxng]` config |
| `brave_api` | api_key | `BRAVE_API_KEY` | |
| `exa` | api_key | `EXA_API_KEY` | Exa semantic search (native freshness/domain filters, highlights on excerpt demand) |
| `tavily` | api_key | `TAVILY_API_KEY` | Tavily search (native safe-search/freshness/language/region/domain/news, chunks on excerpt demand) |
| `serpapi` | api_key | `SERPAPI_API_KEY` | SerpApi Google search (native safe-search/language/region; `base_url` is the full endpoint URL) |
| `kagi` | api_key | `KAGI_API_KEY` | Kagi Search API v1 (native safe-search/freshness/region/domain/timestamps; billed separately from a Kagi subscription) |
| `github_code` | api_key | `GITHUB_TOKEN` | |
| `github_issues` | api_key | `GITHUB_TOKEN` | |
| `github_releases` | api_key | `GITHUB_TOKEN` | |
| `gitlab_code` | api_key | `GITLAB_TOKEN` | |
| `gitlab_issues` | api_key | `GITLAB_TOKEN` | |
| `gitlab_releases` | api_key | `GITLAB_TOKEN` | |
| `gitea_code` | api_key | custom env | Requires `base_url` in `[search.api.gitea_code]` |
| `gitea_issues` | api_key | custom env | Requires `base_url` in `[search.api.gitea_issues]` |
| `gitea_releases` | api_key | custom env | Requires `base_url` in `[search.api.gitea_releases]` |
| `osv` | json_api | none | Security advisory search |
| `github_advisory` | api_key | `GITHUB_TOKEN` | GitHub Security Advisories |
| `nvd` | json_api | none | NIST National Vulnerability Database |
| `cisa_kev` | json_api | none | CISA Known Exploited Vulnerabilities |
| `rustsec` | json_api | none | RustSec Advisory Database |
| `crates_io` | json_api | none | crates.io package metadata |
| `pypi` | json_api | none | PyPI package metadata |
| `npm_registry` | json_api | none | npm package metadata |
| `go_pkg` | json_api | none | Go Proxy module metadata |
| `maven_central` | json_api | none | Maven Central artifact metadata |
| `nuget` | json_api | none | NuGet package metadata |
| `rubygems` | json_api | none | RubyGems gem metadata |
| `packagist` | json_api | none | Packagist package metadata |
| `openalex` | json_api | none | OpenAlex scholarly search |
| `crossref` | json_api | none | Crossref scholarly search |
| `semantic_scholar` | api_key | `SEMANTIC_SCHOLAR_API_KEY` | Semantic Scholar scholarly search |
| `sourcegraph` | api_key | `SOURCEGRAPH_API_KEY` | Sourcegraph code search |
| `firecrawl_developer` | json_api | optional `FIRECRAWL_API_KEY` | Firecrawl Developer Index (keyless-optional; enable in [search.providers]) |
| `wikipedia` | json_api | none | MediaWiki Action API article search (enable in [search.providers]) |
| `arxiv` | structured_api | none | arXiv Atom metadata API with shared request pacing (enable in [search.providers]) |
| `pubmed` | json_api | optional `NCBI_API_KEY` | NCBI E-utilities PubMed search (optional `NCBI_API_EMAIL` contact identity) |
| `hn_algolia` | json_api | none | Hacker News story search with native freshness filters |
| `github_repositories` | json_api | optional `GITHUB_TOKEN` | GitHub repository discovery (not code search) |
| `local_workspace` | local | none | Requires `[local]` config |

`provider_status` returns `routable: true` only when a provider is both enabled and fully configured. Non-routable providers include a `skip_reason` explaining why (e.g. "API key not configured", "SearXNG base_url not configured") and a machine-readable `skip_code` (e.g. `missing_api_key`, `missing_searxng_config`, `disabled_by_user`, `cooldown_active`).

The `Kind` column is the `provider_status` `kind` field. `structured_api` was added alongside `html_scrape`, `json_api`, `api_key`, and `local` for structured non-JSON upstream contracts (the arXiv Atom feed). It is purely additive: existing wire values are unchanged, and harnesses should treat an unrecognized `kind` string as an opaque category.

## Search Defaults

The shipped generic search defaults require no API keys:

- `duckduckgo`
- `brave`
- `yahoo`

Other built-in providers can be enabled explicitly. Credentialed providers
are disabled by default and produce provider-scoped skip telemetry when
credentials are absent.

| Setting | Default |
|---------|---------|
| `mode` | `live` |
| `default_max_results` | `10` |
| `max_results_cap` | `50` |
| `max_query_chars` | `512` |
| `timeout_ms` | `15000` |
| `sanitize_output` | `true` |
| `cache_ttl_seconds` | `300` (`0` disables; max `86400`) |
| `cache_max_entries` | `128` (`1`–`4096`) |

Every field in the table is also the field-level serde default, so a partial `[search]` table (for example only `timeout_ms`) inherits the remaining built-ins. `[search.providers]` follows the same rule only when the table is **absent**: an explicitly present empty `[search.providers]` table stays authoritative and empty, and validation then reports that live mode has no traditional or API providers. This keeps a deliberate empty provider set from being silently repopulated.

Profiles are advisory. The built-in profiles are `generic`, `coding`, `security`, and `research`. eggsearch skips unavailable providers and reports warnings instead of failing the request.

`repo_search` `goal` advertises its complete accepted vocabulary (understand, architecture, debug, migration, security, dependency, performance, compare, pre_change, post_change, api_comprehension, repository_architecture, error_investigation, version_migration, security_review, dependency_evaluation, performance_investigation, comparative_research, pre_change_evidence, post_change_review, api, repo_architecture, error, research, comparative, pre-change, prechange, post-change, postchange); the short spellings select workflow coverage and `goal = "debug"` enables exact-error behavior. Legacy `mode = "exact_error"`, `profile`, `workflow`, and `include_*` booleans remain accepted for backward compatibility.

## Intent-Aware Provider Routing

`web_search` derives a retrieval intent from the query. Routing can add
specialist providers to the default candidate set, such as `osv` for a security
query or `github_code` for a code query. Routing only adds providers. It never
removes or reorders explicitly requested, profile, or default providers.

```toml
[search.routing]
intent_mode = "apply"     # "off" | "apply"
max_extra_providers = 2   # 0..=4
```

| Setting | Default | Bounds | Meaning |
|---------|---------|--------|---------|
| `intent_mode` | `apply` | `off`, `apply` | `off` derives and reports the intent plus the routing decision but adds nothing. `apply` admits the intent's preferred providers. |
| `max_extra_providers` | `2` | `0`–`4` | Cap on providers added by one routing decision. `0` reports without adding. |

Precedence is fixed: an explicit `providers` argument wins, then a supplied
`profile`, then the default path plus intent additions, then the existing
cooldown and health filter.

| Derived intent | Preferred providers, in order | Capability each must declare |
|---|---|---|
| `web`, `docs` | none | none |
| `code` | `github_code`, `gitlab_code`, `gitea_code`, `sourcegraph` | declares code-search or repository-filter support |
| `issues` | `github_issues`, `gitlab_issues`, `gitea_issues`, `firecrawl_developer` | declares issue-search support |
| `releases` | `github_releases`, `gitlab_releases`, `gitea_releases` | declares release-search support |
| `security` | `osv`, `github_advisory`, `nvd` | declares security-search support |
| `news` | `tavily`, `brave_api` | declares news support |

`rustsec` is deliberately absent from the `security` row: it serves advisory-ID lookup only, so a routed keyword query would always fail as an unsupported operation rather than return evidence.

A candidate is admitted only when it is enabled in `[search.providers]`, was
actually built into the engine set, is not cooling down, is admitted by the
keyword-query allowlist, and satisfies the capability predicate for its table
row. Each disposition is reported in `provider_status` as `added`,
`already_selected`, `not_enabled`, `not_built`, `cooling_down`,
`keyword_unsupported`, `capability_missing`, or `cap_exceeded`. A candidate
excluded for capability reasons emits the `intent_routing_capability_excluded`
warning rather than being silently dropped; `keyword_unsupported` names a
provider that knows the subject but cannot answer a keyword query, such as
`rustsec`.

`intent_mode` defaults to `apply`, adding eligible specialists to the candidate
set based on query intent. Set it to `off` to report the routing decision
without adding providers. Explicit providers and profile choices keep precedence.

## Offset Windows, Progress, and Tasks

Long-running reads accept a random-access window instead of returning one
truncated payload.

```toml
[mcp.tasks]
enabled = false
ttl_ms = 300000
max_concurrent = 4
poll_interval_ms = 1000
```

| Setting | Default | Bounds | Meaning |
|---------|---------|--------|---------|
| `enabled` | `false` | none | Exposes the MCP Tasks extension to clients that negotiate it. While off, every long call runs synchronously. |
| `ttl_ms` | `300000` | `1000`–`3600000` | Lifetime of a task record held in process memory. |
| `max_concurrent` | `4` | `1`–`16` | Concurrent task cap. Above it, a call silently falls back to the synchronous path instead of returning an error. |
| `poll_interval_ms` | `1000` | `250`–`10000` | Suggested client polling interval reported with a task. |

**Offset windows** are always available and need no configuration. Canonical
`fetch`, its direct-call compatibility aliases `web_fetch` and `batch_fetch`,
and `research_search` accept optional `offset` and `limit` for random access
over what they address. A read is the original request re-specified with the
window; nothing is stored server-side.

| Tool | Unit | `offset` | `limit` default | `limit` ceiling |
|------|------|----------|-----------------|-----------------|
| `fetch` web item (`items[i]`) | characters of the joined chunk text | zero-based scalar offset | the effective item `max_chars` | `[fetch].max_chars_cap` |
| `fetch` request items | items | zero-based item index | `max_items` | `[fetch].batch_max_items_cap` |
| `web_fetch` | characters of the joined chunk text | zero-based scalar offset | the effective `max_chars` | `[fetch].max_chars_cap` |
| `batch_fetch` | items | zero-based item index | `max_items` | `[fetch].batch_max_items_cap` |
| `research_search` | non-empty result groups | zero-based group index | the `max_groups`-derived page size | 14 (`RESEARCH_PAGE_GROUPS`) |

In canonical `fetch`, item-level `offset`/`limit` on a web item address its
document characters, while top-level `offset`/`limit` window the request
`items` collection. Document windows apply only to web items. `web_fetch` also
accepts `start_index` for `offset`, `max_length` for `max_chars`, and
`question` or `prompt` for `focus` as wire compatibility aliases; see the
[tool matrix](tool-matrix.md#legacy-call-compatibility-and-web-field-aliases).
Aliases do not change the window rules below.

Ranges are half-open `[from, to)` in Unicode scalar values (or item indexes for
collection windows) and clamp rather than error: an offset at or past the end
returns an empty window with `from == to == total` (and `text == ""` for a
document window). A response is addressed when at least one of `offset`/`limit`
is supplied; addressed responses carry `text_from`/`text_to`/`text_total`/`doc_id`
for a web document window, `item_from`/`item_to`/`item_total` for a request item
window (including canonical `fetch` and `batch_fetch`), or `group_from` plus
`aggregate_scope`/`total_groups`/`returned_groups` for `research_search`, and
`next_offset` whenever more units remain. `web_fetch` also reports
`focus_scope: "document"` when a non-null `focus` accompanies the read. A request
item window that omits request items emits `fetch_items_windowed`; an offset at
or past `item_total` emits `fetch_offset_past_end`.

`text_total` is the Unicode scalar count of every chunk text joined by a single
`\n`, measured before control-character stripping and before trust framing;
`document.text_chars_returned` stays window-scoped. `doc_id` is the deterministic
`doc_<16hex(url, title, kind)>` document identity, not a content hash, so two
different bodies at one URL under one title share it.

`limit = 0` is `invalid_semantic_value`: `repair.field = "limit"` for a request
item window (`fetch` or `batch_fetch`) or `web_fetch`, and
`repair.field = "items[i].limit"` for a canonical `fetch` item document window.
A request item or group `limit` above the server maximum is clamped and reported
in `structured_warnings` under `max_results_clamped`. An addressed request whose
plan bound the server had to clamp is `plan_mismatch` (`focus_max_chars` above
`[fetch].max_chars_cap`; `max_items` or `max_total_chars` above their `[fetch]`
caps; `max_results` above `[search].max_results_cap` or `max_per_group` of 0).
Reading by offset never widens a bound: the effective timeout is
`min(caller timeout_ms, [fetch].timeout_ms)`, and no call exceeds its
character, item, or group ceiling.

**Progress** is emitted only when the client supplies a progress token. It is
rate-limited to one notification per 250 ms, capped at 64 notifications and
4 KiB per call, carries counts rather than content, and is sent without ever
delaying the response.

**Tasks** require the client to declare the extension; otherwise the call stays
synchronous. Cancellation is cooperative. Task ids are transport state and never
enter evidence identity.

## Challenge Solving

Some keyless upstreams answer a request with a computational proof-of-work
challenge instead of results. Proof-of-work solving is in-process and
permits nothing else: no interactive CAPTCHA, image puzzle, OCR, human or
third-party solving service, credential bypass, proxy rotation, or
user-agent spoofing. The capability is on by default.

```toml
[search.challenge]
enabled = true            # default; set false to disable the solver
max_difficulty = 6        # Anubis ceiling; difficulty 6 is ~16.8M candidates
max_attempts = 100000000  # candidate / PBKDF2-derivation ceiling per solve
timeout_ms = 20000        # wall-clock ceiling per solve; the request deadline still binds first
cookie_ttl_seconds = 240  # pass-cookie reuse window, per provider and per fetch origin
```

| Setting | Default | Bounds | Meaning |
|---------|---------|--------|---------|
| `enabled` | `true` | none | Turns the solver on. While off, every challenged provider behaves exactly as it did before the capability existed. |
| `max_difficulty` | `6` | `1`–`10` | Refuses an Anubis challenge whose published `rules.difficulty` is above this. This is the operator cost knob, not a fixed engine constant. The default covers the difficulty Startpage publishes today. A `sha256` challenge publishes leading zero bits and is compared as `ceil(bits / 4)`, so the same ceiling stays fast-equivalent. |
| `max_attempts` | `100000000` | `1`–`100000000` | Hard candidate ceiling for one solve. A solve that reaches it fails; it never loops. The default sits above what the wall clock can spend at measured release speed, so `timeout_ms` governs the cost while the ceiling still refuses a projected difficulty 7 (`16^7` candidates). |
| `timeout_ms` | `20000` | `100`–`30000` | Wall-clock ceiling for one solve. Five cold release probes measured a 6,081 ms average for difficulty 6; the calibrated projection is 5,922 ms. The request deadline still binds first; the default search request deadline is 15,000 ms. |
| `cookie_ttl_seconds` | `240` | `0`–`3600` | How long the replayed pass-cookie pair set is reused for that provider, and for an origin on the fetch path. `0` disables reuse, so every request re-solves. |

Challenge solving is supported for bounded, non-interactive proof-of-work
challenges from Mojeek and Startpage. If you raise `max_difficulty`, increase
`max_attempts` and both solver and search timeouts as needed. Requests that hit a
configured limit fail with a structured `blocked` outcome. The solver does not
attempt interactive CAPTCHA, OCR, third-party solving services, or unsupported
challenge methods.

`max_difficulty` gates the Anubis family only. An ALTCHA challenge publishes no
difficulty: it is bounded by `max_attempts`, which counts PBKDF2 counter
iterations, and by `timeout_ms`. The published PBKDF2 `cost` multiplies the work
each iteration performs, so a challenge with a very large `cost` is refused as
malformed rather than started.

Pass cookies are held in process memory only, bounded by
`cookie_ttl_seconds`, and never written to disk or logs. On the HTTP path,
canonical `fetch` web items and the `web_fetch` and `batch_fetch` aliases can
solve one Anubis or ALTCHA challenge when enabled. Set `render = "http_only"`
to avoid automatic browser escalation for that request. Under `render = "auto"`
the solver runs before the browser, so only a wall the solver leaves unsolved
escalates. A fetch-side pass cookie is reused for a later fetch to the same
origin, from a process-local cache keyed by origin and bounded by the same
published lifetime and the same `cookie_ttl_seconds` ceiling. A fetch that
crossed an origin stores nothing and reuses nothing, and a pair set the upstream
rejects is evicted so the next fetch solves again.
See [Capabilities and Optional Features](features.md#bounded-challenge-solving)
for the supported methods and safety limits.

## Provider Profiles

All profiles are advisory routing preferences. Unavailable providers are skipped with warnings, never errors. **Profiles never require API keys to produce useful results.** Missing optional credentials result in provider-scoped skips and degraded coverage, not request failure.

### Keyless Default

The shipped default configuration. No configuration file or API keys needed.

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["duckduckgo", "brave", "yahoo"]
sanitize_output = true

[search.providers]
duckduckgo = true
brave = true
startpage = true
yahoo = true

[fetch]
enabled = true
timeout_ms = 8000
max_bytes = 2000000
max_chars_default = 12000
max_chars_cap = 50000
redirect_limit = 5
allow_private_network = false
allow_localhost = false
sanitize_output = true

[local]
enabled = false
roots = []
```

### Keyless Coding

Uses keyless web providers. Local workspace may be enabled without credentials. Forge-native adapters are optional enhancements.

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["duckduckgo", "brave", "yahoo"]

[search.providers]
duckduckgo = true
brave = true
startpage = true
yahoo = true

[local]
enabled = false
roots = []
```

### Keyless Security

Uses OSV, NVD, CISA KEV, RustSec, and keyless web context. GitHub Advisory is optional.

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["osv", "duckduckgo", "brave"]

[search.providers]
duckduckgo = true
brave = true
startpage = true
osv = true
```

### Keyless Research

Uses keyless web plus OpenAlex and Crossref. Brave API, SearXNG, and Semantic Scholar are optional.

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["duckduckgo", "brave"]

[search.providers]
duckduckgo = true
brave = true
startpage = true
```

### Enhanced Coding

Optional GitHub/GitLab/Gitea/Sourcegraph adapters improve forge-native precision and provenance. These are **not required** for baseline coding search.

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["github_code", "github_issues", "github_releases", "duckduckgo", "brave"]

[search.providers]
duckduckgo = true
brave = true
startpage = true
yahoo = false
mojeek = false
searxng = false
osv = false

[search.api.github_code]
enabled = true
api_key_env = "GITHUB_TOKEN"

[search.api.github_issues]
enabled = true
api_key_env = "GITHUB_TOKEN"

[search.api.github_releases]
enabled = true
api_key_env = "GITHUB_TOKEN"
```

Repeat the same `search.api` pattern for `gitlab_code`, `gitlab_issues`, `gitlab_releases`, `gitea_code`, `gitea_issues`, and `gitea_releases` with the token environment variable used by your forge.

### Enhanced Security

GitHub Advisory token is optional. Improves advisory coverage with GitHub-sourced advisories.

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["osv", "duckduckgo", "brave"]

[search.providers]
duckduckgo = true
brave = true
startpage = true
osv = true

[search.api.github_advisory]
enabled = true
api_key_env = "GITHUB_TOKEN"
```

### Add a SearXNG Instance

To add a SearXNG instance as a search provider, replace the example URL with
your instance address. The instance must allow JSON output; see [Provider
Setup](provider-setup.md#searxng) for the required SearXNG setting:

```toml eggsearch-config
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 15000
default_providers = ["duckduckgo", "brave", "yahoo", "searxng"]

[search.providers]
duckduckgo = true
brave = true
yahoo = true
searxng = true

[search.searxng]
enabled = true
base_url = "https://search.example.org"
```

Credentialed providers such as Brave Search API and Semantic Scholar need
separate API-key configuration. See [Provider Setup](provider-setup.md).

### Developer Index (keyless-optional)

Firecrawl Developer Index is an opt-in specialist for repo_search coding evidence. It routes keyless; a key only raises limits.

```toml eggsearch-config-parse-only
[search.providers]
firecrawl_developer = true

[search.api.firecrawl_developer]
enabled = true
api_key_env = "FIRECRAWL_API_KEY"
```

A missing or empty optional env var falls back keyless with a warning, never `missing_api_key`.

### Local Workspace

```toml eggsearch-config-parse-only
[local]
enabled = true
roots = ["/Users/alice/projects/checkout"]
max_file_bytes = 1048576
max_indexed_files = 50000
include_hidden = false
respect_gitignore = true
follow_symlinks = false
structured_symbols = true
max_parse_bytes = 262144
max_symbols_per_file = 256
max_structured_files = 200
max_total_symbols = 5000
repo_map_structure_cap = 500
```

Local workspace search is opt-in: set `[local].enabled = true` and configure workspace `roots` to enable the backend. A live request with `include_local: true` and no enabled backend still returns remote results and adds the `local_workspace_unavailable` warning in both the raw `warnings` list and the typed `structured_warnings` list (`severity: warning`, dedicated action). When enabled, the local workspace inventory is built automatically on first search (auto-build on cache miss). The git fast path uses `git ls-files -z --cached --others --exclude-standard` with a bounded command runner (5s timeout, 16MB stdout / 64KB stderr caps, concurrent pipe drainage, cap breaches trigger immediate process termination). A `git status --porcelain=v2` hash is stored alongside the inventory for change detection between builds. Native directory walking is the fallback for non-git directories.

Structured code intelligence is dependency-free and deterministic (Rust, Python, JavaScript/TypeScript, Go): functions/methods, structs/classes/types, traits/interfaces, impl relationships, modules, imports, and syntax-level test items. The regex backend remains the fallback when parsing is disabled, unsupported, fails, or exceeds budget. Budgets breach to partial/regex evidence with telemetry (`structured_files_parsed`, `structured_symbols_found`, `regex_fallback_files`, `symbol_budget_breaches`), never to failure. `repo_map` gains bounded additive `packages`, `language_distribution`, `modules`, `entrypoints`, `top_symbols`, `test_relationships`, `build_configs`, and `structure_truncated` from the same local scan. No workspace code is executed.

### SearXNG

```toml eggsearch-config-parse-only
[search.providers]
searxng = true

[search.searxng]
enabled = true
base_url = "https://search.example.org"
```

### Gitea

```toml eggsearch-config-parse-only
[search]
default_providers = ["gitea_code", "gitea_issues", "gitea_releases", "duckduckgo"]

[search.providers]
duckduckgo = true
gitea_code = true
gitea_issues = true
gitea_releases = true

[search.api.gitea_code]
enabled = true
api_key_env = "GITEA_TOKEN"
base_url = "https://gitea.example.org"

[search.api.gitea_issues]
enabled = true
api_key_env = "GITEA_TOKEN"
base_url = "https://gitea.example.org"

[search.api.gitea_releases]
enabled = true
api_key_env = "GITEA_TOKEN"
base_url = "https://gitea.example.org"
```

### Low-Power / Conservative

Reduced caps for Raspberry Pi or low-bandwidth environments.

```toml eggsearch-config-parse-only
[search]
default_max_results = 6
max_results_cap = 20
timeout_ms = 6000
multiquery_concurrency = 4
multiquery_provider_concurrency = 1

[fetch]
timeout_ms = 6000
max_bytes = 1000000
max_chars_default = 8000
max_chars_cap = 24000
batch_max_items = 4
batch_max_items_cap = 8
batch_max_chars_per_item = 8000
batch_max_total_chars = 24000
batch_max_total_chars_cap = 60000
batch_concurrency = 2
```

## Fetch Defaults

| Setting | Default |
|---------|---------|
| `enabled` | `true` |
| `timeout_ms` | `8000` |
| `max_bytes` | `2_000_000` |
| `max_chars_default` | `12_000` |
| `max_chars_cap` | `50_000` (document/extraction budget and cost knob, not the returned-text ceiling; validation requires `max_chars_cap >= max_chars_default`) |
| `redirect_limit` | `5` |
| `allow_private_network` | `false` |
| `allow_localhost` | `false` |
| `include_links_default` | `false` |
| `sanitize_output` | `true` |
| `pdf_enabled` | Compiled-in feature state. Enabled by default in current source builds, published `v0.4.5` binaries, and the `eggsearch==0.4.5` wheel; disabled by `--no-default-features` |
| `documents_enabled` | Compiled-in `documents` feature state. `true` in default source builds, published `v0.4.5` binaries, and the `eggsearch==0.4.5` wheel; setting it to `false` refuses extraction with `document_disabled`. In builds without the feature, the setting is inert |
| `pdf_max_pages` | `25` |
| `pdf_max_chars_per_page` | `12_000` |
| `pdf_max_total_chars` | `50_000` |
| `pdf_max_bytes` | `16_777_216` |
| `pdf_max_decompressed_bytes` | `67_108_864` |

For container documents, `MAX_INPUT_BYTES` is a 16 MiB extractor ceiling, not
the admitted-body size: the body is also clamped by `[fetch].max_bytes`, which
defaults to 2,000,000 bytes, and extraction sees only the admitted body.
`MAX_DOCUMENT_CHARS` is the 200,000-character extracted-text ceiling per
document. The rendered per-part budget defaults to 12,000 characters via
`[fetch].max_chars_default` and can be addressed up to `[fetch].max_chars_cap`,
which defaults to 50,000; those budget defaults are not the hard extracted-text
ceiling.

Fetch is bounded by byte and character budgets. The byte cap limits the
response body. `max_chars_cap` limits how much text is extracted and made
available in `document.blocks` and `document.chunks`; it is not the returned-text
limit. `max_chars_default` and the caller's `max_chars` bound the returned
`text` window, up to `max_chars_cap`. `document.document_truncated` marks an
extraction limit; `document.text_truncated` marks a clipped return window. A
supplied `limit` never widens that window: `max_chars` and `limit` combine by
taking the smaller value, and a page returned without `offset` or `limit` is
clipped to the same budget. Batch web items follow the same rule under
`max_chars_per_item`, which an item's own `max_chars` can narrow but not raise.
When `include_links` is requested, links are charged against the caller's
`max_chars` allowance and trimmed to what remains; in a batch, they also count
against `max_chars_per_item`. `links_truncated_reason` distinguishes a budget cut
(`budget`) from the unchanged 100-link ceiling (`max_links`).

A `max_chars` or `max_chars_per_item` limit shortens returned content rather
than dropping its content field. If the aggregate batch `max_total_chars` budget
forces additional per-item shortening, `degraded_fields` includes
`content_truncated_to_budget`; optional envelope fields are reduced only after
content reaches its minimum. Before any fetch is dispatched, a `max_total_chars`
value below the pre-flight lower bound is rejected immediately, without network
time. A budget the ladder cannot render is rejected as `invalid_semantic_value`,
naming `max_total_chars` and reporting the item's measured minimum that renders
content: its projected payload with the content limit set to one character,
measured at the ladder's own detail. There is no zero-content omission at or above
the reported minimum; the only remaining per-item omission is a later item in a
multi-item request after an earlier item has rendered.

`max_bytes` is the body cap for everything except PDF documents. A response
identified as PDF by `Content-Type: application/pdf` or by a `.pdf` URL path
uses `pdf_max_bytes` instead, so an ordinary paper is not refused or truncated
at the generic 2 MB cap. `pdf_max_bytes` must be between 1 and 268,435,456
(256 MiB); the default is 16 MiB. A PDF that is recognised only by its
`%PDF-` magic (no Content-Type, no `.pdf` path) is still read under
`max_bytes`, because the body cap is fixed before the first bytes arrive.
A PDF that exceeds the effective body cap returns `content_too_large`, not a
parse error.

`pdf_max_decompressed_bytes` limits total expanded stream data before parsing.
It defaults to 64 MiB and accepts 1 MiB through 1 GiB. A document that exceeds
this limit or cannot be bounded fails with `pdf_decompression_bound_exceeded`.
Encrypted documents fail with `pdf_encrypted`; `pdf_password` remains in the
schema for compatibility but is unsupported.

`allow_private_network = true` and `allow_localhost = true` are operator escape hatches. Keep them off for general MCP exposure.

When `allow_private_network = false` (the default), eggsearch blocks fetches to all RFC 1918 private ranges (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`), carrier-grade NAT (`100.64.0.0/10`), link-local (`169.254.0.0/16`), multicast, reserved, and documentation addresses. When `allow_localhost = false` (the default), loopback addresses (`127.0.0.0/8`, `::1`) are blocked independently. The two flags are fully independent. Redirect targets are validated against these same ranges. See [safety.md](safety.md#blocked-address-ranges) for the full policy table.

## Fetch Snapshots

Optional `[fetch.snapshots]` section for the deterministic change comparison
store. It is disabled by default; with it off no store file is opened or
created, and a request that asks for a comparison reports
`snapshot_store_disabled` instead of silently comparing.

```toml
[fetch.snapshots]
enabled = false
path = "/optional/override/snapshots.sqlite3"
max_entries = 10000
max_bytes = 134217728
retention_days = 30
```

| Setting | Default | Meaning |
|---|---|---|
| `enabled` | `false` | Opens the store and allows `snapshot.compare = "line"` |
| `path` | `<data_local_dir>/eggsearch/snapshots.sqlite3` | Store location override |
| `max_entries` | `10000` | Retained snapshot rows |
| `max_bytes` | `134217728` (128 MiB) | Store byte budget, also bounding the SQLite page count with a fixed schema-overhead reservation |
| `retention_days` | `30` | Entries older than this are pruned |

Pruning runs before a near-cap insert against projected incoming bytes and
rows, then again after each write, and continues until both caps hold: expired
entries by `retention_days`, then oldest `last_seen`, then lexicographic
key. A prune failure is a warning, never a failed fetch.

The store is created with a `0700` directory and a `0600` file,
`secure_delete`, `journal_mode = DELETE`, and `busy_timeout = 5000`.
`user_version` carries the schema version: a newer schema fails with
`snapshot_store_schema_unsupported` and a corrupt file with
`snapshot_store_corrupt`. Neither silently resets the store. Snapshots hold
sanitised extracted text and metadata only, never raw bodies, headers,
credentials, or browser profile data.

## Knowledge Delta

Optional `[knowledge_delta]` section for model cutoffs and the local evidence
index. Both are opt-in: a live `knowledge_brief` resolves a cutoff if it can,
reads no index, and writes nothing.

### Model cutoffs

Resolution order is caller `cutoff_override`, then
`[knowledge_delta.cutoffs.<model>]`, then the bundled catalog. Every row
carries `source`, `source_url` and `verified_at`, and
`model_resolution.catalog_as_of` reports the newest of them, so a stale
catalog is visible without a schema change. An unrecognized model resolves
to `unknown` and is not an error. Operator and caller entries keep precedence
over bundled rows and are validated at load. An operator row may set
`precision = "unknown"` with an empty or ignored `date`; it resolves no cutoff
date, keeps `origin: "operator"`, `source`, and `verified_at`, and reports
`cutoff_disposition: "operator_declared_unknown"` with an operator-worded
warning. A caller `cutoff_override` still takes precedence over the operator row.

A row is published at one of two tiers. `verified` is hand-maintained: a human
read the vendor's own page and recorded the wording. `secondary_published`
takes the value from the vendor's own namespace in the models.dev snapshot and
carries `corroboration` (`secondary_agreement` when another namespace publishes
the same value, `secondary_single` when none does). Only these two statuses
enter the resolver table, and a secondary row never reports
`provider_official: true`. Where sources disagree the row is
`unresolved_conflict` and never resolves. The manifest is capped at 1,024
entries and 512 KB. See [model cutoffs](knowledge-delta-cutoffs.md) for the
manifest format, entry statuses, and the refresh procedure.

A model the catalog lists without a published cutoff resolves through the
derived ladder when `cutoff_policy` is `upper_bound`, which is the default:
a recorded vendor collection end, then the model's release date, both used
as-is and both able to support an `after_cutoff` claim; then a measured
horizon plus its 30-day margin, a parent model's cutoff, and a family's
first release, which are lower bounds and label their claims
`after_estimated_cutoff`. A derived cutoff reports `cutoff_basis: derived`,
a `confidence`, and a `derivation` naming the policy, the policy version and
the offset in days, and never reports `provider_official: true`. A model
with no recorded fact still resolves to `unknown`, and `cutoff_policy:
published_only` resolves published values only and reproduces the pre-ladder
response byte for byte. A derived cutoff widens the retrieval window by 183
days; classification always compares against the bound itself.

Caller `max_items` defaults to 8 and is capped at 8. Caller `max_chars`
defaults to 6000 and is capped at 6000. Operator cutoffs are not index
settings. Invalid cutoff precision or date fails closed at load; a date is
trimmed and must otherwise match its precision spelling exactly, with a
four-digit year from `0001` to `9999`. An `unknown` precision entry accepts
an empty date or ignores a supplied one; it loads with `source` required and
resolves no cutoff date.

```toml eggsearch-config
[knowledge_delta.cutoffs.example-model]
date = "2024-06-01"
precision = "day"
source = "operator"
verified_at = "2026-11-20"

[knowledge_delta.index]
enabled = false
max_bytes = 67108864
max_documents = 10000
max_excerpt_chars = 500
retention_days = 365
```

### Local evidence index

The index is disabled by default, and `retain` is rejected while it is
disabled. The advertised `knowledge_brief` descriptions state this
precondition: `retain`, `refresh: "index"`, and `related_topics` require
`[knowledge_delta.index].enabled = true`, while the default `live` refresh
reads no index and writes nothing, and enabling it takes effect after a
restart. An explicit `path` ending in `.sqlite` or `.db` is the database
file; any other path, or the default, is
`<config_dir>/knowledge-delta/<partition>/index.sqlite`, where `<config_dir>`
is the directory of the active config file (`--config` when supplied, otherwise
the default config path). Partitions are
`anonymous` or an opaque `prof_` id, never a display name.

A clean setup is two calls. First enable the index and restart the server, then seed it with public,
cacheable evidence by calling `knowledge_brief` with `refresh: "live"` and
`retain: true` for a topic whose sources carry provider-declared timestamps.
Then read it back with `refresh: "index"` (index only) or
`refresh: "prefer_live"` (live search plus index hits), optionally with
`related_topics: true` to follow one source-backed edge. `retain` persists
only bounded excerpts and spans from already selected, fetch-verified deltas; a
search snippet alone is never retained.

A seeding call that retains nothing says so. The response publishes a
top-level `retain` object with `requested`, `retained`, `skipped`, and
`skipped_reasons` (`expanded_delta`, `provenance_not_live_checked`,
`evidence_not_cacheable`, `document_date_source`), and a retain that wrote
nothing emits `knowledge_brief_nothing_retained: ...` naming the same reason.
Only evidence the fetch layer may store is indexable: the fetch `cache_status`
must be `miss`, `hit`, or `revalidated`; `bypassed`, `not_cacheable`, and an
unrecognised status are never retained and are skipped as `evidence_not_cacheable`.
A cacheable document-dated delta is never written either and is skipped as
`document_date_source`; the `knowledge_brief_document_dates_not_retained` warning
and `nothing_retained` message name that reason. When a bounded source fetch fails
during a retain call, the warning carries the source id and URL and
`knowledge_brief_nothing_retained` identifies the fetch failure instead of claiming
no delta candidate was selected.

`coverage.index_status` distinguishes the index states: `not_opened` (the
call did not touch it), `disabled` (the call asked to read or retain while
`enabled = false`), `open`, `degraded` (opened, but a lookup or status probe
failed), and `offline` (the file could not be opened at all). `degraded` and
`offline` also return a warning naming the failure, and an `index` refresh
reports `freshness_unverified: true` because no live search ran.

When an `index` refresh emits nothing, `coverage.empty_state_reason` names
the cause: `index_not_seeded` when the partition holds no retained documents
at all, `index_stale` when every retained document is older than
`retention_days`, `no_matching_index_hits` when retained documents exist but
none matches the topic after the cutoff, or `index_disabled` when the local
index is disabled. The `index_not_seeded` advice has one arm per reachable
state. A caller that asked to retain is told that an index refresh selects no
live candidates, so this call retained nothing, and that the seeding call's
own warning names the reason anything was skipped. A caller that never asked
to retain is told that a live call with `retain: true` is the seeding step and
that the call reports what it retained and what it skipped. No arm of it names
a skip reason: an index refresh performs no live retrieval, so its retain plan
holds nothing to write and nothing to skip, and the index holds no record of a
retain that wrote nothing. The skip reason rides on the retain call's own
`knowledge_brief_nothing_retained` warning; the seeding call itself carries it.
The live reasons are `no_cutoff_resolved`, `retrieval_failed`
when live retrieval has no successful provider and a cutoff resolved,
`retrieval_deadline_exhausted`, `no_selected_sources`, `no_dated_sources`,
`all_sources_at_or_before_cutoff`, and `deltas_emitted`.

Disable the index by setting `enabled = false` or removing the section; a live brief then neither reads nor writes it. `retain` is rejected while the index is disabled. Delete the database file to drop retained evidence. Schema v1 migrates atomically to v2: evidence rows are preserved while caller-topic fields are cleared and subject edges are rebuilt from public titles and excerpts after the external-untrusted frame is stripped; extraction spans stay offsets into the stored field, never the stripped body; newer schemas are refused without erasure. Back up by copying the `.sqlite` file while no writer is active; the index uses the SQLite `DELETE` rollback journal, so it has no `-wal` or `-shm` sibling to copy.

Two processes may write the same index file. The database uses the `DELETE`
rollback journal with a five-second busy timeout and one bounded retry after
`SQLITE_BUSY` or `SQLITE_LOCKED`, so a legitimate second writer waits for the
first writer's transaction instead of failing after half a second. Every wait is
bounded: the timeout and the 100 ms retry delay are named constants. The
rollback journal is a transient sibling of the database file, so it stays inside
the owner-only partition directory and SQLite removes it on commit or rollback.
`secure_delete` remains enabled, which is why the write-ahead log was rejected:
a WAL would retain old page images in a side file whose checkpoint and cleanup
lifecycle would need filesystem handling of its own. On Unix, partition directories use owner-only mode `0700` and database files use `0600`; an explicitly configured database file under an existing parent directory with group/other permissions is refused. Its warning names that directory and current mode and states that it needs mode `0700`; this remains fail-closed. On Windows, files inherit the selected directory's ACL, so keep configured paths user-private. The index never stores the caller's topic. The brief retains selected public evidence only; it refuses private, `no-store`, pass-cookie, and profile-scoped bodies and does not copy fetch-cache bodies.

## Reserved Live Settings

`[search].live.user_agent` and `[search].live.respect_robots_txt` are parsed for compatibility but are no-ops in the current build.

## Web Fetch Proxy Routing

`[fetch.proxy]` optionally routes web items in canonical `fetch` and its
`web_fetch`/`batch_fetch` aliases through one configured HTTP CONNECT or SOCKS5
proxy. The default is `direct`. This is separate from `[egress]`: it does not
route repository or site items in `fetch`/`repo_fetch`, workflow or provider
traffic, or browser requests. Proxy environment variables are ignored.

```toml eggsearch-config-parse-only
[fetch.proxy]
route = "proxy"
url = "http://127.0.0.1:3128"
username_env = "EGGSEARCH_PROXY_USER"
password_env = "EGGSEARCH_PROXY_PASSWORD"
no_proxy = ["localhost", "127.0.0.1", ".internal.example"]
```

`route` accepts `direct`, `proxy`, or `proxy_required`. `direct` rejects all
other proxy fields. `proxy` uses the proxy except for exact `no_proxy` hosts
and their subdomains; those requests stay direct and report that reason.
`proxy_required` never permits a direct exception and rejects a non-empty
`no_proxy`. Proxy URLs must be `http://` or `socks5://` endpoints without
userinfo, paths, queries, or fragments. Credentials must be named together
and are read from those environment variables at request time; values are
never stored in config or diagnostics.

Only HTTPS targets can use a proxy because the resolved target-address pin must
remain bound to the connection. Unsupported routes and route-changing redirects
fail closed. Cache entries are isolated by route, and responses disclose only
route kind, reason, and proxy scheme.

## Outbound Proxy-Chain Routing

Optional `[egress]` section for listener-free HTTP/SOCKS proxy-chain routing
of fixed provider upstreams. Disabled by default and direct unless enabled.
Requires a source build with `--features egress`; prebuilt/default binaries
reject an enabled route instead of silently ignoring it. Raw proxy passwords
are never stored: each hop references a credential environment variable.
Hop `host` accepts a bare hostname, IPv4 literal, or bare IPv6 literal
(`::1`, `2001:db8::1`); schemes, userinfo, paths, brackets, and appended
ports are rejected, and `port` remains the sole port source.

```toml eggsearch-config-parse-only
[egress]
enabled = false

[[egress.hops]]
scheme = "http"
host = "127.0.0.1"
port = 8080
```

See [features.md](features.md#outbound-proxy-chain-routing) for the full
operator contract, traffic scope, and troubleshooting.

## Local Workspace Defaults

Local workspace search is disabled by default.

| Setting | Default |
|---------|---------|
| `enabled` | `false` |
| `roots` | empty |
| `max_file_bytes` | `1_048_576` |
| `pdf_max_file_bytes` | `16_777_216` (1–268_435_456) |
| `max_indexed_files` | `50_000` |
| `include_hidden` | `false` |
| `respect_gitignore` | `true` |
| `follow_symlinks` | `false` |
| `structured_symbols` | `true` |
| `max_parse_bytes` | `262_144` |
| `max_symbols_per_file` | `256` |
| `max_structured_files` | `200` |
| `max_total_symbols` | `5_000` |
| `repo_map_structure_cap` | `500` |

A repo item in `fetch` extracts an explicitly named workspace PDF when its path ends in
`.pdf` (case-insensitive) or its first bytes contain `%PDF-`. Local PDFs use
`pdf_max_file_bytes`; other files keep `max_file_bytes`. The PDF feature and
`[fetch].pdf_enabled` gates still apply. PDFs remain excluded from local search,
symbol parsing, and repo-map indexing. Repo items in `fetch` do not accept PDF
page selection.

When enabled, local results use `local_trusted` trust labels and can be surfaced through `repo_search`, repo items in `fetch`, and `repo_map`. They remain provenance-trusted, not instruction-trusted.

## Browser Rendering

The `[fetch.browser]` section configures headless Chrome/Chromium rendering. The
`browser` feature is compiled into current default builds, including the
published `v0.4.5` binaries and the `eggsearch==0.4.5` Python wheel. A system
Chrome/Chromium executable is a runtime dependency
only and is never bundled. Its absence does not break installation, process
startup, search, or an HTTP fetch; browser requests follow the degradation
contract below.
`enabled` defaults to the compiled-in feature state, and `policy` defaults to
`auto`.

| Setting | Default | Description |
|---------|---------|-------------|
| `enabled` | `true` when compiled | Enables browser rendering; the `browser` feature is compiled in by default in current source builds, published `v0.4.5` binaries, and the `eggsearch==0.4.5` wheel. |
| `policy` | `"auto"` | Render policy used when the caller omits `render`: `http_only`, `auto`, or `browser`. A per-call `render` overrides it. |
| `executable` | auto-discovered | Optional path to the render executable. A Chrome/Chromium or `chrome-headless-shell` binary is accepted; an invalid explicit path stops discovery rather than falling back. |
| `headed_executable` | auto-discovered | Optional path to the headed executable used by `browser-login` and persistent profiles. A headless-only binary is refused rather than launched. |
| `startup_timeout_ms` | `10000` | Browser startup timeout (1–60000 ms) |
| `navigation_timeout_ms` | `20000` | Page navigation timeout (1–120000 ms) |
| `post_load_wait_ms` | `1500` | Wait after page load (0–30000 ms) |
| `verification_wait_ms` | `10000` | Wait for non-interactive verification (0–60000 ms) |
| `max_requests` | `100` | Renders per browser session (1–1000). The bound is enforced: reaching it closes the session, and the next render relaunches. |
| `idle_timeout_ms` | `90000` | Idle interval with no in-flight render after which the shared browser process is closed. Minimum `5000`; a lower value fails config validation. |
| `max_dom_bytes` | `4000000` | Maximum DOM size (1–50000000 bytes) |
| `global_concurrency` | `1` | Global browser concurrency (maximum 4) |
| `per_origin_concurrency` | `1` | Per-origin browser render cap (maximum 4; combined with `origin_browser_concurrency` via `min`) |
| `block_media` | `true` | Block media autoplay |
| `resource_policy` | `"full"` | `full` or `text_only`. `text_only` fails image, media, and font subrequests for anonymous renders before the SSRF check; the document, stylesheets, scripts, `XHR`, `Fetch`, and `WebSocket` are never blocked. Profile-scoped renders always use `full`. |
| `js_heap_mb` | unset | Optional V8 old-space bound in MiB (`64`–`4096`), passed as `--js-flags=--max-old-space-size=<N>`. A navigation failure under a bound names the value. |

### Executable Discovery and Override

Two executables are resolved. The **render executable** serves anonymous
escalation and explicit `render = "browser"`; the **headed executable** serves
`browser-login` and persistent-profile renders. A non-empty
`[fetch.browser].executable` names the render executable and a non-empty
`[fetch.browser].headed_executable` names the headed one. If either configured
path is invalid, that slot stops and does not fall back to automatic discovery:

```toml
[fetch.browser]
executable = "/usr/bin/google-chrome"
headed_executable = "/usr/bin/google-chrome"
```

Without an explicit render path, discovery checks the headed candidates below and
then `chrome-headless-shell` candidates. Without an explicit headed path, it
reuses the render discovery when that binary is headed-capable, and otherwise
checks the headed candidates only:

1. Linux absolute candidates: `/usr/bin/google-chrome-stable`,
   `/usr/bin/google-chrome`, `/usr/bin/chromium`,
   `/usr/bin/chromium-browser`, `/snap/bin/chromium`, and the Chrome for
   Testing archive layout `/opt/chrome-linux64/chrome`.
2. macOS app-bundle candidates: `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`,
   `~/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`, and
   `/Applications/Chromium.app/Contents/MacOS/Chromium`.
3. `PATH` lookup, in order: `google-chrome-stable`, `google-chrome`,
   `chromium`, `chromium-browser`, `chrome`.
4. Versioned cache layouts, appended to the end of the full-Chrome candidates:
   `~/.cache/ms-playwright/chromium-*/chrome-linux64/chrome` and
   `~/.cache/puppeteer/chrome/linux-*/chrome-linux64/chrome`.
5. Render slot only, after the candidates above:
   `/usr/bin/chrome-headless-shell`, `/usr/local/bin/chrome-headless-shell`,
   `/opt/homebrew/bin/chrome-headless-shell`,
   `/opt/chrome-headless-shell/chrome-headless-shell`, the Chrome for Testing
   archive layout `/opt/chrome-headless-shell-linux64/chrome-headless-shell`,
   then the `PATH` name `chrome-headless-shell`, then the versioned cache
   layout
   `~/.cache/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell`.

Every candidate is probed with a bounded `--version` call. A probe that could
not run is not an absent browser: the failure is named and reported as such
rather than telling the operator to install a browser they already have. A spawn
that fails transiently, which a host under memory pressure does, is retried up to
three times 75 ms apart before the failure is reported; the reported failure
carries the operating-system error.

The family is classified from the canonicalised target of the candidate, with the
candidate's own file name as the fallback. A binary whose resolved name contains
both `headless` and `shell` is treated as headless-only. It renders, but it is
never used for `browser-login` or a persistent profile, and an explicit
`headed_executable` pointing at one is refused with a reason naming the
requirement. The reported and launched path stays the candidate the operator
would recognise.

### Availability and Degradation

The following table is normative for explicit browser requests and implicit
(`auto`) requests:

| Condition | Explicit browser request | Implicit (`auto`) request |
|---|---|---|
| Feature not compiled | `browser_not_compiled_in` | HTTP outcome plus a `browser_unavailable` warning only if rendering was warranted |
| `enabled = false` | `browser_disabled` | HTTP outcome plus a `browser_unavailable` warning only if rendering was warranted |
| Enabled, no executable found | Structured `browser_unavailable` error with the discovery reason | HTTP outcome plus a `browser_unavailable` warning with the discovery reason only if rendering was warranted |
| Enabled, unrecognized Chrome/Chromium version output | Structured `browser_unavailable` error naming the output | HTTP outcome plus a `browser_unavailable` warning with the discovery reason only if rendering was warranted |
| Enabled, explicit path invalid | Structured `browser_unavailable` error naming the path; no fallback to auto-discovery | HTTP outcome plus a `browser_unavailable` warning only if rendering was warranted |
| Enabled, only a headless-only executable for a `browser_profile` request | Structured `browser_unavailable` error naming the headed requirement; no profile session is launched | Not applicable: a profile request is always explicit |
| Enabled, executable present but the version probe failed | Structured `browser_unavailable` error naming the probe failure; never reported as an absent browser | HTTP outcome plus a `browser_unavailable` warning naming the probe failure only if rendering was warranted |
| Enabled and discovered but the launch fails | Structured `browser_unavailable`-class failure naming the launch error, never a silent HTTP fetch | Original HTTP outcome plus a `browser_unavailable` warning with the launch cause only if rendering was warranted |

The explicit tool error carries `data.code = "browser_unavailable"` and a
`data.message` naming the discovery, version, path, probe, or launch cause. In
`auto`, HTTP remains the outcome when rendering is unavailable; no warning is
added when rendering was not warranted. A disabled browser (`enabled = false`)
resolves the configured `policy` (including `policy = "browser"`) and an
omitted MCP `render` to `http_only`; an explicit MCP `render = "browser"` or
`browser_profile` still reports `browser_disabled`, or `browser_not_compiled_in`
when the feature is absent.

The render slot and the headed slot report distinct reasons when neither is
available: the render-slot reason names `chrome-headless-shell` as the remedy
that would serve the render slot, and the headed-slot reason states that a headless
shell cannot run headed.

A profile-scoped request consults the browser slot before the profile lock. A
host with no headed-capable browser therefore refuses the request with the
browser reason, not the lock reason: a profile request cannot be served without
a browser whatever the state of the profile. With a browser present, a held
profile lock refuses the request with the lock-contention reason instead.

`provider_status.browser_capabilities` always reports `compiled`, `configured`,
`discovered`, `usable`, `reason`, `render_executable`, `headed_executable`,
`headed_unavailable_reason`, `resource_posture`, and the lifecycle counters, in
every one of those states. Each executable object names its path, source,
family, version, and `headless_only`.

Under `response_detail = "brief"` or `"compact"` the same object reduces to fit
the brief payload budget: each slot becomes its executable path plus
`render_headless_only` / `headed_headless_only`, `resource_posture` drops the
constant `profile_resource_policy`, and `lifecycle` is omitted. The default and
`diagnostic` payloads keep the full shape.

### Persistent Browser Profiles

The `[fetch.browser.persistent_profiles]` section configures named, origin-scoped persistent browser profiles.
Profile creation and profile-scoped renders require the headed executable; a
host with only `chrome-headless-shell` renders anonymously and reports
`browser_unavailable` for `browser-login`. Profile-scoped renders always use
`resource_policy = "full"`, whatever the anonymous setting is.

| Setting | Default | Description |
|---------|---------|-------------|
| `enabled` | `false` | Enable persistent browser profiles |
| `profiles_dir` | platform default | Custom profiles directory |
| `allowed_profiles` | empty (all allowed) | Allowlist of profile names |
| `profile_process_timeout_ms` | `30000` | Timeout for profile-scoped browser processes |

Profiles are disabled by default. Create them with the local CLI command
`eggsearch browser-login`, which opens a headed browser for operator sign-in.
MCP callers can select an enabled profile by name with `browser_profile` on a
web item in canonical `fetch` (or its `web_fetch` alias); each profile is
restricted to its recorded origin. Chrome manages
the profile's cookies and storage. Eggsearch never exports or logs them.
Removing a profile does not invalidate the process-local cache until the server
process exits.

## Provider Status

`provider_status` reports configuration-derived provider descriptors, code-host summaries, cached health snapshots, server capabilities, tool capabilities, quality metadata, and workflow recipes. Passing `probe: true` runs a bounded live liveness check through the shared probe service (same core as `eggsearch doctor --probe`). The per-provider deadline follows `[search].timeout_ms`; probe outcomes are advisory and never write routing health, so diagnostics cannot raise `consecutive_failures` or start a cooldown.

Each provider descriptor includes:

- `id`, `display_name`, `kind`: identity
- `enabled`, `default`, `configured`: config state
- `requires_api_key`: whether an API key env var is needed
- `routable`: whether the provider can actually be queried right now
- `skip_reason`: human-readable explanation when `routable` is `false`
- `skip_code`: machine-readable skip code when `routable` is `false`
- `capabilities`: feature flags (code search, freshness, etc.)

Skip codes are stable snake_case strings: `unknown_provider`, `disabled_by_user`, `missing_api_key`, `missing_searxng_config`, `missing_base_url`, `invalid_base_url`, `missing_local_backend`, `credential_not_configured`, `credential_env_missing`, `credential_invalid`, `cooldown_active`, `not_built`, `unknown`.

`provider_status` is diagnostic: hosts may inspect it during bootstrap and agents call it only when provider availability itself is relevant or troubleshooting is required. It is not a normal first research step.

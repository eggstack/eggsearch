# M007 — Agent-Trial Default-Path and Context-Economy Correctives

Status: closed
Date: 2026-12-05
Subsystem: MCP tool surface
Milestone class: invariant (agent-facing defaults, response economy, warning honesty)
Baseline: commit `4f5bb58605c84662b2cbcdb7d8940fad37faa6d6` on `release/v0.4.5`
Corrects: the delivered payload-economy requirements of agentic-retrieval-integrity M054, M063,
M065, and M067, and the repository-read surface of tool-surface succession M004. None is reopened
and none of their acceptance criteria is withdrawn; this plan records defects that extend delivered
requirements.
Closure: `plans/closure/mcp-tool-surface/007-status.md` (written at closure)
Decision authority: `plans/003-planning-process.md` §7; `plans/002-long-term-roadmap.md`.
References: `src/core/config/search_defaults.rs`; `src/core/knowledge_delta.rs`;
`src/meta/knowledge_delta/execute.rs`; `src/mcp/tools/provider_status.rs`;
`src/mcp/projection.rs`; `src/mcp/tools/repo_fetch.rs`; `src/mcp/tools/batch_fetch.rs`;
`src/mcp/tools/web_search.rs`; `src/core/error.rs`; `src/core/warning/prefixes.rs`;
`src/meta/forge_adapter/`; `src/fetch/client.rs`; `src/fetch/site_map.rs`;
`src/core/sanitize.rs`; `docs/config.md`; `docs/tool-matrix.md`; `architecture/mcp.md`;
`architecture/fetch.md`; ADR-0011 (bounded fetch); ADR-0016 (unified fetch and alias
compatibility); ADR-0022 (nine-tool surface).

Live evidence: `~/eggsearch-evidence/2026-12-05/agent-trial-r2/` (`findings.md`,
`calls-r1.json` through `calls-r4.json`, and `r1/` through `r4/` with one JSON file and
one text file per probe), from 33 stdio probes at the baseline.

Registration note: registered by the 2026-12-05 agent-style trial run. No code changed at
registration.

## Objective

Ten bounded defects observed when the MCP server was driven as a normal agent across all nine
canonical tools and all three aliases on real tasks. Each is a defect in an existing default,
projection, or message, not a missing capability. The empty `next_actions` templates observed in
the same trial are excluded here: they belong to M005, which is `ready` and unstarted.

1. The default search budget (8 s) is shorter than the default provider fan-out, so most
   multi-provider searches return partial results and no search tool exposes a per-call override.
2. `knowledge_brief` cannot return data in the shipped default: live retrieval hard-fails at the
   same 8 s deadline, and the only fast path returns an empty index.
3. `provider_status` returns its unprojected 61 KB payload when `response_detail` is omitted,
   unlike every other tool.
4. Brief projection reduces `next_actions` to `{"tool": "fetch"}`, stripping the URL, source ids,
   and priority that make a hint executable.
5. Repository fetches return the file twice, once as `text` and once as `lines`.
6. A forge truncation message is classified as `unknown_warning`, and warnings are duplicated
   across three fields.
7. Unknown `fetch` item fields (for example `max_lines`) are silently ignored instead of
   rejected with the accepted-shape message.
8. Site inventory refuses the ordinary www-to-apex redirect of a public site.
9. Alias inputs are undiscoverable and inconsistent, and the error envelope differs by class.
10. Trust fences are embedded inside source-card `title` and `snippet` values, corrupting the
    fields an agent cites.

## Observed defects and why verification missed them

### F1 — The default search budget is shorter than the default fan-out

`default_search_timeout_ms() = 8000` (`src/core/config/search_defaults.rs:24`). Eight multi-provider
probes ended at 8.0–8.4 s with `request_deadline_exceeded`, interrupting one to four subqueries
each: `03-repo-search-nl` (4 interrupted), `04-repo-search-symbol` (2 interrupted, 2 skipped),
`05-research-search` (2/2), `06-security-query` (1), `26-research-compare` (2/2),
`42-security-cve` (1), `43-repo-search-package` (2/2), and `51-repo-brief` (4). The two searches
that completed are the lightest fan-outs (`01-web-search-default` and `02-web-search-focused` at
4.2–5.8 s). `knowledge_brief` shares the same value
(`src/meta/knowledge_delta/execute.rs:155`). `repo_search`, `research_search`,
`security_search`, and `knowledge_brief` advertise no `timeout_ms`, while `fetch` does, so a
caller who receives partial results cannot ask for the remainder.

Verification missed it because `src/core/config.rs:1128` asserts that the configured default is
8,000 but no test relates the budget to a provider fan-out, and a keyless live run is the first
place the two meet.

### F2 — The knowledge brief cannot succeed on its default path

`refresh` defaults to live (`src/core/knowledge_delta.rs:1023-1030`). When the aggregate
deadline expires before any provider completes, the tool returns a hard error
(`src/meta/knowledge_delta/execute.rs:206-224`): `08-knowledge-brief` and `41-knowledge-nomodel` both returned
`upstream_failed` / `deadline_exhausted` at 8.0 s. The only fast path, `refresh: "index"`,
returned in 24 ms with `deltas: []` and warnings that the local index is disabled and no cutoff
was resolved (`53-knowledge-index`). Live fails and index is empty by default, so no shipped configuration
produces data.

Verification missed it because the knowledge-delta fixtures stub providers so that
`providers_ok > 0`, and nothing exercises the zero-provider aggregate path against a real
deadline.

### F3 — The diagnostic tool skips its own projection

`project_response` returns the payload unchanged when `response_detail` is absent
(`src/mcp/tools/provider_status.rs:69`). Every other response-shaping tool resolves the default
through `from_opt_for_profile`, which is `Compact` under the default full schema profile
(`src/mcp/projection.rs:29-41`), while `from_opt(None)` is `Diagnostic`
(`src/mcp/projection.rs:29-35` and its assertion at `:1500`). The measured default was 61,106
bytes, of which `providers` is 47,383; `response_detail: "brief"` was 5,843 bytes (`09-provider-status` and
`25-status-brief`), a 10.5× difference on a tool whose own description says it is not a normal first step.

Verification missed it because every `provider_status` test supplies an explicit detail level;
none asserts the omitted case against a projected payload.

### F4 — Brief projection strips the executable part of a hint

`reduce_brief_fields` retains only a fixed key whitelist
(`src/mcp/projection.rs:743-905`). The whitelist contains `tool` but not `input_template`,
`source_ids`, `priority`, or `reason_code`, so a retained `next_actions` array collapses to
`[{"tool": "fetch"}, {"tool": "fetch"}, {"tool": "build_evidence_bundle"}]` (`50-web-brief` and `51-repo-brief`).
A fetch hint without a URL cannot be executed, so the saved bytes are spent on noise.

Verification missed it because `mcp_projection` asserts that brief output is smaller than
standard, not that a retained action remains executable; `recipes_next_actions` validates
templates in the unprojected envelope only.

### F5 — Repository fetches return the file twice

A repository result carries both `text` and a structured `lines` array. `12-fetch-repo` (a 60-line file) carried 2,530 bytes of text plus
4,144 bytes of lines in an 8,249-byte payload; `23-alias-repo-fetch` (a 280-line file through
`repo_fetch`) carried 11,416 plus 19,204 bytes in 31,443 bytes total. Web
results carry no such array, so the duplication is specific to repository items.

Verification missed it because `repo_fetch` tests assert the content of `text` and `lines`
separately and never account for the combined payload.

### F6 — A forge truncation fact is unclassified and warnings are triplicated

`repo_map` with a small `max_entries` emits
`response_truncated_by_eggsearch: entry limit reached` from each forge adapter
(`src/meta/forge_adapter/github.rs:140`, `gitlab.rs:147`, `gitea.rs:188`); the prefix table
already names `forge_tree_truncated` (`src/core/warning/prefixes.rs:155`), so the message maps to
`{"code":"unknown_warning","recommended_action":"Unclassified warning; review the original message for details."}`
(`10-repo-map`). The same events appear in `warnings`, `structured_warnings`, and
`providers_failed`: `26-research-compare` carried 8 warning entries, 3 unique, 1,011 bytes of strings plus
1,952 bytes of objects. `27-max-results-clamp`'s `max_results_clamped` object also has no
`recommended_action`.

Verification missed it because warning tests assert presence and severity, not that every producer
prefix resolves to a typed code; the `forge_tree_truncated` row exists without a producer test.

### F7 — Unknown fetch-item fields are ignored

`{"type":"repo",...,"max_lines":20}` was accepted and ignored: `12-fetch-repo` returned lines 1–60 of a
60-line file with no warning. `max_lines` is not in the accepted-shape list and the item structs
do not deny unknown fields, so a natural guess costs context instead of producing the error the
tool already knows how to write (`src/mcp/tools/fetch.rs:173-232`). A missing `type` tag does
produce that error, listing all three accepted shapes.

Verification missed it because no test sends an unknown item field; only malformed known fields
are covered.

### F8 — Site inventory refuses a www-to-apex redirect

`fetch` with `{"type":"site","url":"https://www.rust-lang.org/"}` returned
`site_map_cross_origin_redirect: cross-origin redirects are not followed` with
`fetched: 0` (`44-fetch-site`). The site redirects to `https://rust-lang.org/`, the most common
redirect on the public web. The refusal is raised in `src/fetch/client.rs:1942` and surfaced by
`src/fetch/site_map.rs:851`.

Verification missed it because the site-map fixtures are same-origin and no fixture exercises a
www-to-apex host change.

### F9 — Alias inputs are undiscoverable and the error envelope is inconsistent

The three aliases are not advertised, so their shapes exist only in errors. `batch_fetch`
requires `items` (`src/mcp/tools/batch_fetch.rs:21`) and rejects the natural `{"urls": [...]}`
with `missing field `items`` (`22-alias-batch-fetch`). Shape errors carry `{code, field, message, repair}`
while semantic errors carry `{code, message}` only (`28-empty-query`, `29-security-empty`, and
`30-fetch-empty-items`), and
`repair.accepted` is empty even when the message lists accepted shapes (`11-fetch-web`). The empty-query
message doubles its prefix — `invalid query: invalid query: query must not be empty` — because
`src/mcp/tools/web_search.rs:95` formats `SearchError::InvalidQuery`, whose display already
begins with the same words (`src/core/error.rs:13`).

Verification missed it because alias tests call the canonical shape, and the error-shape tests cover
one class only.

### F10 — Trust fences are embedded in citation fields

Every web card carries the frame inside the value, for example
`title: "<<<EXTERNAL_UNTRUSTED field=title id=src_...>>>\nAnnouncing Rust 1.89.0 | Rust Blog\n<<<END>>>"`
(`01-web-search-default`, `02-web-search-focused`,
`27-max-results-clamp`, and `42-security-cve`). The frame is produced by `src/core/sanitize.rs:341` and is also present in
`snippet`. `trust`, `trust_markers`, and the envelope warning already carry the signal; the
in-band copy corrupts display titles and the agent's quotations.

Verification missed it because sanitizer tests assert that framing is applied, never that the
card's `title` remains citation-clean.

## Contract and invariants

- Nine canonical tools and three callable compatibility aliases. No new tool, alias, advertised
  argument, preset, provider, configuration key, or `WarningCode`.
- Changing the two named existing defaults is the milestone: `search.timeout_ms` and the
  `provider_status` detail fallback. No other default moves.
- The advertised schemas and the `tools/list` fingerprint do not change; the baseline surface is
  35,079 bytes and must stay byte-identical.
- `next_actions` remains a bounded list of canonical tools with priorities 1–5; it may not gain a
  new key.
- Trust framing stays in force. A clean display title, if added, is additive payload metadata and
  does not remove or weaken the frame.
- Response detail levels keep their names and meanings; `diagnostic` remains available.
- Tests stay keyless, offline, and browser-free. The live re-trial is opt-in evidence, never a
  gate.

## Work packages

### WP1 — Right-size the search budget (invariant, S)

Raise `default_search_timeout_ms` from 8,000 to 15,000 and update the default assertion at
`src/core/config.rs:1128` and every document that states the default (`docs/config.md`). Append
the effective timeout and the retry instruction to the `request_deadline_exceeded` warning so a
partial result says how to obtain the rest. Do not add a `timeout_ms` argument to the search
tools in this milestone; a per-call override is a contract change that needs its own decision.

Acceptance: the eight deadline probes in a re-trial either complete or return a warning that names
the effective budget and the retry; `config_validation` and the pinned default test pass;
`knowledge_brief` live retrieval no longer fails on the same query (`08-knowledge-brief`) when providers
respond inside 15 s.

### WP2 — Make knowledge_brief degenerate honestly (invariant, M)

When live retrieval finishes with zero successful providers, return the normal response envelope
with `deltas: []`, the collected `warnings`, `budget_exhausted: true`, `model_resolution`,
and `not_evidence_of_absence: true` instead of `BriefFailure::RetrievalFailed`
(`src/meta/knowledge_delta/execute.rs:206-224`). Keep `refresh: "index"` behavior unchanged.
Document the live/index trade-off and the index-disabled default in the tool description and
`docs/tool-matrix.md`.

Acceptance: a stubbed zero-provider run returns `isError: false` with the warning set and no
temporal claim; the existing `knowledge_delta_brief` failure-path test is updated to the new
contract with a recorded decision; `refresh: index` output is unchanged.

### WP3 — Default the diagnostic response to its projected form (invariant, S)

`provider_status` resolves an omitted `response_detail` through the same profile-aware default
as the other tools (`from_opt_for_profile`, compact under the full schema profile) instead of
returning the raw payload (`src/mcp/tools/provider_status.rs:69`). `diagnostic` stays explicit
and unchanged.

Acceptance: the omitted-default payload is at most 10,000 bytes and still reports every routable
provider; `diagnostic` reproduces the 61,106-byte baseline; no advertised-schema change.

### WP4 — Preserve executable hints and stop duplicating repository text (invariant, M)

Exempt `next_actions` entries from the brief field reduction, or add `input_template`,
`source_ids`, `priority`, and `reason_code` to the retained set, so a brief response keeps a
usable hint. For a full-file repository item in compact or brief detail, omit `lines` and keep
`text`; keep `lines` when a span, symbol, or explicit line range was requested. Web behavior is
unchanged.

Acceptance: brief `web_search` and `repo_search` next actions carry a non-empty
`input_template` and are replayable; a 280-line repository fetch payload is at most 60% of the
31,443-byte baseline; a six-line span still returns its `lines` array and the 2,525-byte envelope.

### WP5 — Classify and deduplicate warnings (invariant, M)

Emit the existing `forge_tree_truncated:` prefix from the three forge adapters, or add the current
prefix to the table; add a producer-to-code test for the `repo_map` truncation fact. Deduplicate
the `warnings` and `structured_warnings` views by code and provider with an occurrence count,
and keep `providers_failed` as the id list. Require a `recommended_action` on every structured
warning, including `max_results_clamped`.

Acceptance: a truncated `repo_map` reports `forge_tree_truncated` and no `unknown_warning`; a
repeated blocked provider appears once with a count; every structured warning carries a
recommended action; `26-research-compare`'s warning bytes fall by at least half.

### WP6 — Reject unknown fetch fields and allow the apex redirect (invariant, M)

Add `deny_unknown_fields` to the web, repo, and site item structs so an unknown field returns the
existing accepted-shape error, naming the field. Keep the accepted-shape list authoritative and
make `repair.accepted` carry it. For site discovery, follow one hop when the redirect changes only
`www.` on the same registrable domain and the same scheme and port; keep every other
cross-origin redirect refused.

Acceptance: `max_lines` is rejected with `field: "max_lines"` and the accepted-shape list; a
known field still succeeds; the www-to-apex site inventory returns entries; a redirect to a
different registrable domain is still refused with the current code.

### WP7 — Align alias input and the error envelope (invariant, M)

Accept `urls` as an alias of `items` in the `batch_fetch` compatibility alias without
advertising a new argument, and name the accepted shapes in its error. Populate
`repair.accepted` from the accepted-shape list, give semantic errors the same
`{code, field, message, repair}` envelope as shape errors, and remove the doubled
`invalid query:` prefix.

Acceptance: `{"urls": [...]}` succeeds on the alias; the missing-field error carries three
accepted shapes; `items: []` and the empty query return a populated `repair`; the doubled
prefix test fails on the old string and passes on the new one.

### WP8 — Decide the citation-clean title (polish, S; decision gate)

Add a fence-free `display_title` to web source cards, derived from the fenced `title` without
changing the frame, **or** record a no-change decision and document the frame in the tool
description. Prefer the additive field when it needs no output-schema property and no fingerprint
change; take the no-change branch if a host contract forbids the field.

Acceptance: either every web card carries `display_title` equal to the unfenced title and the
fingerprint is unchanged, or the decision record names why the frame stays and the documentation
states that agents must strip it before citing.

### WP9 — Verification and closure (invariant, S)

Add the regression tests and negative controls for WP1 through WP8, run the focused suites and the
canonical gate, update the affected documents, re-run the live probes, and write the closure
record.

Acceptance: the focused suites and `make check` pass on the exact candidate; each negative
control fails for the reason the plan names; the closure record carries the ten-row
requirement-to-evidence matrix and the before/after probe sizes; the registry and addendum report
`closed` in the same change; no predecessor closure record is modified.

## Ordering and dependencies

WP1 lands first because it changes the measurement every other probe reports. WP2 follows WP1 so
its acceptance can use the new budget. WP3 and WP4 are projection work and independent of WP2. WP5
is warning-only. WP6 and WP7 are fetch-surface work; WP7 touches the error envelope WP6 reuses, so
WP6 lands first. WP8 is last before closure because it may be a documentation-only decision. WP9
runs last.

Dependencies: hard — none. Interface — M005 (empty templates, `ready`, not touched here); M006
(trial-found correctness, closed); ADR-0011, ADR-0016, ADR-0022. Soft — none.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test config_validation
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_projection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test site_map
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_index
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test research_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test dispatch_fault_injection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_config_snippets
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: the same driver and call files at
`~/eggsearch-evidence/2026-12-05/agent-trial-r2/`, with the fixed round retained under
`fixed/` and the before/after table in the closure record.

## Acceptance criteria

- The default search budget is 15,000 ms, the default assertion and documentation agree, and a
  deadline warning names the budget and the retry.
- `knowledge_brief` returns a warning envelope rather than `upstream_failed` when no provider
  completes; `refresh: index` is unchanged.
- Omitted `provider_status.response_detail` is at most 10,000 bytes; `diagnostic` is unchanged.
- Brief `next_actions` remain executable; full-file repository payloads are at most 60% of
  baseline; span behavior is unchanged.
- A truncated `repo_map` reports `forge_tree_truncated`; warnings are deduplicated with counts;
  every structured warning has a recommended action.
- Unknown fetch-item fields are rejected with `field` and the accepted shapes; www-to-apex site
  discovery succeeds; other cross-origin redirects stay refused.
- The `batch_fetch` alias accepts `urls`; semantic errors carry `field` and `repair`; the
  doubled prefix is gone.
- Every web card either carries a clean `display_title` or the documented decision to keep the
  frame.
- `make check` is green and the `tools/list` fingerprint is unchanged.

## Stop conditions and non-goals

Stop and return a decision if 15,000 ms is itself a deliberate latency ceiling recorded elsewhere;
if the `knowledge_brief` envelope change would remove an `isError` signal a documented consumer
relies on; if the `provider_status` default needs an advertised-schema change or a fingerprint
re-pin; if the site rule cannot stay within the same registrable domain and one hop; or if
`display_title` requires an output-schema property.

Non-goals: the empty `next_actions` templates (M005); adding a `timeout_ms` argument to the
search tools; changing the trust fence itself; removing the aliases; adding a tool, alias,
advertised argument, preset, provider, configuration key, or `WarningCode`; provider selection,
ranking, or retrieval changes; editing archived plans or predecessor closure records.

## Closure evidence

`plans/closure/mcp-tool-surface/007-status.md` must record the exact candidate SHA, the ten-row
requirement-to-evidence matrix (F1–F10), the focused suite results, `make check`, the negative
controls, the before/after probe sizes from the retained evidence, confirmation that the
`tools/list` surface is byte-identical, and confirmation that no predecessor closure record was
modified. The closure commit also updates `plans/subsystems/mcp-tool-surface-corrective-addendum.md`
and the registry rows in the same change.

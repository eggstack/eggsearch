# M034 — Request Repair Metadata, Repository Fallback Scope, and Fetch Text-Window Cost

Status: closed
Date: 2026-12-09
Owner: the repair envelope for five validation paths, `repo_search`'s text-query fallback scope, the repo-fetch 404 message, and the fetch document window
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `bf61699` on `release/v0.4.5` (the 2026-12-09 trial-r11 binary, `eggsearch 0.4.5`).
Predecessor (closed, not reopened): M011 (item-field errors), M013 (repair vocabulary), M017 (numeric repair fields), M020 (window wording), and M012/M014 (fetch budgets and measured fields). This plan extends the repair envelope to validation paths those milestones did not cover, and it corrects a fallback scope and a payload cost they did not measure.
Registered by the 2026-12-09 agent trial r11 (`~/eggsearch-evidence/2026-12-09/trial-r11/`, 87 retained probes).

Why `ready`: each repair is a field name and an accepted list on an error the code already returns; the repo fallback qualification is one query change behind an existing warning; the 404 message and the block window are localized response changes with tests. No product decision is outstanding, and the response-shape change is bounded to the addressed-window projection.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M034.
Trial evidence: `~/eggsearch-evidence/2026-12-09/trial-r11/` (probes `dom-both`, `sec-package`, `bundle-empty`, `kb-retain`, `fetch-invalid-url`, `rs-understand`, `rs-symbol`, `rs-debug`, `rs-include-local`, `fetch-array-mixed`, `fetch-repo-matchtext`, `md-off0`, `md-off3000`, `txt-off3000`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: an error that names the wrong field costs the caller a repair loop; a result that answers a different scope than the one requested is a truth defect.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a requested repository scope and a generic web result are different states and must not be presented as one.
- `plans/003-planning-process.md` §§2.5, 7, 9: retained evidence; corrective work is a new plan; the registry is the control surface.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (nine advertised tools). No tool or argument changes.
- ADR-0016 (bounded fetch and response economy). The window change stays inside the existing bounds.

## Primary class

Invariant for the repair and scope corrections; polish for the window cost.

## Current implementation evidence at `bf61699`

### C1 — domain overlap names `query` and offers a query repair

`src/core/query.rs:489-492` returns `domain '{host}' appears in both include_domains and exclude_domains`. Probe `dom-both` reports `code: invalid_semantic_value`, `field: query`, `accepted: ['non-empty query']`. The caller-controlled fields are `include_domains` and `exclude_domains`; following the repair never clears the error. M013 WP2 named `date_range`/`freshness`, `intent`, `cutoff_override.precision`, and the `urls` alias; the domain pair was not in its list.

### C2 — a package without an ecosystem names `query`

`src/core/security.rs:1549-1552` rejects an empty query unless a strong identifier exists, and `has_strong_identifier` at `:256-259` requires both `package` and `ecosystem` for that arm (pinned by `:2029-2036`). Probe `sec-package` (`package: openssl`, `version: 3.0.0`, no `ecosystem`) reports `field: query`, `accepted: ['non-empty query']`. The actionable repair is `ecosystem`, which the message itself names.

### C3 — an empty bundle offers no repair

`src/mcp/tools/evidence_bundle.rs:82-86` returns a validation error when both `sources` and `fetches` are empty. Probe `bundle-empty` reports `accepted: []`. The tool description states 'pass prior output in `sources` or `fetches` (at least one required)'; the repair should name both.

### C4 — `retain` without an index offers no repair

`src/mcp/tools/knowledge_brief.rs:250-254` rejects `retain: true` when `[knowledge_delta.index].enabled` is false. Probe `kb-retain` reports `accepted: []`. The caller can fix this only by dropping `retain` or enabling the index; the repair should name the field and the accepted value.

### C5 — an invalid fetch URL offers no accepted form

`src/core/fetch_locator.rs:107-112` rejects a non-HTTP scheme with 'url scheme must be http or https'. Probe `fetch-invalid-url` reports `locator_invalid` with `accepted: []`. The accepted forms are the two schemes.

### C6 — `repo_search` ignores the requested repository scope in the fallback

When `owner`/`repo` are supplied and no native code provider is configured, `src/meta/adapter/repo.rs:384-410` emits `repo_hints_not_enforced_natively` and searches the bare text query. Probe `rs-understand` (`owner: tokio-rs`, `repo: axum`, query 'middleware layer from_fn') returns `docs.rs/tokio`, `github.com/tokio-rs/tokio`, a Medium article, Microsoft middleware docs, and Wikipedia; `resolved_hints_summary` still says `owner=tokio-rs, repo=axum`. Probe `rs-symbol` (`symbol: with_state`) returns Tokyo/state pages; `rs-debug` (a Rust trait-bound error) returns Wikipedia 'Error'; `rs-include-local` (`sanitize_field`) returns dictionary pages. The warning is honest about the provider limitation but the cards are not marked out of scope, and the requested repo is absent from the query.

### C7 — a repo-fetch 404 does not name the locator

Probes `fetch-array-mixed` item 1 and `fetch-repo-matchtext` request `tokio-rs/axum` path `src/lib.rs` (the file is at `axum/src/lib.rs` in that workspace) and receive `ok: false`, `error: 'http_status: HTTP error: 404'`. `src/mcp/tools/web_fetch_options.rs:57` maps the status to that string. `repo_map` on the same repository resolves, and probe `rm-missing-repo` shows the better pattern (`repository_not_found: repository tokio-rs/... was not found on github`). The caller gets no path, ref, or discovery hint.

### C8 — a web text window still ships the full block document

Probes `md-off0`, `md-off3000`, and `txt-off3000` request the same document with `offset` 0 or 3000 and `limit` 400. The response reports `text_from` 3000, `text_to` 3400, `text_total` 18665, and `next_offset` 3400, so the text window is applied. The same response still carries `document.blocks` with all 104 blocks, and `payload_chars` stays around 28,000 while `chars_returned` is 852. The text projection at `src/fetch/projection.rs:5-20` windows blocks for `text`; the `document.blocks` projection does not. Continuing past the first window therefore costs almost the whole document each time, and `chars_returned` understates the payload.

## Objective

1. Make every semantic rejection name the field the caller can change and a non-empty accepted set, without changing what is accepted.
2. Make `repo_search`'s fallback honor the requested repository scope in its query and say so in the existing warning.
3. Name the locator and a discovery step when a repo fetch returns 404.
4. Stop shipping the full block document beside an addressed text window, and report the payload cost honestly.

## Non-goals

- Do not change any acceptance rule: the same requests succeed and fail after this plan.
- Do not add a tool, argument, or warning code. The fallback reuses `repo_hints_not_enforced_natively` with a corrected sentence.
- Do not change fetch safety, the sitemap read bounds, `MAX_LINKS`, or the aggregate character budgets.
- Do not change the group structure of `repo_search` or the fetch envelope's item ordering.

## Invariants that cannot regress

- `repair.field` names a caller-controlled argument; `repair.accepted` is non-empty for a repairable semantic rejection; the stable `code` is unchanged.
- `repo_search` returns the same group labels and ordering; only the fallback query text and the warning sentence change.
- A fetch text window returns no more text than requested; a document that is not addressed keeps its full block list.
- The advertised surface does not move except for the messages this plan changes.

## Expected production changes

- `src/core/query.rs:489-492`: carry the field pair in the error (a typed variant or a field tag) so the MCP boundary can emit `field: include_domains` and `accepted: ['include_domains', 'exclude_domains']`.
- `src/core/security.rs:1549-1552`: when `package` is present without `ecosystem`, name `ecosystem`; otherwise keep the strong-identifier list.
- `src/mcp/tools/evidence_bundle.rs:82-86`: return the execution error with `accepted: ['sources', 'fetches']`.
- `src/mcp/tools/knowledge_brief.rs:250-254`: return `field: retain`, `accepted: ['false']`, and the index prerequisite.
- `src/core/fetch_locator.rs:107-112` / fetch tool mapping: `field: url`, `accepted: ['http://', 'https://']`.
- `src/meta/adapter/repo.rs:384-410`: when the fallback runs with `owner`+`repo`, qualify the text query with `owner/repo` (for example `repo:tokio-rs/axum <query>`) and change the warning to say the query was qualified, not that the hints were dropped.
- `src/mcp/tools/web_fetch_options.rs:57`: for a repo item, include the locator (owner/repo/path/ref) in the 404 message and a `suggested_value` or next action naming `repo_map`.
- Fetch document projection: when a web item carries an addressed text window, window `document.blocks` to the same range at `compact` and `standard`, keep the full blocks at `diagnostic`, and make `chars_returned` and `total_payload_chars` report the actual payload.

## Migration and compatibility

The repair fields are additive metadata on existing errors; no code changes. The repo fallback query changes result sets for requests that already warned that hints were not enforced; the warning says so. The addressed-window response no longer carries full `document.blocks` at `compact`/`standard`; `diagnostic` keeps them, and an unaddressed fetch is unchanged. This is a response-shape change and must be recorded in the closure record and the release notes.

## Ordered work packages

1. **WP1 — Repair fields.** C1–C5: name the field and accepted set on each path; add tests that assert `field`, non-empty `accepted`, and the unchanged code.
2. **WP2 — Repository fallback scope.** C6: qualify the fallback query, correct the warning sentence, and assert the qualified query and a same-repo card in the workflow suite.
3. **WP3 — Repo 404.** C7: name the locator and the discovery step; test the message and the suggested action.
4. **WP4 — Document window cost.** C8: window or omit `document.blocks` for an addressed text window, correct the char accounting, and test the payload reduction and the `diagnostic` passthrough.
5. **WP5 — Verification and closure.** Focused suites, `make check`, live re-trial, closure record, registry and addendum updates.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_search_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_search_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_search_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: `dom-both`, `sec-package`, `bundle-empty`, `kb-retain`, `fetch-invalid-url`, `rs-understand`, `fetch-repo-matchtext`, `md-off3000`, captured under `~/eggsearch-evidence/2026-12-09/m034/`.

## Static guards and docs to update

- `tests/mcp_tools.rs` and `tests/web_fetch_integration.rs` own the repair and window assertions.
- `docs/tool-matrix.md` and `architecture/mcp.md` for the error and window wording.
- `architecture/research.md` for the fallback scope sentence; `docs/test-inventory.md` if the test count changes.

## Acceptance criteria

1. Probes `dom-both`, `sec-package`, `bundle-empty`, `kb-retain`, and `fetch-invalid-url` each report the actionable field and a non-empty `accepted` set, with the same stable code.
2. The same requests still fail and the same valid requests still succeed; no acceptance rule changes.
3. Probe `rs-understand` returns at least one `tokio-rs/axum` card in the top group, and the warning states that the query was qualified.
4. Probe `fetch-repo-matchtext` names the locator and a discovery step in its 404 message.
5. Probe `md-off3000` returns `text_from` 3000 and `text_to` 3400 with `document.blocks` absent or windowed at `compact`, and `payload_chars` no larger than the windowed content; `diagnostic` still returns the full blocks.
6. `make check` exits 0; the closure record cites the plan, the probes, and the gate log; the registry and addendum read `closed`.

## Stop conditions

- If a repair field cannot be named without changing the acceptance rule, stop and record the conflict.
- If qualifying the fallback query changes a native-provider path, restrict the change to the no-native-provider branch.
- If windowing `document.blocks` breaks an identity or a stable ID, keep the field and window it rather than omitting it.
- Do not add a warning code or a tool argument.

## Required closure evidence

- Candidate re-trial with the named probes under `~/eggsearch-evidence/2026-12-09/m034/`.
- `make check` log with `GATE_EXIT:0`.
- Before/after payload measurements for `md-off3000` and the fallback result sets for `rs-understand`.
- `plans/closure/mcp-tool-surface/034-status.md`, plus registry and addendum updates.
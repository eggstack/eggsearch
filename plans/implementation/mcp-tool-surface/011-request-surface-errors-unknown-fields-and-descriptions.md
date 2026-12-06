# M011 — Request-Surface Honesty: Unnamed Item Errors, a Misattributed Repo Failure, Ignored Unknown Fields, and the Description Budget

Status: active
Date: 2026-12-06
Owner: MCP tool-surface error and description contract
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `f4ffdb4` plus the uncommitted M008 candidate working tree, the tree the
2026-12-06 agent trial built and drove (`agent-trial-r4`).
Predecessors (closed, not reopened): M007 and M008. This plan extends their requirements and does
not withdraw an acceptance criterion.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M011. Registered by
the 2026-12-06 agent trial, which built every call from the advertised `tools/list` schema and
then deliberately made the mistakes a normal agent makes: a wrong optional-field type, a
nonexistent repository, and an extra argument key. Evidence:
`~/eggsearch-evidence/2026-12-06/agent-trial-r4/` (`step6`, `step7`, `step9`).

## Long-term requirements

- `plans/000-long-term-specification.md` §7: an error names the failing field and the accepted
  values; a caller can repair without guessing.
- `plans/001-terminology-and-domain-model.md` §§1, 3: a missing resource, a missing host, and an
  invalid argument are distinct causes.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (tool-surface discovery and advertisement).
- ADR-0022 (response and warning contract).

## Primary class

Corrective: error-repair and schema-description defects on the agent-facing surface. Three were
reproduced with schema-valid calls (the item error used an invalid optional-field type, which the
schema rejects but the error must explain). None is an upstream provider failure.

## Objective

1. Make a rejected `fetch` item name the offending field and its accepted values.
2. Make `repo_map` report a nonexistent repository as a failure, and stop blaming a missing host.
3. Stop ignoring unknown top-level request fields silently.
4. Describe the request-level knobs an agent must understand, and correct the one response-shape
   claim in the documentation that the trial disproved.

## Readiness

- Hard dependencies: none. M007 and M008 are `closed`.
- The shared dispatch path already validates semantic values and returns `code`/`field`/`repair`
  envelopes; this plan extends that path.
- The description budget is pinned at 32,862 bytes by `tests/mcp_schema_slimming.rs:357`, which
  currently has no headroom. WP4 owns the measured budget decision.

## Current implementation evidence at the baseline

### F1 — A rejected `fetch` item never names the field

Probes `42-fetch-render` and `43-fetch-pdf` (`step9`): web items with `render: true` and `pdf:
true`. Both fail in 0 ms with an identical 689-byte error:

```json
{"accepted":["{\"type\":\"web\",\"url\":\"<url>\"}","{...repo...}","{...site...}"],
 "code":"invalid_request","field":"items",
 "message":"invalid arguments for `fetch`: fetch item does not match an accepted shape;
 accepted shapes: {...}, {...}, and {...}",
 "repair":{"accepted":[...],"field":"items"}}
```

The schema documents `render` as `RenderPolicy` (`http_only`, `auto`, `browser`) and `pdf` as an
object (`PdfFetchOptions`); the probe's booleans are invalid. The item's base shape is valid, and
the error does not say which key is wrong or what it accepts. The natural boolean encoding is a
trap an agent will try; the repair text sends it back to the three minimal shapes.

The capabilities themselves work: probe `52-fetch-render-browser` with `render: "browser"`
returned 4,426 bytes in 3,142 ms with `status: 200`, and probe `53-fetch-pdf-valid` with `pdf: {}`
returned 2,925 bytes in 159 ms with `document.kind: "pdf"`. Only the error path is opaque.

Code: `items` deserializes as a serde untagged enum (`NonEmptyFetchItems` over `FetchItem`), so the
specific key error is discarded before the tool error is built.

### F2 — A nonexistent repository reports success and blames the host

Probe `24-repo-map-missing` (`step6`): `repo_map` with
`owner: "eggstack", repo: "definitely-not-a-repo-xyz-404"`. 518 ms, 845 bytes, `isError: false`,
`mode: "fallback_search"`, `query: ""`, no `entries` and no `important_files`; one
`repo_ref_not_found` warning whose message reads `forge tree adapter failed: repository_not_found;
host was not supplied, so github was tried; pass host for gitlab, codeberg, gitea, or forgejo`.

Code: `src/mcp/tools/repo_map.rs:230-240` appends the host hint whenever `inferred_host` is true,
including for `repository_not_found`. The fallback response carries no entries, so the caller
receives an empty layout with a success-shaped envelope and a repair hint that cannot work.

### F3 — Unknown top-level fields are ignored

Probe `20-unknown-field` (`step6`): `web_search` with `{query: "axum middleware", foo: 1}`. 4,574
ms, 15,525 bytes, `isError: false`, ten results, and no warning mentioning `foo`. None of the
tool argument structs uses `deny_unknown_fields`, and no shared boundary check compares the raw
argument keys with the advertised schema. A typo such as `max_result` silently falls back to the
default and the caller believes its limit applied.

### F4 — Request-level knobs are undescribed, and one documented response claim is wrong

From `list/tools_list.json`:

- `fetch` request-level `continue_on_error`, `limit`, `max_chars_per_item`, `max_items`,
  `max_total_chars`, `offset`, `response_detail`, and `timeout_ms` have empty descriptions.
- `response_detail` on `repo_search`, `research_search`, `security_search`, and `web_search` has no
  description beyond the shared enum; `fetch`'s is empty.
- `cache_policy` is described as `default`, `bypass`, or `refresh`, while the enum also accepts
  `cache_only`.
- `include_local` and the `repo_search` description do not say that local search is opt-in
  configuration, which is why a default install ignores it silently (M010 F3).
- `docs/tool-matrix.md` says a container document carries `document.format`, ordered one-indexed
  `document.parts`, and `document.parts_total`. Probe `44-fetch-csv` (`step9`) returned
  `document.kind: "csv"`, `parts_total: 0`, and neither `format` nor `parts`; `format` is an
  `Option<DocumentFormat>` skipped when absent (`src/core/document.rs:470-480`), and `parts` is
  skipped when empty. The sentence overstates what a CSV carries.

The schema budget is the constraint: the full `tools/list` surface is 32,862 bytes and
`tests/mcp_schema_slimming.rs:357` pins that figure. Twelve short descriptions plus the
`cache_policy` correction cost roughly
0.9-1.2 KB, so WP4 must either reclaim the bytes from redundant prose or raise the cap with a
measured justification.

## Invariants that must not regress

- The error envelope keeps `code`, `field`, `message`, and `repair` and stays repairable.
- Legacy aliases (`web_fetch` field aliases, `batch_fetch` `urls`) keep working.
- `repo_map` keeps its fallback for rate-limited and auth-required cases; only the no-content case
  becomes a failure.
- `response_detail` values and defaults do not change.
- No new tool, alias, advertised argument, provider, preset, config key, or default.
- `tools/list` bytes may change only by the measured description delta pinned in WP4.

## In scope

- Field-specific `fetch` item errors with accepted values.
- An honest `repo_map` failure for a nonexistent repository and a corrected host hint.
- A boundary check for unknown top-level fields, with a documented `_`-prefixed exemption.
- Descriptions for the request-level knobs, the `cache_policy` enum correction, and the document
  shape claim.
- Tests, documentation, registry, and addendum records.

## Out of scope

- Any change to accepted `fetch` item fields or their types.
- Any change to `repo_map` retrieval, ranking, or fallback search semantics.
- Any new argument; the unknown-field check rejects rather than adds a switch.
- The behavior findings in M009 and M010.
- Reopening M007 or M008.

## Required production changes

### WP1 — Name the failing `fetch` item field (invariant, M)

- On item deserialization failure, recover the field path: either deserialize with a path-aware
  error wrapper, or pre-validate the item's present keys against the discriminated shape and report
  the first mismatch.
- Return `field: "items[<index>].<key>"`, the accepted values for that key, and a repair that
  keeps the base shape.
- Keep the existing error when the `type` discriminator itself is missing or unknown.

Acceptance evidence: `render: true` reports `items[0].render` with `http_only|auto|browser`;
`pdf: true` reports `items[0].pdf` and the accepted object shape; an unknown item key still fails
and names the key. Negative control: the current tree returns the 689-byte shape-list error for
both.

### WP2 — Report a missing repository honestly (invariant, S)

- Append the host hint only when the failure is host-ambiguous (auth required, rate limited, or a
  host-specific tree error). For `repository_not_found`, name the repository and host and stop.
- When the fallback produces no entries, return `upstream_failed` with the cause instead of a
  success-shaped empty layout.
- Keep `mode: "fallback_search"` for the cases where the fallback produced content.

Acceptance evidence: the nonexistent repository returns `isError: true` with
`repository_not_found`; a rate-limited probe keeps the fallback and the host hint; a valid
repository is unchanged.

### WP3 — Flag unknown top-level fields (invariant, S)

- In the shared dispatch path, compare the raw `arguments` object keys with the tool's advertised
  schema properties plus its documented alias set.
- On an unknown key, return `invalid_request` with `field` naming the key and `accepted` listing
  the schema's keys; ignore keys beginning with `_`.
- Keep alias keys accepted for their owning tools.

Acceptance evidence: `foo` is rejected with the key named; `_meta` is tolerated; all nine tools
behave the same; the alias probes still pass.

### WP4 — Describe the knobs and correct the document claim (polish, M)

- Add one-line descriptions to the eight `fetch` request-level properties, covering defaults, caps,
  and the zero-based half-open item window.
- Add a `response_detail` description to the four tools that lack one beyond `fetch`, naming the compact default
  and the repair to `standard` for links.
- Correct `cache_policy` to include `cache_only`.
- Add the opt-in sentence to `include_local` and to `repo_search`'s description, and count those
  bytes in the same measured delta.
- Correct the `docs/tool-matrix.md` container-document sentence to say `format` and `parts` appear
  only for formats that carry them, and add a fixture assertion for CSV.
- Measure the new `tools/list` byte count. Reclaim bytes from redundant prose in the same schema
  where possible; otherwise raise the pin in `tests/mcp_schema_slimming.rs` by no more than 1,200
  bytes, record the exact figure and sha, and state the reason in the closure record.

Acceptance evidence: a guard test asserts every advertised request-level property has a
non-empty description except a documented exemption list; the CSV fixture asserts the corrected
claim; the new budget and sha are pinned.

### WP5 — Verification and records (S)

Run the focused suites and `make check`, re-take the misuse probes, write the closure record, and
update the registry and addendum in the same change.

## Ordering and dependencies

WP1, WP2, and WP3 are independent. WP4 changes the schema budget and should land after WP1-WP3 so
one measurement covers the final surface. WP5 runs last. M010 supplies the window semantics that
WP4's `offset`/`limit` descriptions refer to.

## Failure, timeout, and recovery semantics

- A rejected item is a caller error and does not reach the network.
- `repo_map` failure keeps the `upstream_failed` classification and does not retry.
- Unknown-field rejection happens before any provider dispatch.
- A description-only change cannot alter runtime behavior; if it does, the test suite catches it.

## Compatibility and migration

- Unknown-field rejection is a behavior change: a host that sent extra argument keys now receives
  an error. The `_` exemption and the alias set bound the risk; the release note names it.
- `repo_map` now returns a tool error for a nonexistent repository; hosts that treated the empty
  fallback as success must handle the error.
- Item-field errors change text and `field`; the `code` stays `invalid_request`.
- `tools/list` grows by the measured description delta.

## Required tests

- `tests/mcp_tools.rs`: item-field errors, unknown-field rejection, `_meta` tolerance.
- `tests/web_fetch_integration.rs`: the `render`/`pdf` probes and an unknown item key.
- `tests/repo_workflow.rs`: missing repository error; rate-limited fallback unchanged.
- `tests/mcp_schema_slimming.rs`: the new budget and sha.
- `tests/mcp_tool_contract.rs`: every advertised property has a description.
- A CSV fixture assertion for the corrected document claim.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
```

Re-take the probes with the retained driver and `calls-6.json`, `calls-9.json`, and
`calls-10.json` in `~/eggsearch-evidence/2026-12-06/agent-trial-r4/`.

## Documentation updates

- `docs/tool-matrix.md`: request-level knobs, `cache_policy`, and the container-document sentence.
- `architecture/mcp.md`: the error envelope's field-path rule and the unknown-field boundary.
- `architecture/fetch.md`: `repo_map` failure classification if it lives there.
- `plans/registry.md` and the addendum at action and closure time.

## Acceptance criteria

1. A web item with an invalid optional field returns a Field-specific error naming the key and its
   accepted values; an unknown item key is still rejected and named.
2. `repo_map` for a nonexistent repository returns `isError: true` with `repository_not_found`;
   rate-limited and auth-required fallbacks keep their current shape and hint.
3. An unknown top-level argument key is rejected with the key named on all nine tools; `_`-keys
   are tolerated; aliases still work.
4. Every advertised request-level property has a non-empty description except documented
   exemptions; `cache_policy` lists `cache_only`.
5. The container-document documentation matches a CSV fixture.
6. The `tools/list` byte count is measured and pinned; any increase is at most 1,200 bytes and is
   justified in the closure record.
7. `make check` is green; focused suites pass keyless and offline.

## Stop conditions and non-goals

- Stop if path-aware item errors require changing the untagged item representation in a way that
  alters accepted input; report the constraint and fall back to key-by-key pre-validation.
- Stop if unknown-field rejection breaks a documented alias or an MCP transport-injected key;
  narrow the check to the offending class instead of dropping it.
- Do not add an argument, a tool, or a provider.
- Do not change `response_detail` defaults or values.
- Do not reopen M007 or M008.

## Known limitations recorded at registration

- The description budget is a hard agent-context tradeoff. If the delta exceeds 1,200 bytes, some
  descriptions must be deferred to a follow-on plan.
- Unknown-field rejection cannot catch a typo that collides with a real key.
- `repo_map`'s fallback remains best-effort for failures other than a missing repository.

## Closure evidence

`plans/closure/mcp-tool-surface/011-status.md` with the WP table, the finding-to-evidence matrix,
suite counts, the `make check` figure, the before/after probe pairs, the new `tools/list` byte
count and sha, and negative controls. Registry and addendum move in the same change.

## Handoff notes

- Read `plans/closure/mcp-tool-surface/007-status.md` and `008-status.md` first, and M007's F7
  entry on unknown fetch-item fields: this plan names the field that M007 correctly rejected but
  did not identify.
- The description budget is the only contested decision; measure before writing prose, and keep
  each description to one line.
- Do not use the alias error envelope as a template for item errors; it lists shapes, which is the
  defect.
- Cite `agent-trial-r4` call labels; do not restate M007/M008 figures.

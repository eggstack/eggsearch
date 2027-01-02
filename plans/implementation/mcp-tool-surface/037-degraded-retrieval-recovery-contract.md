# M037 — Degraded-Retrieval Recovery Contract for `web_search` and the Repository Recovery Actions

Status: closed
Date: 2026-12-09
Owner: the `web_search` total-failure envelope, the diagnostics it discards, and the recovery actions a repository workflow publishes when no native provider is configured
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `1613907d0a9adfe810fc7d3d63175ab6b47a3685` on `release/v0.4.5` (`eggsearch 0.4.5`), clean working tree, binary `target/debug/eggsearch`
Predecessor (closed, not reopened): M007, M013, M034, M036. This plan corrects behaviour those milestones left in place; it does not reopen any of them.
Registered by the 2026-12-09 agent trial r12 against `1613907`, retained at `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`. Probe ids: `ws_basic`, `ws_rich`, `repo_search_understand`, `r_owner_repo`, `r_package`, `repo_map_tokio`, `repo_fetch_hidden`, `fetch_repo_item`, `ps_default`, `ps_probe`.

Why `ready`: the diagnostics already exist at the exact line that throws them away, and the recovery-action vocabulary already exists in `src/core/workflow_coverage.rs`. No product decision is outstanding; the advertised tool set, argument set, and input schemas do not move.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M037.
Trial evidence: `~/eggsearch-evidence/2026-12-09/agent-trial-r12/`, one JSON per probe, each carrying probe id, date, version, egress class, transport, and the raw response.

## Long-term requirements

- `plans/000-long-term-specification.md` §§2, 7: a retrieval that fails must say what failed and what to do next; a tool must not discard a diagnostic it has already computed.
- `plans/001-terminology-and-domain-model.md` §§1, 3: one surface, one meaning. Four search tools on one server report retrieval failure one way.
- `plans/003-planning-process.md` §§2.5, 7: retained observations are cited; corrective work is a new plan.

## Applicable ADRs

- ADR-0006 (Keyless Metasearch and Deterministic Retrieval with Optional Extraction): the keyless engines are first-class and their per-engine failure kinds are the diagnostic surface. No retrieval change.
- ADR-0016 (Unified Fetch Discovery and Legacy Alias Compatibility): no fetch shape changes here.
- ADR-0022 (Nine-Tool Surface After Repository-Read Consolidation): the advertised set stays nine.

## Primary class

Capability. The `web_search` failure path publishes less than the server already knows.

## Current implementation evidence at `1613907`

### A1 — `web_search` computes a full failure payload and returns a bare string

`src/mcp/tools/web_search.rs` builds `next_actions` at `:285` and assembles `providers_queried`, `providers_failed`, `warnings`, `structured_warnings`, `routing_decision`, and `trust_markers` for the success payload at `:305-317`. Then:

```rust
if providers_failed.len() == effective_providers.len()
    && !effective_providers.is_empty()
    && resp.results.is_empty()
{
    return Err(ToolError::upstream_failed(format!(
        "all providers failed: {}",
        ...
    )));
}
```

(`src/mcp/tools/web_search.rs:291-303`)

Probes `ws_basic` and `ws_rich` returned exactly that and nothing else — 285 and 282 bytes:

```json
{"code":"upstream_failed","message":"all providers failed: engine 'brave' blocked: challenge page detected (Verifying you're not a bot) on HTTP 429; browser render failed: ...; engine 'yahoo' returned status 500; provider timed out"}
```

No `providers_queried`, no `providers_failed` array, no `routing_decision`, no `next_actions`, no `warnings`. The per-engine `error_class` values that the other three search tools publish (`blocked`, `http_status`, `timeout`) survive only as prose inside one message string.

The code is reconstructed from that message by substring matching in `src/mcp/tools/common.rs:432` (`lower.contains("all providers failed") || lower.contains("upstream")`), so the branch is known at the failure site and the code is re-derived from text afterwards.

### A2 — the other three search tools publish a degraded envelope instead

Probes `repo_search_understand` (18 attempted jobs, 0 completed), `research_compare` (8 attempted, 0 completed), and `sec_cve` (10 attempted, 4 completed) all returned `isError: false` with `groups: []`, a populated `retrieval_status`, an object `warnings` array, `providers_failed` carrying `error_class` per provider, and `next_actions`. `knowledge_brief` likewise returns its normal envelope on an all-provider failure (`kb_gpt4o`: `deltas: []`, `empty_state_reason: retrieval_deadline_exhausted`, `not_evidence_of_absence: true`), and its retrieval-failure path already carries structured data through `ToolError::execution_with_data` (`src/mcp/tools/common.rs:316-327`, used by `run_knowledge_brief` for `BriefFailure::RetrievalFailed { message, data }`).

`web_search` is therefore the only search tool whose total failure is a 285-byte dead end, and the only one that discards a payload it had already built.

### A3 — repository recovery actions name tools that cannot work in the same configuration

Probes `repo_search_understand` and `r_owner_repo` (`owner: tokio-rs`, `repo: tokio`, `query: spawn`) returned `groups: []` with `retrieval_status.failed_job_count: 18` and `providers_queried: ["duckduckgo","brave","yahoo"]`. The published `next_actions` propose `web_search` (priority 1) and `repo_search` with the rationale `retry with different provider or query scope` (`src/core/workflow_coverage.rs:527`), plus `web_search` again for documentation. In the same default configuration, in the same session:

| Tool | Probe | Result |
|---|---|---|
| `repo_map` | `repo_map_tokio` | success, 0.77 s, 17,115 bytes |
| `repo_fetch` | `repo_fetch_hidden` | success, 0.16 s, 11,507 bytes |
| `fetch` (repo item) | `fetch_repo_item` | success, 0.12 s, 2,919 bytes |
| `web_search` | `ws_basic` | `upstream_failed`, 15.1 s |

So the action list offers only tools that share the failed provider set, and never names the three repository tools that work without any provider at all. `role_to_next_tool` (`src/core/workflow_coverage.rs:470`) maps roles to `repo_search`, `security_search`, `research_search`, and `web_search`; `repo_map` and `fetch` are absent from the mapping.

### A4 — the default provider map has no native repository provider, and no description says so

`src/core/config/search_defaults.rs` `default_provider_map` sets every `github_*` entry to `false`. Probe `r_owner_repo` accordingly emitted `native_code_search_unavailable`, `repo_hints_not_enforced_natively`, `issue_search_no_native_provider`, and `release_search_no_native_provider` while its advertised description reads `"Discover repository evidence across source, docs, issues, releases, and packages"`. The warning set is honest; the description and the action list are not.

## Objective

1. When every selected provider fails, `web_search` must publish the diagnostics it already computed — selected providers, per-provider failures with their `error_class`, the warning arrays, the routing decision, and at least one recovery action — instead of discarding them for a message string.
2. A repository workflow whose only failures are absent native providers must publish a recovery action naming a tool that works in that configuration (`repo_map` for orientation, `fetch` with a repo locator for a known path), and must not present an action that depends on the same failed provider set as the only option.
3. `web_search`'s advertised description must not promise capability the default provider map cannot deliver, without naming the condition.

## Non-goals

- Do not change the false-to-error decision: whether an all-provider failure remains `isError: true` is out of scope. This plan moves the data, not the status.
- Do not add, remove, rename, or re-advertise any tool, alias, argument, preset, or provider.
- Do not change the success envelope of any tool.
- Do not change the default provider map, enable a provider, or add an API provider.
- Do not reverse M007's `provider_status` default detail. Probe `ps_default` (5,936 bytes) and `ps_diag` (60,158 bytes) show that projection working as designed.
- Do not add a fuzzy provider-selection heuristic; the action list must stay deterministic.
- Do not reopen M007, M013, M034, or M036.

## Options considered

- **Carry the computed payload through the existing error seam (chosen).** `ToolError::execution_with_data` already exists and `knowledge_brief` already uses it for exactly this case; `web_search` reuses the payload it built at `:305`.
- **Return the success envelope with `groups: []` like the workflow tools (rejected).** It would change the `isError` contract that existing tests and clients pin, which is a larger decision than this defect needs.
- **Extend the message string with the provider list (rejected).** It keeps per-provider `error_class` as prose, which is precisely what the other three tools stopped doing.
- **Add `repo_map` to `role_to_next_tool` by role (rejected as the only fix).** The role already maps to `repo_search`; the defect is that a failed `repo_search` had no working alternative, so the recovery action must be conditioned on the native-provider absence, not on the role alone.
- **Emit a repository-orientation action when the native-provider warnings are present (chosen).** The warning set is already computed and deterministic.

## Invariants that cannot regress

- `tools/list` advertises exactly nine tools; the surface does not move except by an intentional description byte delta measured in WP3.
- `web_search` keeps `code: "upstream_failed"` and its existing `isError` value on a total failure.
- The success payloads of `web_search`, `repo_search`, `repo_map`, `fetch`, and `repo_fetch` are unchanged.
- `next_actions` remain bounded, sanitized by `sanitize_next_actions`, and reference only advertised tools.
- No new provider, default, tool, or alias.

## Expected production changes

- `src/mcp/tools/web_search.rs`: replace the `ToolError::upstream_failed(...)` return at `:295` with an `execution_with_data` call carrying `providers_queried`, `providers_failed`, `warnings`, `structured_warnings`, `routing_decision`, and `next_actions`; keep the message text.
- `src/mcp/tools/common.rs`: if `inferred_code_for_legacy` becomes unreachable for this path, keep it for the remaining legacy messages and record why.
- `src/core/workflow_coverage.rs`: when the retrieval history or the warning set records an absent native repository provider, add a repository-orientation action (`repo_map` with `owner`/`repo` when known) and a `fetch`-with-repo-locator action, ahead of a `repo_search` retry that cannot differ.
- `src/mcp/tool_contract.rs`: adjust the `repo_search` description only by the sentence the measured budget allows (name the condition, not a new capability).

## Migration and compatibility

The error envelope gains fields; no field is removed. A client reading only `code` and `message` is unaffected. The advertised input schemas do not move; the `repo_search` description moves by a measured delta and the pinned surface figures in `tests/mcp_schema_slimming.rs` are updated in the same change if WP3 changes it.

## Ordered work packages

1. **WP1 — Publish the computed failure payload.** Carry the existing diagnostics through `execution_with_data` and add a regression test that asserts an all-provider failure still yields `code: upstream_failed` plus non-empty `providers_failed`, `warnings`, `routing_decision`, and `next_actions`.
2. **WP2 — Working recovery actions.** Condition the repository-orientation and repo-locator actions on the absent-native-provider warnings; assert that a repository workflow with no native provider publishes at least one action whose tool does not depend on that provider set.
3. **WP3 — Description truth.** Add the condition sentence to the `repo_search` description inside the description budget, or record that the budget cannot absorb it and stop.
4. **WP4 — Verification and record.** Run the focused suites, measure the surface, and write the closure record plus the registry and addendum rows.

## Focused and broad verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test dispatch_fault_injection
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Live re-trial: required for WP1 and WP2, because both are failure-path behaviour. Re-run probes `ws_basic` and `r_owner_repo` and retain them under `~/eggsearch-evidence/<date>/m037/` beside their `trial-r12` baselines.

## Static guards and docs to update

- `tests/mcp_tools.rs` owns the `web_search` envelope assertions.
- `tests/repo_workflow.rs` owns repository recovery-action behaviour.
- `tests/mcp_schema_slimming.rs` pins the advertised surface; it moves only by the WP3 description delta.
- `docs/tool-matrix.md` rows for `web_search` and `repo_search`.
- `docs/agent-workflows.md` if the recovery-action guidance is described there.
- `docs/test-inventory.md` only if a suite count changes.

## Acceptance criteria

1. An all-provider `web_search` failure returns `code: upstream_failed` **and** non-empty `providers_failed` entries carrying `error_class`, a non-empty `warnings` array, the `routing_decision`, and at least one `next_actions` entry.
2. The failure payload of `web_search` and the degraded envelope of the three workflow tools agree on the per-provider failure vocabulary (`error_class` names and structure), with no second spelling of one failure.
3. A repository workflow whose only failures are absent native providers publishes a recovery action naming `repo_map` or a repo-locator `fetch`, and no longer presents a same-provider `repo_search` retry as the only option.
4. Every published action names an advertised tool and validates against that tool's advertised schema.
5. `tools/list` still advertises nine tools; the surface moves only by the measured WP3 description delta.
6. `make check` exits 0 and the closure record, registry row, and addendum row read `closed`.

## Stop conditions

- If carrying data through the error seam changes the `isError` value or the `code` for any existing case, stop and record the conflict rather than accepting a contract move this plan did not declare.
- If the description budget cannot absorb the `repo_search` condition sentence without exceeding the pinned ceiling, record the delta and stop; do not remove an existing sentence to make room without naming it.
- If a repository-orientation action cannot be shown to validate against `repo_map`'s advertised schema for a case where `owner`/`repo` are unknown, stop and record it rather than emitting a template that fails.
- Do not enable a provider or change the default map to make the new action work.

## Required closure evidence

- Focused suite results and the `make check` log with `GATE_EXIT: 0`, retained under `~/eggsearch-evidence/<date>/m037/`.
- Live `ws_basic` and `r_owner_repo` re-takes beside their `trial-r12` baselines, with probe identifiers enumerated.
- The advertised-surface measurement (bytes, SHA-256, fingerprint) and the description delta, if any.
- `plans/closure/mcp-tool-surface/037-status.md`, plus the registry and addendum updates.

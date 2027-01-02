# M051 Fetch Item Errors State Their Code Once and Name the Item Shapes — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/051-fetch-item-error-code-and-internal-enum-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M051

Implementation: `8162c7c` on `release/v0.4.5`, planning baseline `8edd2d6` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`). Cherry-picked from `ff73dd3`, so its parent in the delivered history is the registration commit `7431a7e`.

Decision authority: ADR-0016 (MCP request and response contract) and ADR-0022 (nine-tool surface and aliases) are untouched. No tool, argument, error class, `isError` value, or advertised schema changes; only the text of two existing messages moves.

## Defect

1. `src/mcp/tools/web_fetch_options.rs:76-79` built `format!("{code}: {error}")` in `fetch_tool_error`, and `src/mcp/tools/batch_fetch_item.rs:161` wrapped the same error again as `format!("{code}: {error}")`; `src/mcp/tools/repo_fetch.rs:685` carried the same second prefix. The probe `error_ssrf.json` recorded the item error `private_network_blocked: private_network_blocked: private network access blocked: address not allowed by policy: 127.0.0.1`, while `docs/tool-matrix.md:170` says an item error is `upstream_failed: http_status: HTTP error: 403`: the code once, then the message.
2. `src/mcp/tools/common.rs` passed the serde message through as the argument rejection, so the probe `alias_batch_fetch.json` received `invalid arguments for batch_fetch: invalid type: string "https://example.com/", expected internally tagged enum BatchFetchItem`. The three tagged shapes were accepted, but the message named an internal Rust enum, and `docs/tool-matrix.md:159` says the repair envelope's `accepted` list names the shapes a caller can send.

## Change

1. `src/mcp/tools/web_fetch_options.rs`: new `pub(crate) fn code_once(code: &str, message: &str) -> String`, and `fetch_tool_error` becomes the only producer of `{code}: {message}`.
2. `batch_fetch_item.rs` and `repo_fetch.rs` call `code_once` instead of formatting a second prefix, including the site that wrapped a `FetchError` whose `Display` carries no code, so every item error now has exactly one code.
3. `src/mcp/tools/common.rs`: the shape rejection is described in caller-facing prose that names `type: "web"`, `type: "repo"`, and `type: "site"` and quotes the three accepted shapes; the envelope's `raw_message` uses that text, while `repair.field` stays `urls` and `accepted`/`repair.accepted` keep the three shapes verbatim.
4. `tests/mcp_tools.rs`: new `item_errors_state_their_code_once_on_fetch_batch_fetch_and_repo_fetch` assert the single code on the direct, batch, and repo paths, and `invalid_legacy_urls_items_list_the_accepted_shapes` now also asserts the message names the three tagged shapes and never `BatchFetchItem`.
5. `docs/tool-matrix.md:159` and `:170` state that the code appears once and that the rejection names the tagged shapes.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | The private-network item error contains `private_network_blocked:` exactly once | Met by `item_errors_state_their_code_once_on_fetch_batch_fetch_and_repo_fetch` in `tests/mcp_tools.rs` and by the probe diff below. |
| 2 | A `urls` string rejection names the three tagged shapes and contains no `BatchFetchItem` | Met by the extended `invalid_legacy_urls_items_list_the_accepted_shapes` and by the rejection envelope below. |
| 3 | Direct `fetch`, `batch_fetch`, and `repo_fetch` item failures keep `ok: false` and the envelope `isError: false` | Met by the same test and by the probe, which reports `"ok":false` for both failing items and `is_error = Some(false)` on both envelopes. |
| 4 | `make check` exits 0 | The closing gate log cited below carries `GATE_EXIT: 0`. |

## Probe before and after

`private_network_blocked` on the direct, batch, and repo paths:

| Path | Before | After |
|---|---|---|
| direct message | `private_network_blocked: private_network_blocked: private network access blocked: address not allowed by policy: 127.0.0.1` | `private_network_blocked: private network access blocked: address not allowed by policy: 127.0.0.1` |
| batch item error | the same doubled prefix | the same single prefix, beside `"ok":false` and the unchanged envelope `is_error = false` |
| repo item error, Gitea item | the same doubled prefix | the same single prefix, beside `"ok":false` and `is_error = false` |

The legacy `urls` rejection after the change carries `code: "invalid_request"`, `field: "urls"`, and `message: "invalid arguments for `batch_fetch`: fetch item does not match an accepted shape; each item is a tagged object with `type: "web"`, `type: "repo"`, or `type: "site"`; accepted shapes: {...}"`, with `accepted` and `repair.accepted` byte-identical to the three shapes and no `BatchFetchItem` anywhere in the payload.

## Mutation evidence

Two mutations on the delivered tree, performed, observed, and reverted. Raw output at `~/eggsearch-evidence/2026-12-11/m051/mutation.log`.

- Restoring the second prefix in `batch_fetch_item.rs` failed `item_errors_state_their_code_once_on_fetch_batch_fetch_and_repo_fetch` at `tests/mcp_tools.rs:462` with `the web item error states its code once` and `left: 2` against `right: 1`. Restoring `code_once` made it green again.
- Restoring the internal enum message in `common.rs` failed `invalid_legacy_urls_items_list_the_accepted_shapes` at `tests/mcp_tools.rs:394` with `the rejection must name the tagged shapes; type: "web" is missing: invalid arguments for `batch_fetch`: invalid type: string "https://example.com", expected internally tagged enum BatchFetchItem`. Describing the shapes made it green again.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib mcp::` | 154 passed, 0 failed |
| `cargo test --locked --all-features --test mcp_tools` | 60 passed, 0 failed |
| `cargo fmt --all -- --check` | clean |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0` |

## Migration, security, and documentation

- Migration: none. Only the text of an existing message changes; no field, class, code, or `isError` value moves, and the `urls` alias still accepts the three tagged shapes and rejects a bare string.
- Security: no change. The private-network block is still enforced and still reports `private_network_blocked`; the milestone removes a duplicate prefix from its message and touches no policy.
- Documentation: `docs/tool-matrix.md:159` and `:170` state the single code and the shape-naming rejection.

## Known limitations

- The shape message is prose generated in `common.rs` from the serde rejection, so a future tagged variant must be added to that prose and to `repair.accepted` together; the test fails if the prose omits a shape the envelope accepts.
- The repo path's wrapped `FetchError` carries no code in `Display`, so its single prefix comes from `code_once` rather than from the error; a second wrapper there would be invisible to the direct-path probe, which is why the batch and repo paths are asserted separately.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the direct `fetch` path also reports an error class beside the message, so a caller reads the same fact in `code` and in the text. The two are deliberately not merged: the class is the documented machine value and the text is the caller-facing message, and only the duplicated prefix inside the text was a defect.

## Recommendation

Close M051. Every item error states its code once on the direct, batch, and repo paths, and a rejected `urls` value names the shapes a caller can send.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

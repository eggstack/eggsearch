# M051 — Fetch Item Errors Repeat Their Code and Name an Internal Enum

Status: closed
Date: 2026-12-11
Owner: `fetch` item error text on the canonical and alias paths
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `8edd2d6` on `release/v0.4.5` (`eggsearch 0.4.5`, `v0.4.5-137-g8edd2d6`), clean working tree
Predecessor (closed, not reopened): M034 (repair metadata and fetch text windows), M035 (alias error parity), M037 (degraded envelopes). This plan corrects item-error text those left alone.
Registered by: the 2026-12-11 agent trial r13; evidence `~/eggsearch-evidence/2026-12-11/trial/TRIAL.md`, probes `error_ssrf.json` and `alias_batch_fetch.json`.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M051.

## Long-term requirements

- `plans/000-long-term-specification.md` §2: an error states its code once and its cause in caller-facing language.
- `plans/001-terminology-and-domain-model.md` §1: one code, one message; internal type names never reach the wire.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, 9.

## Applicable ADRs

- ADR-0016 (MCP request and response contract).
- ADR-0022 (nine-tool surface and the compatibility aliases).

## Primary class

Polish. The failures are correct and bounded; the text repeats a code and names a Rust enum.

## Current implementation evidence at `8edd2d6`

### A1 — the private-network item error carries its code twice

`error_ssrf.json` records the item error `private_network_blocked: private_network_blocked: private network access blocked: address not allowed by policy: 127.0.0.1`. `src/mcp/tools/web_fetch_options.rs:76-79` builds `format!("{code}: {error}")`; `src/mcp/tools/batch_fetch_item.rs:161` wraps the same error again as `format!("{code}: {error}")`, and `src/mcp/tools/repo_fetch.rs:685` carries the same second prefix. `docs/tool-matrix.md:170` says an item error is `upstream_failed: http_status: HTTP error: 403`: the code once, then the message.

### A2 — the legacy `urls` rejection names `BatchFetchItem`

`alias_batch_fetch.json` passes `urls: ["https://example.com/"]` and receives `invalid arguments for batch_fetch: invalid type: string "https://example.com/", expected internally tagged enum BatchFetchItem`; its `accepted` list holds JSON-escaped strings of the three tagged shapes. `docs/tool-matrix.md:62` says `urls` is an alias of `items`, and `:159` says `repair.accepted` lists the tagged item shapes. The shapes are accepted, but the message names the internal enum.

## Objective

1. Every item `error` is exactly `{code}: {message}`, with the code once, on the direct, batch, and repo paths.
2. A rejected `urls` value names the accepted tagged shapes in caller-facing prose, never `BatchFetchItem`; `repair.accepted` keeps the three shapes.
3. The alias behavior, the envelope `isError: false`, and the item fields are otherwise unchanged.

## Non-goals

- Do not accept a bare string as a web item; `urls` remains an alias whose elements are tagged item objects.
- Do not change the canonical `fetch` item schema, the aliases' request shapes, or any error class.
- Do not reopen M034, M035, or M037.

## Options considered

- **Keep `fetch_tool_error` as the single code site and never prefix again (chosen).** The direct web path already renders `code: message`; the batch and repo wrappers must not add a second code.
- **Drop the code from `fetch_tool_error` and prefix at every caller (rejected).** More sites to keep in sync, and the direct path would lose the code if a caller forgets.
- **Accept strings as web items (rejected).** It changes the legacy alias's wire semantics; the documented alias takes tagged shapes.

## Invariants that cannot regress

- A failed item still reports `ok: false`, its `error`, and the envelope `isError: false`.
- The `urls` alias still accepts the three tagged shapes and rejects a bare string.
- `repair.field` is `urls` (or `items`) and `repair.accepted` lists the shapes.
- No error class, warning, or advertised schema changes.

## Expected production changes

- `src/mcp/tools/batch_fetch_item.rs` and `src/mcp/tools/repo_fetch.rs`: stop adding a code the error already carries.
- `src/mcp/server.rs` / `src/mcp/tools/common.rs`: map the `BatchFetchItem` serde message to the accepted shapes for the `urls`/`items` field.
- Tests for both probes; `docs/tool-matrix.md` if the wording moves.

## Migration and compatibility

The wire code changes only the text of an existing error; no field, class, or `isError` value changes.

## Ordered work packages

1. **WP1 — One code site.** Make `fetch_tool_error` the only producer of `{code}: message` and remove the second prefix at `batch_fetch_item.rs:161` and `repo_fetch.rs:685`.
2. **WP2 — Caller-facing shape message.** Rewrite the `BatchFetchItem` rejection to name `type: "web"`, `type: "repo"`, and `type: "site"` in prose; keep the repair's accepted shapes.
3. **WP3 — Tests.** Pin the private-network item error to one code; pin the `urls` string rejection to the three shapes and assert the message does not contain `BatchFetchItem`; pin a direct `fetch` failure to one code.
4. **WP4 — Docs.** State in `docs/tool-matrix.md:170` that the code appears once, and in `:159` that the message names the shapes.
5. **WP5 — Mutation.** Restore the second prefix; observe WP3 fail; revert.
6. **WP6 — Verify and record.** Focused suites, canonical gate, closure record, registry and addendum rows.

## Focused and broad verification

    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib mcp::
    RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tools
    RUSTUP_TOOLCHAIN=1.89.0 make check

## Acceptance criteria

1. The private-network item error contains `private_network_blocked:` exactly once.
2. A `urls` string rejection names the three tagged shapes and contains no `BatchFetchItem`.
3. Direct `fetch`, `batch_fetch`, and `repo_fetch` item failures keep `ok: false` and the envelope `isError: false`.
4. `make check` exits 0.

## Stop conditions

- If a second code prefix is produced by a shared formatter rather than the two wrapper sites, fix the formatter and record the actual site.
- Do not change the `urls` alias into a string list to avoid the message.

## Required closure evidence

- The two probes before and after, with the full error strings.
- The mutation failure and reverted state.
- Focused and gate logs under `~/eggsearch-evidence/2026-12-11/m051/`.
- The closure record plus the registry and addendum rows.

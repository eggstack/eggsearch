# M096 — Semantic enum and token validation field-scoped repair metadata

Status: closed
Date: 2026-12-24
Owner: MCP request validation repair metadata for strict enums, lists, freshness, and include tokens
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `dd660e0` on `release/v0.4.5` (`eggsearch 0.4.5`)
Predecessor (corrective to M013, M017, M034, and M081, not reopened): their repair-field work is extended to the remaining semantic validation producers, not reverted.

Why ready and not proposed: the 2026-12-24 agent-trial invalid-enum probes returned `invalid_semantic_value` with no `field` and an empty `repair.accepted` for documented accepted vocabularies. The contract at `architecture/mcp.md` and `docs/tool-matrix.md` already requires field-scoped repair metadata for semantic failures; no policy choice is open.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M096.

## Long-term requirements

- `plans/000-long-term-specification.md` §2 and §7: a rejection names what to change and the accepted vocabulary.
- `plans/001-terminology-and-domain-model.md` §§1 and 3: invalid semantic values carry the field and accepted domain values, not only a display string.
- `plans/003-planning-process.md` §§2.4, 2.5, 4, 7, and 9.

## Applicable ADRs

- ADR-0022 (the MCP tool surface and its response contract).

## Primary class

Invariant. `parse_strict_enum_arg` (`src/mcp/tools/common.rs:1019-1055`), `parse_strict_freshness` (`:1057-1067`), `parse_symbol_kind_arg` (`:963-1012`), the legacy `severity_min` parser (`src/mcp/tools/security_search.rs:140-152`), the `desired_source_types` parser (`src/mcp/tools/research_search.rs:242-255`), and the canonical workflow/include parsers (`src/mcp/tools/canonical.rs:446-650`) return `ToolError::Validation` strings with no structured repair. `error_payload`/ `validation_repair` (`src/mcp/tools/common.rs:439-608`) only infer field and accepted values for a small set of message patterns, so strict-enum failures produce `{code:"invalid_semantic_value", message, repair:{field:null, accepted:[]}}` and omit top-level `field`/`accepted`.

## Current implementation evidence at `dd660e0`

- Retained 2026-12-24 probes in `~/eggsearch-evidence/2026-12-24/agent-trial/remaining-probes/` and `security-pkg-probes/`: `research_search_bad_depth` (`depth: extreme`), `research_bad_domain` (`research_domain: bogus`), `research_bad_include` (`include:["bogus"]`), `security_search_bad_include`, and `security_bad_severity` (`severity_min: catastrophic`) all return `code: invalid_semantic_value` with `repair.accepted: []` and no top-level `field`. By contrast `research_bad_goal`, `repo_search_bad_goal`, `security_bad_goal`, `repo_search_sources_bad`, timeout/range rejection, `fetch_bad_extract_mode`, and `fetch_empty_items` populate `field` and `repair.field`/`accepted`.
- `src/mcp/tools/common.rs:394-437` infers the error code from legacy text; `:532-608` `validation_repair` has no rule for `"invalid <field> '<raw>'; accepted values: ..."` produced by `parse_strict_enum_arg`, `parse_symbol_kind_arg`, the legacy `severity_min` message, or `desired_source_types`.
- `parse_strict_enum_arg` already receives the field name and accepted list, including alias hints; `parse_symbol_kind_arg` has a hardcoded accepted list; `parse_strict_freshness` wraps a serde error; canonical helpers already use structured `goal_error`/`source_error`/`conflict_error` for some paths but leave legacy `ToolError::Validation` for legacy workflow values, include entries, and include conflicts.
- `src/mcp/tools/canonical.rs:446-462` (research workflow invalid/conflict), `:494-510` (research include invalid/conflict), `:564-580` (security workflow invalid/conflict), and `:612-628` (security include invalid/conflict) produce legacy `Validation` errors; `goals` errors already populate repair.
- `src/mcp/tools/tests.rs:483-546` asserts `ToolError::Validation` for unknown code hosts, so any conversion of `parse_code_host_arg` must update its tests and keep the payload contract; `unknown host` already maps through `validation_repair` to field `host` and accepted aliases.

## Why original verification did not catch it

- M013/M081 tests covered the specific repair fields they added (intent, precision, query subfields) and did not iterate every strict-enum producer.
- The existing contract test asserts semantic failures carry `{code, field, message, repair}` only for the fixtures that already used the structured helper.

## Non-goals

- No change to accepted values, parsing rules, aliases, enum variants, or error message wording unless needed to add the field name consistently.
- No change to legacy free-form validation paths (URLs, ranges, budget preconditions, free-text sanitization) that already produce field-scoped repairs through `validation_repair`; only audit and add missing rules where a semantic enum/token failure is still empty.
- No schema/description change and no advertised-surface byte change.
- No reopening of M013, M017, M034, or M081.

## Invariants that cannot regress

- Every semantic validation failure for a strict enum, token list, freshness, severity, workflow goal/workflow, include token, or conflicting include/workflow produces `code: invalid_semantic_value` (or `conflicting_arguments` for conflicts), a non-empty top-level `field`, and a non-empty `accepted` list wherever the field has a closed vocabulary; `repair` mirrors them.
- Error codes and message text remain stable for existing tests except where the plan explicitly corrects an empty repair; existing accepted aliases keep parsing unchanged.
- Legacy `ToolError::Validation` remains for genuinely free-form validation and policy denials; its field/accepted behavior is unchanged or improved by new `validation_repair` rules.
- `make check` and `planning-consistency` stay green; advertised surface bytes stay unchanged.

## Work packages

1. **WP1 — Structured strict parsers.** Convert `parse_strict_enum_arg` to return `ToolError::execution_with_repair(ToolErrorCode::InvalidSemanticValue, msg, RepairHint::new(Some(field), &values, None))` (keep alias hints in the message; keep `values` as accepted canonical values). Convert `parse_symbol_kind_arg` to the same shape with field `symbol_kind` and its accepted list. Convert `parse_strict_freshness` to field `freshness` with accepted `any, day, week, month, year`. Convert `parse_code_host_arg` to field `host` with `CodeHost::accepted_alias_values()` and update `src/mcp/tools/tests.rs` assertions to inspect `error_payload` (preserving the message text).
2. **WP2 — Legacy enum/token producers.** In `security_search.rs`, replace the `severity_min` `ToolError::Validation` with `invalid_semantic_value("severity_min", s, &["critical", "high", "medium", "low"]) ` plus alias wording; in `research_search.rs`, replace `desired_source_types` validation with `invalid_semantic_value` naming `desired_source_types` and its accepted list (first invalid entry named in the message); in `canonical.rs`, convert invalid workflow values to field `workflow` accepted lists, conflicting goal/workflow to `ToolError::conflicting_arguments` with field `workflow` (or `goal` where only one is supplied), invalid include entries to field `include` with the tool's include vocabulary, and conflicting include/legacy flags to `conflicting_arguments` with the legacy flag field. Keep messages compatible with existing assertions.
3. **WP3 — Legacy fallback audit.** Add `validation_repair` rules (message-derived) for any remaining semantic enum/token `ToolError::Validation` messages found by a repository-wide audit, so the payload contract holds even through legacy paths; include a unit test table that constructs every audited validation message and asserts non-empty `field` and `repair.field`. Do not break existing `error_payload` shape tests.
4. **WP4 — Regression tests.** Add `tests/mcp_tool_contract.rs` (or the validation-focused suite) regression asserting for `research_search` (`depth`, `research_domain`, invalid `include`, invalid `workflow`), `security_search` (invalid `severity_min`, invalid `include`, invalid `workflow`), `repo_search` (invalid `ecosystem`, invalid `sources`, invalid `workflow`), `fetch` (invalid `extract_mode`, empty items), and `web_fetch` (bad freshness) that the error payload has `code`, `field`, `accepted`, and `repair.field`/`repair.accepted` populated with the documented vocabulary. Keep the live-probe error wording truthful for conflicts.
5. **WP5 — Documentation.** Update `architecture/mcp.md` § validation contract (strict enum/parser failures are structured field-scoped repairs, not only message-inferred) and `docs/tool-matrix.md` if the repair contract sentence needs synchronization; update `docs/test-inventory.md` / `architecture/test-inventory.md` counts.
6. **WP6 — Live re-probe.** Rebuild the all-features binary and re-run the retained bad-argument probes (`research_search_bad_depth`, `research_bad_domain`, `research_bad_include`, `security_search_bad_include`, `security_bad_severity`, plus bad workflow and `repo_search` ecosystem) under `~/eggsearch-evidence/2026-12-24/m096/` with `manifest.json`, asserting populated `field`/`accepted`/repair metadata on each and unchanged valid calls. Update `plans/closure/mcp-tool-surface/096-status.md` and registry/addendum.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test tool_surface_live
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test repo_workflow
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
python3 packaging/check-planning-consistency.py
```

## Acceptance criteria

1. Every audited semantic enum/token/freshness/severity/include/workflow failure returns a field-scoped payload with `field`, `accepted` (for closed vocabularies), and matching `repair` metadata; conflicts return `conflicting_arguments` with a named field.
2. Existing message text, error codes, parsing behavior, and valid request paths remain unchanged except where a missing field/repair is added.
3. Regression tests cover each audited producer and the legacy fallback table; `make check` is green and `planning-consistency` passes.
4. Advertised surface bytes are unchanged; live re-probes confirm populated repair metadata for every corrected probe.

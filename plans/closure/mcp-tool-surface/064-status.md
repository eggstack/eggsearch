# M064 knowledge_brief Cutoff Wire and Repair Truth — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/064-knowledge-brief-cutoff-wire-and-near-miss-repair-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M064

Implementation: uncommitted working tree on `release/v0.4.5` at `ec59899` (planning baseline `ec59899`, `eggsearch 0.4.5`). The tree also carries pre-existing uncommitted M005 changes that are not part of M064.

Decision authority: ADR-0006 (deterministic identity and ordering) and ADR-0022 (the MCP tool surface and its response contract) are untouched. The M050 unknown-cutoff resolution semantics stay fixed: an unknown cutoff resolves to `status: "unknown"` with `cutoff_disposition: "caller_declared_unknown"` and no `cutoff_date`. The wire schema makes `date` optional/nullable for that case, the repair channel names the actual field and accepted value, and the advertised surface is re-pinned by the measured +35-byte delta with the explicit ceiling decision recorded below.

## Defect

The registering probes and retained `m064/before-*.json` files showed the wire schema and repair channel contradicting the documented unknown-cutoff shape and each other:

| Before probe | Response |
|---|---|
| `before-kb_override_unknown_omitted_date.json` | `invalid_request`, field `date`, `missing field date`, `repair.accepted: []` |
| `before-kb_override_unknown_null_date.json` | `invalid_request`, field `cutoff_override`, `invalid type: null, expected a string`, `repair.accepted: []` |
| `before-kb_override_empty_source_reason.json` | `invalid_semantic_value`, message `cutoff_override: reason must be non-empty`, no `field`, `repair.accepted: []` |
| `before-kb_override_missing_reason.json` | `invalid_request`, field `reason`, `missing field reason`, `repair.accepted: []` |
| `before-kb_topic_blank.json` | `invalid_semantic_value`, message `topic must be non-empty`, no `field`, `repair.accepted: []` |
| `before-kb_extra_unknown_field.json` | `invalid_request`, field `bogus_field`, accepted list included the near-miss keys `cutoff`, `cutoff_date`, and `knowledge_cutoff` |

1. `CutoffOverrideInput` required `date`, so the documented unknown shape (`precision: "unknown"` with no date) was rejected; only `date: ""` or a supplied date reached the resolution path. `docs/tool-matrix.md` already documented that an unknown cutoff needs no date.
2. `input_error`/`validation_repair` left `repair.accepted` empty or field-less for topic, source, reason, and provider-official rejections and for malformed nested cutoff shapes.
3. The generic unknown-field error listed the dedicated near-miss keys as accepted fields, contradicting the dedicated `cutoff_override` intercept.

## Change

1. `src/core/knowledge_delta.rs` implements manual `Deserialize` for `CutoffOverrideInput`: omitted, null, or empty `date` normalizes to an empty string, while day/month/year dates remain validated against `precision`; scoped errors name `cutoff_override.date`, `cutoff_override.precision`, `cutoff_override.source`, `cutoff_override.reason`, and the accepted formats. `date` is advertised with `#[schemars(with = "Option<String>")]` and its description states the matching-date requirement; unknown precision requires no date.
2. `src/mcp/tools/knowledge_brief.rs` completes `input_error` for `EmptyTopic`, `MalformedOverride` reason/source/provider-official, and the existing date/precision branches so every rejection carries a field and a non-empty accepted list; `src/core/warning.rs` updates the `NoCutoffResolved` action to say unknown precision needs no date.
3. `src/mcp/tools/common.rs` makes `accepted_arguments` split on commas only outside backticks, so the object-shape guidance `object with date, precision, source, reason` remains one accepted item.
4. `src/mcp/server.rs` removes the dedicated near-miss keys from the generic unknown-field accepted list while keeping the `cutoff_override` intercept and its four-field accepted list.
5. Tests: `tests/knowledge_delta_brief.rs` covers unknown omitted/null/empty/supplied dates, the day/month/year matching-date matrix, malformed topic and cutoff repairs, missing/invalid nested cutoff fields, the near-miss intercept, and the filtered generic accepted list; `tests/mcp_schema_slimming.rs` pins the cutoff schema/description and measured searches; `tests/mcp_tool_contract.rs` and `tests/static_guards.rs` pin the advertised surface.
6. Docs: `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, `docs/tool-matrix.md`, and `architecture/mcp.md` align the unknown-precision, wire, repair, near-miss, and surface statements.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | `cutoff_override` with `precision: "unknown"` succeeds with date omitted, null, or empty; unknown with a supplied date still ignores it | `m064/after/unknown-omitted.json`, `unknown-null.json`, `unknown-empty.json`, and `unknown-day-supplied.json` all succeed with `model_resolution.status: "unknown"`, `cutoff_disposition: "caller_declared_unknown"`, `precision: "unknown"`, and no `cutoff_date`; the before omitted/null probes are the `invalid_request` rows above. Met by `unknown_cutoff_wire_accepts_omitted_null_empty_and_supplied_dates` in `tests/knowledge_delta_brief.rs`. |
| 2 | Day/month/year override with missing, null, empty, or mismatched date fails with field `cutoff_override.date` and accepted three date formats | `m064/after/day-empty.json`, `day-missing.json`, `day-null.json`, `day-year.json`, `month-empty.json`, `month-missing.json`, `month-null.json`, `month-day.json`, `year-empty.json`, `year-missing.json`, `year-null.json`, and `year-month.json` all return `invalid_semantic_value` with `field: "cutoff_override.date"` and `repair.accepted: ["YYYY-MM-DD (precision day)","YYYY-MM (precision month)","YYYY (precision year)"]`; `valid-day.json`, `valid-month.json`, and `valid-year.json` resolve to `2025-06-01`, `2025-06`, and `2025`. Met by `day_month_year_cutoff_override_requires_matching_date_with_field_repair` in `tests/knowledge_delta_brief.rs`. |
| 3 | Blank topic, empty source, empty reason, `provider_official` source, and missing/invalid nested cutoff fields each report a specific field and accepted repair; none reports `repair.accepted: []` | `m064/after/topic-blank.json` reports `field: "topic"`, accepted `["non-empty topic"]`; `empty-source.json` reports `cutoff_override.source` accepted `["non-empty source"]`; `empty-reason.json` reports `cutoff_override.reason` accepted `["non-empty reason"]`; `official-source.json` reports `cutoff_override.source` accepted `["caller-declared source (not provider_official or official)"]`; `missing-precision.json` reports `cutoff_override.precision` accepted four precisions; `missing-source.json`/`missing-reason.json` report `invalid_request` with their nested fields and non-empty accepted lists; `bad-date-type.json` and `bad-override-shape.json` report `cutoff_override.date` and `cutoff_override` with their accepted formats; `unknown-precision-runtime.json` reports `cutoff_override.precision` accepted four precisions. Met by `malformed_topic_and_cutoff_override_fields_report_scoped_repairs` and `missing_or_invalid_nested_cutoff_fields_report_wire_repairs` in `tests/knowledge_delta_brief.rs`. |
| 4 | Generic unknown-field rejection does not list `cutoff`, `cutoff_date`, or `knowledge_cutoff` as accepted; the near-miss intercept still returns `cutoff_override` with its four fields | `m064/after/unknown-field.json` returns `invalid_request`, field `bogus_field`, and accepted `["cutoff_override","cutoff_policy","language","max_chars","max_items","model_id","refresh","related_topics","retain","topic"]`; `m064/after/near-miss.json` returns `invalid_semantic_value`, field `cutoff_override`, accepted `["date","precision","source","reason"]`. Met by `unknown_knowledge_brief_field_excludes_near_miss_keys_from_accepted_list` and `cutoff_near_miss_fields_return_repairable_cutoff_override_error` in `tests/knowledge_delta_brief.rs`. |
| 5 | `NoCutoffResolved` and the three docs describe unknown precision as requiring no date | `src/core/warning.rs` `NoCutoffResolved` action states that an unknown precision needs no date; `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, and `docs/tool-matrix.md` state that unknown precision needs no date (and supply an optional date); `architecture/mcp.md` carries the same wire statement. Met by `cutoff_override_and_character_budget_constraints_are_advertised` in `tests/mcp_schema_slimming.rs` for the schema shape. |
| 6 | The advertised surface pin matches the measured output and the full ceiling is not exceeded without an explicit recorded decision | The measured surface and itemized ceiling decision appear under `Measured advertised surface`; the shared constants in `tests/support/advertised_surface.rs` match the measured `37,502` full bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), `37,492` summed, `22,111` compact, and `15,044` search sum; the three ceilings were re-derived to measured + 17/17/18 with the itemization recorded in the assertion messages and in this record. Met by `search_four_schema_bytes_stay_slim` in `tests/mcp_schema_slimming.rs`, `full_preset_advertisement_is_byte_identical_to_the_pinned_surface` and `descriptions_stay_within_size_budget` in `tests/mcp_tool_contract.rs`, and `advertised_surface_figures_have_one_source_of_truth` in `tests/static_guards.rs`. |
| 7 | `make check` exits 0 | `~/eggsearch-evidence/2026-12-14/gate-m062-m069.log` ends `GATE_EXIT: 0`; the full all-features run passed 7,192 tests with 0 failed and 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`). |

## Measured advertised surface

Before is the dirty tree at `ec59899` before M062–M069; after is the delivered tree. The description measurements are in `tests/support/advertised_surface.rs` and the focused `mcp_schema_slimming` run.

| Measure | Before | After M062–M069 | Ceiling |
|---|---|---|---|
| serialized nine-tool array | 36,861 bytes (SHA-256 `3f742ed8c4026a396c0cf9c88e17b70b15c7304c3c6d775560bcdfbc9d119eaa`) | 37,502 bytes (SHA-256 `8625c2a06b099661d1c314795080875799e8c8492c37efb659180855dc52cf91`), +641 | 37,519 (17 bytes) |
| summed per-tool definitions | 36,851 bytes | 37,492 bytes, +641 | 37,509 (17 bytes) |
| full advertisement fingerprint | `72356b0d13a040dd` | `27712a21c74d9329` | — |
| full preset plus compact schema | 21,910 bytes | 22,111 bytes, +201 | 22,114 (3 bytes) |
| compact fingerprint | `50dfb86e11373571` | `46ab53bf0b084b9a` | — |
| four-search schema sum | 14,481 bytes | 15,044 bytes, +563 | 15,062 (18 bytes) |
| M029 byte delta (`summed` − 78,079) | — | −40,587 | — |
| M029 token delta (`ceil(37,492/4)` − 19,520) | — | −10,147 (9,373 vs 19,520) | — |

Itemization of the +641 full / +201 compact movement: M066 contributed +563 full (+26 for the `repo_search` tool description and +537 across eight property descriptions: `query` +51, `owner` +28, `repo` +47, `ecosystem` +145, `package` +92, `version` +43, `version_requirement` +51, `package_namespace` +80) and +201 compact (the compact `repo_search` description); M067 contributed +43 serialized (the `provider_status.recipe_detail` description grew 45 bytes and dropped two escaped newlines); M064 contributed +35 (`cutoff_override` description +31, `date` description +2, nullable `date` type +9, optional `date` removed from `required` −7); M062, M063, M065, M068, and M069 contributed zero advertised schema bytes.

Ceiling decision (recorded explicitly): the three prior ceilings were outgrown by the combined truthful descriptions. Following the M044/M054 precedent, the serialized-array ceiling was re-derived to measured 37,502 + 17 = 37,519, the summed-definition ceiling to measured 37,492 + 17 = 37,509, and the four-search-schema ceiling to measured 15,044 + 18 = 15,062. The compact ceiling did not move (measured 22,111 against 22,114, leaving 3 bytes). The full itemized rationale is carried in the three ceiling assertion messages in `tests/mcp_schema_slimming.rs` and in this record plus `066-status.md` and `067-status.md`; the ceilings were not raised silently.

## Mutation evidence

Restoring the required `date` in `CutoffOverrideInput` deserialization (mutating `src/core/knowledge_delta.rs`) failed `unknown_cutoff_wire_accepts_omitted_null_empty_and_supplied_dates` at `tests/knowledge_delta_brief.rs:306` with `unknown precision accepts omitted, null, empty, or supplied date: Error("missing field `cutoff_override.date`; expected one of ... ")` (`0 passed; 1 failed`). The file was restored byte-identically: SHA-256 before and after `bbad0f12d2eb9f89bc8ec3dda9a940cf8b39f5f7e80d56f0f7f2a7768a71f59a`; mutated SHA-256 `926e50fa87f6113b54a0bbaff572e53d71f59766794e5eac3af734a182f82256`. Raw output: `~/eggsearch-evidence/2026-12-14/m064/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --test knowledge_delta_brief` | 75 passed, 0 failed |
| `cargo test --locked --all-features --lib knowledge_delta` | 47 passed, 0 failed (4,104 filtered) |
| `cargo test --locked --all-features --test mcp_schema_slimming` | 36 passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 86 passed, 0 failed |
| `cargo test --locked --all-features` (full run) | 7,224 tests: 7,192 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-14/full-test-all-features.log`) |
| `python3 packaging/check-planning-consistency.py` | `planning-consistency: ok` |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | `GATE_EXIT: 0` (`~/eggsearch-evidence/2026-12-14/gate-m062-m069.log`) |

Focused log `~/eggsearch-evidence/2026-12-14/m064/focused.log`.

## Migration, security, and documentation

- Migration: `cutoff_override.date` becomes optional/nullable in the advertised schema while day/month/year validation still requires a matching date. Existing callers that supply a date for unknown precision still succeed and the date remains ignored; callers that omit, null, or empty it now reach the documented unknown resolution. Error repairs gain fields and accepted lists instead of empty arrays; the near-miss keys leave the generic accepted list while their dedicated `cutoff_override` intercept remains. M064 adds +35 advertised bytes and the combined ceilings are recorded above.
- Security: no change to untrusted-input sanitization, network calls, file writes, or trust. The schema and repair text are static strings; validation stays in `knowledge_brief` and `knowledge_delta`.
- Documentation: `docs/agent-workflows.md`, `docs/knowledge-delta-cutoffs.md`, `docs/tool-matrix.md`, and `architecture/mcp.md` state the optional date, unknown precision requiring no date, near-miss repair, and measured surface; `docs/test-inventory.md` updates counts and coverage; `architecture/testing.md` records the suite contract.

## Known limitations

- JSON Schema cannot express `date` as conditionally required only for day/month/year precision without schema branches that would change the advertised shape. The field is advertised as optional/nullable with a description stating the matching-date requirement, while server validation enforces the day/month/year matrix; the stop condition permits this and the schema test pins the shape and description.
- The compact schema profile continues to drop property descriptions (the M047 behavior); the full profile carries `cutoff_override` and `date` descriptions and the compact tool description remains unchanged by M064.
- The generic unknown-field accepted list now lists only the admitted request fields; the three near-miss keys remain callable through the dedicated `cutoff_override` intercept rather than the generic list.
- Three full-profile ceilings now sit 17/17/18 bytes above measured values and the compact ceiling sits 3 bytes above measured; any future description edit must re-measure and record any re-derivation.

## Recommendation

Close M064. Unknown-precision cutoffs accept omitted, null, empty, or supplied dates honestly, every cutoff/topic/nested rejection names its field and accepted repair, generic unknown-field lists exclude near-miss keys while the intercept survives, the schema and docs match the wire behavior, and the surface pin plus explicit ceiling decision and gate evidence pass.

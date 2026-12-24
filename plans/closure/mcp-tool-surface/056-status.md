# M056 Brief-Owned Warning Strings State Their Typed Code — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/056-brief-typed-warning-classification-truth.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M056

Implementation: `d9b6ba4` on `release/v0.4.5`, registration `4ff4c52`, planning baseline `455ea3c` (`eggsearch 0.4.5`, `v0.4.5-146-g455ea3c`).

Decision authority: ADR-0006 (keyless deterministic retrieval) and ADR-0022 (the MCP tool surface and its response contract) are untouched. No producer string, warning order, empty-state reason, budget, delta, tool, argument, or advertised byte changes; the milestone adds warning codes, two matching tables, and one guard.

## Defect

Probe `~/eggsearch-evidence/2026-12-12/m056/before-probe.log` drove every brief-owned producer string through `convert_brief_warnings`: eighteen converted to `unknown_warning`, five of them carrying a `: ` separator.

| Family | Sites | Producer text | Before |
|---|---|---|---|
| Aggregate deadline | `execute.rs:240,268,378,440` | `knowledge_brief aggregate deadline reached during live retrieval: {budget}`, `... interrupted live retrieval: {budget}`, `... reached before source fetch: {budget}` | `unknown_warning` |
| Aggregate outcome sentences | `execute.rs:318` | `the aggregate deadline expired before any provider response completed; ...` and `every selected provider failed; ...` | `unknown_warning` |
| Source fetch | `execute.rs:407,418,430,499` | `source excerpt was fetched with truncation: {id}`, `source fetch deadline interrupted: {id}`, `bounded source fetch path unavailable` | `unknown_warning` |
| Document date | `execute.rs:486` | `knowledge_brief_document_date_conflicted: {url} declares more than one publication date; ...` | `unknown_warning` |
| Index | `index.rs:110-123` | `knowledge index unavailable: {detail}`, `... busy: {detail}`, `... schema {version} is newer than {SCHEMA_VERSION}`, `... corrupt: {detail}`, `... read-only: {detail}`, `... full: {detail}`, `... path must be private to the current user`, `... directory {directory} has mode {mode:04o}; ...`, `... partition is not anonymous or prof_<16 hex>` | `unknown_warning` |

1. Five of the eighteen carry a fixed `: ` separator, so the separator table could have carried them and did not. M052's stated limitation, that a separator-less fact needs its own constant, was therefore incomplete rather than wrong about one string.

2. `brief_warning` (`src/core/warning.rs:1133`) matched the separator-less index-refresh fact by equality and every other string by the text before its first `: `, so a fact whose identifying text is followed by an id, a budget, a version, or a path had no rule at all. That is why the gap was more than one missing constant.

3. The five controls mapped as documented and kept mapping: `knowledge_brief_index_disabled:` became `index_disabled`, `_system: date_range_unenforced:` became `date_range_unenforced`, `duckduckgo: [blocked] ...` became `provider_failed` at severity `error`, the separator-less `index refresh did not search live` became `index_refresh_not_live`, and `knowledge_brief_retrieval_failed:` became `retrieval_failed`.

## Change

1. `src/core/warning.rs:259-282` adds eleven variants with their wire strings (`:415-425`), default severities (`:452-462`), and recommended actions (`:587-597`): `source_fetch_deadline_interrupted`, `bounded_source_fetch_unavailable`, `document_date_conflicted`, `index_unavailable`, `index_busy`, `index_newer_schema`, `index_corrupt`, `index_read_only`, `index_full`, `index_insecure_permissions`, and `index_partition_invalid`. `index_busy` and `index_newer_schema` are `notice`; the other nine are `warning`.

2. `src/core/warning/prefixes.rs:293-323` adds eleven separator entries, three of them reusing `retrieval_deadline_exhausted`, and `:330-357` adds `BRIEF_WARNING_LEADING` with seven entries for the facts whose identifying text is followed by data. `brief_warning` consults the leading table first (`src/core/warning.rs:1137-1142`): a leading match keeps the whole message, so the budget, id, version, or path survives, and every separator match still strips its prefix.

3. `src/core/warning/tests.rs:738-864` is the producer table: for each site it records the source file, the literal text, a sample, the expected code, and the expected message. `every_brief_producer_string_maps_to_its_code` (`:868`) reads `execute.rs` and `index.rs` through literal `include_str!` paths and fails when a literal is absent from its file or maps to another code, so a producer text change fails closed. `a_brief_leading_fact_keeps_the_data_its_message_carries` (`:902`) and `a_brief_separator_fact_still_strips_its_prefix` (`:926`) pin the two matching rules.

4. `tests/knowledge_delta_brief.rs:1171` now asserts `retrieval_deadline_exhausted` and the absence of `unknown_warning` on an aggregate-deadline run, and `:1231` adds `an_unopenable_index_states_the_typed_index_code`, which points the index under an unopenable path and asserts `index_status: offline`, the `knowledge index unavailable:` string, and a typed `index_unavailable` whose message drops the shared prefix.

5. `docs/tool-matrix.md:168` gains the index-failure, bounded-source-fetch, and document-date families plus the two-part rule: a covered string publishes the remainder after its prefix, a fact whose identifying text is followed by an id, a version, or a path keeps the whole message, and only an uncovered message stays `unknown_warning`. `docs/test-inventory.md:37` moves to 67 tests and names the typed index code.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Every brief producer string in the guard table maps to its listed code, and none maps to `unknown_warning` | `~/eggsearch-evidence/2026-12-12/m056/after-probe.log` lists all eighteen sites with a typed code; the deliberate unclassified control still reports `unknown_warning`. `every_brief_producer_string_maps_to_its_code` asserts the table on every run. |
| 2 | The aggregate-deadline family reports `retrieval_deadline_exhausted`, the bare provider-failure sentence reports `retrieval_failed`, and the excerpt truncation reports `fetch_content_truncated` | After-probe `execute.rs:240/268/378` and `:318 aggregate` report `retrieval_deadline_exhausted`, `:318 failed` reports `retrieval_failed`, and `:407` reports `fetch_content_truncated`. |
| 3 | The new source-fetch, document-date, and index facts report their codes, and a leading match keeps the id, version, or path | After-probe: `:418` `source_fetch_deadline_interrupted`, `:430` `bounded_source_fetch_unavailable`, `:486` `document_date_conflicted`, and the nine index codes; the `:240` message keeps `15000 ms aggregate budget; ...`, `index.rs:113` keeps `knowledge index schema 9 is newer than 2`, and `index.rs:120` keeps the directory and its mode. |
| 4 | The strings, their order, the empty-state reason, and the deltas are unchanged, and the advertised surface is byte-identical | `git show --stat d9b6ba4` touches no `src/meta/knowledge_delta/` file, so no producer string moved; the closing gate's `full_and_compact_advertisements_are_smaller_than_the_ten_tool_baseline` passes, comparing the serialized `tools/list` array's byte count and SHA-256 against their pinned values, and `search_four_schema_bytes_stay_slim`, `advertised_surface_pin_sites_share_one_expectation`, and `advertised_surface_figures_have_one_source_of_truth` pass. |
| 5 | `make check` exits 0 | `~/eggsearch-evidence/2026-12-12/gate-m056-m057.log` ends `GATE_EXIT: 0`. |
| 6 | A guard reads the producer sources and fails when a brief producer string is absent from the table or maps to `unknown_warning` | `every_brief_producer_string_maps_to_its_code` plus the mutation below; the guard's literal `include_str!` path is also required by `packaging-check`. |

## After-probe

`~/eggsearch-evidence/2026-12-12/m056/after-probe.log` prints one line per site; these are representative:

```
SITE=execute.rs:240 | CODE=retrieval_deadline_exhausted | SEVERITY=warning | MESSAGE=15000 ms aggregate budget; retry with a larger timeout_ms or fewer providers
SITE=execute.rs:318 failed | CODE=retrieval_failed | SEVERITY=warning | MESSAGE=every selected provider failed; this is not evidence that no developments occurred
SITE=execute.rs:407 | CODE=fetch_content_truncated | SEVERITY=warning | MESSAGE=kdelta_abc
SITE=execute.rs:418 | CODE=source_fetch_deadline_interrupted | SEVERITY=warning | MESSAGE=kdelta_abc
SITE=index.rs:113 | CODE=index_newer_schema | SEVERITY=notice | MESSAGE=knowledge index schema 9 is newer than 2
SITE=index.rs:120 | CODE=index_insecure_permissions | SEVERITY=warning | MESSAGE=knowledge index directory /tmp/index has mode 0755; it must be private to the current user with mode 0700
SITE=control: provider failure | CODE=provider_failed | SEVERITY=error | MESSAGE=engine 'duckduckgo' blocked
CONTROL=unclassified | CODE=unknown_warning | MESSAGE=index storage unavailable
```

## Mutation evidence

Removing the `knowledge index unavailable` entry from `BRIEF_WARNING_PREFIXES` failed `every_brief_producer_string_maps_to_its_code` at `src/core/warning/tests.rs:891` with `assertion left == right failed: knowledge index unavailable: disk I/O error`, `left: UnknownWarning`, `right: IndexUnavailable`. The entry was restored and `core::warning` reported 56 passed. Raw output at `~/eggsearch-evidence/2026-12-12/m056/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --all-features --lib core::warning` | 56 passed, 0 failed |
| `cargo test --locked --all-features --test knowledge_delta_brief` | 67 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0`; 104 suites, 7,148 passed, 0 failed, 32 ignored |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` on the closing tree | `GATE_EXIT: 0`; 104 suites, 7,148 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-12/gate-closing-m056-m057.log`) |

Focused log `~/eggsearch-evidence/2026-12-12/m056/focused.log`; gate log `~/eggsearch-evidence/2026-12-12/gate-m056-m057.log`.

## Migration, security, and documentation

- Migration: additive in the typed view only. A host that reads codes sees the fact instead of `unknown_warning`; a host that reads strings sees byte-identical strings. No delta, empty-state reason, count, budget, argument, or advertised byte changes.
- Security: no change. The guard reads two in-repo source files at compile time; the milestone adds no input, network call, or file write. `packaging/check-packaged-assets.py` requires the literal path, so the asset stays in the published crate.
- Documentation: `docs/tool-matrix.md:168` states the families and the fallback rule; `docs/test-inventory.md:37` counts 67 tests and names the typed index code.

## Known limitations

- The guard pins the eighteen literals by substring in the two producer files. A future producer that assembles its identifying text at runtime is invisible to it, and a producer added after this change is only covered once its literal is listed.
- `index_busy` and `index_newer_schema` are `notice`, so a caller that treats only `warning` as actionable will not surface them. WP1 chose those severities because both facts are retryable without changing what the caller asks for.
- `BRIEF_WARNING_LEADING` matches a text prefix without requiring a separator, so a future message that begins with one of the seven texts is classified by it. None does that today, and requiring the separator would drop the data the message carries.
- The plan named an `InvalidPartition` code that is delivered as `index_partition_invalid` (`IndexPartitionInvalid`), so "not anonymous" and "not prof_<16 hex>" share one code rather than two.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the eighteen literals are pinned by substring, so a producer that keeps its keyword and changes the sentence after it still passes the guard. The typed code is then still derived from the same leading or separator rule, which is the behaviour the plan wanted; the guard does not claim the sentence itself is pinned.
- Low: two of the eleven facts are `notice` rather than `warning`, a severity decision a later milestone may revisit.

## Recommendation

Close M056. No brief-owned producer string reaches `unknown_warning`, the aggregate, provider-failure, and truncation facts reuse the codes they already had, and the eleven new codes keep the id, version, and path the messages carry.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::warning
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

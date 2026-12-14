# M058 A Zero-Source `security_search` States That No Source Card Was Assessed — Closure Evidence

Status: closed

Source plan: `plans/implementation/mcp-tool-surface/058-security-source-quality-claim-without-assessed-sources.md`

Roadmap: `plans/subsystems/mcp-tool-surface-corrective-addendum.md`, row M058

Implementation: `ffa3e49` on `release/v0.4.5`, registration `033e2f4`, planning baseline `3ae90db` (`eggsearch 0.4.5`, `v0.4.5-149-g3ae90db`).

Decision authority: ADR-0006 (keyless metasearch and deterministic retrieval) and ADR-0022 (the MCP tool surface and its response contract) are untouched. No tier vocabulary, source-quality field, card count, warning code, tool, argument, or advertised byte changes; the milestone adds one empty-input branch and one card-count condition.

## Defect

The plan's registering trial observed a live zero-card `security_search {cve_id: "CVE-2024-3094"}` response with `groups: []` whose `security_context.source_quality.tier_reasons` still claimed `only low-tier sources found; results may lack advisory authority` and whose `security_context.warnings` still carried `source quality is low (unknown); advisory authority may be limited`. The retained probes for this closure are offline mock probes (`~/eggsearch-evidence/2026-12-12/m058/before-probe.log`, `zero-card.json`, `one-card.json`; date 2026-12-14; version 0.4.5; `egress_class: none`).

| Run | `groups` | `source_quality.tier` | `tier_reasons` before | `security_context.warnings` before |
|---|---:|---|---|---|
| zero-card | 0 | `unknown` | `["only low-tier sources found; results may lack advisory authority"]` | `["source quality is low (unknown); advisory authority may be limited"]` |
| one-card control | 1 | `news_or_blog` | `["results include news or blog sources only", "only low-tier sources found; results may lack advisory authority"]` | `["source quality is low (news_or_blog); advisory authority may be limited"]` |

1. `assess_source_quality` (`src/core/security.rs:729`) folds every card's tier into a set, chooses the highest tier, and pushes `only low-tier sources found; results may lack advisory authority` whenever the chosen tier is `NewsOrBlog`, `CommunityDiscussion`, or `Unknown`. An empty card slice leaves the set empty, selects `Unknown`, and pushes the low-tier reason.

2. The security context builder (`src/meta/security_search.rs:1312`) appends `source quality is low ({tier}); advisory authority may be limited` on the same tier condition with no card-count check.

3. No other field claimed a found source: `groups`, `more_results`, and `excerpt_economy.considered_count` all reported zero, so `security_context.source_quality` and the context warning were the only assertions about an unassessed source.

## Change

1. `src/core/security.rs:729` adds an early return in `assess_source_quality` when the card slice is empty (`:732-737`): the assessment keeps `tier: Unknown` and returns the single reason `no source cards were assessed`. The non-empty fold and reason order are unchanged.

2. `src/meta/security_search.rs:1312` gates the context warning on `!web_resp.results.is_empty()` (`:1312-1324`), so no low-quality sentence is emitted for an empty assessment while the one-card wording remains byte-identical.

3. `src/core/security_tests.rs:991` tightens the blog-only assessment test to pin both reasons, and `:1367` adds `assess_source_quality_empty_input`, which asserts the `Unknown` tier, the exact new reason, and the absence of any `low-tier` reason. `tests/security_workflow.rs:583` adds `security_search_zero_card_source_quality_states_no_cards_assessed`, and `:619` adds `security_search_one_card_keeps_low_tier_verdict_and_warning`. The zero-card test accepts an absent `security_context.warnings` field or a present array with no low-quality sentence, because the field already carries `#[serde(default, skip_serializing_if = "Vec::is_empty")]` at `src/core/security.rs:1430`.

4. `docs/tool-matrix.md:12` states that when no source card was assessed `security_context.source_quality` reports `tier: "unknown"` with `tier_reasons: ["no source cards were assessed"]` and `security_context.warnings` omits the low-quality sentence.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | A zero-card response reports `tier: unknown` with `tier_reasons: ["no source cards were assessed"]` and no low-tier reason | `~/eggsearch-evidence/2026-12-12/m058/after-probe.log` prints `PROBE zero_card {"groups":0,"quality":{"tier":"unknown","tier_reasons":["no source cards were assessed"]},"warnings":null}`; `zero-card.json` retains the before and after payload. Met by `assess_source_quality_empty_input` in `src/core/security_tests.rs:1367` and by `security_search_zero_card_source_quality_states_no_cards_assessed` in `tests/security_workflow.rs:583`. |
| 2 | The same response carries no `source quality is low` context warning | After-probe reports `warnings: null`; the serialized response omits the empty `security_context.warnings` field through its existing skip-empty attribute, and the workflow test accepts either an absent field or a present array with no low-quality sentence. `zero-card.json` records the before warning and the after `null`. |
| 3 | A response with at least one card keeps its tier, reasons, and warning | After-probe `one_card` is byte-identical to before-probe `one_card` (`news_or_blog`, both reasons, and `source quality is low (news_or_blog); advisory authority may be limited`), and `one-card.json` retains both. Met by `security_search_one_card_keeps_low_tier_verdict_and_warning` in `tests/security_workflow.rs:619`. |
| 4 | `make check` exits 0 | `~/eggsearch-evidence/2026-12-12/gate-m058-m061.log` and `~/eggsearch-evidence/2026-12-12/gate-closing-m058-m061.log` both end `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored. |
| 5 | `docs/tool-matrix.md:12` states the zero-source case | The row now names the `tier: "unknown"` verdict, the exact `no source cards were assessed` reason, and the omission of the low-quality sentence; the edit is in `ffa3e49`. |
| 6 | No field, count, vocabulary, or advertised change beyond the verdict wording | `ffa3e49` adds no warning variant, response field, counter, provider, or tool argument for M058; the advertised-surface pin tests pass in the closing gate. |

## After-probe

`~/eggsearch-evidence/2026-12-12/m058/after-probe.log` prints, with an offline mock provider (`egress_class: none`):

```
PROBE zero_card {"groups":0,"quality":{"tier":"unknown","tier_reasons":["no source cards were assessed"]},"warnings":null}
PROBE one_card {"groups":1,"quality":{"tier":"news_or_blog","tier_reasons":["results include news or blog sources only","only low-tier sources found; results may lack advisory authority"]},"warnings":["source quality is low (news_or_blog); advisory authority may be limited"]}
```

`zero-card.json` and `one-card.json` record `probe_id`, `date: 2026-12-14`, `version: 0.4.5`, and `egress_class: none`, with the plan's registering live trial probe directory remaining at `~/eggsearch-evidence/2026-12-12/trial-run/probes/`.

## Mutation evidence

Removing the empty-input branch from `assess_source_quality` failed `assess_source_quality_empty_input` at `src/core/security_tests.rs:1377` with `left: ["only low-tier sources found; results may lack advisory authority"]` and `right: ["no source cards were assessed"]`, and failed `security_search_zero_card_source_quality_states_no_cards_assessed` at `tests/security_workflow.rs:599` with the same reason mismatch beside `tier: "unknown"`. The branch was restored; `core::security` reported 93 passed and `security_workflow` reported 30 passed. Raw output at `~/eggsearch-evidence/2026-12-12/m058/mutation.log`.

## Tests and guards run

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::security` | 93 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow` | 30 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract` | 33 passed, 0 failed |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` on the closing tree | `GATE_EXIT: 0`; 104 suites, 7,157 passed, 0 failed, 32 ignored (`~/eggsearch-evidence/2026-12-12/gate-closing-m058-m061.log`) |

Focused log `~/eggsearch-evidence/2026-12-12/m058/focused.log`; implementation gate log `~/eggsearch-evidence/2026-12-12/gate-m058-m061.log`.

## Migration, security, and documentation

- Migration: the zero-card `tier_reasons` string changes from the low-tier sentence to `no source cards were assessed`, and the low-quality context warning is no longer emitted. When that warning was the only context warning, the existing skip-empty attribute omits `security_context.warnings` from the serialized response instead of sending an empty array; the one-card payload is unchanged. No tier vocabulary, count, or type changes.
- Security: no change to source classification, ranking, grouping, vulnerability handling, or outbound I/O. The milestone removes a false low-tier verdict for an empty assessment; it adds no input, network call, or file write.
- Documentation: `docs/tool-matrix.md:12` states the zero-source case; `docs/test-inventory.md` refreshes the measured counts and adds the zero-card source-quality coverage phrases.

## Known limitations

- The retained before/after probes use an offline mock provider (`egress_class: none`) so the canonical gate and closure evidence stay network-free; the plan's registering live probe remains the live observation at `~/eggsearch-evidence/2026-12-12/trial-run/probes/security_search_cve.json`.
- A zero-card response whose context warnings become empty omits the `security_context.warnings` key through the existing `skip_serializing_if = "Vec::is_empty"` attribute; the probe summary renders the absent value as `null`. Hosts that require the key unconditionally must treat it as optional, which the serde contract already allowed.
- The empty-input reason is a fixed English string, like the other `tier_reasons` entries; it is not a structured code, and the plan's non-goal kept the field and vocabulary unchanged.

## Unresolved findings by severity

- None at severity medium or above.
- Low: the zero-card verdict is distinguished only by the reason string; a caller that branches on text must match `no source cards were assessed`. A structured reason code was an explicit non-goal.
- Low: the context warning gate checks `web_resp.results.is_empty()`; any future warning path that appends the low-quality sentence outside that builder would need its own card-count check.

## Recommendation

Close M058. A zero-card `security_search` now reports `tier: unknown` with `no source cards were assessed` and emits no low-quality context warning, while a one-card response keeps its tier, reasons, and warning byte-for-byte.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::security
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test security_workflow
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

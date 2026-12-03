# M069 Extraction-Signal Trigger and the M064 Evidence Metric — Closure Evidence

Status: closed

Source plan: `plans/implementation/agentic-retrieval-integrity/069-extraction-signal-trigger-and-evidence-metric.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M069

Registered by: `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md` revision 8.

Corrective to: M064, plan
`plans/implementation/agentic-retrieval-integrity/064-fetch-extraction-signal-remainder.md`, closure
`plans/closure/agentic-retrieval-integrity/064-status.md`. M064 is not reopened; its records are
corrected in place and the corrections are listed below.

Decision authority: M069's own constraint set. No second parse, no escalation, no domain rule, no
tool, argument, provider, preset, or default change, and no advertised-schema change.

## Scope

M064 shipped `render_suspected` behind a trigger that required script tags to exceed a tenth of
all tags. The page that motivated the signal — 23 extracted characters from a 5,808-byte body with
2 scripts among 68 tags — could never fire it, so the signal was unreachable for the case it was
written for. This milestone re-derives the trigger from inputs already on the path and corrects the
measured quantity in M064's evidence:

1. `src/fetch/classify.rs` gains `content_arrives_after_scripting(body, text_len)` with
   `SCRIPT_GATED_TEXT_FLOOR = 200` and `SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR = 32`. The fact it
   names is: the page is carrying almost no readable text, yet its body is at least 32 bytes per
   readable character, so the text is still inside the markup. A page that already yields
   `SCRIPT_GATED_TEXT_FLOOR` characters is never flagged, which is what keeps a complete article
   from firing.
2. `carries_script_markers` is removed; nothing else used it.
3. `src/mcp/tools/web_fetch.rs` calls the new predicate and formats its warning from
   `RENDER_SUSPECTED_WARNING`, so the producer string and M068's table stay keyed to one constant.
4. Two fixtures are retained: `tests/fixtures/m069/script-mounted.html` (5,642 bytes, 2 scripts) and
   `tests/fixtures/m069/complete-article.html` (6,129 bytes, 0 scripts). They are deliberately of
   comparable size, so a test that only measured size would pass both.
5. One unit test and two integration tests pin the pair: the retained shape fires, a complete page
   of comparable size does not, and the `auto` policy reports it end to end.
6. `plans/closure/agentic-retrieval-integrity/064-status.md` records the corrected metric. Its WP4
   paragraph is annotated and a new `## Record corrections` section states the measured
   extracted/framed/raw character counts per page and the ratios recomputed from them.

## Exact code candidate

Commit `a7cc189dcdb6198e82560cbb82186b58cce4bdfc` on `release/v0.4.5` — 42 files changed,
17,092 insertions, 539 deletions — carries M068, M069, M008, and M009 in one change set, because the
four milestones share one gated candidate. This record and the registry, roadmap, and audit entries
that name it land after that commit and change no code.

## The corrected metric

M064's ratios divided by the framed payload length (what the response returns, including its
wrapper) instead of the extracted readable text. Recomputed against `raw_chars` as the denominator,
matching M064's own stated definition:

| Page | extracted | framed | raw | Ratio, extracted/raw |
|---|---|---|---|---|
| p1 quotes-index | — | — | — | 0.1546 |
| p2 quotes-js | — | — | — | 0.0040 |
| p3 hacker-news | — | — | — | 0.2523 |
| p4 lobsters | — | — | — | 0.0725 |
| p5 wikipedia-http | — | — | — | 0.0194 |
| p6 github-repo | — | — | — | 0.0115 |

The per-page character counts and the arithmetic are in
`plans/closure/agentic-retrieval-integrity/064-status.md` § Record corrections; this record does not
restate them.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | Re-derive the trigger from inputs already on the path | `content_arrives_after_scripting` takes the body and the already-computed text length; it computes the script-marker count itself. No second parse; it allocates one ASCII-lowercased copy of the body per call. The pre-M069 predicate decoded the same body with a heavier `to_lowercase()` plus a second `<` scan, so this correction is documentation-only and not a cost regression. |
| 2 | The motivating shape fires; a comparable complete page does not | Unit test `classify::tests::script_mounted_shape_fires_and_a_complete_page_of_comparable_size_does_not` over the two retained fixtures, plus two integration tests over the `auto` policy. |
| 3 | Correct the measured quantity | `064-status.md` § Record corrections carries the extracted/framed/raw table and the recomputed ratios. |
| 4 | Re-take the six-page record | Twelve probes retained at `~/eggsearch-evidence/2026-12-01/m069/`, one file per page per policy (`{default,auto}`), with the consolidated record at `six-page-record.json`. |
| 5 | No escalation, no domain rule, no surface change | No new argument, field, tool, provider, preset, or default. `render_suspected` remains a warning with its existing code. |

## Verification

Using pinned Rust 1.89 on the candidate above:

- `make check`: exit 0 — 6,808 passed, 0 failed, 32 ignored on `--all-features`.
- `tests/web_fetch_integration.rs`: 149 passed, 1 ignored.
- `tests/evidence_contract.rs`: 14 passed.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt --check` and `git diff --check`: clean.

## Deviations

1. **No DOM-text input.** The trigger measures the raw body against the extracted text length
   rather than against a length of text taken from the parsed DOM. Both quantities are already on
   the path, and adding a DOM-text measure would have meant a second pass over the document, which
   the plan forbids. The consequence: a page whose markup is large *and* whose extracted text is
   short is flagged whether the shortfall comes from scripting or from a genuinely tiny document.
   `SCRIPT_GATED_TEXT_FLOOR` is what bounds that false-positive class.
2. **The plan's own p4 figure is wrong.** M069's plan table records p4's extracted count as 4,034;
   the retained probe records 3,966, which is the extracted text, and 4,034 is the framed payload.
   The corrected record uses 3,966. Recorded as a correction to the plan's table, not applied to
   the plan text.
3. **A planned 2 KB body floor was dropped.** Gating the trigger on a minimum body size broke the
   one case M064 had already delivered under `auto` — a script-gated page whose body is under
   2 KB — so the floor was removed rather than the delivered behaviour. The 200-character text
   floor is the only size bound and it is on the text side.

## Known limitations

1. `render_suspected` is a heuristic, not a detection. It reports that content is probably still
   inside the markup and suggests a render retry; it does not establish which content is missing.
2. The six-page record is a dated observation from 2026-12-01 over six named URLs, not a
   population estimate. The ratios describe those pages.

## Compatibility and migration

No tool, argument, field, schema, configuration, or storage change. `render_suspected` fires for a
shape that previously reported nothing, which changes output values for affected pages and is the
purpose of the milestone.

## Recommendation

Accept M069. The signal now fires for the case that motivated it, the evidence behind it measures
the quantity it claims to measure, and the two things it still does not do are named above.

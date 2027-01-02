# M031 — M027–M029 Record, Citation, and Claim Truth

Status: closed
Date: 2026-12-09
Owner: the M027–M029 closure records, the M028 test citations, the M027 `no_selected_sources`
warning, and the M029 caller-text marker scope
Subsystem: MCP tool surface (corrective addendum)
Planning baseline: `4ec0d48` plus the uncommitted M023–M030 change set that the 2026-12-09
audit examined; the canonical gate on that tree exited 0 (105 test-binary invocations,
7,015 passed, 0 failed, 32 ignored; `~/eggsearch-evidence/2026-12-09/gate-closing.log`), and
the advertised surface re-measured 34,050 bytes / `b564b005…`.
Predecessor (closed, not reopened): M027, M028, and M029
(`plans/closure/mcp-tool-surface/027-status.md` through `029-status.md`). The
record-correction method follows M022 and M030.
Registered by the 2026-12-09 audit of the M027–M029 implementation
(`~/eggsearch-evidence/2026-12-09/audit-m027-m029/findings.md`).

Why `ready`: the record and citation corrections are comparisons between a record sentence
and the tree; the citation guard is a mechanical check over existing records; the M027
warning correction removes a claim the ladder cannot support in one reachable shape; and
the M029 refinement is a small predicate change whose test shape already exists. No product
or measurement decision is outstanding.

## Source roadmap and milestone

`plans/subsystems/mcp-tool-surface-corrective-addendum.md` (active). This is M031.
Audit evidence: `~/eggsearch-evidence/2026-12-09/audit-m027-m029/` (`findings.md`,
`citation-scan.txt`, `gate-reconcile.txt`).

## Long-term requirements

- `plans/000-long-term-specification.md` §§1, 2, 7: a closure record is evidence; a
  citation that names no function, and a warning that claims a comparison the run never
  made, are truth defects even when no behavior is otherwise wrong.
- `plans/001-terminology-and-domain-model.md` §§1, 3: 'verbatim', 'caller-supplied', and
  'compared and rejected' are different states and must not be collapsed.
- `plans/003-planning-process.md` §§2.5, 7, 9: closure evidence is retained and cited; a
  corrective pass corrects the record rather than reopening the milestone; the registry
  is the control surface.

## Applicable ADRs

- ADR-0006 (keyless deterministic retrieval).
- ADR-0022 (nine advertised tools). No surface decision changes.

## Primary class

Invariant for the record, citation, and warning-claim corrections; polish for the M029
marker-provenance refinement.

## Current implementation evidence at the audited tree

Full detail and line anchors are in
`~/eggsearch-evidence/2026-12-09/audit-m027-m029/findings.md`.

### A1 — the M028 closure record cites six tests that do not exist, plus a wrong anchor

`plans/closure/mcp-tool-surface/028-status.md` criteria 1–4 cite six functions that exist
in no file. The delivered names are:

| Record citation | Delivered function | Location |
|---|---|---|
| `bom_prefixed_xml_sitemap_parses` | `site_discovery_parses_bom_prefixed_xml_sitemap` | tests/site_map.rs:333 |
| `bom_prefixed_text_list_admits_its_first_url` | `site_discovery_admits_the_first_url_in_a_bom_prefixed_text_sitemap` | tests/site_map.rs:354 |
| `comment_first_text_sitemap_parses_without_a_parse_break` | `site_discovery_treats_a_comment_first_url_list_as_text` | tests/site_map.rs:370 |
| `whitespace_only_body_is_an_empty_document` | `site_discovery_counts_a_whitespace_only_sitemap_as_an_empty_document` | tests/site_map.rs:408 |
| `malformed_xml_without_a_root_still_reports_a_parse_break` | `site_discovery_keeps_unrecognized_malformed_xml_as_parse_break` | tests/site_map.rs:427 |
| `binary_body_still_reports_an_unsupported_format` | `binary_and_non_url_bodies_report_unsupported_format` | src/fetch/site_map.rs:1158 (unit test) |

The record cites the BOM strip at `src/fetch/site_map.rs:589`; `:589` is the
`site_map_format_unsupported` string inside `parse_text_sitemap`, and the strip is at
`:625`. The WP2 evidence cell also claims `src/fetch/site_map.rs` unit tests for the six
shapes; `src/fetch/site_map.rs:1112-1213` holds only the pre-existing unit tests, and all
six M028 shapes are pinned through `discover()` in `tests/site_map.rs:333-440`. The
behaviours are delivered and pass; only the record's pointers are wrong. A citation scan
over every `plans/closure/mcp-tool-surface/*-status.md` record finds ten
`Met by … in tests/…` citations and exactly these six failures, so the defect is isolated
to M028 (`citation-scan.txt`).

### A2 — M027's warning dedup is an undeclared production change

`src/meta/knowledge_delta/execute.rs:626-635` pushes the empty-state warning only when
`warnings` does not already contain it. The disabled-index path pushes the identical
`knowledge_brief_index_disabled:` sentence at `:518-521`, so without the dedup the same
response carries the warning twice. M027's WP3 requires the `index_disabled` warning to
appear exactly once (`027-…md:158`), so the dedup is the change that satisfies the
criterion. Neither the plan's Expected production changes (items 1–4) nor the closure
record's WP1/WP2 rows name it, and the dedup applies to every empty-state reason, not only
`IndexDisabled`. M024's plan and record contain no dedup or 'twice' wording, so the change
belongs to M027.

### A3 — M027 can still claim no dated comparison after a `prefer_live` index rejection

`src/meta/knowledge_delta/execute.rs:950-951` returns `NoSelectedSources` when
`accounting.selected_cards == 0`, and the fallback's index arms require
`refresh == RefreshMode::Index` (`:936-949`), so a `PreferLive` run never takes them.
`merge_index_hits` (`:1168-1200`) counts a hit only when it is already a live delta or
when `hit_delta` converts it; `hit_delta` (`:1224-1240`) returns `None` for a conflicted,
unparseable, or at/before-cutoff hit, so such a retained hit is compared and rejected
without being counted. A `prefer_live` brief with an open index, a retained hit at or
before the current cutoff, and zero live selectable cards therefore reports
`no_selected_sources`, and the warning at `:1029-1031` says 'live retrieval returned no
selectable card, so no dated evidence was compared' — but the index comparison did happen
and rejected the hit. The plan's F1 analysis assumed `index_matches > 0` implies a delta
was merged, which is true for counted matches but not for rejected hits. No test covers
the shape: `tests/knowledge_delta_brief.rs:1504` is the only `prefer_live` test and it
uses an offline index. The docs make the same claim at
`architecture/evidence-workflow.md:319-321`.

### A4 — M029 treats a byte-identical caller text as foreign

`src/core/evidence_bundle.rs:476-478` defines
`text_from_envelope = wire.text.is_none() && text.is_some()`. A caller that copies the
envelope's framed text into the top-level `text` therefore receives the bundle's default
markers: `text_framed: false` and `text_sanitized: false` for bytes that are framed. The
handoff test constructs exactly that shape
(`tests/evidence_bundle_handoff.rs:649-675`) and asserts `text_framed == false`, so it
encodes the conservative reading rather than the plan's invariant that a verbatim fetch
result keeps the envelope's `trust` and `trust_markers`. The record's residual discloses
the default materialisation but not the false under-claim for identical bytes.

The documented primary handoff is unaffected: `BatchFetchResult`
(`src/core/batch_fetch.rs:205-235`) carries `ok`, `stable_id`, `response`, `error`,
`chars_returned`, and `truncated` with no top-level `text`, so passing a fetch entry
verbatim resolves `text` from `response` and adopts its markers.

### A5 — adjacent documentation defects

`architecture/research.md:297` says empty-state selection prioritizes zero-provider live
failure, then no resolved cutoff, then aggregate-deadline exhaustion. The ladder checks
`cutoff.is_none()` first (`:599-601`), then the ledger-deadline branch, then
`RetrievalFailed`, then aggregate-deadline exhaustion (`:602-614`), so a no-cutoff +
zero-provider run reports `no_cutoff_resolved`, not `retrieval_failed`. M027 edited the
enumeration in the same sentence and left the ordering clause unchanged. Separately,
`architecture/evidence-workflow.md:322-325` names three index-refresh-only reasons and
omits `no_matching_index_hits`, which is also reachable only under `refresh == Index`.

## Why the earlier verification missed it

- M028's record was written from the plan's intended case list rather than from the
  delivered function names; the tests landed under `site_discovery_*` names, and no check
  compared a record citation with the tree. M030 added registry and closed-record gate
  checks, but not a citation check.
- M027's dedup was added to make WP3's single-warning assertion pass; the plan's Expected
  production changes were not re-read after the implementation, and the record's WP1/WP2
  rows describe the carve-up and the warning text only. The plan's F1 reachability
  argument treated `index_matches` as the count of every retained hit, but
  `merge_index_hits` counts only converted hits, so rejected index hits are invisible to
  the argument.
- M029's plan prescribed the presence test in its Expected production changes, and the
  handoff test used the identical text the plan named, so the verification confirmed the
  implementation instead of testing the invariant's literal 'text taken from the
  envelope'.

## Invariants

- The M027 reason vocabulary, the M028 classifier outcomes, and the M029 bundle identity
  do not change. No new tool, argument, reason, warning code, or marker field.
- The advertised surface stays 34,050 bytes / `b564b005…`.
- Closed plans are not rewritten; only the closure records are corrected, with the audit
  citation that authorizes the correction.
- The M027 `no_selected_sources` reason keeps its condition; only the warning's causal
  clause and the docs definition narrow to what the run can support.
- The M029 refinement adopts the envelope's `trust` and `trust_markers` only when the
  caller's text is byte-identical to the envelope's; a different text keeps the current
  conservative behavior, and `bundle_id`/`source_id`/`original_id` do not move for
  identical text.

## Expected production changes

### 1. M028 closure record

`plans/closure/mcp-tool-surface/028-status.md`: replace the six citations per the A1
table; `src/fetch/site_map.rs:589` → `:625`; the WP2 evidence cell names
`tests/site_map.rs:333-440` for the six shapes and `src/fetch/site_map.rs:1158` for the
binary unit test.

### 2. Citation guard

`packaging/check-planning-consistency.py` gains `check_closure_test_citations`: for every
line in a `plans/closure/**/*.md` record that contains `Met by`, take the backticked
snake_case tokens between `Met by` and the first `` in `tests/<file>.rs` `` or
`` in `src/<file>.rs` `` reference, and require each token to match `fn <token>` in that
file. Fail closed on a missing file or a missing function. On the audited tree the rule
checks ten citations and flags exactly the six A1 names, so it has no false positives
today.

### 3. M027 closure record

`plans/closure/mcp-tool-surface/027-status.md`: the WP1 row names the
`warnings.contains(&warning)` dedup at `src/meta/knowledge_delta/execute.rs:626-635` and
states that it suppresses the duplicate `knowledge_brief_index_disabled:` sentence the
disabled-index path pushes at `:518-521`; the WP3 row cites
`disabled_index_refresh_reports_disabled_and_creates_no_file` as the pin. The record notes
that the plan's Expected production changes omitted the dedup.

### 4. M027 `no_selected_sources` warning and definition

`src/meta/knowledge_delta/execute.rs:1029-1031`: change the message to
`live retrieval returned no selectable card, so no live card was date-compared`. The
reason and its condition stay unchanged. `architecture/evidence-workflow.md:319-321`:
state the same and add that retained index hits read under `prefer_live` are classified
separately and may be rejected as at or before the cutoff, so the reason does not claim
that no index comparison happened. Add a regression test in
`tests/knowledge_delta_brief.rs`: `prefer_live`, an open index holding a retained hit at
or before the cutoff, zero live selectable cards; assert `no_selected_sources`, the new
warning clause, and the absence of the old 'no dated evidence was compared' clause.

### 5. M027 adjacent documentation

`architecture/research.md:297`: state the ladder order the code implements — no resolved
cutoff first, then the ledger-deadline branch, then zero-provider failure, then
aggregate-deadline exhaustion, then date/index accounting.
`architecture/evidence-workflow.md:322-325`: add `no_matching_index_hits` to the
index-refresh-only list.

### 6. M029 marker provenance

`src/core/evidence_bundle.rs`: resolve the envelope text once into a local, then
`text_from_envelope = text.is_some() && match wire.text.as_deref() { None => true,
Some(supplied) => envelope_text.as_deref() == Some(supplied) }`. A byte-identical caller
text adopts the envelope's `trust` and `trust_markers`; a different text keeps the current
`None` resolution. Add unit cases for the identical and different shapes, and a handoff
case with a genuinely different text that asserts the markers stay absent and that
`fetch_id`/`bundle_id` move with the text.

### 7. M029 closure record

`plans/closure/mcp-tool-surface/029-status.md`: the residual states that the gate now
compares text and that a different text is the conservative case; the criterion 2 and 4
rows cite the identical-text and different-text cases.

## Migration and compatibility

No response shape, vocabulary, or advertised byte moves. The M027 warning text changes
only its causal clause for `no_selected_sources`; the reason, coverage shape, and
`not_evidence_of_absence` rules are unchanged. A caller that supplies text identical to
the envelope's now receives the markers that describe it; a caller that supplies
different text keeps the current conservative default. Record corrections are
documentation. The planning check becomes stricter: a closure record that cites a
function which does not exist now fails `make packaging-check`.

## Work packages

1. **WP1 — M028 citations.** Apply the A1 table and the anchor correction; re-read the
   record's WP2 row.
2. **WP2 — Citation guard.** Add `check_closure_test_citations`; prove it fails on the
   pre-correction record and passes after.
3. **WP3 — M027 declared change.** Apply the WP1/WP3 corrections and the plan-omission
   note.
4. **WP4 — M027 warning truth.** Apply the warning and docs change, and the `prefer_live`
   regression test.
5. **WP5 — M027 adjacent docs.** Apply the ordering and index-only-list corrections.
6. **WP6 — M029 provenance.** Apply the text-equality predicate and the unit/handoff
   cases.
7. **WP7 — Verification and closure.** Correct `029-status.md`, run the focused suites,
   `python3 packaging/check-planning-consistency.py`, and `make check`; write
   `plans/closure/mcp-tool-surface/031-status.md`.

## Verification commands

```bash
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 cargo fmt
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test knowledge_delta_brief
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib evidence_bundle
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_bundle_handoff
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_schema_slimming
RUSTUP_TOOLCHAIN=1.89.0 make check
```

Retain the pre-correction and post-correction citation scans, the `prefer_live` probe,
and the M029 bundle re-probe under `~/eggsearch-evidence/<date>/m031/`.

## Static guards and docs to update

- `packaging/check-planning-consistency.py` (WP2).
- `tests/knowledge_delta_brief.rs` (WP4).
- `src/core/evidence_bundle.rs` and `tests/evidence_bundle_handoff.rs` (WP6).
- `architecture/evidence-workflow.md`, `architecture/research.md`, and the two closure
  records.
- No `docs/tool-matrix.md` change is required; its reason list already carries every
  value. The guidance example list's omission of `fetch` and `repo_map` is recorded as a
  nit in the audit findings, not widened here.

## Acceptance criteria

1. No closure record in `plans/closure/mcp-tool-surface/` cites a `Met by … in tests/…`
   function that does not exist; `028-status.md` names the six delivered functions and
   `src/fetch/site_map.rs:625`.
2. The new citation check fails when a cited name is changed to a non-existent one and
   passes on the corrected records.
3. `027-status.md` names the warning dedup, its site, and the disabled-index duplicate it
   suppresses; no delivered production change is left undeclared.
4. A `prefer_live` brief with a retained at-or-before-cutoff hit and zero live cards
   reports `no_selected_sources` with a warning that does not claim no dated evidence was
   compared; `architecture/evidence-workflow.md` states the same scope.
5. `architecture/research.md` states the ladder order the code implements, and
   `architecture/evidence-workflow.md` lists `no_matching_index_hits` among the
   index-refresh-only reasons.
6. A byte-identical caller text adopts the envelope's `trust` and `trust_markers`; a
   different text does not; `bundle_id`, `source_id`, and `original_id` are unchanged for
   identical text.
7. `make check` exits 0; `planning-consistency: ok`; the surface stays 34,050 /
   `b564b005…`.

## Stop conditions

Stop if the M029 predicate would change `bundle_id` or the serialized shape for identical
text; identity and shape outrank the marker refinement, and the record then documents the
conservative behavior instead. Stop if the M027 `prefer_live` correction would require
changing the reason or the index-reason conditions; narrow the warning and the docs
instead. Stop if the citation check would need to parse prose beyond the
`Met by … in <path>` shape; keep the rule narrow and fail-closed.

## Closure evidence

`plans/closure/mcp-tool-surface/031-status.md` with the corrected-record diff summary, the
pre/post citation scans, the `prefer_live` and bundle probes, the focused suite tallies,
`GATE_EXIT`, and the measured surface. Evidence root:
`~/eggsearch-evidence/<date>/m031/`.

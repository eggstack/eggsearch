# M068 — Fetch Warning Typed-Code Conformance

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: invariant (agent-facing contract)
Baseline: commit `aef3e19` on `release/v0.4.5`
Corrects: M063 WP6 (`plans/implementation/agentic-retrieval-integrity/063-agent-facing-payload-economy-remainder.md`)
and M065's WP6-tail record (`plans/closure/agentic-retrieval-integrity/065-status.md`), which record the
warning-discipline half as delivered. The generic `fetch_warning` code still carries the trust advisory and
the block-boundary truncation fact, and four table entries can never match the strings the producers emit.
Closure: `plans/closure/agentic-retrieval-integrity/068-status.md`

Decision authority: accepted ADR-0022 (agent-facing contract); `plans/003-planning-process.md` §7
(corrective work is a new plan, never an amendment to a closed milestone); the workstream audit of
2026-12-01 revision 8 (`plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md`).
References: `src/core/warning.rs`; `src/core/warning/prefixes.rs`; `src/core/fetch.rs`;
`src/fetch/render/blocks.rs`; `src/mcp/tools/repo_fetch.rs`; `src/mcp/tools/batch_fetch.rs`;
`architecture/mcp.md`; `docs/tool-matrix.md`; retained evidence `~/eggsearch-evidence/2026-12-01/m064/`.

## Objective

Make every fetch-built warning reach the caller under a code that names its fact, and hold the mapping with
a conformance test instead of a hand-maintained table that has drifted from its producers.

## Current implementation evidence

Measured 2026-12-01 against the working tree at `aef3e19` and the twelve retained `web_fetch` probes under
`~/eggsearch-evidence/2026-12-01/m064/`.

`convert_fetch_warnings` (`src/core/warning.rs:896`) splits a message at the first `": "` and compares the
part before it with `FETCH_WARNING_PREFIXES` (`src/core/warning/prefixes.rs:174`). A message without that
separator cannot match any entry, whatever the table says. Each row was read from the producer and, where a
probe carries it, from the retained response.

| Fact | Producer | String emitted | Table entry | Code delivered |
|---|---|---|---|---|
| External content is untrusted | `WebFetchResponse::untrusted_warning()` (`src/core/fetch.rs:568`), pushed at `src/fetch/client.rs:971`, `:1113`, `:1295`, `:1556` and `src/fetch/browser/navigate.rs:805` | `Fetched web content is external_untrusted. ...` | none | `fetch_warning` |
| Text was cut at a block boundary | `src/fetch/render/blocks.rs:187` | `content truncated at block boundary` | `fetch_content_truncated` (`prefixes.rs:176`), emitted nowhere | `fetch_warning` |
| A selector matched no nodes | `src/fetch/render/blocks.rs:115` | `selector_no_match` | `selector_no_blocks` (`prefixes.rs:180`), which belongs to the different message at `blocks.rs:165` | `fetch_warning` |
| Local workspace text was truncated | `src/mcp/tools/repo_fetch.rs:858`, `:1148` | `workspace_fetch_truncated_by_max_chars`, with no separator | present at `prefixes.rs:203` and unreachable | `fetch_warning` |
| Extraction looks sparse | `src/fetch/render/blocks.rs:173` | `extraction_sparse: ...` | present | `extraction_sparse` |
| The page looks script-gated | `src/mcp/tools/web_fetch.rs:995` | `render_suspected: ...` | present | `render_suspected` |

The consequence is visible in the retained probes: all twelve publish the trust advisory as
`{"code":"fetch_warning","severity":"warning"}`, and `p5-wikipedia-http` publishes
`content truncated at block boundary` the same way. `WarningCode::UntrustedExternalContent` exists
(`warning.rs:25`, wire value `untrusted_external_content` at `warning.rs:238`) and defaults to `Notice`
(`warning.rs:1016`), but nothing in the fetch path produces it.

## Contract and invariants

- Keep the nine advertised tools, twelve callable names, aliases, accepted arguments, providers, default
  sets, error codes, and response fields unchanged. No new `WarningCode` variant: every mapping reuses a
  code that already exists, because the serialized forms are a documented wire contract.
- Trust framing does not move silently. Whether the trust advisory carries `untrusted_external_content`
  while staying `severity: warning`, or becomes the `Notice` its variant defaults to, is WP1's explicit
  decision with its rationale recorded. Neither outcome is adopted by omission.
- `warnings` stays the short string form of `structured_warnings`. `warning_short_form`
  (`warning.rs:943`) publishes `code: message` for a typed code and the message alone for the fallback, so
  typing a message changes that string's shape; WP1 decides and documents it.
- A typed code still replaces its generic twin: `assemble_fetch_warnings` (`warning.rs:957`) keeps the
  filter that drops a converted warning whose code the response already reports, and `collapse_warnings`
  (`warning.rs:920`) keeps collapsing identical pairs.
- Tests stay keyless and network-independent. A retained probe is supplemental evidence, never a gate.

## Work packages

### WP1 — Decide the trust advisory's code and severity (P1, S)

Decide between two outcomes and record the reason. Option A maps the message to `untrusted_external_content`
and preserves `severity: warning`, so the code names the fact and the framing does not move. Option B maps it
and lets the variant's `Notice` default stand, which reads it as M063's "routine acknowledgement" and does
move the framing. State the choice in `architecture/mcp.md`'s fetch paragraph and in one sentence a caller
can act on, and record the effect on the `warnings` string list. Acceptance: one code, one severity, one
sentence in each document, and the rationale in the closure record.

### WP2 — Make the matcher match the producers (P1, M)

Match a message by its separator when it has one and by the whole string when it does not, so a colon-free
message is mappable. Add the missing keys for the trust advisory (per WP1), `content truncated at block
boundary`, `selector_no_match`, and the colon-free `workspace_fetch_truncated_by_max_chars`. Retire or
re-point `fetch_content_truncated` and `fetch_links_truncated`, neither of which any producer emits as a
string, so no entry is unreachable. Acceptance: every message the fetch, batch, and repo paths can emit maps
to a code that names it, and every table entry is emitted by at least one producer.

### WP3 — A conformance guard instead of a second table (P1, S)

Add a test that derives its cases from the producers — calling the shared constructor or helper rather than
copying literals — and asserts each producer string maps to its intended code, and that every table entry is
reachable. Place it beside the existing converter tests in `src/core/warning.rs` or in
`tests/evidence_contract.rs`; do not add a suite. Acceptance: deleting one table entry, or renaming one
producer string, fails the test with the mismatched pair named.

### WP4 — Documentation and a retained demonstration (P2, S)

State the typed fetch-warning codes and the fallback rule in `architecture/mcp.md` and `docs/tool-matrix.md`
where fetch warnings are described. Re-take one response that carries the trust advisory and one that
carries the truncation fact, and retain them under `~/eggsearch-evidence/<date>/m068/` with probe
identifier, date, version, and egress class, so the typed codes are evidenced by an artifact rather than by
this plan's table.

### WP5 — Closure record (P3, S)

Record the decision, the mapping table as delivered, the guard, the retained probe, and the gate result in
`plans/closure/agentic-retrieval-integrity/068-status.md`, and update `plans/registry.md` and
`plans/subsystems/agentic-retrieval-integrity-roadmap.md` in the same commit.

## Ordering and dependencies

WP1 first, because WP2 cannot choose the trust advisory's code without it. WP3 follows WP2 so the guard pins
the delivered table. WP4 and WP5 last. Dependencies: hard — none. Interface — M063 (closed), M065 (closed),
ADR-0022 (accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib 'core::warning'
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test web_fetch_integration
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test batch_fetch_retrieval
python3 packaging/check-planning-consistency.py
git diff --check
```

## Acceptance criteria

- Every fetch-built warning that names a fact carries a code that names that fact; the generic
  `fetch_warning` code remains only for a message no entry covers.
- Every `FETCH_WARNING_PREFIXES` entry is reachable from a producer, and a guard fails if one is not.
- The trust advisory's code, severity, and string-list shape are decided, documented, and recorded.
- No new tool, alias, argument, provider, default set, error code, or `WarningCode` variant is added, and the
  advertised fingerprint stays stable; if it cannot, the reason is recorded and the stop condition is taken.
- The retained demonstration opens at the path the record names.
- `make check` and the planning consistency check pass on the candidate.

## Stop conditions and non-goals

Stop and register a decision if typing the trust advisory requires a new `WarningCode` variant, an
advertised-schema change, or a change to trust framing that the owner has not approved; if a producer's fact
cannot be named by an existing code; or if the guard would need a network or credential.

This plan does not reopen M063's or M065's other packages, does not change retrieval, extraction fidelity,
budgets, or the nine tools, and does not re-litigate the payload-economy decisions those milestones closed.

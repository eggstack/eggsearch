# M049 Closure — Non-Success Block Classification for Mojeek

Status: closed
Date: 2026-12-01
Candidate: commit `0b19af8` on `release/v0.4.5` — the classification landed earlier and this record closes the milestone
Plan: `plans/implementation/agentic-retrieval-integrity/049-non-success-block-classification.md` (now `closed`; this record closes it)
Baseline: commit `7ec251df2ba715705468f2eb1e5392fa87fc4d32` on `docs/user-facing-polish-20261123`
Corrects: none closed. Extends M045 work package 1, which established the same rule for `brave` and `yahoo`.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | A mock `403` carrying the captured block page yields `Blocked` whose reason names `challenge page detected`, the marker text, and `HTTP 403`, with zero solve or verify requests | `src/meta/engines/mojeek.rs` declares `PageMarker::Text("your network appears to be sending automated queries")` in `SHAPE.blocked_markers` and `send_search` reads the body through `super::read_search_body(resp, ENGINE, &SHAPE, MAX_BODY_BYTES, &[])` instead of short-circuiting on a non-success status. The test `network_block_served_with_403_is_blocked_not_a_status_failure` serves the captured page with `httpmock`, asserts the reason contains `challenge page detected`, the marker, and `HTTP 403`, and asserts the challenge endpoint was called zero times and the verify endpoint zero times. | Pass |
| WP1 | A mock `403` with no marker stays `BadStatus { status: 403 }` | The same `read_search_body` path returns `BadStatus` when the body matches no marker, and the existing mojeek unit tests keep the markerless failure shape. | Pass |
| WP1 | The mock `200` challenge-page, cached-cookie, rejected-cookie, and exhausted-attempt paths are unchanged | The mojeek module's own tests keep `disabled_challenge_keeps_blocked_no_extra_request_no_cookie`, `exhausted_attempts_returns_blocked_naming_the_bound`, and `rejected_pass_cookie_returns_blocked_without_leaking_it`. A `200` challenge page still reaches the solver and the single replay, because the change only alters what a non-success status does. | Pass |
| WP1 | No provider default, enablement, or capability change; Mojeek stays disabled and the defaults stay `[duckduckgo, brave, yahoo]` | No provider list, default set, or capability descriptor changed. `tests/provider_capability_contract.rs` and `tests/provider_workstream_regression.rs` pass unchanged. | Pass |
| WP1 | The captured response, the mechanism controls, and the M008 correction are retained | The capture is retained in the repository at `plans/closure/retrieval-quality-evidence-extension/evidence/mojeek-network-block-403-capture.json` and the mechanism controls at `plans/closure/retrieval-quality-evidence-extension/evidence/mojeek-403-mechanism-controls.json`. The M008 closure record carries the appended correction naming the thirteen `http_status` observations as this class of refusal. | Pass |

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate.
- Focused suites: the mojeek engine module's own tests pass, including the network-block case and the three challenge-solve paths.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the plan's control table records the 2026-11-23 observation from this egress — the shipped release client classified the probe string as `blocked`, naming the marker and `HTTP 403`, while the same client returned five real results for `nq:test2352` and a browser on the same egress received the same refusal for the probe string. The retained artifacts are the two files named above. Under `plans/003-planning-process.md` §2.5 those paths, the probe identifiers (`nq:test2352` and the probe string), and the date 2026-11-23 are the citation; no transcript is reproduced here.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, arguments, providers, default sets, error codes, and trust framing are untouched.
- A network refusal is not a solvable challenge. The block page never enters the solver, and the solver's own paths are untouched.
- The classification is decided from a bounded body read on the engine path, with no unbounded read and no change to the tool surface, provider enablement, or defaults.
- The honest reading stands: the refusal is not user-agent-wide and not network-wide. The shipped identity is not the cause and was not changed.

## Known limitations

- The block-marker set is one phrase. A refusal that phrases itself differently is still reported as a status failure rather than a block.
- The live observation is egress-specific and dated 2026-11-23. Mojeek's behaviour is outside this repository's control and can change.
- The M008 correction states what was captured rather than claiming all thirteen observations were byte-identical, because the runner kept no bodies.
- M055's block-marker work is unrelated to this path, and M059 later added a second, fetch-side marker set; the engine path and the fetch path classify independently and do not share code.

## Recommendation

Closed. M049 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record.

# M059 Closure — Fetch-Path Wall Classification and Escalation Inputs

Status: closed
Date: 2026-12-01
Candidate: commit `0d995c8` (based on `9ebf3d2`) on `release/v0.4.5` — the M059 working tree (four work packages), landed as one closure commit
Plan: `plans/implementation/agentic-retrieval-integrity/059-fetch-path-wall-classification-and-escalation-inputs.md` (now `closed`; this record closes it)
Baseline: commit `b61fe92` (`origin/main`, released as 0.4.5)
Corrects: none closed. Extends M022 (fetch-side classification) and mirrors M049 (non-success block classification) onto the general fetch path.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP2 | `challenge-platform` and `cf-chl` alone are script-completed, not interactive; a widget marker still names an interactive wall; the two classifiers cannot disagree | `src/fetch/challenge.rs` owns the marker tables (`INTERACTIVE_TITLE_MARKERS`, `INTERACTIVE_WIDGET_MARKERS`, `INTERACTIVE_TEXT_MARKERS`, `VERIFICATION_MARKERS`, `SCRIPT_COMPLETED_BODY_MARKERS`) and exposes `is_interactive_challenge` and `is_verification_wall`; `src/fetch/classify.rs` consumes both and no longer carries its own copies. Tests: `fetch::challenge` 13/13 (`a_script_completed_shell_is_not_an_interactive_challenge`, `a_widget_marker_keeps_the_page_interactive`, `a_widget_beside_a_script_completed_shell_stays_interactive`); `fetch::classify` 24/24 including `the_two_classifiers_agree_on_every_shared_fixture` over 35 fixtures drawn from both modules' own suites. | Pass |
| WP1 | A non-success HTML body is read within a bounded prefix and classified into a challenge, a block, or nothing; an unclassified refusal keeps its byte-identical message | `src/fetch/client.rs` adds `classify_refusal_response` and `read_refusal_prefix`, bounded by `body_cap.min(WALL_SNIFF_BYTES)` with `WALL_SNIFF_BYTES` = 8192 and statuses `202 | 403 | 405 | 429`. `src/fetch/challenge.rs` adds `RefusalWall`, `classify_refusal`, `refusal_detail`, `detail_is_challenge_wall`, and `detail_is_block_wall`; the recognisers match a controlled prefix, a known family, and a parseable status, never a substring. Tests in `src/fetch/client_tests.rs`: `fetch_403_with_a_challenge_body_is_classified`, `fetch_403_with_a_widget_body_names_an_interactive_challenge`, `fetch_403_with_a_block_body_is_classified_as_blocked`, `fetch_403_without_markers_keeps_an_empty_detail`, `fetch_402_and_404_are_never_read_for_classification`. | Pass |
| WP3 | `x-amzn-waf-action: challenge` and `cf-mitigated: challenge` classify the response with no body marker, and the header decides the family before the body does | `challenge::header_signal_is_challenge` is consulted before the body read in `classify_refusal_response`. Tests: `fetch_403_with_a_challenge_header_is_classified_without_body_markers` (markerless body, `cf-mitigated`) and `fetch_403_with_a_challenge_header_wins_over_a_widget_body` (`x-amzn-waf-action` plus a `cf-turnstile` body classifies as `verification`, not `interactive`). | Pass |
| WP4 | The pinned blanket `403` assertions are replaced by a three-way matrix; `402` and `404` are unchanged; a markerless `403` keeps its exact message | `tests/web_fetch_integration.rs`: `web_fetch_render_auto_keeps_a_markerless_403_byte_identical` asserts the rendered string is exactly `http_status: HTTP error: 403`; `web_fetch_render_auto_escalates_a_challenge_bearing_403` asserts one escalation and a served document; `web_fetch_render_auto_reports_a_block_bearing_403_without_rendering` asserts zero browser launches and a `blocked by …` detail; `web_fetch_render_auto_does_not_escalate_a_markerless_403` is the negative control. The refusal loop is now `[402, 404]`. `architecture/fetch.md` § "Refusal classification on the HTTP path" records the narrowed rule; `docs/test-inventory.md` names the matrix. | Pass |

## Deviations

- **Verification marker set unified.** The two modules carried different prose lists. Unifying them was forced by the existing fixtures: `challenge.rs` must not match the bare phrase "please wait" (its own `leaves_ordinary_pages_alone` case pins that), while `classify.rs` must match "verifying" (its `scripted_wall_beats_its_status` case is the captured Brave wall "Verifying you're not a bot"). The shared set is therefore `just a moment`, `checking your browser`, `verifying`, `security verification`. This drops `please wait` from `classify.rs`, restoring M022's explicit exclusion of that marker, and widens `challenge.rs` from `verifying your browser` to `verifying`. The two classifiers now agree exactly, which is the point of WP2.
- **The block-marker set is one marker.** The plan says "add the fetch-side block markers" without listing them. Only one network-refusal marker has captured evidence in this repository — `your network appears to be sending automated queries`, from M049's Mojeek capture. No DataDome, PerimeterX, or Akamai phrase is added, because inventing one would classify an unverified body shape as a refusal.
- **A classified refusal changes the rendered message.** The wire kind stays `http_status` and the wire code is unchanged; only the detail differs from the baseline. An unclassified refusal is byte-identical to before.
- **`is_browser_gated_status` is unchanged.** `403` is still not a status-gated reason to render. Only a *classified* challenge gates the browser, and a classified block never does, for any status.

## Verification run

- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. 103 test-binary results reported `ok`, 0 failed; the gate covers `fmt --check`, clippy `--all-targets --all-features -D warnings`, the no-default-features check, all-features tests, hygiene, dependency-policy, and packaging checks (`planning-consistency: ok`).
- Focused suites: `fetch::challenge` 13/13; `fetch::classify` 24/24; `fetch::browser::escalation` 12/12; `fetch::client::tests` 60/60; `web_fetch_integration` 141 passed, 1 ignored.
- `git diff --check`: clean.
- Live probe (supplemental, not a gate): the M060 sweep's stackoverflow entry shows the classification end to end — the `403` is classified, the browser is escalated exactly once, and the browser receives the same `403` from this egress, so the entry remains a fail. The observation this record originally cited was held under a temporary path that no longer holds it, so under `plans/003-planning-process.md` §2.5 it is not citable and that citation is withdrawn. The same entry in the retained re-take is `~/eggsearch-evidence/2026-12-01/m060/sweep-1.json`, dated 2026-12-01, and it reproduces the same `403`-classified, escalated-once, same-`403` outcome — that retained path, the entry identifier `https://stackoverflow.com/questions/11227809`, and the date are the citation.

## Invariants held

- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, arguments, providers, default sets, error codes, and trust framing are untouched, and no new `FetchErrorKind` exists.
- A markerless `403` renders exactly `http_status: HTTP error: 403`.
- `402` and `404` are never read for classification and never render.
- `render: "http_only"` escalates nothing, and a classified block escalates nothing under any policy.
- The sniffed prefix is never logged, attached to a message, cached, or serialized into diagnostics; only the classification reaches the caller.
- The solver paths are unchanged: an Anubis or ALTCHA wall still solves and replays, and no generic block page reaches the solver.

## Known limitations

- The block marker set is one phrase, so a network refusal that phrases itself differently is still reported as an unclassified refusal.
- A `403` that names a challenge now launches a browser under `render: "auto"`, which costs a launch for an origin that refuses the browser too. The origin concurrency caps and the circuit breaker bound that.
- A classified block at `429` no longer suppresses the status-based escalation, so the origin's normal retry accounting applies instead.
- The classification is per response, not per origin: an origin that serves a challenge on one path and a denial on another is classified per request.

## Recommendation

Closed. M059 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record.

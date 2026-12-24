# M066 — Durable Live-Evidence Re-Take and Retention

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity
Milestone class: corrective (evidence retention; no product change)
Baseline: to be named at execution, on `release/v0.4.5`
Corrects: the citation basis of M060, M062, and M064. Each closed or conditionally closed with a
live observation retained under `/tmp/eggsearch-m060/`, `/tmp/eggsearch-m062/`, and
`/tmp/eggsearch-m064/`. Those paths no longer hold the artifacts, so under
`plans/003-planning-process.md` §2.5 the observations are recorded as **unverified** in the three
closure records. This plan re-takes them and retains the artifacts durably.
Closure: `plans/closure/agentic-retrieval-integrity/066-status.md`

Decision authority: `plans/003-planning-process.md` §2.5 (a cited live observation is retained
under a named path outside the repository); §7 (corrective work is a new plan, never an amendment
to a closed one).

References: `plans/closure/agentic-retrieval-integrity/060-status.md`;
`plans/closure/agentic-retrieval-integrity/062-status.md`;
`plans/closure/agentic-retrieval-integrity/064-status.md`;
`plans/implementation/agentic-retrieval-integrity/060-bot-challenge-conformance-sweep.md`;
`tests/bot_challenge_sweep.rs`; `tests/tls_client_hello_capture.rs`.

## Objective

Restore the auditability of the workstream's live evidence. Three milestones measured something
real and then left the artifact in a temporary directory. The measurements are not disputed; their
artifacts are gone. This plan re-takes them into a durable location outside the repository, names
that location in each closure record, and turns the `unverified` label back into a citation that a
reader can open.

## Contract and invariants

- No production source changes. This plan produces evidence and record corrections only.
- No tuning toward a flattering score: a re-take reports what it measures on the day it runs, and a
  number that moved is reported as moved, not adjusted until it matches the earlier record.
- A re-take that changes a recorded decision is a separate plan. This one records the new
  observation; it does not re-decide M062's WP2 gate, which stays declined.
- The nine advertised tools, twelve callable names, aliases, arguments, error codes, providers,
  default sets, and trust framing are untouched.
- Live re-takes are diagnostics, never gates: they are not added to `make check` and not run in CI.

## Work packages

### WP1 — A durable retention convention (P1, S)

Name the durable location and the record shape the re-takes use, and state the convention where the
next closure record will read it: a directory under the operator's home
(`~/eggsearch-evidence/<date>/<milestone>/`), never a temporary directory, with one JSON file per
probe, each carrying the probe identifier, the date, the version, the egress class, and the
observation. Acceptance: the convention is stated in this plan and in
`skills/eggsearch-planning/SKILL.md` beside the §2.5 rule, and the three records name a durable
path.

### WP2 — M060 bot-challenge sweep re-take (P1, M)

Re-run `make bot-challenge-sweep` three times with `REPORT` pointing into the durable directory and
`EGRESS_CLASS` set for the day's egress, then record the per-system and overall scores beside the
2026-12-01 baseline. Acceptance: three reports are retained durably, each carrying `date_utc`,
`version`, `egress_class`, `config_digest`, and per-URL outcomes; the closure record names the
paths and states whether the scores moved. A moved score is reported as a new dated observation and
the 2026-12-01 numbers stay in the record as the historical baseline.

### WP3 — M064 six-page extraction re-take (P1, M)

Re-take the six-page extraction record through the MCP `web_fetch` tool under the shipped default
render policy, recording for each page the extracted character count, the marker counts, whether
`extraction_sparse` fired, and the control-page ratios; then take it once more under
`render: "auto"` so the `render_suspected` signal is exercised where it applies. Acceptance: the
record is retained durably with the six page identifiers and both policy runs; the closure record
names the path; M064's WP4 stops being `Unverified`.

### WP4 — M062 loopback ClientHello capture re-take (P2, S)

Re-run `cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored`
with `EGGSEARCH_TLS_CAPTURE_PATH` pointing into the durable directory. The h2 variant is re-taken
only if the protocol question is reopened; WP2 of M062 stays declined and this plan does not
re-measure the delta. Acceptance: the baseline capture is retained durably and reproduces the
recorded `alpn=["http/1.1"] groups=[29, 23, 24] ciphers=10 grease=false post_quantum=false`
observation, or the difference is reported.

### WP5 — Record corrections (P1, S)

Replace every citation of a `/tmp` artifact in the M060, M062, and M064 records, the M060 plan
evidence note, and `plans/registry.md` with the durable path, or with `unverified` where the
re-take did not happen in this pass. Acceptance: no record cites a path that does not exist;
`python3 packaging/check-planning-consistency.py` passes.

## Ordering and dependencies

WP1 first, because every other package writes into the named directory. WP2, WP3, and WP4 are
independent. WP5 last. Dependencies: hard — none. Interface — M060, M062, and M064 (all recorded),
ADR-0028 (accepted).

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make bot-challenge-sweep REPORT=~/eggsearch-evidence/<date>/m060/sweep-1.json EGRESS_CLASS=<class>
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored
python3 packaging/check-planning-consistency.py
ls -l ~/eggsearch-evidence/<date>/m060 ~/eggsearch-evidence/<date>/m062 ~/eggsearch-evidence/<date>/m064
```

## Acceptance criteria

- Every re-taken probe is retained under a durable path outside the repository, with its identifier,
  date, version, and egress class.
- The three closure records cite the durable paths, and no record cites a temporary one.
- A number that moved is recorded as a new observation, with the earlier number kept.
- No production source changed; `make check` is green on the candidate.
- A closure record at `plans/closure/agentic-retrieval-integrity/066-status.md` maps each
  requirement to the retained artifact.

## Stop conditions and non-goals

Stop and register a decision if a re-take requires a production change to reproduce, or if an
origin's behaviour makes a probe unrepeatable on this egress; record the observation as unverified
rather than substituting a proxy.

This plan does not reopen M062's declined WP2, does not change any default, does not add a probe to
CI, and does not re-litigate the 2026-12-01 measurements.

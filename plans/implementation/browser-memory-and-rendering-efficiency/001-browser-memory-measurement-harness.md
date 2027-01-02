# M001 — Browser Memory and Latency Measurement Harness

Status: closed
Date: 2026-12-02
Subsystem: browser memory and rendering efficiency
Milestone class: infrastructure
Baseline: commit `0c0dafb` on `release/v0.4.5`. The uncommitted M076 working tree is out of scope.
Source roadmap: `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M001
Closure: `plans/closure/browser-memory-and-rendering-efficiency/001-status.md`
References: ADR-0030; `scripts/`; `Makefile`; `docs/retrieval-quality-extraction-qualification.md`; `docs/test-inventory.md`; `~/eggsearch-evidence/2026-12-02/browser-memory/`.

## Objective

Make the browser memory and latency comparison repeatable from the repository instead of repeatable only in one session. M002 and M003 are judged against this harness, so it must be checkable by a reader who was not present.

This milestone exists because the 2026-12-02 research run was ad hoc: two Python scripts in a temporary directory, a hand-written config, and numbers pasted into a report. Nothing in the repository can reproduce them, and a maintainer with a different host cannot confirm the ratio before depending on it.

## Non-goals

- No production-code change of any kind. No change to `src/`, the tool surface, defaults, or the cache.
- No CI gating. CI has no browser; the harness must never run inside `make check`.
- No new dependency, crate, or Python package.
- No claim about escalation rate. `browser_escalated` is recorded per response and is not aggregated anywhere; measuring that share is a different question and is not part of this harness.
- No Windows support in this milestone. Process-tree RSS has no portable equivalent there; the harness reports an unsupported-host reason rather than a number.

## Current implementation evidence

- A working measurement exists only outside the repository: `~/eggsearch-evidence/2026-12-02/browser-memory/probe.py`, `measure.py`, `cdp_flow.py`, and `measurements.json`. It drove `mcp stdio`, called `web_fetch` with `render: "browser"`, sampled `ps -axo pid,ppid,rss` every 50 ms, and summed the process tree.
- The repository already has `scripts/` runners for live qualification (`test_retrieval_quality_runner.py`, `run_retrieval_quality_external_live.py`, `lm_studio_stdio_smoke.py`), so a Python probe script is the established shape.
- `Makefile` has opt-in targets outside `check` (`bench-check`, `live-smoke`, `live-mcp-smoke`, `eval-tool-surface`). The harness follows that pattern: a target a maintainer runs deliberately.
- ADR-0014's qualification already reported peak process-tree RSS. The concept is established; the reproducibility is not.
- `docs/retrieval-quality-extraction-qualification.md` is the existing home for qualification narrative and is where a reader looks for how a resource number was produced.

## Invariants

- The harness never launches a browser on a host where discovery fails; it reports a named reason.
- Every measurement disables the fetch cache. A stored `RawRepresentation::BrowserDom` entry would otherwise serve a previous run's DOM and hide the backend under test.
- Every artifact states the probe identifier, the date, the eggsearch version, the binary path, the engine version, and the egress class.
- No credential is used or read. The egress class is `keyless_direct_no_credentials`.
- The harness writes no repository state; artifacts go to a path outside the tree.

## Expected changes

| Area | Change |
|---|---|
| `scripts/browser_memory_probe.py` | New opt-in probe: drives `mcp stdio`, samples process-tree RSS, records latency, writes one JSON artifact |
| `Makefile` | New `browser-memory-check` target outside `check`; no change to existing targets |
| `docs/retrieval-quality-extraction-qualification.md` | New subsection: the command, the fixture set, the artifact schema, and the meaning of each number |
| `docs/test-inventory.md` | One line recording that the harness is opt-in and not part of `check` |

## Storage, protocol, and migration effects

None. No schema, no persisted repository artifact, no response-shape change. Evidence lives under `~/eggsearch-evidence/<date>/<milestone>/` per `plans/003-planning-process.md` §2.5.

## Work packages

### WP1 — Probe with a fixed invocation contract (P1, M)

`scripts/browser_memory_probe.py` takes a backend label, an executable path (or `system`), a URL, and a repeat count. It writes a temporary config with the cache disabled, `policy = "browser"`, the executable under test, and a long `idle_timeout_ms` so the resident sample is meaningful. It spawns `eggsearch mcp stdio --config <tmp>`, performs the MCP handshake, issues one `web_fetch` with `render: "browser"`, and samples the process tree every 50 ms for the life of the call plus 2 s.

Recorded per run: peak tree RSS, tree RSS 2 s after the response, call wall time, response `cache_status`, `browser_escalated`, and the transport tag. The probe fails closed when the backend is not discovered or the response is an error, and prints the reason.

Acceptance: running it twice on the same backend produces the same schema and a stable order of magnitude; a missing executable exits non-zero with a reason and no artifact.

### WP2 — Opt-in `make` target (P1, S)

`make browser-memory-check` runs the probe over the fixture set with the configured backends and writes one artifact. It is not a dependency of `check`, `release-check`, or `ci`.

Acceptance: `make -n check` does not mention the new target; `make browser-memory-check` runs it; the target fails when neither backend is discoverable.

### WP3 — Baseline run and retention (P1, S)

Run the harness on the current default (system Chrome) and on `chrome-headless-shell` at the version the host provides, three repeats per fixture, and retain the artifact under `~/eggsearch-evidence/<date>/m001-browser-memory/`.

Fixture set, fixed in the plan so runs are comparable:

| Fixture | Why |
|---|---|
| `https://example.com/` | Fixed overhead: trivial document, measures cold start |
| `https://en.wikipedia.org/wiki/Chromium_(web_browser)` | Text-heavy article with many images |
| `https://react.dev/learn` | Server-rendered application page with hydration |

Report median and maximum across repeats; keep every run in the artifact rather than only the summary.

Acceptance: the artifact names both engine versions, all runs, and both aggregates; the summary states that the figures are a debug build on this host.

### WP4 — Documentation (P2, S)

Document the command, the fixture rationale, the schema, and the caveats: debug versus release build, host dependence, cache bypass, and the absence of an escalation-rate measure.

Acceptance: a reader can run the command from the documented text without reading the script.

## Verification

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 -m py_compile scripts/browser_memory_probe.py
make -n browser-memory-check
make -n check | grep -c browser-memory   # must be 0
```

## Static guards and documentation

- No new guard is required; the milestone changes no production path.
- `packaging/check-repo-hygiene.sh` must stay clean: no artifact is written inside the repository.
- Document in `docs/retrieval-quality-extraction-qualification.md`; record the opt-in status in `docs/test-inventory.md`.

## Acceptance criteria

- The probe reproduces the research numbers within the same order of magnitude on this host.
- Peak, resident, and latency are recorded per run, with repeats and both aggregates.
- The artifact carries probe identifier, date, version, binary, engine version, and egress class.
- The target is outside every required gate, and `make -n check` proves it.
- The documented command works from a clean checkout.

## Stop conditions

Stop and return a decision if process-tree RSS cannot be sampled reliably on macOS and Linux with only standard tools; if the probe requires a credential; or if the only way to make it reproducible is to add it to `check`.

## Closure evidence required

The retained artifact path and its probe identifiers; the `make check` outcome on the exact candidate; the documented command; and a statement of what the harness does not measure (escalation rate, release-build baseline, Windows).

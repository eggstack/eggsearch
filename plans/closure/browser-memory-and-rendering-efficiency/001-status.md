# Browser Memory and Rendering Efficiency M001 — Measurement Harness — Status

Status: closed
Date: 2026-12-02
Milestone: M001 — Browser Memory and Latency Measurement Harness
Milestone class: infrastructure
Decision authority: ADR-0030
Source plan: `plans/implementation/browser-memory-and-rendering-efficiency/001-browser-memory-measurement-harness.md`
Source roadmap: `plans/subsystems/browser-memory-and-rendering-efficiency-roadmap.md` M001
Baseline: `0c0dafb` on `release/v0.4.5`
Candidate: the working tree on `0c0dafb`, uncommitted

## Implementation commits

No commit was created for this milestone. The candidate is the uncommitted working
tree on `0c0dafb`; the tree also carries 25 pre-existing uncommitted M076 files that
are out of scope for this milestone and are not part of its evidence. Reverting the
M001 files alone leaves every other milestone unchanged, because M001 touches no
`src/` file.

## Executive finding

The comparison is now reproducible from the repository. `scripts/browser_memory_probe.py`
drives the real `mcp stdio` transport, calls `web_fetch` with `render: "browser"` and
`response_detail: "diagnostic"`, samples the process tree every 50 ms, and writes one
JSON artifact per session. It reproduces the ad-hoc 2026-12-02 research numbers within
the same order of magnitude on the same host, is outside every required gate, and fails
closed with a named reason and no artifact when no backend is measurable.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| Fixed invocation contract: backend label, executable or `system`, fixture, repeat, artifact path | `--backend LABEL=system\|/path`, `--fixture`, `--repeat`, `--out`; all four exercised in the retained artifacts | pass |
| Drives the real MCP path, not an internal call | `StdioSession` performs `initialize` plus `notifications/initialized`, then `tools/call` `provider_status` and `tools/call` `web_fetch` | pass |
| Cache disabled for every run | `write_config` sets the cache off; every artifact records `config.cache_enabled = false` and every run records `cache_status = "miss"` | pass |
| Process-tree RSS sampled every 50 ms | `ps -axo pid=,ppid=,rss=` tree walk summed per sample; runs record `sample_count` 40-43 and `sampled_pids` 5 | pass |
| Peak, resident, wall, `cache_status`, `browser_escalated`, transport recorded per run | Every run block carries all six | pass |
| Fails closed with a named reason and writes no artifact | `--backend broken=/nonexistent/chrome` exits 2 with `no backend was measured and no artifact was written`; the `--out` path does not exist afterwards | pass |
| Opt-in target outside every gate | `make -n check \| grep -c browser-memory` returns `0`; `make -n browser-memory-check` prints the probe invocation | pass |
| Artifact names both engine versions, every run, and both aggregates | `backends[].engine_version`: `Google Chrome 158.0.8127.91` and `Google Chrome for Testing 158.0.8127.91`; per-fixture median and maximum computed from the retained runs | pass |
| Documentation a reader can run from | `docs/retrieval-quality-extraction-qualification.md` § Browser memory and latency probe: command, fixture rationale, schema table, caveats; `docs/test-inventory.md` records the opt-in status | pass |
| Reproduces the research numbers within an order of magnitude | Peak tree RSS 968.4-1306.8 MB for system Chrome against 337.5-521.1 MB for the shell on the same three fixtures, in the same range as the research run | pass |

## Production implementation evidence

No production path changed. The milestone adds `scripts/browser_memory_probe.py`
(stdlib only, no new dependency), a `browser-memory-check` target in `Makefile` that no
other target depends on, one documentation section, and one inventory line.

## Measurement evidence

Retained under `~/eggsearch-evidence/2026-12-02/m001-browser-memory/`, probe identifier
`20261202T223610Z-804d`, date 2026-12-02, egress class `keyless_direct_no_credentials`,
eggsearch 0.4.5, debug build, cache disabled, three repeats per fixture.

| Backend | Fixture | Peak median (max) MB | Resident median (max) MB | Wall median ms | Text chars |
|---|---|---:|---:|---:|---:|
| system Chrome 158.0.8127.91 | `example.com` | 968.4 (970.9) | 661.3 (721.2) | 2001 | 917 |
| system Chrome 158.0.8127.91 | Chromium article | 1054.8 (1064.5) | 677.7 (685.4) | 3411 | 11988 |
| system Chrome 158.0.8127.91 | `react.dev/learn` | 1304.9 (1306.3) | 682.2 (683.6) | 2370 | 11759 |
| `chrome-headless-shell` 158.0.8127.91 | `example.com` | 337.5 (340.6) | 239.5 (239.7) | 2156 | 917 |
| `chrome-headless-shell` 158.0.8127.91 | Chromium article | 412.2 (445.6) | 256.4 (256.9) | 2963 | 11988 |
| `chrome-headless-shell` 158.0.8127.91 | `react.dev/learn` | 512.1 (546.2) | 258.2 (260.7) | 2125 | 11772 |

The shell-to-Chrome peak ratio is 0.349, 0.391, and 0.392 by fixture; the resident ratio
is 0.362, 0.378, and 0.378. Every figure is a debug build on one macOS arm64 host
(24 GB, 14 CPU); release-build figures were not measured.

## Verification executed

| Command | Outcome |
|---|---|
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | pass (exit 0): fmt, clippy, `--no-default-features` check, documents feature-off parity, `mcp_schema_slimming` build-variant, all-features tests (6,856 passed, 32 ignored, 0 failed across 105 suites), repo hygiene, dependency policy, planning consistency, and the packaging contract |
| `python3 -m py_compile scripts/browser_memory_probe.py` | pass |
| `make -n browser-memory-check` | pass: prints the probe invocation |
| `make -n check \| grep -c browser-memory` | `0` |
| `bash packaging/check-repo-hygiene.sh` | pass; no artifact is written inside the tree |
| `python3 scripts/browser_memory_probe.py --backend broken=/nonexistent/chrome ...` | exit 2, no artifact |

No test suite exercises the probe, because it launches a browser and cannot run
keyless in CI. That is the intended scope, not a skipped check.

## Invariant review

- The harness never launches a browser on a host where discovery fails: it inspects
  `provider_status.browser_capabilities` first and raises a named reason when
  `usable` is false.
- Every run disables the cache, so a stored `RawRepresentation::BrowserDom` cannot
  serve a previous run's DOM.
- Every artifact states probe identifier, date, eggsearch version, binary path and build
  profile, host, engine version per backend, and `keyless_direct_no_credentials`.
- No credential is read. The probe passes no provider key and does not consult provider
  configuration.
- The harness writes nothing inside the repository: `--out` refuses a path under the
  working tree.

## Failure and recovery review

Failure is a named exit, not a partial artifact: an unusable or missing backend, a
failed handshake, a failed `web_fetch`, or an unwritable output path all exit non-zero
before the artifact is written. A single failed run does not abort a session that has
already produced runs; the backend report carries the reason and the session marks the
comparison incomplete.

## Migration and compatibility review

None. No schema, response shape, default, or persisted state changes.

## Security review

The probe executes a browser from a caller-supplied absolute path and drives the public
MCP surface. It uses no credential, opens only the fixture URLs named on the command
line, and writes only outside the tree. It is not part of any gate and is not shipped in
a release asset.

## Documentation and operations

`docs/retrieval-quality-extraction-qualification.md` documents the command, the fixture
rationale, the artifact schema, and the caveats (debug build, host dependence, cache
bypass, absent escalation-rate measure). `docs/test-inventory.md` records that the
harness is opt-in and excluded from `check`.

## Deviations

The probe was extended after the milestone's first delivery: backend reports now read
`browser_capabilities.render_executable` for the resolved path, family, and engine
version on `system` backends, record the headed slot, and each run records
`capabilities_after` from a post-fetch `provider_status` call. M002 needs slot identity
in the artifact; M003 needs blocked-subresource counters. The extension is additive and
every artifact cited above was produced after it.

## Known limitations

- Debug build only. No release-build baseline was measured.
- One host, one OS, one architecture. The numbers are host-dependent by construction.
- No Windows support: process-tree RSS has no portable equivalent, so the probe reports
  an unsupported host rather than a number.
- No escalation-rate measurement. `browser_escalated` is recorded per response and
  aggregated nowhere.
- Latency is measured cache-disabled on three public fixtures; no local or authenticated
  page is measured.
- The fetched but unextracted byte volume is not measured; only process-tree RSS and call
  wall time are.

## Unresolved findings

| Severity | Finding | Disposition |
|---|---|---|
| critical | none | — |
| high | none | — |
| medium | The probe records the returned text length, not the text, so a text-projection comparison is a length comparison | Accepted: M003's corpus gate is expressed in the same unit |
| low | `make browser-memory-check` defaults `--backend shell` to a machine-local cache path that a fresh host does not have | Accepted: the target fails closed with a named reason and the documented invocation names both backends explicitly |

## Recommendation

Closed. The harness is reproducible, opt-in, documented, and produced the baseline that
M002 and M003 were judged against.

## Roadmap disposition and registry updates

M001 moves to `closed` in the roadmap status table and the registry implementation row,
each pointing at this record. The subsystem row stays `active` until M002 and M003 close
in the same change set.

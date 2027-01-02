# Harness Integration M002 — One-Command Installer and README Fast Path — Status

Status: closed
Date: 2026-12-18
Milestone: M002 — One-command installer and README fast path
Decision authority: ADR-0031 (accepted 2026-12-18), decision 8
Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`
Candidate: uncommitted working tree above the planning baseline; no commit was created.

## Candidate and changes

All six harness-integration milestones landed in one integrated uncommitted working tree above the baseline. This record covers the installer flags, installer tests, and documentation fast path.

- `packaging/install.sh`: added `--integrate HARNESS` parsing and validation before any download, absolute destination invocation `$destination integrate $INTEGRATE --apply`, integration after `--service` registration, failure message `binary installed at ..., but integration failed for ...; run: ...`, and cargo/fallback path failure propagation.
- `packaging/install.ps1`: added `[string]$Integrate`, bound-parameter validation rejecting empty/leading-dash/whitespace values before temp/network work, service-then-integrate ordering, absolute `& $Destination integrate $Integrate --apply`, and failure message with rerunnable absolute command.
- `packaging/test-install.sh`: deterministic Unix cases for legacy behavior plus integrate success (install directory absent from `PATH`), default no-call, integration failure preserving the binary and exact message, missing/empty/leading-dash/unknown flag rejection before URL download, service-then-integrate order, startup failure preventing integration, and cargo fallback.
- `packaging/test-install.ps1`: static contract checks plus behavioral tests that load the actual `Install-Candidate` function AST and exercise default no-call, integrate success, integration failure preserving the binary and exact rerunnable message, service-then-integrate order, startup failure preventing integrate, and direct validation of empty/leading-dash/missing `-Integrate`.
- `README.md`, `docs/installation.md`, `docs/deployment.md`, `docs/integrations.md`, `packaging/README.md`: one-command examples with `--integrate`/`-Integrate`, order and recovery semantics, and the 27-harness matrix.
- `CHANGELOG.md`: Unreleased Added entry.

## Requirement-to-evidence matrix

| Criterion | Evidence | Outcome |
|---|---|---|
| `install.sh --integrate <harness>` and `install.ps1 -Integrate <harness>` invoke the installed destination binary absolutely with `integrate <harness> --apply` and work with install directory absent from `PATH` | `packaging/install.sh`, `packaging/install.ps1`; `packaging/test-install.sh` integrate-success case asserts `$home_dir/.local/bin/eggsearch integrate claude --apply` while asserting that path is absent from `PATH`; `packaging/test-install.ps1` behavioral `integrate-success` case | pass |
| Integration failure exits nonzero, leaves binary installed, prints rerunnable absolute-path command; default invocation performs no integration | `packaging/test-install.sh` integrate-failure and default-success cases; `packaging/test-install.ps1` `default` and `integrate-failure` cases asserting exact message `Run '<destination> integrate claude --apply' to retry` | pass |
| Existing version/checksum/fallback/service behavior and 16-asset packaging contract unchanged; `make packaging-check` passes | Existing Unix installer assertions retained and passing; `release-targets.txt` and release contract untouched; `./packaging/check-contract.sh` passes | pass |
| Installer tests cover Unix success/failure/default/validation/order and PowerShell counterparts | `bash packaging/test-install.sh` exit 0; `pwsh -NoProfile -File packaging/test-install.ps1` exit 0 printing `PowerShell installer contract checks passed` | pass (with host disclosure below) |
| README and docs show accurate one-command and direct commands only for landed harnesses, document recovery, and match flags | Updated docs list the 27 landed ids and exact `--integrate`/`-Integrate` syntax; no planned-only adapter is advertised | pass |
| Planning consistency, hygiene, and canonical gate pass; closure, roadmap, and registry updated together | Verification table below; closure records, roadmap, and registry updated together | pass |

## Verification on the candidate

| Command | Outcome |
|---|---|
| `bash -n packaging/install.sh` | pass |
| `bash packaging/test-install.sh` | pass: exit 0 |
| `pwsh -NoProfile -File packaging/test-install.ps1` | pass: exit 0, `PowerShell installer contract checks passed` |
| `./packaging/check-contract.sh` | pass |
| `python3 packaging/check-planning-consistency.py` | pass |
| `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` | pass; wrapper recorded `GATE_EXIT: 0` |

## Deviations and design notes

- Unix rejects `--integrate` values starting with `-`, empty values, and missing values before download; PowerShell rejects empty, whitespace-only, and leading-dash bound values before temp-directory or network work.
- Startup registration runs before integration; a startup failure exits nonzero and skips integration while leaving the binary installed.
- The docs matrix advertises all 27 adapters because M003-M006 landed in the same candidate.

## Recommendation

Close this milestone. All acceptance criteria pass on the reviewed working tree, ADR-0031 is accepted, the canonical gate completed with `GATE_EXIT: 0`, and the only outstanding boundary is that the candidate is uncommitted and live-harness probes were not run (fixture-only evidence).

## Limitations

- The PowerShell behavioral tests ran under `pwsh` on Linux using the actual extracted `Install-Candidate` function with a shell mock candidate. The Windows-specific host path (admin check, `ProgramFiles` destination, Windows `.cmd` branch, network download) was not executed on a Windows host. Static contract checks cover the Windows asset mapping, test hooks, and validation path.
- No live release download or live harness probe was used; installer tests are offline and deterministic.
- The working tree is uncommitted above `5691e546526c9837e0e1b141e596f3a1b7cad5de`; no implementation commit SHA exists for this candidate.

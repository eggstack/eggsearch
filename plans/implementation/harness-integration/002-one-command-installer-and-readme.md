# M002 — One-Command Installer and README Fast Path

Status: closed

Date: 2026-12-18

Owner: packaging, installer, and documentation maintainers

Subsystem: harness integration

Planning baseline: `5691e546526c9837e0e1b141e596f3a1b7cad5de` on `release/v0.4.5`, clean working tree

Registered by: 2026-12-18 harness integration research and proposed ADR-0031.

Why proposed: M001 is not closed and ADR-0031 is proposed; this plan becomes handoff-ready only after M001 closes.

## Source roadmap and milestone

`plans/subsystems/harness-integration-roadmap.md` M002.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: seven-target/16-asset release matrix remains exact; `integrate` prints by default and mutates only with `--apply`; never register `target/debug` binaries.
- `plans/001-terminology-and-domain-model.md` §6: installer and distribution contract remain local-binary, single-SKU, checksum-verified, never-elevating.
- `plans/003-planning-process.md` §2.4, §6: bounded handoff and honest closure evidence.

## Applicable ADRs

- `plans/adrs/ADR-0031-harness-integration-adapter-contract.md` (proposed): decision 8 fixes installer integration via the installed destination binary by absolute path and requires the binary to remain installed on integration failure.
- `plans/subsystems/binary-distribution-deployment-roadmap.md`: existing installer/updater/packaging contract; no asset matrix change.

## Primary class

Capability. Users gain a one-command install-plus-integrate path on Unix and PowerShell; the underlying adapter capability is already delivered by M001 (and later M003-M006).

## Objective

1. Add `--integrate <harness>` to `packaging/install.sh` and `-Integrate <harness>` to `packaging/install.ps1`, invoking the installed destination binary by absolute path with `integrate <harness> --apply` after successful install.
2. Preserve all existing installer behavior: version/checksum verification, fallback rules, install directory selection, never elevating, PATH hint, `--service / -Service` behavior, and failure semantics.
3. On integration failure, leave the binary installed and exit nonzero with a clear message and the rerunnable absolute-path command; never imply install failure or integration success.
4. Add deterministic installer tests proving absolute-path invocation with the install directory absent from PATH, success, failure-preserving-binary, default no-call, and flag-validation behavior.
5. Update README and installation/deployment/integration docs with truthful one-command examples for the currently supported harnesses and the direct `integrate` alternative.

## Non-goals

- No adapter implementation, scope/strategy changes, readback changes, or new harness ids; M003-M006 add those rows when their adapters land.
- No automatic detection or `--integrate all`; one harness id per invocation.
- No release asset, workflow, checksum file, updater, or 16-asset assembly change.
- No elevation, package-manager integration, shell profile mutation, or PATH editing.
- No network-dependent installer tests and no change to the default install path when the new flag is omitted.

## Readiness

- Hard dependency: M001 closed (the installed binary must accept `integrate <harness> --apply` generically and preserve the seven ids). Not ready at this baseline.
- Interface contract: ADR-0031 decision 8 and M001's CLI contract are stable once M001 closes.
- Soft dependency: docs matrix rows for M003-M006 harnesses are added by those wave plans; M002 ships rows only for adapters that actually exist.
- The installer and packaging tests must remain deterministic and offline.

## Current implementation evidence at `5691e546526c9837e0e1b141e596f3a1b7cad5de`

- `packaging/install.sh:15` prints `Usage: %s [--version X.Y.Z] [--service]`; `:20-33` parses only `--version` and `--service` and rejects unknown flags.
- `packaging/install.sh:56-58` selects `/usr/local/bin` as root or `$HOME/.local/bin` otherwise. `:137-154` (`install_candidate`) stages, moves the binary to `$INSTALL_DIR/eggsearch`, prints the install path and PATH hint, and optionally runs `"$destination" startup install` with a binary-installed-on-failure message. `:194` and `:248` call `install_candidate` for Cargo fallback and prebuilt paths.
- `packaging/install.ps1:2-5` accepts only `[string]$Version` and `[switch]$Service`. `:39` sets `$Destination = Join-Path $InstallDirectory 'eggsearch.exe'`; `:55-78` installs, prints destination/PATH hint, and optionally invokes `& $Destination startup install` with a binary-installed-on-failure message; `:101` and `:152` call `Install-Candidate`.
- `packaging/test-install.sh` and `packaging/test-install.ps1` exist as deterministic installer harnesses with mock candidate/curl/uname/cargo behavior; they currently cover checksum/version/failure paths but no `integrate` invocation.
- `README.md:19-33` shows the default Unix/Windows install one-liners and checksum/version/fallback note; `:82-87` shows manual `eggsearch integrate list` and `eggsearch integrate claude --transport stdio --apply`.
- `docs/installation.md`, `docs/deployment.md`, `docs/integrations.md`, and `packaging/README.md` hold the operator installation/integration details that must stay consistent with the installer.

## Invariants that cannot regress

- Checksum and version verification remain mandatory before installation; fallback behavior remains unchanged; installer never elevates.
- Default invocation without `--integrate / -Integrate` performs no integrate call and behaves exactly as before.
- The integrate call uses the absolute installed destination path, never a PATH lookup, no shell interpolation, and the harness id is passed as one argv element.
- Installer failure semantics stay truthful: binary installed at destination, nonzero exit, exact rerunnable command; binary is never removed on integration failure.
- Existing `--version`, `--service`, `-Version`, and `-Service` behavior stays compatible; combined flags have a documented order.
- Packaging assets, release inputs, and expected asset counts do not change; no new runtime or script dependency.
- README/docs advertise only harness ids that exist in the current tree; no dead or planned-only harness rows.

## Expected production changes

- `packaging/install.sh`: usage line gains `[--integrate HARNESS]`; flag parser accepts `--integrate` with a nonempty value and errors on missing/empty value; `install_candidate` after successful move and optional startup install invokes `"$destination" integrate "$INTEGRATE" --apply`. On failure, print the binary-installed and integration-failed message with the rerunnable command and return nonzero.
- `packaging/install.ps1`: param gains `[string]$Integrate`; validate nonempty when bound; after successful move and optional startup install, invoke `& $Destination integrate $Integrate --apply`, check `$LASTEXITCODE`, and throw a binary-installed-on-failure message with the rerunnable command.
- `packaging/test-install.sh` and `packaging/test-install.ps1`: extend mock candidate to handle `integrate` argv by recording arguments and configurable exit status; add cases described in Required tests.
- `README.md`: add one-command install-plus-integrate examples and a truthful supported-harness matrix/table for the existing seven, pointing to `eggsearch integrate list` and `docs/integrations.md`; keep direct `integrate` quickstart.
- `docs/installation.md`, `docs/deployment.md`, `docs/integrations.md`, `packaging/README.md`: document flags, order with `--service`, failure recovery, PATH-independent absolute invocation, and harness rows.

## Migration and compatibility

- Additive flags only; existing install commands are unchanged and produce identical behavior when the new flag is absent.
- Release asset count stays 16; no packaging manifest, checksum, release workflow, or updater change. `make packaging-check` must remain green.
- Combined `--service --integrate <harness>` runs startup install first; if startup install fails, integrate is not attempted (consistent with existing startup failure semantics). Document this order.
- PowerShell parameter is named `-Integrate`; no alias that could collide with existing `-Service` or `-Version`.
- If the target harness id is unknown, the installed binary exits nonzero; installer surfaces the failure and leaves the binary installed, which is the same recovery contract as any other integration failure.

## Ordered work packages

1. **WP1 — Unix installer flag and invocation.** Add `--integrate` parsing/usage/validation and the post-install absolute-path invocation in `packaging/install.sh`; preserve `--service` order and error messages. Ensure no PATH dependency and no shell eval of the harness.
2. **WP2 — PowerShell installer flag and invocation.** Add `[string]$Integrate` validation and post-install absolute-path invocation in `packaging/install.ps1`; preserve `$LASTEXITCODE` and existing error semantics; keep the rerunnable command in the thrown message.
3. **WP3 — Installer test extensions.** Extend `packaging/test-install.sh` with fake candidate recording `integrate` argv and exit code; extend `packaging/test-install.ps1` analogously. Cover success, failure preserving binary, PATH exclusion/absolute path, flag validation, no-call default, and combined-service ordering. Keep mocks deterministic and offline.
4. **WP4 — Documentation and README matrix.** Add Unix/PowerShell one-command examples and a truthful supported-harness matrix for currently implemented adapters; document recovery and scope alternatives with `eggsearch integrate <harness> --scope project --apply`. Update installation/deployment/integrations/packaging docs. Keep wave-added rows out until those adapters land.
5. **WP5 — Verification and closure record.** Run installer tests, packaging checks, planning consistency, and canonical gate; write `plans/closure/harness-integration/002-status.md` with requirement-to-evidence matrix, exact commands/results, gate exit, docs/ops evidence, unrun platform notes, and recommendation; update roadmap and registry.

## Failure, timeout, and recovery semantics

- Missing/empty `--integrate` value fails during argument parsing before any download/install.
- Download/checksum/version/install failures keep existing behavior and never reach the integrate step.
- Startup failure with `--service` keeps existing binary-installed message and prevents integrate from running; returns nonzero.
- Integration failure (nonzero exit from installed binary, bounded process failure, unknown harness, unsupported scope/strategy) prints binary-installed + integration-failed message including absolute destination and rerunnable `<destination> integrate <harness> --apply`, returns nonzero, and leaves binary present.
- No integration output is interpreted as success unless exit status is zero; stderr/stdout from the binary may be shown by the installer but is not trusted as structured state.
- No command mutates PATH or shell profiles.

## Required tests

- Unix mock candidate records `integrate` argv; install with `--integrate claude` calls absolute `$INSTALL_DIR/eggsearch integrate claude --apply` even when `$INSTALL_DIR` is absent from PATH.
- Unix integration failure: candidate exits nonzero; installer exits nonzero; binary exists at destination; message names binary installed and rerunnable command.
- Unix default: no `--integrate` means no integrate call recorded; existing install behavior assertions still pass.
- Unix missing/empty `--integrate` fails before download/install; unknown flag still fails.
- Unix combined `--service --integrate claude`: startup install runs before integrate; startup failure prevents integrate call.
- PowerShell tests mirror success, failure-preserving-binary, default no-call, invalid/empty parameter, and combined-service order; run on a PowerShell host or record honestly if unavailable.
- Packaging contract checks (`make packaging-check`) prove no asset/input/expected-asset drift.

## Focused and broad verification

```sh
bash packaging/test-install.sh
```

On a PowerShell host:

```powershell
pwsh -NoProfile -File packaging/test-install.ps1
```

Then:

```sh
./packaging/check-contract.sh
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

The canonical gate must report `GATE_EXIT: 0`. If PowerShell is unavailable in the executing environment, record the PowerShell test as unrun in the closure record rather than claiming it passed.

## Static guards and docs to update

- `packaging/test-install.sh` and `packaging/test-install.ps1`: installer behavior coverage.
- `packaging/check-contract.sh` / existing packaging guards: verify no accidental usage/asset drift; update only if a new machine-checked installer contract is required.
- `README.md`: install one-liners with flags and supported-harness matrix (existing seven at M002; later wave plans append their rows).
- `docs/installation.md`, `docs/deployment.md`, `docs/integrations.md`, `packaging/README.md`: flags, order, recovery, PATH independence.
- `CHANGELOG.md`: append-only entry if release notes are being prepared; do not rewrite history.
- `plans/subsystems/harness-integration-roadmap.md` and `plans/registry.md`: status updates only at closure.

## Acceptance criteria

1. `install.sh --integrate <harness>` and `install.ps1 -Integrate <harness>` invoke the installed destination binary absolutely with `integrate <harness> --apply`; they work when the install directory is not on PATH.
2. Integration failure exits nonzero, leaves the binary installed, and prints the rerunnable absolute-path command; default invocation without the flag performs no integration.
3. Existing version/checksum/fallback/service behavior and the 16-asset packaging contract are unchanged; `make packaging-check` passes.
4. Installer tests cover Unix success/failure/default/validation/order and PowerShell counterparts (or honestly record PowerShell unrun with evidence).
5. README and docs show accurate one-command and direct commands for only landed harnesses, document recovery, and match the actual flag names; no planned-only harness rows are advertised.
6. Planning consistency, hygiene, and `RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check` pass with `GATE_EXIT: 0`; closure record, roadmap, and registry updated together.

## Stop conditions

- Stop if M001 is not closed or the generic `integrate <harness>` CLI contract is not available; do not hardcode seven installer branches as a workaround.
- Stop if installer changes require changing the release asset matrix, workflow, or checksum protocol; return to planning.
- Stop if a test would require network access or a real release download; use existing mocks.
- Do not claim PowerShell verification from Unix-only execution; record unrun honestly.
- Do not advertise harnesses not present in the source tree.

## Required closure evidence

- `plans/closure/harness-integration/002-status.md` with implementation commits, requirement-to-evidence matrix, exact installer test commands/results, PowerShell host/result or unrun disclosure, packaging-check result, canonical gate `GATE_EXIT: 0`, docs/ops evidence, known limitations, and recommendation.
- Updated roadmap M002 row and registry status/closure link when closed.
- No live harness probe required for this milestone; fixture installer tests are sufficient and any optional live record stays outside the repo.

## Handoff notes

This plan is proposed and not yet handoff-ready. After M001 closes, implement only the installer flag, tests, and docs described here; do not add adapters or change scope/strategy/readback behavior. Keep the absolute destination invocation and the binary-installed-on-failure contract exact. Verify both Unix and PowerShell test paths where hosts exist and disclose any host gap.

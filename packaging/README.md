# Release packaging

eggsearch publishes default-feature executables as GitHub Release assets. The
release tag is the version namespace; executable names do not contain a
version. Each executable has an adjacent SHA-256 file in the standard
`digest  filename` format.

The public target contract is in `release-targets.txt` and is mirrored in the
workflow and installers. `install.sh` and `install.ps1` are attached to each
draft release as reviewed source bytes. `check-egress-qualify-contract.sh`
holds the non-default `egress` compile lane to exact set equality with the
same contract.

`release-smoke.sh` and `release-smoke.ps1` verify version/help startup and a
keyless MCP initialize plus `tools/list` handshake against a built or installed
binary. The exact-SHA candidate qualification runs the Windows PowerShell
installer and `release-smoke.ps1` wrappers in addition to the standard consumer
validators; the release producer runs per-target `--version` qualification and
consumer validation without running MCP protocol smoke.

The installers never elevate. They install to `/usr/local/bin` or
`%ProgramFiles%\\Eggsearch` when already privileged, and otherwise use
`$HOME/.local/bin` or `%LOCALAPPDATA%\\Eggsearch`. Cargo compilation is only a
fallback for unsupported targets or a confirmed 404 for the exact binary.

Pass `--service` to `install.sh` or `-Service` to `install.ps1` only when a
persistent service is wanted. The script delegates to the installed binary's
`startup install` command. Manager templates are embedded in that binary and
mirrored in `packaging/systemd/`, `packaging/launchd/`, and
`packaging/windows/`; the scripts contain no service-manager logic and never
invoke elevation.

Pass `--integrate HARNESS` to `install.sh` or `-Integrate HARNESS` to
`install.ps1` to register one harness after installation. Both scripts invoke
the installed destination binary by absolute path as
`<destination> integrate <harness> --apply`, never through `PATH`. Without the
flag no integration runs. Invalid empty or leading-dash harness values fail
before any download; with `--service`/`-Service`, startup registration runs
first and prevents integration when it fails. Integration failure leaves the
verified binary installed, exits nonzero, and prints the rerunnable
absolute-path command. `packaging/test-install.sh` (Unix) and
`packaging/test-install.ps1` (PowerShell host; contract checks plus behavioral
`Install-Candidate` coverage) exercise these semantics.

After binary installation, `eggsearch integrate list` reports the available
client adapters in the read-only registry inventory. `eggsearch integrate
<harness>` renders a registration without mutation; `--apply` is required for
native CLI or strict JSON changes, and scope defaults to `user` with explicit
`--scope project` resolving from the current directory. Reports keep server
verification separate from harness readback (`not_run`, `confirmed`,
`unavailable`, or `mismatch`). The integration layer uses the same stdio command
and loopback HTTP endpoint as the release smoke and startup runtime.

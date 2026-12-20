# Release Process

Release cadence is manual and maintainer-controlled. GitHub Actions does not
publish eggsearch or publish a GitHub Release automatically. The crate is
published directly to crates.io with `cargo publish`; the binary workflow then
assembles a draft GitHub Release after all target artifacts qualify.

`v0.4.5` is the latest published binary release, published on 2026-11-30. Its
binaries include PDF extraction, browser rendering, and container-document
extraction by default.

The separate Python distribution `eggsearch==0.4.5` was published to PyPI on
2026-11-30; it does not represent a new binary release. The first Python
publication, `eggsearch==0.4.4`, was published on 2026-10-28 with PDF extraction
only. Corrections after a crates.io publication require a new version, a
changelog entry, and full re-qualification.

The current Python wheel compiles PDF extraction, browser rendering, and
container-document extraction, matching the CLI binaries built from the same
source. Browser rendering relies on a system Chrome or Chromium at runtime and
never bundles one; a host without one still installs, imports, searches, and
fetches.

## Preparation

1. Ensure intended changes are on `main`.
2. Choose the next SemVer version.
3. Update `Cargo.toml`, `bindings/python/Cargo.toml` (including its exact
   `eggsearch` dependency), and `bindings/python/pyproject.toml`.
4. Refresh `Cargo.lock` and `bindings/python/Cargo.lock`.
5. Update `CHANGELOG.md`.
6. Commit the release preparation.
7. Ensure the working tree is clean.

## Verification

```bash
make release-check
```

This runs the full routine gate (formatting, clippy, no-default-features compile
check, feature-off parity, all-features deterministic tests, repository hygiene,
dependency policy, and packaging checks), plus release-candidate validation,
catalog freshness, documentation build, release compilation, and
`cargo publish --dry-run --locked`. The publish dry-run requires a clean working
tree; commit or stash changes before running this step.

`.github/workflows/qualify-eggpack-candidate.yml` provides a separate,
non-publishing hosted qualification for an exact 40-character commit SHA. It
reuses the current Eggpack producer's seven target builds, qualification,
consumer validators, required gate, and aggregate. It creates only
run-scoped qualification artifacts and does not stage a draft, create a tag,
or publish a crate. The workflow must be available on the default branch
before it can be dispatched; inspect its run and all seven target results
before publication. The candidate qualifier additionally records Linux and
Windows footprint measurements and runs the Windows PowerShell installer and
release-smoke wrappers; these qualification extras are not part of release
staging.

The generated `.github/workflows/release-eggpack.yml` remains the release
producer. It accepts an exact existing tag and stages the exact 19-asset draft.
The candidate must be a clean, pushed commit, and the tag must resolve to that
same commit. Do not dispatch the release producer until the matching crate
version is visible on crates.io. See `architecture/packaging.md` for the live
producer contract.

## Python package publication

The native Python distribution has its own release path and does not use root
Rust tags, crates.io publication, Eggpack, or the 19-asset binary inventory.
The controlling workstream is `plans/subsystems/python-pypi-distribution-roadmap.md`.
The first publication completed on 2026-10-28 as `eggsearch==0.4.4` from
qualified source `1135608af5d625cd72db6704adf3bcabd1a58ab1`. Publication run
`40742653291` verified the exact source and wheelhouse, published through
Trusted Publishing, and passed public binary-only installs on five native
platform families plus emulated ARMv7. See
`plans/closure/python-pypi-distribution/003-status.md` for the inventory and
evidence.

The current release `eggsearch==0.4.5` was published to PyPI on 2026-11-30 with
six wheels (macOS x86_64 and arm64, manylinux x86_64, aarch64, and armv7l,
Windows amd64) plus the source distribution. It carries PDF extraction, browser
rendering, and container-document extraction by default.

For future Python releases, configure the PyPI Trusted Publisher for owner
`eggstack`, repository `eggsearch`, workflow `release-python-pypi.yml`, and
pre-create the GitHub environment `pypi`. The workflow takes the exact candidate
SHA, successful Python qualification run ID, and synchronized package version.
It verifies the environment exists, checks the qualified source and artifact
inventory, then publishes with OIDC. Explicit workflow dispatch is the release
action; a required environment reviewer is not configured.

PyPI's long description is embedded from `bindings/python/PYTHON_README.md`,
which mirrors the root `README.md`. Updating that source changes the description
on the next version upload; an existing PyPI release cannot be overwritten.

The wheel compiles the same feature set as the binary assets:
`bindings/python/Cargo.toml` sets `default-features = false` and
`features = ["pdf", "browser", "documents"]`, so the Python distribution carries
PDF extraction, browser rendering, and container-document extraction. `egress`
is compiled into neither the released binaries nor the wheel. This parity
changes no binary asset name or count.

Public install instructions are in `README.md` and `docs/python-library.md`.
The published aarch64 wheel has passed native smoke and benchmarking; results
are recorded in `plans/closure/python-pypi-distribution/004-status.md`. ARMv7
support remains experimental until physical 32-bit board evidence is gathered.
Physical SBC measurements happen after publication and do not block a future
Python release unless they reveal a compatibility defect.

## Publication and binary release

```bash
cargo publish --locked
```

Once crates.io accepts a version, that version cannot be overwritten. Any
correction requires a new version bump and another changelog entry.

After the exact crate version is visible on crates.io:

```bash
git tag vX.Y.Z
git push origin vX.Y.Z
```

The generated `.github/workflows/release-eggpack.yml` (`Eggpack candidate builds`)
accepts the exact existing `release_tag`, checks out that tag, and runs the
pinned Eggpack plan: preflight, release identity resolution, seven target
builds, seven qualification jobs, seven consumer validations, a required gate,
aggregate, and draft staging. Builds use default features for the seven targets
in [installation.md](installation.md), so every published binary includes PDF
extraction, browser rendering, and container-document extraction; `egress` is
never in a release asset. Linux GNU builds keep a glibc 2.17 floor, and macOS
artifacts are unsigned. Consumer validation runs
`packaging/validate-release-binary.py` (`--version`, `--help`, and the glibc
ceiling for ELF candidates) on six targets; ARMv7 runs
`packaging/validate-armv7-candidate.py` to prove the 32-bit ELF, glibc floor,
version, and help under its pinned runtime. Aggregate verifies all seven target
results and finalizes the 19-asset release root and `release-manifest.json`.
The stage job verifies the exact-tag source, prepares the payload from the
finalized root and manifest, and stages the draft through Eggpack without
creating a tag or publishing the release. Eggpack's draft policy refuses
published or immutable releases, clobbering, differing existing assets, or
unexpected asset inventories. The generated workflow does not create GitHub
attestations; `Release provenance` does that separately while the release
remains a draft.

Every external GitHub Action in `.github/workflows/` is pinned to its full
40-character commit SHA. Keep the upstream version in the adjacent YAML
comment; when upgrading, review the intended upstream release and source at
that commit, update the SHA and version comment together, then run
`python3 packaging/check-workflow-pins.py`. `make check` enforces this policy.

`Release provenance` creates GitHub artifact attestations for all seven
executable assets, both public installers (`install.sh`, `install.ps1`), and
both generated exact installers (`install-exact.sh`, `install-exact.ps1`). It
runs separately after the draft is staged, verifies the draft is unpublished,
checks out the tag commit, downloads the exact 19-asset inventory read-only,
and runs `packaging/verify-staged-release.py` to check digests, checksums,
manifest fields, and wrappers before attesting. The job's `contents: write`
scope exists only so GitHub returns draft release metadata for GET requests;
the job never mutates release state, and the Eggpack-generated build and stage
jobs never request OIDC or attestation write permissions. Attestations bind
artifact digests to the GitHub repository, workflow, and candidate commit; they
do not assert that software is vulnerability-free. SHA-256 checksum files
continue to support download integrity checks and the existing updater
contract. To verify a downloaded asset with GitHub CLI, run
`gh attestation verify <asset-path> --repo eggstack/eggsearch` and inspect the
reported source repository, workflow, and commit.

Repository release immutability is enabled for future releases. The workflow
assembles and verifies all 19 assets on a draft first; a maintainer reviews
and manually publishes that draft only after checking the asset set and
attestation. Published immutable releases cannot have their tag or assets
replaced.

The current Eggpack release sequence is:

```text
make release-check on a clean, pushed candidate commit
Eggpack exact-SHA candidate qualification: dispatch candidate_sha=<full commit SHA>
inspect all seven target, consumer, and aggregate results; confirm no release state changed
cargo publish --locked
confirm the exact version is visible on crates.io
git tag vX.Y.Z at the candidate commit && git push origin vX.Y.Z
Eggpack candidate builds: dispatch release_tag=vX.Y.Z
Release provenance: dispatch release_tag=vX.Y.Z (after the draft is staged)
inspect the 19-asset draft and publish it manually
run external Unix and Windows installer smoke against the published assets
```

`Release provenance` additionally proves, without mutating anything, that the
staged draft holds exactly the 19 expected files with digests and sizes
matching GitHub's own report, that all seven binary/checksum pairs verify, and
that `release-manifest.json` declares the same tag, source revision, and target
inventory.

Publishing stays manual. The candidate qualifier, release producer, and
provenance workflow do not publish the crate or GitHub Release: crates.io is
first, the draft is second, and a human performs the final publish. A tag whose
crate version is not yet visible on crates.io must not be dispatched. Publish
the crate first.

`Release provenance` must run **while the release is still a draft**: its guard
rejects an already-published release, so the ordering above is not advisory.
That guard also means the job needs a push-scoped token. GitHub answers
`GET /releases/tags/{tag}` with 404 for a draft unless the token carries push
access, so a read-scoped token fails closed with `release not found` even when
the draft exists. The job therefore requests `contents: write` while issuing
only GET requests; `packaging/check-contract.sh` enforces that it stays a
non-writer by rejecting any mutating release command and by requiring the write
scope to remain job-scoped rather than workflow-wide.

Installers never elevate and only use Cargo for unsupported targets or a
confirmed HTTP 404 for the exact binary. They fail closed on all other download,
integrity, identity, or version errors. The release smoke still starts `mcp
serve` in the foreground and requests its bounded graceful shutdown; service
registration is exercised separately through the CLI manager paths.

The installed `eggsearch update` command consumes this same seven-target asset
contract. crates.io `crate.max_stable_version` is its version authority; it then
requests only the matching `vX.Y.Z` release asset and checksum, verifies the
candidate, and replaces the currently running executable. Exact asset 404 or an
unsupported host may use an isolated exact-version Cargo build. Other network or
integrity failures never fall back to compilation. A normal update restarts
only a previously healthy registered persistent service; stdio-only and
stopped services remain untouched. See [Managed service](service.md).

The deployment closure also validates the 27-harness adapter registry:
`eggsearch integrate list`, rendered stdio/HTTP forms across the full matrix,
scope and strategy selection, honest readback, and print-only boundaries.
Applied paths verify MCP initialize and `tools/list`; strict JSON edits are
atomic and backup-preserving. Official MCP Registry metadata is
deferred until its package schema can represent the complete multi-architecture
release contract without implying unsupported remote authentication.

## Routine verification

The daily developer command is:

```bash
make check
```

This runs formatting, clippy, feature compilation, the deterministic
test suite, repository hygiene, and packaging contract checks. It does
not require a clean tree and does not build release artifacts.

## Where the release gate is defined

| Location | Purpose |
|----------|---------|
| `Makefile` / `make check` | Routine deterministic local gate |
| GitHub Actions / `make ci` | Remote repetition of routine gate |
| `Makefile` / `make release-check` | Local packaging gate |
| `cargo publish --locked` | Explicit maintainer publication |
| `.github/workflows/qualify-eggpack-candidate.yml` | Hosted exact-SHA candidate qualification; no tag or release writes |
| `release/eggpack/` + `.github/workflows/release-eggpack.yml` | Eggpack producer authority and the generated release workflow (build, qualify, validate, aggregate, draft staging) |
| `.github/workflows/release-drift.yml` | `eggpack ci check` drift guard on every push and pull request |
| `.github/workflows/release-provenance.yml` | Read-only verification of the staged draft plus artifact attestation |

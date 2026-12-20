# Release Checklist

Short operational checklist. The authoritative release process lives in
[`docs/release.md`](release.md).

## Pre-release

- [ ] All intended changes are on `main`
- [ ] Version bumped in `Cargo.toml`
- [ ] Python manifests and lockfiles synchronized (`bindings/python/Cargo.toml`,
  its exact `eggsearch` dependency, `bindings/python/pyproject.toml`, and both
  lockfiles)
- [ ] `CHANGELOG.md` updated
- [ ] `make release-check` passes from a clean tree
- [ ] `make packaging-check` passes
- [ ] Push the exact candidate commit and dispatch `.github/workflows/qualify-eggpack-candidate.yml` with `candidate_sha=<full 40-character commit SHA>`
- [ ] Inspect all seven target, consumer, and aggregate qualification results; confirm no release state changed; record `QUALIFIED_SHA`

## Publication

- [ ] `cargo publish --locked`
- [ ] Verify crates.io listing at <https://crates.io/crates/eggsearch>
- [ ] Verify the exact version is visible on crates.io before tagging
- [ ] `git tag vX.Y.Z` at the candidate commit and `git push origin vX.Y.Z`
- [ ] Confirm `git rev-parse vX.Y.Z^{commit}` equals `QUALIFIED_SHA`
- [ ] Dispatch `.github/workflows/release-eggpack.yml` (`Eggpack candidate builds`) with `release_tag=vX.Y.Z`

## Post-publication

- [ ] After the draft is staged, dispatch `.github/workflows/release-provenance.yml` with `release_tag=vX.Y.Z`
- [ ] Confirm the draft has exactly 19 assets and provenance attestations cover the seven binaries, `install.sh`, `install.ps1`, `install-exact.sh`, and `install-exact.ps1`
- [ ] Review binary checksums and publish the draft release manually
- [ ] Verify the published release has exactly 19 assets (7 executables, 7 `.sha256` sidecars, `install.sh`, `install.ps1`, `release-manifest.json`, `install-exact.sh`, `install-exact.ps1`) and run external Unix/Windows installer smoke

## Initial Python package publication — completed 2026-10-28

- [x] Confirm M001 and M002 exact-SHA qualification and root CI are green for `1135608af5d625cd72db6704adf3bcabd1a58ab1`
- [x] Configure PyPI Trusted Publishing for `eggstack/eggsearch`, workflow `release-python-pypi.yml`, environment `pypi`
- [x] Create GitHub environment `pypi` before dispatching; no required reviewer was configured per maintainer direction
- [x] Dispatch run `40742653291` with the qualified SHA, Python qualification run `40729011504`, and version `0.4.4`
- [x] Confirm public binary-only installs on five native platforms and emulated ARMv7; see `plans/closure/python-pypi-distribution/003-status.md`
- [x] Run M004 installed-wheel smoke and benchmark on native aarch64; see `plans/closure/python-pypi-distribution/004-status.md`
- [ ] Run a physical ARMv7 32-bit benchmark; maintainer deferred this line, so ARMv7 stays experimental

## Future Python package publications

- [ ] Qualify the exact candidate source and verify a synchronized, unused Python version
- [ ] Confirm PyPI Trusted Publishing and the pre-created GitHub `pypi` environment remain configured
- [ ] Dispatch `.github/workflows/release-python-pypi.yml` with the exact SHA, successful qualification run ID, and version
- [ ] Confirm public binary-only installs and record the release evidence before announcing availability

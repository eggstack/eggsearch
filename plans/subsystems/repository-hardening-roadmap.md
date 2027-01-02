# Repository Security, Supply-Chain, and Maintenance Hardening Roadmap

Status: active; M001/M002/M007/M008/M009/M010/M011 closed, M006 superseded by ADR-0014, M012, M013, M014, M015, and M016 closed, M017, M018, M019, M020, M021, and M022 closed

Planning baseline: `c49c600b76e690bb1bc52f641554cca6bf79f36f`

Long-term references:

- `plans/000-long-term-specification.md#4` — trust and safety bounds.
- `plans/000-long-term-specification.md#6` — distribution and operations.
- `plans/000-long-term-specification.md#9` — verification gates.
- `plans/002-long-term-roadmap.md`.

Related ADRs:

- `plans/adrs/ADR-0002-eggfetch-transport-ownership.md`.
- `plans/adrs/ADR-0003-outcome-b-optional-outbound-routing.md`.

## 1. Purpose and ownership boundary

Close current dependency, CI/release supply-chain, process-execution, unsafe-code,
and security-sensitive maintenance gaps without changing eggsearch's ten-tool MCP
surface, CLI capability, provider coverage, fetch semantics, or CodeGG contract.

This workstream owns the repository-level policy and implementation seams around:

- Cargo dependency security and dependency-policy enforcement;
- GitHub Actions and release provenance;
- the remaining transitive `reqwest` graph and eggfetch transport ownership;
- external process execution, output bounds, timeout/kill behavior, and the small
  Unix unsafe boundary required for process groups/sessions;
- decomposition of security-sensitive high-density modules where change locality
  is itself an auditability risk.

It does not own search ranking, provider semantics, dependency-evidence meaning,
MCP request/response schemas, or new network capabilities.

## 2. Work classification

### Invariants

- The ten MCP tools and their wire contracts remain unchanged.
- Outbound HTTP owned by eggsearch uses `eggfetch-core`; no new eggsearch-local
  reqwest client/facade is permitted.
- Dynamic web fetch SSRF, redirect, resolved-address pinning, body limits, timeout,
  sanitation, and cache semantics do not weaken.
- Existing optional browser, PDF, and egress capabilities remain available.
- External process execution never introduces shell interpolation.
- Unsafe code is confined to a documented platform helper where no safe equivalent
  provides the required session/process-group behavior.
- Historical closure evidence for the earlier transport, maintenance, distribution,
  and tool-surface workstreams remains intact.

### Infrastructure

- Automated dependency advisory/license/source policy.
- Immutable/pinned CI action references and release provenance attestations.
- Shared bounded process-execution primitive.
- Static guards preventing reintroduction of retired dependency/process patterns.

### Polish / maintenance

- Security-sensitive module decomposition with stable module/API seams.
- Documentation and ownership maps reconciled with the landed implementation.

## 3. Non-goals

- New providers or MCP tools.
- Non-loopback MCP exposure or authentication redesign.
- Replacing eggfetch with another HTTP stack.
- Removing browser/PDF/egress functionality to make dependency graphs smaller.
- A permanent eggsearch-private chromiumoxide fork without a separate explicit
  architecture decision.
- Rewriting rmcp or chromiumoxide protocol implementations locally.
- Requiring a second release SKU.
- Turning dependency warnings into blanket deny rules without classifying current
  unavoidable transitive dependencies.

## 4. Current state at the planning baseline

### Dependency security

`Cargo.lock` resolves:

- `quick-xml 0.38.4`. RUSTSEC-2026-0194 affects the default checked
  `BytesStart::attributes()` path and is fixed in `>=0.41.0`. Eggsearch's
  `.csproj` parser iterates that path in
  `src/meta/dependency_parse/dotnet.rs`, so the advisory is reachable on
  attacker-controlled dependency evidence.
- `rustls 0.23.43`. RUSTSEC-2026-0285 affects
  `>=0.23.13,<0.23.45`. The production graph reaches rustls through
  `eggfetch-core` / `hyper-rustls`.
- `ttf-parser 0.25.1` through optional `lopdf`. RUSTSEC-2026-0192 marks the
  crate unmaintained and provides no patched ttf-parser release. This is a
  maintenance finding, not justification to regress PDF capability.

The lock already contains patched versions for other recently relevant notices
reviewed during planning (for example `h2 0.4.19`, `anyhow 1.0.104`,
`lru 0.18.2`).

Routine CI runs fmt, clippy, feature checks, tests, repository hygiene, and
packaging checks, but there is no RustSec/license/source policy gate.

### CI and release supply chain

Workflows use movable action tags such as `actions/checkout@v4`,
`actions/upload-artifact@v4`, `dtolnay/rust-toolchain@stable`,
`mlugg/setup-zig@v2`, and `docker/setup-qemu-action@v3`.
The release assembly job correctly narrows write permission to the job that
publishes assets, but release artifacts have no GitHub artifact attestation.
The existing release workflow already follows the useful draft -> assemble ->
manual publish shape required for a clean immutable-release transition.

### Remaining reqwest graph

Eggsearch has no direct reqwest dependency. `Cargo.lock` contains one reqwest
package (`0.13.4`) and two direct reverse dependencies:

1. `rmcp 3.2.0`, because Cargo enables
   `transport-streamable-http-client-reqwest`;
2. `chromiumoxide 0.9.1`, which declares reqwest unconditionally even when
   eggsearch selects `default-features = false`.

`src/integrations/common.rs::verify_http()` already uses eggfetch for the
health request, then switches to rmcp's reqwest-backed
`StreamableHttpClientTransport` for MCP initialization and `tools/list`.
rmcp 3.2.0 also offers a transport-agnostic Streamable HTTP client seam, but a
custom backend must correctly implement SSE parsing, cancellation, and raw
event-size bounds. For eggsearch's local registration verification, retaining a
general streaming HTTP client is unnecessary: the repository already exercises
the HTTP MCP protocol directly with eggfetch in `tests/mcp_http.rs`.

Chromiumoxide is different. Current upstream source uses reqwest only for the
HTTP(S) `Browser::connect()` discovery probe that resolves
`/json/version`; eggsearch's browser lifecycle uses `Browser::launch()`.
The dependency remains in the graph solely because chromiumoxide does not make
that HTTP-discovery dependency optional.

### Process and unsafe boundary

`src/meta/local_inventory_cache.rs` has a mature bounded command runner with
concurrent stdout/stderr draining, output caps, deadlines, and process-group
termination. `src/startup.rs` still has separate `.output()` /
`.status()` helpers, including unbounded captured output for `crontab -l`
and generic command probes.

Both startup and local git execution contain their own Unix
`CommandExt::pre_exec` + `libc::setsid()` unsafe blocks. The behavior is
legitimate, but duplicated unsafe process-session setup increases maintenance
and review risk.

## 5. Research basis

Primary current references used to form this roadmap:

- RUSTSEC-2026-0194:
  https://rustsec.org/advisories/RUSTSEC-2026-0194.html
- RUSTSEC-2026-0285:
  https://rustsec.org/advisories/RUSTSEC-2026-0285.html
- RUSTSEC-2026-0192:
  https://rustsec.org/advisories/RUSTSEC-2026-0192
- GitHub Actions secure-use guidance (full-SHA action pinning):
  https://docs.github.com/en/actions/reference/security/secure-use
- GitHub artifact attestations:
  https://docs.github.com/en/actions/concepts/security/artifact-attestations
- GitHub immutable releases:
  https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases
- rmcp 3.2.0 feature inventory:
  https://docs.rs/crate/rmcp/3.2.0
- rmcp generic Streamable HTTP client seam:
  https://docs.rs/rmcp/latest/rmcp/transport/streamable_http_client/trait.StreamableHttpClient.html
- chromiumoxide upstream:
  https://github.com/mattsse/chromiumoxide

## 6. Target architecture

The intended end state is:

```text
Cargo manifest/lock
    |
    +--> cargo-deny / RustSec / source-license policy ------> CI fail closed
    |
GitHub Actions
    |
    +--> full-SHA action references
    +--> least-privilege publish job
    +--> provenance attestations
    +--> immutable future releases
    |
eggsearch HTTP
    |
    +--> eggfetch-core --------------------> providers/fetch/update/probes
    +--> rmcp server transport ------------> server-side MCP only
    +--> rmcp child-process client --------> stdio integration verification
    `--> no rmcp reqwest HTTP client
             |
             `--> chromiumoxide is the only temporary reqwest residue
                       |
                       `--> removed after upstream optional HTTP discovery
    |
process execution
    |
    +--> one bounded runner
    +--> one process-session/group helper
    +--> one narrow documented unsafe location
    `--> static guards prevent bypass
```

## 7. Dependency graph

```text
M001 dependency remediation + policy gate ---------+
                                                    |
M002 CI/release supply-chain provenance ------------+---- can proceed in parallel
                                                    |
M003 rmcp HTTP verification on eggfetch ------------+
                                                    |
M004 process execution + unsafe boundary -----------+----> M005 forge safety decomposition
                                                          (hard dependency on M004 only)

M003 closed + chromiumoxide upstream optionalization/release
        |
        `-----------------------------------------------> M006 zero-reqwest closure
                                                           (external hard blocker)
```

M001-M004 have no hard dependency on one another. They should still land as
separate commits/candidates so a dependency update, workflow hardening,
transport-feature change, and process refactor remain independently reviewable.

## 8. Milestones

Current milestone state: M001/M007 are closed by M010 after reconciling the first scheduled dependency-security run `38290328560`. M002 is closed by M009 after reconciling the recorded first tagged-release provenance and immutable-release evidence. M003 remains closed. M004 remains closed through M007. M005 remains closed. M006 is superseded by ADR-0014: the chromiumoxide `reqwest` edge is accepted by decision and bounded by the dependency-shape guard, so the zero-reqwest objective is deferred rather than achieved. M011 is closed at `99316f31caf37ad2165cd5e822316942faf20c6f`; closure is recorded in `plans/closure/repository-hardening/011-status.md`. Original closure records remain historical evidence; M007 is the corrective control point. The 2026-12-09 canonical-gate review registered M012 against `1fc4784`: the repository's Markdown-fragment guard walks the working tree rather than the tracked file set, so it inspects gitignored vendored trees and fails on a third-party README's own broken in-file anchors, while the sibling hygiene guard enumerates `git ls-files` and sees tracked files only.

| Milestone | Current status | Control point |
|---|---|---|
| M001 dependency security/policy | closed via M007/M010 | `plans/closure/repository-hardening/001-status.md` + `plans/closure/repository-hardening/010-status.md` |
| M002 release provenance | closed by M009 | `plans/closure/repository-hardening/002-status.md` + `plans/closure/repository-hardening/009-status.md` |
| M003 rmcp HTTP verification on eggfetch | closed | `plans/closure/repository-hardening/003-status.md` |
| M004 process/unsafe boundary | closed through M007 once repository-wide guards pass | `plans/closure/repository-hardening/004-status.md` + M007 |
| M005 forge safety decomposition | closed | `plans/closure/repository-hardening/005-status.md` |
| M006 full zero-reqwest closure | superseded by ADR-0014 | `plans/closure/repository-hardening/006-status.md` + `plans/adrs/ADR-0014-browser-artifact-availability-and-render-bounds.md` |
| M007 closure evidence + process ratchet corrective | closed by M010 | `plans/archive/implementation/repository-hardening/007-corrective-closure-evidence-and-process-ratchet.md` + `plans/closure/repository-hardening/007-status.md` |
| M008 Windows startup/release portability corrective | closed | `plans/archive/implementation/repository-hardening/008-windows-startup-cross-target-portability-corrective.md` |
| M009 first tagged-release provenance reconciliation | closed | `plans/closure/repository-hardening/009-status.md` |
| M010 scheduled dependency-security evidence reconciliation | closed | `plans/closure/repository-hardening/010-status.md` |
| M011 macOS symlink containment and test portability corrective | closed | `plans/archive/implementation/repository-hardening/011-macos-symlink-containment-and-test-portability.md`; closure `plans/closure/repository-hardening/011-status.md`; exact candidate `99316f31caf37ad2165cd5e822316942faf20c6f`; also discharges deterministic retrieval M006 closure condition |
| M012 repository Markdown-fragment guard scope | closed | `plans/implementation/repository-hardening/012-repository-markdown-fragment-guard-scope.md`; closure: `plans/closure/repository-hardening/012-status.md` |
| M013 comment hygiene, planning-artifact removal, and test-boilerplate consolidation | closed | `plans/implementation/repository-hardening/013-comment-hygiene-and-test-boilerplate-consolidation.md`; closure: `plans/closure/repository-hardening/013-status.md` |
| M014 residual comment hygiene, planning-artifact removal, and test-harness consolidation | closed | `plans/implementation/repository-hardening/014-residual-comment-hygiene-and-test-harness-consolidation.md`; closure: `plans/closure/repository-hardening/014-status.md` |
| M016 packaging and release-tooling comment sweep | closed | `plans/implementation/repository-hardening/016-packaging-and-release-tooling-comment-sweep.md`; closure: `plans/closure/repository-hardening/016-status.md` |
| M015 no-mock build parity and curated-minimal inline comments | closed | `plans/implementation/repository-hardening/015-no-mock-build-parity-and-curated-comment-minimisation.md`; closure: `plans/closure/repository-hardening/015-status.md` |

### M001 — Dependency remediation and enforceable dependency policy

Primary class: infrastructure + security invariant.

Patch the reachable quick-xml and rustls advisories, establish a checked-in
dependency policy, add advisory/license/source checks to CI, and make
exception/expiry handling explicit.

Implementation plan:
`plans/archive/implementation/repository-hardening/001-dependency-security-and-policy-gate.md`.

### M002 — CI and release supply-chain provenance

Primary class: infrastructure.

Pin every external GitHub Action to an immutable full commit SHA, enforce that
shape mechanically, add release artifact provenance attestations without
changing the 16 release-asset contract, and operationalize immutable future
releases.

Implementation plan:
`plans/archive/implementation/repository-hardening/002-ci-release-supply-chain-provenance.md`.

### M003 — Retire rmcp's reqwest HTTP client in favor of eggfetch

Primary class: infrastructure + maintenance.

Move `integrate --apply --transport http` verification onto eggfetch-backed
bounded MCP requests and remove the rmcp reqwest Streamable HTTP feature while
retaining rmcp's client/child-process feature for stdio verification.

Implementation plan:
`plans/archive/implementation/repository-hardening/003-rmcp-http-verification-on-eggfetch.md`.

### M004 — Bounded process execution and unsafe-boundary consolidation

Primary class: infrastructure + security invariant.

Extract the existing robust git runner mechanics into a shared process owner,
migrate startup/process probes to bounded deadlines/output, and consolidate
Unix session/process-group setup into one narrowly allowed unsafe seam.

Implementation plan:
`plans/archive/implementation/repository-hardening/004-process-and-unsafe-boundary-hardening.md`.

### M005 — Forge safety ownership decomposition

Primary class: maintenance.

After M004 reduces cross-cutting process ownership, decompose
`meta/forge_adapter` so URL/address/SSRF/read-budget policy has one small
auditable owner and host-specific request/tree mechanics cannot silently fork
that policy.

Implementation plan:
`plans/archive/implementation/repository-hardening/005-forge-safety-maintenance-decomposition.md`.

### M006 — Full zero-reqwest dependency-graph closure

Primary class: maintenance + dependency footprint.

Blocked until chromiumoxide exposes an upstream release in which the HTTP
DevTools discovery dependency is optional (or an equivalently clean upstream
client-injection seam exists). Adopt that release with HTTP discovery disabled
for eggsearch's launch-only browser use, then prove `reqwest` is absent from
the all-features graph.

**Superseded 2026-11-14 by ADR-0014.** The default artifact decision accepts the
chromiumoxide `reqwest` edge in both the default and all-features graphs, with
`src/` still reqwest-free, no direct dependency, and the reverse-dependency set
restricted to chromiumoxide by `packaging/check-http-dependency-shape.py`. Do not
start this milestone; if an upstream release later makes HTTP discovery optional,
removing the edge is an optimization under ADR-0014, not a reopening of this
objective. The blocked closure record remains historical evidence.

Implementation plan:
`plans/archive/implementation/repository-hardening/006-chromiumoxide-zero-reqwest-closure.md`.

### M007 — Corrective closure evidence and repository-wide process ratchet

Primary class: invariant + infrastructure corrective.

Preserve the landed hardening implementation while correcting M001's missing
scheduled-workflow evidence, extending M004's process/unsafe guard to every
production Rust source, and reconciling roadmap/registry closure state. Full
closure has one operational dependency: a successful dependency-security run
whose GitHub Actions event is `schedule`.

Implementation plan:
`plans/archive/implementation/repository-hardening/007-corrective-closure-evidence-and-process-ratchet.md`.

### M008 — Windows startup and cross-target release portability corrective

Primary class: invariant + infrastructure corrective.

Fix the Windows compile regression in startup PID-record token handling, clean
the directly exposed cfg warnings, add a routine Windows compile sentinel, and
requalify the exact candidate across all seven release targets. M008 is a hard
release gate for the next tagged release, including the intended v0.4.0 CodeGG
parity handoff.

Implementation plan:
`plans/archive/implementation/repository-hardening/008-windows-startup-cross-target-portability-corrective.md`.

### M012 — Repository Markdown-fragment guard scope

Primary class: polish on the correctness boundary of a verification gate.

The repository's in-repository Markdown-fragment guard enumerates the filesystem from the crate root
and skips three directory names, so it inspects gitignored vendored trees such as
`.opencode/node_modules` and fails on a third-party README's own broken in-file anchors. The gate is
red on a developer machine and green in CI, which runs no npm step, and the sibling repository-scoped
hygiene guard enumerates `git ls-files` and sees tracked files only. The milestone enumerates the
tracked Markdown instead, keeps the fragment rules and the six unit tests untouched, proves both
directions, and shares the scope rule with the hygiene guard. Test-only.

Implementation plan:
`plans/implementation/repository-hardening/012-repository-markdown-fragment-guard-scope.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/012-status.md`.

### M013 — Comment hygiene, planning-artifact removal, and test-boilerplate consolidation

Primary class: polish on the maintainability boundary.

The inline comment layer mixed three kinds of content: separator rules carrying no text, comments bound
to a planning record, and comments that restated the statement below them. The test tree separately
repeated one 16-field request struct 111 times although the type already derives `Default`. The milestone
removes the rules and the narration, rewrites the record references to keep their explanatory content
while dropping the record, redirects the one pointer that named an archived plan to the owning
`architecture/` section, and collapses the repeated literals onto `..Default::default()` with an
effective field map verified equal before and after. No behaviour, contract, provider, engine, or
advertised-surface change; the one changed expression is a test guard's pinned line number, which the comment
removal shifted. Two engine-level duplications were measured
and deferred, because consolidating them would parameterise engine behaviour the four-outcome scrape
contract guards directly.

Implementation plan:
`plans/implementation/repository-hardening/013-comment-hygiene-and-test-boilerplate-consolidation.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/013-status.md`.

### M014 — Residual comment hygiene, planning-artifact removal, and test-harness consolidation

Primary class: polish on the maintainability boundary.

The tree M013 left behind still carried planning references in comments, four comments that contradicted
the code beside them, six duplicated comment blocks, eight narration comments, eighteen guard assertion
messages tagged with a plan requirement id, four dead helper functions, and four test helpers repeated
byte-identically in eight integration suites. The milestone removes the planning references and the stale
claims, keeps every invariant-bearing comment and every titled section banner, deletes the dead helpers,
and moves the repeated test helpers into the existing `tests/support/mod.rs` harness. No behaviour,
contract, provider, engine, or advertised-surface change.

Implementation plan:
`plans/implementation/repository-hardening/014-residual-comment-hygiene-and-test-harness-consolidation.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/014-status.md`.

### M015 — No-mock build parity and curated-minimal inline comments

Primary class: polish on the maintainability boundary, plus a build-hygiene correction.

The M014 closure record recorded two limitations and the second was described more narrowly than it
measures. The `documents`-only helper `sanitize_field` is dead in the default-less build, and the
no-mock test build does not compile at all: two hard errors and six warnings, where the record
spoke of one failing suite. The milestone gates the mock-only and feature-only code at its call
sites rather than publishing it, so the published API surface does not grow, and then reduces the
inline comment layer of every crate to the comments that carry information the code does not.
No behaviour, contract, provider, engine, or advertised-surface change.

Implementation plan:
`plans/implementation/repository-hardening/015-no-mock-build-parity-and-curated-comment-minimisation.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/015-status.md`.

### M016 — Packaging and release-tooling comment sweep

Primary class: polish on the maintainability boundary.

M015 reduced the inline comment layer of every Rust crate and left the packaging and release
tooling untouched, where 75 prose comment lines sat across eight files. M016 applies the same
written policy to that layer. The comments that only label a block, enumerate values the
repository already states, or restate the assertion below them are deleted; the comments that
carry a rationale, an invariant, a policy, a security property, a precedence rule, or a
producer-provenance fact are kept and compressed to their informative core. The scope covers the
packaging shell, Python, and PowerShell tools and the hand-maintained release-provenance workflow,
so the packaging family is covered in one pass. No check verdict, error message, or exit code
changes, no executable line changes, and the eight shebangs and the `contents: write`
justification survive.

Implementation plan:
`plans/implementation/repository-hardening/016-packaging-and-release-tooling-comment-sweep.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/016-status.md`.

### M017 — Minimal comment house style and rustdoc narration reduction

Primary class: polish on the maintainability boundary, with an infrastructure
deliverable: the comment house style becomes an enforced guard.

M015 reduced the inline comment layer of every Rust crate and M016 swept the packaging
and release tooling, but the corpus is still large and the house style for comments is
a convention rather than a guard. The measured baseline across 481 Rust files is 1,497
inline comment lines, 4,331 single-line doc blocks, and 622 multi-line doc blocks holding
3,905 narration lines. The multi-line blocks carry 41% of the doc corpus in prose that
restates the code.

M017 applies a written minimal-comment policy across the whole codebase. Inline comments
that restate the code are deleted, multi-paragraph rustdoc narration is compressed to its
informative core, and a long module overview becomes a one-line pointer to the owning
`architecture/` section. A one-line doc summary stays, because that is the API contract.
Doc-test examples stay, because a fenced block is executable documentation rather than
prose. The reduction runs through nine subagent shards under the policy rather than a
script, because a mechanical rule cannot tell a stale comment from a load-bearing one.

The house style is then written into `skills/eggsearch-dev/SKILL.md` and the enforceable
parts are enforced by a new static guard, so the corpus cannot silently re-inflate and a
later contributor or agent cannot append a planning-artifact reference. No executable line
changes in the reduction half, no behavioural change, and no performance regression.

Implementation plan:
`plans/implementation/repository-hardening/017-minimal-comment-house-style.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/017-status.md`.

### M018 — Rust style-guide conformance review

Primary class: polish on the maintainability boundary, with an infrastructure deliverable: the style contract becomes measured, recorded, and partially enforced.

The 2026-12-22 maintainer request asked for the codebase to be reviewed against the Rust style guide, for readability and maintainability to be improved, for implementation plans to be registered for the large items, and for those plans to then be implemented with no behavioural or performance regression.

The review measured the production tree with the crate's own toolchain. `cargo clippy --locked --lib --all-features` compiles the library without `cfg(test)`, so the counts are production code only: 403 panicking index and slice sites, 111 `unwrap` and `expect` sites, 141 truncating, sign-losing, or wrapping casts, and 52 modules above the ordinary 1,600-line ceiling, each carrying an explicit ratchet row with a recorded next slice. 32 files under `src/` exempt themselves from the crate's own `#![warn(missing_docs)]` policy 112 times in total, among them the stable native facade `src/sdk.rs`, so the surface that native Rust consumers depend on is one of the surfaces that is undocumented.

M018 is the review itself. It registers three implementation milestones, and the same effort implements all three.

Implementation plan:
`plans/implementation/repository-hardening/018-rust-style-guide-conformance-review.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/018-status.md`.

### M019 — Stable native facade documentation contract

Primary class: polish on the documentation boundary of the stable contract.

`src/lib.rs` declares `#![warn(missing_docs)]`, so every public item in the crate carries rustdoc. `src/sdk.rs` declared `#![allow(missing_docs)]`, which exempted the whole module. That module is the narrow native operation facade the crate names as the supported entry point for native Rust consumers, so the documented public surface for those consumers was one of the surfaces that was undocumented.

M019 removes the exemption, documents the facade's twenty-five public sites, adds a guard that fails closed when the facade re-exempts itself, and ratchets the tree-wide exemption count so the thirty-two other exempting files can only shrink. Documentation and a guard only: no signature, default, error code, or wire shape changes.

Implementation plan:
`plans/implementation/repository-hardening/019-stable-facade-documentation-contract.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/019-status.md`.

### M020 — Decompose the two ratcheted modules whose next slice is a pure code motion

Primary class: polish on the maintainability boundary.

The size ratchet in `architecture/maintenance.md` names a next slice for every module above the ordinary 1,600-line / 80 KB ceiling. Two rows name a slice that is pure code motion with no semantic content: move URL canonicalization out of `src/core/identity.rs` into its own module, and move identifier and query-classification helpers out of `src/core/security.rs` into a `security/` submodule.

M020 executes both, re-exports the moved items so every public path is unchanged, and takes both modules off the ratchet table. No function body, signature, visibility, canonicalization rule, identifier normalization rule, or stable identifier changes; the change is code motion, so the generated code and the runtime behaviour are unchanged.

Implementation plan:
`plans/implementation/repository-hardening/020-ratcheted-module-decomposition.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/020-status.md`.

### M021 — Style-conformance guard for the production tree

Primary class: polish on the maintainability boundary, with an infrastructure deliverable.

The project gate runs `cargo clippy --all-targets --all-features -- -D warnings`, which enables the default lint groups only. The restriction and pedantic groups are invisible to it, so a new `todo!`, a new panicking index in a parser, or a new truncating cast enters the tree silently.

M021 adds a guard that bans `todo!`, `unimplemented!`, and `dbg!` in production `src/`, bans a `missing_docs` exemption in the stable facade, ratchets the tree-wide count of `missing_docs` exemptions, and ratchets the production counts of panicking index and slice sites, `unwrap` and `expect` sites, and truncating, sign-losing, or wrapping casts at their measured baseline, so the tree can only move in one direction. No production change.

Implementation plan:
`plans/implementation/repository-hardening/021-style-conformance-guard.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/021-status.md`.

### M022 — Remove the redundant conditional the comment sweep exposed

Primary class: polish on the maintainability boundary.

The M017 comment sweep deleted the two arm comments in `infer_test_path` in `src/meta/suggested_fetches.rs` as restatements of the format strings below them. Clippy does not fire `if_same_then_else` on a conditional whose arms begin with a comment, because the comment may explain an apparent duplication, so the redundancy had been hidden from the project gate by the comments themselves. With the comments gone the lint fired, and the conditional it exposed was genuinely redundant: the helper returns `None` earlier when the path holds no `/`, both arms of the inner conditional format the same string, and the `parent` binding exists only to feed the comparison that cannot change the result.

M022 removes the dead conditional and the dead binding, and replaces the path-component vector the three sibling helpers allocate only to read a count with the `contains` test that count already answered. The inferred paths, the `Option` contract, and the helper unit tests are unchanged, and three allocations are removed.

Implementation plan:
`plans/implementation/repository-hardening/022-redundant-conditional-removal.md`.

Closed on the verified tree. Closure record:
`plans/closure/repository-hardening/022-status.md`.

## 9. Cross-cutting requirements

### Compatibility

No milestone may change the ten tool names, request/response schemas, provider
IDs, default feature behavior, release target set, installer contract, browser
availability, PDF availability, egress behavior, CodeGG integration contract,
or loopback-only HTTP serving policy.

### Security

Security checks fail closed for known vulnerabilities. Policy waivers must be
specific, justified, time-bounded, and visible. No milestone may convert an
SSRF, redirect, output-size, timeout, or process-boundary failure into silent
success.

### Failure and recovery

Dependency-policy service/network failures must not be confused with a clean
audit. Release attestation failures block publication. Process timeouts must
terminate owned process groups and report a typed/bounded diagnostic.
Transport verification failure must leave client configuration reporting the
same failure semantics it has today.

### Performance/resources

Dependency and workflow guards should avoid adding a second full compilation to
ordinary CI where metadata/advisory checks suffice. Process output and MCP
verification responses remain bounded.

### Documentation

`architecture/security.md`, `architecture/maintenance.md`,
`architecture/fetch.md`, release docs, and testing inventories must move with
the milestone that changes their factual contracts.

## 10. Verification strategy

Every implementation milestone runs `make check` on its exact candidate plus
its focused security/transport/process suite. M002 additionally validates all
workflow files mechanically. M003/M006 record `cargo tree` evidence for
reqwest. M004 records process timeout/output-cap/process-group tests. M005
records forge SSRF/redirect/read-budget parity.

Release-facing changes require the repository's qualification workflow before
a publication candidate is accepted. M008 additionally requires ordinary Windows compilation plus exact-candidate seven-target egress and release-binary qualification before the next tagged release. Since this work does not publish a new
version, M002's code and repository setting are implemented while its first
release's generated/verified attestation and immutable behavior remain an
operational closure condition.

## 11. Risks and deferred work

- `ttf-parser` currently has no patched release; do not remove PDF support to
  produce a cosmetically clean advisory report. Track the transitive owner and
  use an explicit waiver if policy tooling requires one.
- Artifact attestations establish provenance, not artifact safety. Checksums
  remain part of the release contract.
- The self-updater currently verifies same-release-domain checksums before
  executing a candidate. Consuming Sigstore/GitHub attestations inside the
  updater is intentionally deferred until an attested immutable release exists
  and an in-process trust-root/verification design is separately accepted.
- Chromiumoxide must not be permanently forked merely to remove one dead-for-
  eggsearch HTTP dependency. If upstream declines an optional transport seam,
  revisit with a dedicated ADR instead of hiding a patch in Cargo configuration.
- Broad splits of `core/config.rs` and `core/security.rs` remain later
  maintenance candidates; this roadmap only decomposes the forge boundary where
  security policy and host mechanics are currently co-located.

## 12. Completion definition

The workstream is complete when:

- current known reachable dependency vulnerabilities are patched and CI enforces
  an explicit dependency policy;
- all external Actions used by eggsearch are immutable-SHA pinned and guarded;
- release binaries/installers have provenance attestations and future release
  immutability is enabled/verified;
- rmcp no longer brings reqwest into the default graph;
- production process capture/probes use bounded execution, and unsafe process
  session setup has exactly one documented owner;
- forge safety policy is decomposed without behavioral drift;
- the chromiumoxide `reqwest` edge is accepted by ADR-0014 and bounded by
  `packaging/check-http-dependency-shape.py`, with production source reqwest-free
  (M006 superseded, not closed);
- all milestones have SHA-specific closure records and no unresolved High/Medium
  finding is hidden by a waiver.

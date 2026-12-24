# M012 — User-Facing Integration Documentation Truth and Discoverability

Status: closed

Date: 2026-12-20

Owner: integrations subsystem and user documentation maintainers

Subsystem: harness integration (corrective addendum)

Planning baseline: `d036d0bb5de050f288a973548c187ff8cbc772c8` on `release/v0.4.5` (clean working tree; documentation cleanup committed)

Registered by: 2026-12-20 review of the 27-harness user-facing documentation at `d036d0b`; repository evidence only, no code changed.

Predecessors (closed, not reopened): M001 (`plans/implementation/harness-integration/001-adapter-registry-cli-and-readback.md`; closure `plans/closure/harness-integration/001-status.md`), M002 (`002-one-command-installer-and-readme.md`; closure `002-status.md`), M003 through M006 (adapter rows and matrix; closures `003-status.md` through `006-status.md`), and M007 (`007-documentation-and-test-surface-truth.md`; closure `007-status.md`). M008 through M011 are unaffected by this documentation pass and are not reopened; their plans and closure records remain closed.

Why ready: every correction is a documentation, static-guard, or planning-record edit on the current tree. The runtime contract is already implemented and fixture-tested: the report fields, list header, adapter binary declarations, scope-specific strategies, readback states, and installer flag behavior are in source, so no policy decision, product change, or hard dependency is outstanding.

## Source roadmap and milestone

`plans/subsystems/harness-integration-corrective-addendum.md` M012, registered as a later corrective pass after closed M007–M011 without amending their scope.

## Long-term requirements

- `plans/000-long-term-specification.md` §6: print by default, explicit `--apply`, explicit supported scopes, no silent mutation, and no ephemeral binary registration.
- `plans/001-terminology-and-domain-model.md` §6: availability, verification, readback, and manual fallback keep distinct meanings, and reports remain truthful.
- `plans/003-planning-process.md` §7: a corrective pass is a new plan that cites predecessors, lists each defect, explains why original verification missed it, and adds regression evidence.

## Applicable ADRs

- ADR-0031 decision 1: the adapter registry owns harness metadata, including declared binaries, scopes, strategies, and readback; user documentation must describe that metadata without inventing behavior.
- ADR-0031 decision 2: `integrate list` and `integrate <harness>` have stable CLI shapes and fields; documentation samples must match the shipped header and JSON fields.
- ADR-0031 decision 5: availability is separate from mutability; strict JSON apply does not require the harness binary, while native-CLI strategies do.
- ADR-0031 decision 7: server verification and harness readback stay separate, and readback states are truthfully qualified per adapter and scope.
- ADR-0031 decision 8: installer integration invokes the installed destination by absolute path and preserves the failure/recovery contract.
- ADR-0031 decision 9: detection is read-only; `integrate list` reports detection and never writes or runs native commands.

## Primary class

Polish. User-facing documentation truth, consistency, discoverability, and fail-closed regression guards. No production behavior change.

## Defects in scope

| # | Severity | Defect | Anchor | Observed |
|---|---|---|---|---|
| 1 | Medium | `docs/integrations.md` retains maintainer and research phrasing in user reference | `docs/integrations.md:124-127`, `:192`, `:288-290`; runtime contract `src/integrations/plan.rs:20-31`; provenance in `plans/subsystems/harness-integration-roadmap.md` §4.1 | "Additive fields" and "Existing `apply_mode` values for the seven original ids stay unchanged" describe implementation history rather than the current report contract; "Stdio entries now include" describes a migration; and Hermes PR #31979, issue #31970, and "as researched on 2026-12-18" are upstream research provenance. The runtime facts are the current report fields, the Cursor stdio shape, and capability-detected Hermes `--yes`. |
| 2 | Medium | README compact harness matrix hides scope and readback qualifiers | `README.md:118`, `:121`, `:124`, `:131`; `docs/integrations.md:156`, `:159`, `:162`, `:169`, `:282-291`; `src/integrations/plan.rs:351-381`, `:396-402`; `src/integrations/readback.rs:234-273` | Kilo and Copilot list project print-only only in Scopes while Apply and Readback look unconditional; Hermes readback says merely "native CLI" instead of `hermes mcp list --json` with an unavailable fallback; Roo Code readback says strict JSON although user scope is print-only. Values must state which scope receives each behavior. |
| 3 | Medium | No end-to-end HTTP recipe connects the persistent server, client registration, and managed-service guidance | `docs/integrations.md:435-437`; `docs/installation.md:164-170`; `docs/service.md:1-105`; `docs/deployment.md:10-21`; `src/integrations/plan.rs:18` | The integrations page gives the loopback URL after "HTTP registers..." but never shows the prerequisite `eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp`; installation says "after the service is running" without showing the command; service never links integrations. |
| 4 | Medium | `integrate list` has no sample output | `docs/integrations.md:16-19`; `src/commands/integrate.rs:21-42`; `src/integrations/plan.rs:21-31` | The commands section lists field names but shows no tabular header/row sample and no `--json` sample. Readers must run the command to discover column order, stable values, and JSON keys. |
| 5 | Medium | Availability semantics for MiniMax Code, Roo Code, and Cline VS Code are undocumented | `src/integrations/registry.rs:299-307`, `:397-417`; `src/integrations/paths.rs:549-566`; `src/integrations/plan.rs:96-119`, `:300-412`; `docs/integrations.md:83-85`, `:160`, `:169-170`; `README.md:122`, `:131-132` | `available` is true only when a declared binary is found on `PATH`. MiniMax Code declares `mcode`, so `integrate list` may report `available: false` while strict JSON apply still works. Roo Code and Cline VS Code declare no binary and always report `available: false`; their project strict JSON or print-only surfaces still preview or apply as documented. The README lists `mcode` as an alias without explaining that it is the availability binary. |
| 6 | Low | Installer integration semantics repeat across four pages and can drift | `README.md:31-36`; `docs/installation.md:51-73`, `:127-129`, `:164-170`; `docs/deployment.md:79-87`; `docs/integrations.md:29-52` | The absolute-path invocation, service-before-integrate ordering, failure-preserving-binary behavior, and rerunnable command are restated in several places. The text agrees today, but every future installer change requires four synchronized edits and no test pins one authoritative explanation. |
| 7 | High | The `d036d0b` documentation cleanup introduced a test-only Clippy `const_is_empty` error that blocks the canonical gate | `tests/mcp_schema_slimming.rs:650`; `Makefile` clippy lane | The new `if EXEMPT.is_empty()` branch in `the_tool_matrix_exemption_sentence_names_the_exempt_properties` trips `clippy::const_is_empty` under the pinned 1.89 toolchain and stops `make check` before tests. The same behavior can use an exhaustive slice match without suppressing the lint or changing the assertion. |

## Why the original verification did not catch these

- M007's documentation guard pinned the `mock` feature-gate rows and rejected the removed absolute preview-probe sentence; it did not check report-field wording, README matrix qualifiers, availability semantics, HTTP prerequisites, list samples, or duplicated installer prose. `docs_links` verifies that links resolve, not that a workflow includes its prerequisite commands.
- M002 added installer flags, tests, and docs across README, installation, deployment, and integrations. Its acceptance checked that each page showed the flags and recovery behavior, not that one page owned the detailed semantics and the others linked to it; four repeated descriptions therefore passed as consistent at the time.
- M003–M006 added harness rows wave by wave. Each wave verified its own adapter behavior and matrix entries, but no guard compared the compact README matrix with the full integrations matrix and the registry/strategy/readback declarations. In particular, a qualifier placed only in the Scopes column still passed review while Apply and Readback looked unconditional.
- M001 contract tests exercise `integrate list` output and `adapter_available`, but no test asserted that user documentation contains a sample or explains that an empty declared-binary list means `available: false`. M009 and M011 added availability and resolver tests for VS Code and Windows, but neither added a guard tying registry binary declarations to user-facing availability prose.
- `packaging/check-planning-consistency.py` checks planning statuses and closure claims, not documentation prose. Maintenance was manual across four user pages, so the absence of cross-links and the presence of research history were not executable failures.
- The 2026-12-20 documentation cleanup at `d036d0b` ran focused documentation and guard suites plus formatting, but not the canonical `make check`, so the Clippy lint in `tests/mcp_schema_slimming.rs` was not observed until M012's required gate.

## Objective

1. Remove implementation history and upstream research provenance from `docs/integrations.md`, leaving current user contracts and preserving maintainer provenance where it already belongs.
2. Make the README compact matrix scope-explicit and readback-explicit for Kilo Code, GitHub Copilot CLI, Hermes Agent, Roo Code, and MiniMax Code, and direct readers to the full matrix for details.
3. Document the complete HTTP workflow: start or install the persistent loopback service, then register a client with `--transport http --apply`, with cross-links between integrations, installation, deployment, and service pages.
4. Show abbreviated tabular and `--json` output for `integrate list`, with exact stable fields and a note that values such as `available` are host-dependent.
5. Explain what `available` means, including that MiniMax Code probes `mcode` while Roo Code and Cline VS Code declare no binary and always report `available: false`, and that strict JSON or print-only paths do not become unavailable for that reason.
6. Give `docs/integrations.md` one authoritative installer-integration section and replace repeated ordering, failure, and recovery details elsewhere with concise usage plus links.
7. Repair the test-only Clippy `const_is_empty` regression in `tests/mcp_schema_slimming.rs` so the canonical gate can run unweakened.

## Non-goals

- Do not change adapter metadata, availability resolution, strategy precedence, scopes, native argv, strict JSON writes, readback, installer scripts, packaging behavior, report fields, CLI flags, or tool surfaces.
- Do not change the 27 harness count, any canonical id or alias, the nine advertised MCP tools, or the three compatibility aliases.
- Do not add a documentation page, a new dependency, a live harness probe, or runtime loading claims.
- Do not move or delete maintainer provenance from the roadmap or architecture; only keep it out of user-facing docs.
- Do not amend or edit closed M001–M011 plans or closure records; do not modify the closed base roadmap.
- Do not suppress the Clippy lint or change the exemption assertion; replace only the const-empty branch form.

## Invariants that must not regress

- Print remains the default and only `--apply` mutates; print-only scopes still fail `--apply` before mutation.
- `integrate list` stays read-only and never invokes a native command; preview remains no-write and opens no network connection, while OpenClaw and Hermes preview capability probes remain bounded `--help` probes.
- Scope-specific strategies and readback remain exactly as implemented: Kilo and Copilot project print-only, Roo Code user print-only, Hermes native-only with `hermes mcp list --json` readback, and MiniMax Code strict JSON independent of binary availability.
- Server verification and harness readback remain separate facts; `confirmed` never claims runtime loading.
- The loopback-only HTTP boundary, default `127.0.0.1:11320` and `/mcp`, and installer absolute-path invocation remain unchanged.
- User-facing pages remain free of planning, milestone, closure, evidence, and implementation-history language.

## Expected changes

### `docs/integrations.md`

- Rewrite the report-field paragraph to state the current JSON fields, that `apply_mode` is the adapter's static registration mode while `strategy` is the selected invocation strategy, and that text output adds scope, strategy, readback, manual command or snippet, backup, and warnings. Remove "Additive fields" and "seven original ids stay unchanged".
- Remove "now" from the Cursor stdio sentence; state that stdio entries include `"type": "stdio"`.
- Rewrite the Hermes paragraph to state only user behavior: bounded `hermes mcp add --help` detects `--yes`; without it apply sends bounded stdin acknowledgements and fails closed with the exact manual command on EOF, cancel, timeout, or nonzero exit; readback uses `hermes mcp list --json` when available and otherwise reports `unavailable`. Remove PR, issue, and research-date provenance from this page; keep it in `plans/subsystems/harness-integration-roadmap.md` §4.1.
- Under Commands, add an abbreviated text sample for `eggsearch integrate list` with the exact header from `src/commands/integrate.rs` and one `codegg` row, plus an abbreviated `--json` array with one object using the exact `IntegrationSummary` keys. Note that `available` and scope/strategy results vary by host and that every adapter prints.
- Under Scope, strategy, and readback, add an Availability paragraph before Readback: `available` reports whether a declared harness binary is on `PATH`, not whether strict JSON or print-only preview/apply works. State that MiniMax Code probes `mcode`; Roo Code and Cline VS Code declare no binary and always report `available: false`; strict JSON apply still works without a binary and print-only surfaces still preview.
- Add `### HTTP transport` under Scope, strategy, and readback. Show `eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp` unchanged, then `eggsearch integrate <harness> --transport http --apply`; note the defaults and loopback-only rule, state that `mcp serve` starts a server and does not register clients, and link `[Managed service](service.md)` for managed startup. Keep the existing executable and HTTP verification facts accurate.
- Keep `## One-command installer integration` as the single authoritative explanation of absolute-path invocation, service-before-integrate ordering, failure-preserving-binary behavior, and rerunnable recovery text. Remove duplicated detail from the other pages rather than shortening this canonical section.
- In the Harness matrix, make MiniMax Code's notes say availability checks `mcode` and JSON apply does not require it; make Roo Code and Cline VS Code notes state that no binary is declared and `available` is false. Keep all scope, strategy, path, and readback cells unchanged.

### `README.md`

- Fix the matrix cells:
  - Kilo Code: scope remains `user; project print-only`; Apply states user native CLI or strict JSON and project print-only; Readback states strict JSON for a strict-JSON target and otherwise unavailable, with project print-only.
  - GitHub Copilot CLI: scope remains `user; project print-only`; Apply states user native CLI or strict JSON and project print-only; Readback states strict JSON for user and no apply for project.
  - Hermes Agent: Readback states `hermes mcp list --json` when available, otherwise unavailable.
  - Roo Code: Apply states project strict JSON and user print-only; Readback states strict JSON for project and user print-only.
  - MiniMax Code: retain the canonical id/alias cell and explain `mcode` recognition in the availability note below the table rather than implying a native add command.
- Add one compact availability note immediately below the matrix: `integrate list` `available` reports binary detection on `PATH`, not whether preview or apply can work; MiniMax Code probes `mcode`; Roo Code and Cline VS Code declare no binary and always report `available: false`.
- Replace the repeated installer ordering/failure paragraph with the examples, the absolute-path invocation fact, and a link to `docs/integrations.md#one-command-installer-integration`. Do not restate the full recovery and service-order details.

### `docs/installation.md`, `docs/deployment.md`, and `docs/service.md`

- `docs/installation.md`: keep the `--integrate`/`-Integrate` examples, the version caveat, and the client-setup cross-link. Replace the repeated ordering/failure/recovery details in both installer sections with a short statement plus a link to `integrations.md#one-command-installer-integration`. Replace "after the service is running" with the explicit HTTP prerequisite command `eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp` (or `eggsearch startup install`) and the registration command, linking `integrations.md#http-transport` and `service.md`.
- `docs/deployment.md`: replace the repeated installer ordering, failure, and recovery paragraph with a short flag note and a link to `integrations.md#one-command-installer-integration`. Keep the persistent-server commands and health/topology sections unchanged.
- `docs/service.md`: add only a cross-link to `integrations.md#http-transport` for registering a client against the persistent endpoint. Do not restate integration strategy, readback, or installer behavior.

### Tests, guards, and maintainer documentation

- Add one static guard in `tests/static_guards.rs`, `integration_user_docs_truth_and_discoverability_match`, with no new dependency or production access:
  - Read `docs/integrations.md` and reject the six removed history phrases: `Additive fields`, `seven original ids stay unchanged`, `entries now include`, `PR #31979`, `issue #31970`, and `researched on 2026-12-18`; assert the roadmap still retains the Hermes upstream provenance.
  - Derive the text header fields from the header literal in `src/commands/integrate.rs` and assert the documented tabular sample has the same columns; assert the documented JSON sample contains all nine `IntegrationSummary` field names.
  - Parse the README matrix rows by first cell and assert the qualifiers for Kilo Code, GitHub Copilot CLI, Hermes Agent, Roo Code, and MiniMax Code; assert the availability note names `mcode`, `roo-code`, and `cline-vscode`, explains binary detection, and states `available: false`.
  - Read the `binaries` declarations for `minimax-code`, `roo-code`, and `cline-vscode` from `src/integrations/registry.rs`; assert the docs availability paragraph names each adapter and matches the declared binary list: `mcode`, empty, and empty.
  - Assert `docs/integrations.md` contains `eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp`, `--transport http --apply`, and a link to `service.md`; assert `docs/service.md` links `integrations.md#http-transport`; assert `docs/installation.md` links `integrations.md#http-transport` and the HTTP prerequisite command appears.
  - Assert `docs/integrations.md` contains the canonical detailed failure sentence and the heading `## One-command installer integration`; assert `README.md`, `docs/installation.md`, and `docs/deployment.md` link `integrations.md#one-command-installer-integration` and do not repeat the canonical detailed failure sentence.
- In `tests/mcp_schema_slimming.rs`, replace the Clippy-rejected `if EXEMPT.is_empty()` branch with an equivalent exhaustive slice `match` that keeps the same empty-list and future-exemption assertions; this is a test-only gate repair and changes no production behavior.
- Update `architecture/integrations.md` § Static guards and tests to describe the fifth guard; update `architecture/test-inventory.md` and `architecture/testing.md` with the measured static-guard count and description; update `skills/eggsearch-dev/SKILL.md` only if its guard or documentation-maintenance guidance needs the new guard name.
- On closure, create `plans/closure/harness-integration/012-status.md` and update this plan, the corrective addendum, and `plans/registry.md` statuses to closed. Do not edit M001–M011 closure records or the closed base roadmap.

## Production-code changes

None. No files under `src/` or `packaging/` change. The only non-documentation/test edit is the test-only `tests/mcp_schema_slimming.rs` Clippy repair.

## Storage, protocol, and compatibility effects

- Storage and config writes: none.
- Protocol and tool surface: none; nine advertised tools and three compatibility aliases remain unchanged.
- CLI and report schema: none; the new samples document existing output only.
- Installer and package behavior: none; the existing flags, absolute-path invocation, and recovery behavior remain unchanged.
- Compatibility: documentation-only; no user configuration requires migration. The 27 adapters and all id/alias/scope/strategy/readback behavior remain unchanged.
- Dependencies: none.

## Ordered work packages

### P1 — Correct `docs/integrations.md` truth and add discoverability sections

- Apply the truth edits in Commands, Report fields, Cursor, and Hermes.
- Add the tabular and JSON `integrate list` samples, the Availability paragraph, and the `### HTTP transport` section with the exact prerequisite and registration commands and the service link.
- Keep `## One-command installer integration` as the canonical detail section and update MiniMax Code, Roo Code, and Cline VS Code notes for binary availability.
- Acceptance: none of the six history phrases remain; both samples use current fields; an HTTP reader can start or install the server, register a client, and reach managed-service guidance; availability prose names `mcode`, `roo-code`, and `cline-vscode`.

### P2 — Align README, installation, deployment, and service pages

- Fix the five README matrix rows and add the compact availability note; shorten the README installer paragraph to a link.
- Update `docs/installation.md` with the HTTP prerequisite and registration commands and replace duplicate installer semantics with links to the canonical integrations section.
- Update `docs/deployment.md` with the same installer link and keep server commands intact.
- Add one HTTP registration cross-link to `docs/service.md` and no other integration prose.
- Acceptance: each README row states the scope-specific Apply/Readback behavior; installation and service expose the complete HTTP path; one page owns detailed installer semantics and the other three link to it.

### P3 — Add the fail-closed guard and close documentation records

- Add `integration_user_docs_truth_and_discoverability_match` in `tests/static_guards.rs` with the code-derived header, JSON-key, README-row, registry-binary, HTTP-command, link, banned-phrase, and de-duplication assertions above.
- Update `architecture/integrations.md`, `architecture/test-inventory.md`, `architecture/testing.md`, and `skills/eggsearch-dev/SKILL.md` for the new guard and measured counts.
- Repair the test-only Clippy regression in `tests/mcp_schema_slimming.rs` and confirm `make check` reaches and passes the test suites.
- Demonstrate the guard fails closed by temporarily reverting one guarded claim or README qualifier, running the guard, restoring the file, and recording the result.
- On closure, write `plans/closure/harness-integration/012-status.md`, update the addendum and registry, and report changed files, exact counts, commands, limitations, and gate log path.
- Acceptance: the guard passes on the final tree, fails on each representative reverted claim during review, the test-only Clippy repair preserves the exemption test without lint suppression, and the architecture and planning records match the five-guard inventory and measured count.

## Failure, timeout, and recovery semantics

- No runtime behavior changes. The documentation guard fails closed when a required phrase, sample header, JSON key, link, scope qualifier, availability rule, or HTTP command is missing or when a banned maintainer phrase returns.
- If a guard would need broad prose parsing or would pin wording unrelated to a listed defect, narrow it to the exact row, claim, command, or declaration named in this plan.
- If documentation and runtime behavior disagree on scope, strategy, readback, availability, or report fields, stop and record the discrepancy; do not change runtime behavior or rewrite the docs around the guard in this milestone.
- No timeout, retry, network, or live harness behavior is introduced.

## Required tests and verification

Focused:

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test docs_links --test docs_config_snippets --test docs_tool_names --test docs_provider_inventory --test docs_keyless_contract --test docs_safety_vocabulary
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo fmt --check
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 ./packaging/check-contract.sh
```

Measure the static-guard count with:

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 cargo test --locked --all-features --test static_guards -- --list
```

Broad closure requires the canonical gate:

```bash
RUSTUP_TOOLCHAIN=1.89.0 CARGO_BUILD_JOBS=6 make check
```

All checks remain keyless, fixture-only, and network-free. No live harness probe or runtime-loading claim is required.

## Acceptance and stop conditions

- `docs/integrations.md` states current behavior without "Additive fields", "seven original ids stay unchanged", "now include", Hermes PR/issue provenance, or the research date; the provenance remains in the roadmap.
- The README matrix and availability note accurately qualify Kilo Code, GitHub Copilot CLI, Hermes Agent, Roo Code, and MiniMax Code, and the guard pins the rows against the runtime declarations.
- A reader can follow the HTTP workflow from server start or managed installation through `--transport http --apply`; installation and service pages link to it and `docs_links` passes.
- Both `integrate list` samples show the current columns/keys, note host-dependent values, and match the source header and `IntegrationSummary` fields.
- Availability prose explains binary detection, MiniMax Code's `mcode`, and the empty-binary Roo Code and Cline VS Code cases without implying strict JSON or print-only paths are unusable.
- `docs/integrations.md` owns detailed installer ordering/failure/recovery semantics; README, installation, and deployment link to it and the guard rejects the repeated detailed sentence.
- The new guard passes, fails closed on representative reverted claims, the architecture and measured test-count records are current, planning consistency and repository hygiene pass, and the canonical gate ends with `GATE_EXIT: 0`.
- Stop if a correction would require changing production code, adapter metadata, CLI output, report fields, readback, installer scripts, or packaging behavior. Stop if an apparent mismatch is actually intended runtime behavior; record it and leave the milestone open rather than editing behavior. Stop if a guard would have to parse broad prose or duplicate the runtime contract.

## Required closure evidence

- Exact candidate and changed-file list confirming documentation, static-guard, architecture, planning, and test-only Clippy-repair files only; no production source or packaging change.
- Requirement-to-evidence matrix for defects 1–7, including the banned-phrase assertions, samples, README rows, availability declarations, HTTP commands and links, installer-section ownership guard, and test-only Clippy branch repair.
- Focused command outcomes with counts, docs link suite results, formatting, planning consistency, hygiene, contract check, measured static-guard count, and canonical gate log path with `GATE_EXIT: 0`.
- Guard fail-closed demonstration from a temporary reverted claim or qualifier with restoration noted.
- Explicit limitation statement: verification is repository-text and fixture-only; no live harness probe, runtime loading claim, or installer execution was added by this documentation pass.
- Closed plan/addendum/registry updates and `plans/closure/harness-integration/012-status.md`; M001–M011 closure records remain untouched.

## Handoff notes

- Start from `d036d0b` on `release/v0.4.5`; keep the work documentation, tests, and planning only. Do not commit or push unless explicitly asked.
- Use the existing `docs/integrations.md` heading names `## One-command installer integration` and `### HTTP transport`; the fragment links in the guard and other pages depend on those exact anchors and `docs_links` verifies them.
- Treat the list samples as illustrative: preserve the exact columns and JSON keys, but mark host-dependent values such as `available` and strategies as examples rather than promises.
- Keep the Hermes upstream provenance in the roadmap or architecture, never in user docs. Keep architecture implementation detail in `architecture/integrations.md`, not in `docs/`.
- Do not copy counts from older closure records: `architecture/test-inventory.md` is the live count site after the M007/M011 era, and the new guard count must be measured from the final tree.
- On completion, mark M012 closed in the addendum and registry and record the closure evidence; leave closed M001–M011 plans and closure records untouched.

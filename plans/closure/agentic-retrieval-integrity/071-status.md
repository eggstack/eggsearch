# M071 Fetch Warning Producer Coverage and Record Correction — Closure Evidence

Status: closed
Date: 2026-12-02

Source plan: `plans/implementation/agentic-retrieval-integrity/071-fetch-warning-producer-coverage-and-record-correction.md`

Roadmap: `plans/subsystems/agentic-retrieval-integrity-roadmap.md` M071

Registered by: `plans/closure/agentic-retrieval-integrity/workstream-audit-2026-12-01.md` revision 10.

Decision authority: M068's constraint set and `plans/003-planning-process.md` §7. No new
`WarningCode`, warning-severity change, source scanner, tool, argument, preset, provider, default,
configuration, advertised-schema change, or fingerprint re-pin.

## Exact candidate and implementation commits

Reviewed base: `f8be9e1b925e12785fd2fee2a6e4d476b8d8651e` on `release/v0.4.5`. M071's source,
test, and documentation changes were validated in the working tree based on that HEAD and then
committed as `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`. That commit also carries the sibling
corrective changes, which are not attributed to M071 here. The source plan still names baseline
`42b3bfb`; only its `Status:` line was authorized to change, so that baseline text was left intact.
The merged candidate SHA and its aggregate-gate result are recorded below.

## Executive finding

M071 makes the HTTP and browser injection-marker strings match one producer-owned prefix and
publishes a single typed `prompt_injection_marker_detected` hit-count warning from both transports.
It replaces the selector and sparse-extraction table literals with producer constants, pins the
accessible evidence-contract expectations to producer constants and `WarningCode::as_str()`,
corrects M068's compatibility and untyped-warning inventory, aligns the two fetch-code documents,
and adds an explicit four-fact unmapped-warning inventory with reasons and missing-code names.

The per-hit marker strings are converted twins and are dropped when the structured warning carries
the same code. Per the integration decision, per-hit pattern detail is therefore absent from both
public `warnings` and `structured_warnings`; the hit-count message survives. This is recorded as
a compatibility change, not hidden as preservation. The WP6 guard is an explicit, test-owned
producer inventory, not a source-call-site scanner; this limitation is classified below.

## Requirement-to-evidence matrix

| Finding | Package | Result and evidence |
|---|---|---|
| F1 — HTTP marker fact was untyped and browser published a generic twin | WP1 | `src/core/fetch.rs:571` defines the shared `INJECTION_MARKER_WARNING`; HTTP and browser message producers use it (`src/fetch/client.rs:2299`, `src/fetch/browser/navigate.rs:495`) and the table maps it to the existing marker code (`src/core/warning/prefixes.rs:220-222`). HTTP adds one structured hit-count warning when hits exist (`src/fetch/client.rs:1777-1790`). Browser retains the same hit-count structured warning (`src/fetch/browser/navigate.rs:674-683`). The HTTP unit test asserts one assembled typed warning and no generic twin (`src/fetch/client_tests.rs:734-797`). Browser runtime behavior was source-reviewed but not exercised by the listed focused test commands. |
| F3 — selector/sparse keys duplicated producer prefixes | WP2 | `src/fetch/render/blocks.rs:34-46` owns both prefix constants and uses them in the formatters; `src/core/warning/prefixes.rs:188-196` keys the table from those constants. The producer-mapping and table-reachability tests pass. |
| F5 — evidence-contract codes were literals | WP3 | `tests/evidence_contract.rs:952-1005` uses accessible producer values and `WarningCode::as_str()` for expected codes. The workspace-truncation fixture remains a literal because its producer constant is crate-private behind private `mcp::tools`; this bounded visibility exception is recorded below. |
| F2 and F6 — M068 compatibility wording was incomplete; three additional generic facts were undisclosed | WP4 | `plans/closure/agentic-retrieval-integrity/068-status.md:84-118` now distinguishes unchanged structured messages from the code-prefixed short list, enumerates the four generic producer facts, and records the M071 marker-string/detail change. M068's acceptance matrix, candidate, and recommendation remain unchanged as required. |
| F4 — tool-matrix code list was incomplete | WP5 | `docs/tool-matrix.md:152` and `architecture/mcp.md:153` now list the same seven fetch warning codes plus the `fetch_warning` fallback, and both state that HTTP and browser publish the same typed marker fact. The documentation tests pass. |
| F1/F6 — producer-side completeness needed explicit coverage and exceptions | WP6 | `src/core/warning/prefixes.rs:238-274` records four unmapped facts with producer, reason, and missing-code fields; `prefixes.rs:391-458` tests the declared producer inventory, allowlist metadata, table reachability, and trust-advisory severity. The inventory covers the irregular-row warning, metadata-only selector suppression, aggregate PDF OCR warning, and PDF screenshot-not-produced warning. It does not inspect production source call sites; see the deviation and finding below. |

## Production, invariant, and failure evidence

- HTTP and browser use the same marker prefix and the existing `PromptInjectionMarkerDetected`
  code. Both structured messages use the hit-count form
  `possible prompt injection markers detected in fetched content: N hit(s)`.
- The HTTP structured warning is emitted only when `injection_hits > 0`; the browser path retains
  its prior hit-count structured warning. Warning assembly drops a converted twin sharing a code,
  leaving the structured warning once. No new scanning algorithm, network behavior, or fetch success/error policy was introduced.
- The per-hit string forms change from HTTP
  `possible prompt injection marker detected in {field}: {pattern}` to
  `possible prompt injection marker detected: {field}={pattern}`, and from browser
  `possible prompt injection marker detected in browser body: {pattern}` to
  `possible prompt injection marker detected: browser body={pattern}`. The pattern is not exposed
  in either public warning list after twin-drop; the aggregate hit count remains.
- No warning code or severity was added or changed. No tool, argument, schema, provider, default,
  configuration, storage, or network behavior changed. Existing trust framing and untrusted-content
  treatment remain intact.
- The four allowlisted facts remain generic because the existing code set has no code that names
  them. Each missing code is named in the test inventory; none is silently represented as typed.

## Verification

All commands below ran with pinned Rust 1.89 on the working tree described above:

- `RUSTUP_TOOLCHAIN=1.89.0 cargo fmt --all && git diff --check`: exit 0; no formatting or whitespace errors.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test evidence_contract`: 14 passed.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib core::warning::prefixes`: 4 passed.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --lib fetch::client`: 60 passed.
- `RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names --test docs_links`: 3 docs-tool-name tests and 7 docs-link tests passed.

A preliminary warning-prefix test build exposed a test-only reference-comparison type error; it was
corrected, and the final warning-prefix run above passed.

Not run in this worker: `web_fetch_integration`, `static_guards`,
`python3 packaging/check-planning-consistency.py`, or `make check`. In particular, the browser
path has no runtime assertion in the focused commands listed here. The merged-candidate gate is
assigned to the integrating parent:

Full `make check` gate on the merged candidate `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`: run by the integrating parent on the merged tree of all five correctives. PASS — exit 0; 105 test binaries reported `test result: ok` and 0 reported `test result: FAILED`; 6811 tests passed and 32 were ignored across the aggregate run; `repo-hygiene: ok`; `planning-consistency: ok`; `catalog-verify: manifest and coverage table are current`. The gate ran with `RUSTUP_TOOLCHAIN=1.89.0`. This line was written after that gate; the closure commit re-gates the final tree and records that result in its commit message.

## Deviations and known limitations

1. **WP6 call-site coverage (medium).** The producer-conformance tests validate an explicit,
   test-owned inventory and its four allowlisted entries; they do not read or parse production
   warning call sites. Therefore an additional production warning could escape detection unless its
   producer is added to that inventory. The assigned scope prohibited adding a source scanner. This
   is a bounded deviation from WP6's stronger call-site-discovery wording, not evidence that every
   future producer is mechanically discovered.
2. **Browser runtime coverage (low).** Browser string and structured-warning paths were source
   reviewed, but the recorded focused test commands did not execute a browser behavior test.
3. **Evidence-contract visibility (low).** The workspace-truncation warning text remains a literal
   fixture because the producer constant is not accessible outside the private `mcp::tools` module;
   the other accessible expected values now use producer constants and typed-code accessors.
4. **M068 recommendation wording (low).** WP4 preserved M068's recommendation verbatim as directed;
   it still says “the one fact” left untyped although the corrected limitation inventory identifies
   four facts. The detailed compatibility and limitation sections are the corrected evidence.
5. **Candidate identity (low).** The validation ran against the working tree based on `f8be9e1`; the
   merged candidate is `dcb0bf9941f71a7c8d93e4a4cb45a38894352d01`. The source plan's baseline remains `42b3bfb`.

## Documentation, operations, and control-surface disposition

The fetch-code inventory and shared HTTP/browser marker behavior are documented in
`docs/tool-matrix.md:152` and `architecture/mcp.md:153`. There is no operator migration, configuration,
new dependency, credential, or live-evidence retention requirement for this change.

M071's roadmap row and registry milestone row were promoted to `closed` with M073's registry promotion. The registry links this record at `plans/closure/agentic-retrieval-integrity/071-status.md`; the M071 plan header is `closed`.

## Recommendation

Accept M071 with the WP6 inventory limitation and the unrun merged-candidate gate explicitly
recorded. The integration parent owns the roadmap/registry reconciliation and must amend this
record with the exact merged-candidate `make check` result. Do not treat the unit inventory as an
automatic source-call-site scanner.

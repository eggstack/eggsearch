# M008 — Typed-Surface Parity Corrective and Local Guard

Status: active
Date: 2026-12-02
Subsystem: Python PyPI distribution and prebuilt SBC wheels
Milestone class: invariant (corrective to the typed binding surface qualified by M007)
Baseline: `release/v0.4.5` `0b80358` (2026-12-02; source version 0.4.5)
Corrects: `a7cc189` (knowledge-delta M008, derived cutoff upper-bound ladder) advertised the
canonical `knowledge_brief` argument `cutoff_policy` without mirroring it into the Python typed
surface that `plans/closure/python-pypi-distribution/007-status.md` qualified.
Closure: `plans/closure/python-pypi-distribution/008-status.md`

## Objective

Restore parity between the canonical Rust tool input schemas and the typed surface in
`bindings/python/python/eggsearch/types.py` for the `knowledge_brief` request, and give the
repository a local guard that fails inside `make check` when a canonical input property is not
mirrored. This is a binding-and-guard corrective; the Rust tool surface, schemas, advertised
fingerprint, workflows, and versions are correct and are not reopened.

## Source roadmap and milestone

Roadmap: `plans/subsystems/python-pypi-distribution-roadmap.md`, milestone M008.

Related long-term requirements and decisions: `plans/000-long-term-specification.md` §§1, 6–9;
`plans/001-terminology-and-domain-model.md`; `plans/002-long-term-roadmap.md`;
`plans/003-planning-process.md` §§2.4, 2.5, 7; accepted `plans/adrs/ADR-0020-python-native-library-boundary.md`
(renamed `ADR-0005-python-native-library-boundary.md` in the current tree); `architecture/python-library.md`.

## Findings

| Finding | Evidence |
|---|---|
| F1 `knowledge_brief` advertises `cutoff_policy`, but `KnowledgeBriefRequest` omits it. | Hosted `Python native qualification` on PR #23 at head `618ff89`: job `Emulated ARMv7 installed-wheel smoke` (`143538811403`) and job `Rebuild and smoke extracted sdist` (`143533044246`) both fail at `bindings/python/tests/test_native.py:359` with `AssertionError: knowledge_brief request type is missing schema properties: ['cutoff_policy']`. The canonical schema property is `{"type": ["string","null"]}` (`src/mcp/tools/knowledge_brief.rs`, `pub cutoff_policy: Option<String>`), and the Python `KnowledgeBriefRequest` at `bindings/python/python/eggsearch/types.py:451` has nine fields without it. |
| F2 The class of drift has no local guard. | The only assertion that compares the canonical input schemas to the Python typed surface is `test_typed_requests_cover_canonical_rust_input_schemas` in `bindings/python/tests/test_native.py`, which runs only in the hosted `Python native qualification` workflow. `make check` runs `fmt clippy feature-check parity-check test hygiene dependency-policy packaging-check`; none of those lanes builds or tests `bindings/python`, and no Rust test reads `bindings/python`. M007 recorded this as its own known limitation: "The Python typing tests run only in hosted `Python native qualification`, not in `make check`, so local gates cannot catch this class of drift." |
| F3 The drift was latent in CI for one milestone. | `a7cc189` had never been exercised by a hosted `Python native qualification` run. The last green hosted CI commit `aef3e19` (run `46735831136`) predates it: `git merge-base --is-ancestor aef3e19 a7cc189` exits 0. The first push of the branch to a `main` pull request is what exposed the accumulated drift. |

Measured drift at baseline `0b80358`, comparing the canonical `tools/list` input-schema properties
against the Python `TypedDict` annotations for all nine advertised tools:

| Tool | Schema properties | Python fields | Missing |
|---|---:|---:|---|
| `build_evidence_bundle` | 8 | 8 | none |
| `fetch` | 9 | 9 | none |
| `knowledge_brief` | 10 | 9 | `cutoff_policy` |
| `provider_status` | 3 | 3 | none |
| `repo_map` | 13 | 14 | none |
| `repo_search` | 22 | 36 | none |
| `research_search` | 16 | 23 | none |
| `security_search` | 17 | 24 | none |
| `web_search` | 12 | 14 | none |

Exactly one property is missing, on one tool. The Python-side surplus in four tools is pre-existing
and is not a defect: the typed surface may carry additive fields the schema does not advertise,
because the runtime dictionaries retain additive keys.

## Why the original verification did not catch it

Knowledge-delta M008 (`a7cc189`) advertised a new canonical argument and verified only the Rust
surface. Its recorded verification is `make check` (`exit 0 — 6,808 passed`), `tests/mcp_tool_contract.rs`,
and the `knowledge_delta_*` suites. None of those lanes builds the Python binding: the binding is a
separate crate with its own manifest (`bindings/python/Cargo.toml`) and its own pytest suite, run
only by `.github/workflows/python-native-qualification.yml`. The parity assertion existed and was
correct — it simply was not in any local gate, so a green `make check` could not distinguish
"the binding is in parity" from "nothing looked at the binding". M007 had already recorded that
limitation against its own closure; this milestone is the defect that the limitation let through.

## Invariants that cannot regress

- The canonical Rust tool surface, the advertised schemas, and the schema fingerprint stay exactly
  as they are: full+full `2497d6cf7194bedd` / 32,862 bytes, compact `28b4e2b35bcb18f6` / 22,113 bytes.
- The nine advertised tool names, the three callable compatibility aliases, the ten canonical
  operations, the tool presets, and the schema profiles are unchanged.
- No `src/` file, no schema, no tool, no argument, no provider, no default set, no workflow, no
  package version, and no published artifact changes.
- The Python package keeps `py.typed`, the `abi3-py311` stable ABI, and import-side-effect-free
  behavior.
- `cutoff_policy` remains a free string on the wire. The Rust side validates it at runtime and
  answers an unknown value with a repair hint built from `upper_bound` and `published_only`.

## Expected production-code changes

Exactly one production file changes: `bindings/python/python/eggsearch/types.py`. One test file
is added to: `tests/tool_inventory_parity.rs`. No `src/` change, no schema change.

## Work packages

- **WP1 — Mirror the canonical field.** Add `cutoff_policy: str | None` to
  `KnowledgeBriefRequest`. The canonical property type is `["string","null"]`, the same shape as
  the adjacent `refresh` property, which the binding already mirrors as `str | None`. The binding
  must not narrow the value set to a `Literal`: the canonical schema advertises a plain string and
  validates the accepted values at runtime, so a `Literal` in the binding would be stricter than
  the canonical contract and would become the next drift.
- **WP2 — Add a local cross-surface parity guard.** Extend `tests/tool_inventory_parity.rs` with a
  test that compares the canonical input-schema properties against the Python typed surface and
  runs inside `make check`. It must derive both sides at run time, never from a hand-maintained
  list:
  - the canonical side is `eggsearch::sdk::EggsearchClient::tool_contracts()`, the same artifact the
    Python binding and the hosted test compare, with the default configuration and therefore the
    full schema profile;
  - the tool-to-request-type mapping is parsed from the `REQUEST_TYPES` table in
    `bindings/python/tests/test_native.py`, so the guard and the hosted assertion cover the same
    nine tools;
  - the typed fields are parsed from the `TypedDict` class bodies in
    `bindings/python/python/eggsearch/types.py`;
  - the assertion is one-directional: every canonical property must be present in the matching
    Python request type, and a canonical tool with no request type fails. Python-side surplus stays
    allowed.
- **WP3 — Correct the affected closure record.** Annotate
  `plans/closure/knowledge-delta/008-status.md` with a deviation stating that the milestone
  advertised a canonical argument that the Python typed surface did not mirror, that the omission
  was outside the milestone's own Rust-surface verification, and that the correction lands in
  python-pypi-distribution M008. The annotation must not reopen the milestone, change its
  acceptance matrix, or revise its recommendation.
- **WP4 — Documentation.** Update `architecture/python-library.md` so the parity statement names
  both places the check runs: the hosted `Python native qualification` lane and the `make check`
  gate. Update `docs/test-inventory.md`, `architecture/testing.md`, and
  `skills/eggsearch-dev/SKILL.md` for the changed suite count and aggregate test counts.
- **WP5 — Verification and closure.** Execute the verification below and write the closure record.

## Verification

Focused:

```bash
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test tool_inventory_parity
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test mcp_tool_contract
python3 -m py_compile bindings/python/python/eggsearch/types.py
```

Broad:

```bash
RUSTUP_TOOLCHAIN=1.89.0 make check
python3 packaging/check-planning-consistency.py
./packaging/check-repo-hygiene.sh
git diff --check
```

Parity harness over the canonical `tools/list` from `target/debug/eggsearch mcp stdio` and the
Python `ast` annotations, plus a negative control that removes a mirrored field and shows the
new guard failing.

Hosted: `Python native qualification` on the corrective commit.

## Acceptance criteria

- `KnowledgeBriefRequest` covers every `knowledge_brief` canonical input property, so the hosted
  assertion `test_typed_requests_cover_canonical_rust_input_schemas` passes.
- The new local guard passes on the merged tree and fails when a mirrored field is removed
  (negative control), and it fails when a canonical tool has no Python request type.
- `make check` exits 0 with the guard included; the aggregate test counts are re-measured and the
  inventory documents are updated to the measured values.
- Hosted `Python native qualification` is green on the corrective commit.
- The advertised fingerprint is unchanged: full+full `2497d6cf7194bedd`, compact `28b4e2b35bcb18f6`.
- No `src/`, schema, tool, argument, provider, default-set, workflow, version, or published-artifact
  change.

## Non-goals and stop conditions

- No change to the Rust tool surface, the advertised schemas, the fingerprint, the tool inventory,
  the presets, or the schema profiles.
- No narrowing of `cutoff_policy` to a `Literal` in the binding, and no new binding-side
  validation of the accepted values.
- No change to the hosted Python test suite: its assertion is the thing that caught this, and it
  stays as the hosted check.
- No extension of the new local guard to the response `TypedDict`s or to the fetch item union;
  the item union is covered by M007's schema-derived hosted guard, and widening the local guard
  beyond request property coverage is a separate decision.
- No re-qualification of the published 0.4.4 artifacts and no version change.
- Stop and register a separate decision if parity turns out to require a Rust surface change rather
  than a binding mirror.

## Closure evidence required

`plans/closure/python-pypi-distribution/008-status.md`, with the section set required by
`plans/003-planning-process.md` §2.5 and `plans/closure/README.md`: source plan and roadmap,
repository baseline reviewed, implementation commits, executive finding, requirement-to-evidence
matrix, production implementation evidence, verification executed with exact commands and counts,
invariant review, failure and recovery review, migration and compatibility review, security review,
documentation and operations, unresolved findings by severity, roadmap disposition, registry updates,
known limitations and deviations, and a recommendation.

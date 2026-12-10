# M012 Repository Markdown-Fragment Guard Scope — Closure Evidence

Status: closed

Source plan: `plans/implementation/repository-hardening/012-repository-markdown-fragment-guard-scope.md`

Roadmap: `plans/subsystems/repository-hardening-roadmap.md` §M012, and
`plans/implementation/repository-hardening/000-overview-and-sequencing.md` §M012

Implementation candidate: no commit has been created for this milestone yet. The candidate is the uncommitted working tree over baseline `1fc478462523793d57a926155d0b7861069eb64f` (`eggsearch 0.4.5`, `v0.4.5-125-g1fc4784`) on `release/v0.4.5`, which carries M012 (repository-hardening) together with M007, M008, M042, and M012 (knowledge-delta).

Decision authority: no ADR governs repository guard scope, so the scope rule is recorded where the
other repository-scoped guards can see it. ADR-0014 and ADR-0024 are unaffected: this milestone
touches no browser, dependency, or artifact behaviour.

## Defect

`tests/docs_links.rs` walked the working tree from `CARGO_MANIFEST_DIR` and skipped only
`bindings`, `.git`, and `target`. Every other directory under the crate root was inspected.

`.gitignore` ignores `.opencode/` in its entirety, so that directory is not part of the
repository: `git ls-files .opencode` returns nothing. It is present on a developer machine because
something ran `npm install` there. Symlinks are skipped, which excludes some vendored trees but not
this one: `.opencode/node_modules` is a real directory full of real files.

Two of the thirty vendored READMEs, in `zod/README.md`, link to in-file anchors the file does not
define: `[refinements](#refine)` and `[transforms](#transform)`. The absolute form of the same
links is skipped by the guard's `has_scheme` check, which is why exactly two of that file's links
fail. The retained 2026-12-09 transcript recorded:

```text
unresolved in-repository Markdown fragments:
.opencode/node_modules/zod/README.md -> #refine: missing fragment
.opencode/node_modules/zod/README.md -> #transform: missing fragment
```

Three consequences, each a defect in its own right:

- **The gate is red on a developer machine and green in CI.** CI performs a clean checkout and runs
  no `npm` step, so the failure is invisible to the pipeline that is supposed to catch it.
- **The failure is not actionable.** The remedy a developer reaches for is to delete `.opencode/` or
  widen the skip list, neither of which fixes the scope error, and both of which make the next
  occurrence harder to diagnose.
- **The guard's name overclaims.** `in_repository_markdown_fragments_resolve` asserts that
  *in-repository* fragments resolve, while it inspected any Markdown that happened to be on the disk.

The sibling hygiene guard, `packaging/check-repo-hygiene.sh`, enumerates `git ls-files` and checks
only tracked paths. Two repository-scoped guards disagreed about what the repository is, and the
stricter one was the wrong one.

## Change

1. `tests/docs_links.rs` enumerates the tracked Markdown with `git ls-files -z -- "*.md"` over the
   repository root. The working-tree walk, its skip list, and its directory recursion are gone.
2. The enumeration first runs `git rev-parse --show-prefix` and requires the root to be the work
   tree's root. A tree that is not a Git work tree is an explicit, loud failure with the path and
   the underlying error, never a silent pass.
3. The fragment rules are untouched: the heading-slug rules, the fence and inline-code exclusions,
   the duplicate-heading suffixes, and the punctuation handling all still apply to every tracked
   document. The six fragment unit tests pass unchanged.
4. The scope rule is now shared: both repository-scoped guards enumerate `git ls-files`, and
   `architecture/testing.md` states that where the suite-ownership table lives.
5. `tests/static_guards.rs` gains `the_markdown_fragment_guard_inspects_tracked_files_only`, which
   pins the enumeration and fails if the working-tree walk returns.

Test-only. No production source, schema, tool surface, or configuration changes.

## Requirement-to-evidence mapping

| # | Acceptance criterion | Evidence |
|---|---|---|
| 1 | With `.opencode/node_modules` present, the guard passes, and the retained transcript's two failures are gone | The vendored tree is present on this host (26 entries, including `zod/README.md`), and `cargo test --locked --features mock --test docs_links` passes with it there. The 660 tracked Markdown files are the subject; the vendored tree is not in it. |
| 2 | With a broken fragment injected into a tracked document, the guard fails and names the file and the fragment. The injection is reverted | Met by `fn tracked_broken_markdown_fragment_is_reported` in `tests/docs_links.rs`: the fragment failure list is asserted to be exactly `tracked.md -> #missing: missing fragment`. The injection lives in a temporary fixture, not in the repository. |
| 3 | Every tracked Markdown file is inspected: the tracked set is a strict subset of the walked set, and the enumeration proves it | The enumeration is `git ls-files` over the repository root, which is a strict subset of the previous working-tree walk: the walk included every untracked and ignored Markdown file under the crate root. Met by `fn untracked_markdown_is_out_of_scope` in `tests/docs_links.rs`, which writes an untracked document with a broken fragment and asserts it is not enumerated. |
| 4 | The six fragment unit tests pass unchanged | `matching_fragment_resolves`, `synthetic_broken_fragment_is_reported`, `duplicate_headings_receive_github_style_suffixes`, `punctuation_is_dropped_from_headings`, `fenced_code_fragment_is_ignored`, and `inline_code_fragment_is_ignored` are unmodified and pass. |
| 5 | The scope rule is stated once and shared with `packaging/check-repo-hygiene.sh` | Both guards enumerate `git ls-files`; `architecture/testing.md` states the rule, and the static guard pins both sides of it. |
| 6 | A tree that is not a Git work tree is handled explicitly: it either still runs against a defined file set or fails loudly. It never silently passes | Met by `fn markdown_enumeration_requires_a_git_work_tree` in `tests/docs_links.rs`: outside a work tree the enumeration returns an error naming the path and the failed Git command. |
| 7 | The canonical gate exits 0 on a host with the vendored tree present, and the hygiene guard reports ok | The gate log cited below was produced on this host, with `.opencode/node_modules` present throughout. |
| 8 | No production source, schema, tool surface, or configuration changes | The change is confined to `tests/docs_links.rs`, one new static guard, and documentation. |
| 9 | The closure record, registry row, roadmap row, and sequence-overview row read `closed` | The statuses are flipped in this commit. |

## Tests and guards run

| Command | Outcome |
|---|---|
| `cargo test --locked --features mock --test docs_links` | 11 passed, 0 failed, with the vendored tree present |
| `cargo test --locked --all-features --test docs_tool_names` | passed, 0 failed |
| `cargo test --locked --all-features --test docs_provider_inventory` | passed, 0 failed |
| `cargo test --locked --all-features --test static_guards` | 81 passed, 0 failed |
| `./packaging/check-repo-hygiene.sh` | repo-hygiene: ok |
| `python3 packaging/check-planning-consistency.py` | planning-consistency: ok |
| `RUSTUP_TOOLCHAIN=1.89.0 make check` | GATE_EXIT: 0 |
The canonical gate log for the implementation candidate is `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-implementation.log`; the gate re-run on the closing tree is retained at `~/eggsearch-evidence/2026-12-09/gate/make-check-corrective-closure.log`.


## Migration, security, and documentation

- Migration: none. Test-only; no production behaviour, schema, tool surface, or configuration
  change. The difference a developer sees is that the gate no longer fails because of a directory
  the repository does not contain.
- Security: no change to the trust model, the sanitization tiers, the credential handling, or the
  dependency policy. The guard's subject narrows to the repository the project owns; the documents
  it checks are the ones the project ships, which are the ones the project can fix. The vendored
  third-party tree is a dependency of the developer's environment, not of the repository, and is
  covered by the dependency-policy guard instead.
- Documentation: `architecture/testing.md` states that both repository-scoped guards use
  `git ls-files`, next to the suite-ownership table. `docs/test-inventory.md` describes the
  `docs_links` suite as inspecting tracked Markdown, excluding untracked files, and failing loudly
  when Git enumeration is unavailable.

## Known limitations

- The guard needs a Git work tree. A source archive or a vendored copy without `.git` cannot run
  it, and the guard fails loudly there rather than silently passing. That is the decided behaviour,
  recorded as the plan's stop condition resolution.
- The enumeration cost is one `git ls-files` invocation per run, over 660 tracked Markdown files.
- Untracked Markdown is no longer inspected at all. A developer's local notes with a broken anchor
  are out of scope by design.

## Unresolved findings by severity

- None at severity medium or above.
- Low: a Git work tree whose root is not the crate root is refused with an explicit error. The
  repository is a single crate, so the case does not arise here; a future workspace layout would
  need the enumeration adjusted.

## Recommendation

Close M012. The guard's subject is the repository it claims to check, it keeps its teeth on tracked
documents, and the scope rule is shared with the sibling hygiene guard so the two cannot drift apart
again. The vendored tree was left in place; the gate passed with it there, which is the point of the
milestone.

## Verification commands

```sh
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --features mock --test docs_links
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_tool_names
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test docs_provider_inventory
RUSTUP_TOOLCHAIN=1.89.0 cargo test --locked --all-features --test static_guards
./packaging/check-repo-hygiene.sh
python3 packaging/check-planning-consistency.py
RUSTUP_TOOLCHAIN=1.89.0 make check          # GATE_EXIT: 0
```

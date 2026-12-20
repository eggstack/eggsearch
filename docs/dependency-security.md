# Dependency security policy

eggsearch checks its complete dependency graph for known vulnerabilities,
unsound advisories, yanked versions, unapproved registries, git sources, and
licenses outside the allowlist. Duplicate versions are reported for review and
do not fail the policy by themselves.

## License allowlist

The license allowlist is based on the complete all-features dependency graph.
It contains the permissive licenses used by direct and transitive packages,
plus MPL-2.0 and CDLA-Permissive-2.0. New license families require review
before they are added. A package offering multiple license alternatives is
accepted when at least one listed license applies.

## Scoped unmaintained notices

These exact RustSec notices are temporarily ignored. Each exception is limited
to one notice, names its dependency path and capability context, and must be
reviewed by the date recorded for it. A review date cannot be more than 60 days
away, and reachable vulnerability advisories are never accepted through this
mechanism. Wildcard and crate-wide ignores are not allowed.

| Advisory | Dependency path and context | Reason | Review by |
|---|---|---|---|
| RUSTSEC-2026-0543 | `eggsearch` direct dependency and `rmcp` -> `chrono`, `schemars` -> `chrono`; every feature graph | chrono is unmaintained upstream and the advisory states no safe upgrade exists. The pinned MCP and schema stack still requires it, so no local dependency change removes the path. Track `rmcp`/`schemars` for a chrono-free release and review by the stated date. | 2026-12-31 |

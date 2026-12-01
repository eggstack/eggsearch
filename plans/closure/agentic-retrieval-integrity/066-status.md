# M066 Closure — Durable Live-Evidence Re-Take and Retention

Status: closed
Date: 2026-12-01
Candidate: commit `4cf61b2` on `release/v0.4.5` — the last commit that changes code or tests, at
which the canonical gate is green end to end; the work of this plan is records, one planning-skill
line, and one retained-evidence tree outside the repository, and it lands after that commit
Plan: `plans/implementation/agentic-retrieval-integrity/066-durable-live-evidence-retake-and-retention.md` (now `closed`; this record closes it)
Baseline: commit `83688de` on `release/v0.4.5` (M065 WP2 tail)
Corrects: the citation basis of M060, M062, and M064 under `plans/003-planning-process.md` §2.5. Their
live observations were retained in temporary directories that no longer held them, so each record
carried an `unverified` label. This plan re-took the observations and retained them durably. No
production source changed and no milestone decision is re-litigated.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | A durable retention convention stated in this plan and in `skills/eggsearch-planning/SKILL.md` beside the §2.5 rule, and used by every re-take | The convention is stated in the plan's WP1: a directory under the operator's home, `~/eggsearch-evidence/<date>/<milestone>/`, one JSON file per probe, each carrying the probe identifier, the date, the version, and the egress class. `skills/eggsearch-planning/SKILL.md` states the same path beside the §2.5 rule and now states the record shape as well: one JSON file per probe carrying the probe identifier, the date, the version, and the egress class, so a reader can open the artifact rather than trust the record's summary of it. Every artifact this plan produced carries those fields: the three sweep reports carry `date_utc`, `version`, `egress_class`, `config_digest`, and per-URL outcomes; the ClientHello capture carries `capture`, `date_utc`, `version`, and `egress_class`; each of the twelve extraction probes carries `probe_id`, `date_utc`, `server_version`, and `egress_class`. | Pass |
| WP2 | `make bot-challenge-sweep` re-run three times into the durable directory, and the per-system and overall scores recorded beside the 2026-12-01 baseline | Three runs, each written by the suite itself: `~/eggsearch-evidence/2026-12-01/m060/sweep-1.json`, `sweep-2.json`, `sweep-3.json`. Each carries `date_utc` 2026-12-01, `version` 0.4.5, `egress_class` `unclassified`, `config_digest` `fnv1a64:2b495a69576e5ed7`, and nine per-URL outcomes. All three scored **6/9** with an identical split: `anubis` 2/2, `aws-waf` 2/2, `akamai` 1/2, `cloudflare` 1/2, `datadome` 0/1. The baseline recorded 7/9, so the score moved. The re-take is recorded as a new dated observation, the 7/9 stays in M060's record as the historical baseline, and nothing was retuned. The `config_digest` is identical to the baseline's, so the move is not a configuration change. | Pass — score moved 7/9 → 6/9, reported as moved |
| WP3 | The six-page extraction record re-taken through the MCP `web_fetch` tool under the shipped default render policy, then once more under `render: "auto"`, retained durably with both policy runs | Twelve probes under `~/eggsearch-evidence/2026-12-01/m064/`, one JSON per probe named `<page>-<policy>.json`, plus `six-page-record.json` consolidating them and `raw-bodies.json` holding the raw-body marker counts. Every probe was issued through a client-owned `eggsearch mcp stdio` server at `protocolVersion` 2025-06-18 against the `web_fetch` tool, and every response was HTTP 200 with `transport: http` and `response_detail: compact`. Page identifiers: `https://quotes.toscrape.com/`, `https://quotes.toscrape.com/js/`, `https://news.ycombinator.com/`, `https://lobste.rs/`, `https://en.wikipedia.org/wiki/HTTP`, `https://github.com/rust-lang/rust`. Extracted characters under the default policy: 1,782 / 104 / 8,355 / 4,034 / 11,914 / 3,767; under `render: "auto"` the same six counts. Extracted-to-raw-body ratios: 0.1617 / 0.0179 / 0.2547 / 0.0737 / 0.0195 / 0.0118. `extraction_sparse` fired on no page. `render_suspected` fired on no page, including the thin script-rendered page, whose script density (2 of 68 tags) stays below the classifier's one-tenth floor. | Pass |
| WP4 | `tls_client_hello_capture` re-run with `EGGSEARCH_TLS_CAPTURE_PATH` into the durable directory, and the recorded observation reproduced or the difference reported | `cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored --nocapture` printed `alpn=["http/1.1"] groups=[29, 23, 24] ciphers=10 grease=false post_quantum=false` and wrote `~/eggsearch-evidence/2026-12-01/m062/clienthello-baseline.json`, carrying `capture` `tls_client_hello`, `date_utc` 2026-12-01, `version` 0.4.5, `egress_class` `loopback`, the ALPN list, the group list, and the full ten-entry cipher-suite list. The observation reproduces the recorded one exactly, with no difference to report. The h2 variant was not re-taken: M062's WP2 stays declined and re-measuring it would re-litigate a closed decision. | Pass — exact reproduction |
| WP5 | Every citation of a `/tmp` artifact in the M060, M062, and M064 records, the M060 plan's evidence note, and `plans/registry.md` replaced with the durable path, or with `unverified` where the re-take did not happen | M060's record cites `~/eggsearch-evidence/2026-12-01/m060/sweep-{1,2,3}.json` in its WP4 row, its verification run, and its recommendation, and states the 6/9 re-take beside the 7/9 baseline. M062's record cites `~/eggsearch-evidence/2026-12-01/m062/clienthello-baseline.json` in its WP1 row and its verification run, and states explicitly that the h2 capture and the lockfile delta were not re-taken and stay unverified. M064's record cites `~/eggsearch-evidence/2026-12-01/m064/` in its WP4 row and its verification run and names the six URLs. The M060 plan's evidence note carries the retained re-take with its digest and per-entry outcomes, and states that the twelve-entry preliminary probe was not re-taken. `plans/registry.md` carries the durable path for all three milestones. One further dangling citation was found and withdrawn: M059's record cited `/tmp/eggsearch-m060/sweep-baseline-1.json` as a retained path, and now cites the retained re-take. `python3 packaging/check-planning-consistency.py` exits 0. | Pass |

## Deviations

- **The six original page URLs were never recorded, so the re-take could not replay an identified set.** M064's record named six page families and their character counts but no URLs. Inventing a URL set and calling it the original would have fabricated a citation, so the re-take fixes six concrete URLs in the plan's named families, states them in M064's record, and labels the result a fresh dated observation over the same families. Two of the six counts reproduced the earlier record exactly (1,782 and 104 characters) and four moved.
- **The re-take's overall sweep score is lower than the baseline.** Three runs scored 6/9 against a recorded 7/9. The move is one entry, `https://www.accuweather.com/`, which the baseline recorded as a pass and which now returns a 403 with `browser escalation exceeded the call budget`. The identical `config_digest` rules out a configuration cause; the origin's behaviour on this egress is the remaining explanation and this plan does not test it further. Nothing was retuned to recover the missing point.
- **Four of the twelve extraction probes reused a cached raw body.** The `render: "auto"` runs of the first four pages report `cache_status: hit` because the default run had just fetched the same URL; the last two pages are `not_cacheable` and were fetched on both runs. The classifier therefore saw the same body on both policies for those four pages, which is the right input for a policy comparison, but it means the `auto` run of those pages was not a second network fetch.
- **The `render_suspected` signal did not fire on the page that motivated it.** The plan asked for the `auto` run "so the `render_suspected` signal is exercised where it applies". On the thin script-rendered page it does not apply: the page carries two script tags out of 68 tags, below the classifier's one-tenth density floor. The signal is exercised in the sense that the code path ran on a thin, scripted page and correctly declined to fire; the plan's wording implies a firing case that this page is not. Recorded as a finding rather than a defect, and the limitation is named in M064's record.
- **M064 keeps the `conditionally closed` label although its named condition is met.** The condition was "WP4's live record is re-taken and durably retained", and it now is. Lifting the label is a status transition owned by the registry, and this plan's contract is "evidence and record corrections only", so the transition is recommended here and not performed. M064's record states the same.

## Verification run

- `make bot-challenge-sweep REPORT=~/eggsearch-evidence/2026-12-01/m060/sweep-{1,2,3}.json EGRESS_CLASS=unclassified`: three runs, exit 0 each, 8.07 s / 8.50 s / 8.06 s, 6/9 on every run, reports written outside the repository.
- `cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored --nocapture`: exit 0, 1 passed, 5.01 s, capture written to the durable path.
- Twelve `web_fetch` calls over `mcp stdio`: all exit 0, six pages × two policies, every response HTTP 200.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate.
- `git diff --check`: clean.

## Invariants held

- No production source changed. `src/` is untouched by this plan; the whole diff is records, one planning-skill line, and the evidence tree outside the repository.
- The nine advertised tools, twelve callable names, aliases, accepted arguments, error codes, providers, default sets, and trust framing are untouched, and no advertised fingerprint moved.
- Live re-takes are diagnostics, never gates: `bot-challenge-sweep` is still not in `make check` and not in CI, and no probe was added to either.
- A number that moved is reported as moved. The baseline 7/9 and the four moved character counts stay in their records beside the re-take.
- M062's WP2 gate stays declined and was not re-measured; no default was changed and no manifest entry was touched.
- No observation is cited from a path that does not hold it. Where a re-take did not happen — the twelve-entry preliminary probe, the h2 capture, the h2 lockfile delta — the artifact stays written as unverified.

## Known limitations

- The evidence tree lives outside the repository under `~/eggsearch-evidence/`, so it is durable against a session but not against the machine. It is named by path in every record that cites it.
- The re-take is one egress on one date. It qualifies the earlier numbers; it does not make them reproducible by a third party who cannot reach those origins.
- The sweep's failing-entry set changed on the same date as the baseline, which shows that a per-entry failure is not a stable identity — the same limitation M060's record already names.
- Four extraction probes reused a cached raw body, so the `auto` policy comparison on those pages is a classifier comparison rather than a second fetch.
- The GitHub repository page moved from 5,002 to 3,767 extracted characters, which is consistent with a different page variant being served but was not investigated; the re-take records what it measured.
- M064 remains labelled `conditionally closed`. That is a deliberate deferral of a status transition, not an unmet condition.

## Recommendation

Closed. The three milestones whose live evidence was lost now cite retained artifacts a reader can open: the M060 sweep at 6/9 in three reports, the M062 ClientHello capture reproducing the recorded observation exactly, and the M064 six-page extraction record over six named URLs under both render policies. The observations that were not re-taken — the twelve-entry preliminary probe, the h2 capture, and the h2 lockfile delta — remain written as unverified rather than quietly dropped. The convention that prevents a repeat is stated where the next closure record will read it. Recommended follow-up, outside this plan: promote M064 to `closed` in `plans/registry.md` and the roadmap, since the condition its label names is met.

# M060 Closure — Bot-Challenge Conformance Sweep

Status: closed
Date: 2026-12-01
Candidate: commit `0d995c8` (based on `9ebf3d2`) on `release/v0.4.5` — the M060 working tree (one new opt-in suite, one Makefile target, documentation), landed as one closure commit
Plan: `plans/implementation/agentic-retrieval-integrity/060-bot-challenge-conformance-sweep.md` (now `closed`; this record closes it)
Baseline: commit `b61fe92` (`origin/main`, released as 0.4.5)
Corrects: none closed. Supplies the measurement prerequisite that M062's WP2 gate names, and is the first consumer of M059's escalation path.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | An opt-in, network-free-at-compile-time suite over a bounded table of at most two URLs per system, with every entry backed by a recorded initial observation | `tests/bot_challenge_sweep.rs` opens with `#![cfg(feature = "live-smoke")]` and holds exactly one `#[ignore]` test, `bot_challenge_sweep_measures_per_system_coverage`. `SWEEP_TABLE` holds nine entries: `cloudflare` (stackoverflow, 3m), `akamai` (nike, accuweather), `aws-waf` (espn, zillow), `anubis` (lore.kernel.org, sourceware.org), `datadome` (yelp). Every expected phrase is page content that a wall page does not carry (`Stack Overflow`, `What the world needs next`, `BEST OF NIKE RUNNING`, `Privacy Promise`, `All of ESPN`, `About Zillow's Recommendations`, `Linux`, `Sourceware Bugzilla`, `reviews`). `cargo test --locked --features live-smoke --test bot_challenge_sweep -- --list` compiles the suite and lists it with no network access; the suite is skipped unless `--ignored` is passed. The per-entry observations are the plan's evidence note. | Pass |
| WP2 | Bounded worker pool, one request per URL, the shipped default transport and timeouts, a case-insensitive phrase match on extracted text, bounded failure reasons, per-system and overall scores, and a runtime estimate in the plan header | `run_sweep` drives the table through `futures::stream::buffer_unordered(SWEEP_WORKERS)` with `SWEEP_WORKERS = 4`; each entry issues exactly one `web_fetch` call with `render: "auto"`, so M059's escalation is exercised on the shipped path rather than a private client. `probe` scores on `text.to_lowercase().contains(expected.to_lowercase())`. `print_summary` prints per-system `passed/total`, the overall score, and one bounded failure line per failure, using the existing `FetchError` display. The plan header carries the runtime estimate; the observed nine-entry run finishes in 8.05 s. | Pass |
| WP3 | A machine-readable report bundle outside the repository carrying the date, the egress identity class, the resolved config digest, the version, per-URL outcomes, and failure reasons; an in-repository path is refused | `write_report` emits `date_utc`, `version`, `egress_class`, `config_digest`, `totals`, `systems`, and per-URL `outcomes` with `system`, `url`, `passed`, `transport`, and `detail`. `config_digest` hashes the resolved non-credential fetch, browser, and challenge settings with the existing `FnvHasher`. `refuse_repository_path` resolves the path against `CARGO_MANIFEST_DIR` and panics with a clear message when the normalized path is inside the work tree. The report path arrives through `EGGSEARCH_BOT_SWEEP_REPORT` and the egress class through `EGGSEARCH_BOT_SWEEP_EGRESS_CLASS`. | Pass |
| WP4 | A dated, egress-specific baseline recorded in the plan's evidence note, with its report path named, and no tuning toward a flattering score | The plan's evidence note records the nine entries with their date (2026-12-01), egress class (`unclassified`), and outcome. Three consecutive baseline runs each scored 7/9 with the identical per-system split, written to `/tmp/eggsearch-m060/sweep-baseline-1.json`, `sweep-baseline-2.json`, and `sweep-baseline-3.json`. That path no longer holds the artifacts, so under `plans/003-planning-process.md` §2.5 the scores are recorded as unverified rather than cited as evidence; M066 WP2 re-takes them. The two failures were left as failures and were not retuned away. | Pass (record); artifact unverified |

## Deviations

- **`--report <path>` is delivered as an environment variable.** libtest rejects an unknown flag: `cargo test -- --report x` fails with `error: Unrecognized option: 'report'`. The report path is therefore taken from `EGGSEARCH_BOT_SWEEP_REPORT` and the egress class from `EGGSEARCH_BOT_SWEEP_EGRESS_CLASS`, with the convenience target `make bot-challenge-sweep REPORT=<path> EGRESS_CLASS=<class>` setting both. The plan's intent — a named report path, refused inside the work tree, retained outside it — is unchanged.
- **The table is nine entries, not the plan's starter twelve.** The plan sets twelve as a ceiling and requires each entry to carry a recorded initial observation. The retained nine are the entries whose system attribution is carried by an observed response header and whose outcome was stable across three consecutive runs. The preliminary twelve-entry probe was written to `/tmp/eggsearch-m060/initial-sweep.json` (9/12) and is not retained; it is recorded as unverified, and M066 WP2 re-takes the baseline.
- **No PerimeterX entry is claimed.** The preliminary probe attributed `indeed.com` and `zillow.com` to PerimeterX, but that attribution did not survive header inspection: `zillow.com` presents a CloudFront response and is recorded as `aws-waf`, and no PerimeterX signal was observed for `indeed.com`, so it was dropped rather than carried on a guess. PerimeterX is therefore an unmeasured system in this baseline, not a covered one.
- **The system column records observed attribution, not a marketing label.** Cloudflare is evidenced by Cloudflare response headers, Akamai by `ak_p` and `AkamaiGHost`, AWS WAF by `x-amzn-waf-action: challenge`, Anubis by its published proof-of-work interstitial, and DataDome by `server: DataDome`. No label was assigned to a host that did not present it.

## Verification run

- `cargo test --locked --features live-smoke --test bot_challenge_sweep -- --list`: exit 0, compiles without network.
- `cargo test --locked --features live-smoke --test bot_challenge_sweep -- --ignored --nocapture`: exit 0. Nine entries, four bounded workers, 8.05 s wall clock, per-system and overall scores printed, two failures reported with bounded reasons, report bundle written outside the repository.
- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. 103 test-binary results reported `ok`, 0 failed. The sweep is not part of `check`: it is not in the `check` target, not in CI, and the `bot-challenge-sweep` Makefile target is standalone. Under `--all-features` the suite compiles but stays ignored, so the gate never touches the network.
- `git diff --check`: clean.
- Live sweep (supplemental, not a gate): three consecutive baseline runs were written to `/tmp/eggsearch-m060/sweep-baseline-1.json`, `sweep-baseline-2.json`, and `sweep-baseline-3.json`, dated 2026-12-01, egress class `unclassified`, config digest `fnv1a64:2b495a69576e5ed7`, version `0.4.5`. Entry identifiers are the table's URLs; `https://stackoverflow.com/questions/11227809` and `https://www.yelp.com/` are the two failing entries. **That path no longer holds the artifacts**, so under `plans/003-planning-process.md` §2.5 the observation is recorded as unverified rather than cited; M066 WP2 re-takes the three runs into a durable directory outside the repository. No transcript is reproduced here.

## Invariants held

- The suite is a diagnostic: it is not wired into `make check`, not run in CI, and is not cited as an acceptance criterion for another milestone.
- No production source changed. `src/` is untouched by this milestone.
- The advertised surface is unchanged: nine advertised tools, twelve callable names, aliases, arguments, providers, default sets, error codes, and trust framing are untouched.
- The sweep issues one request per URL per run with no retry beyond the product's own behaviour, and it writes nothing inside the repository.
- A score is stated as an egress-specific, dated observation, never as a product claim.

## Known limitations

- The baseline is nine entries over five systems from one unclassified egress on 2026-12-01. It is a floor for future comparison, not a coverage claim: a score here says nothing about an origin that was not in the table.
- PerimeterX is unmeasured. A future table revision needs a real observation and a real header before the system appears.
- Two entries fail on this egress. `stackoverflow.com` returns `403`, is escalated once, and the browser receives the same `403`; `yelp.com` returns `403` with `server: DataDome`. Neither is a defect eggsearch can close by itself.
- The failure reason for an escalated entry varies between `browser escalation failed: HTTP error: 403` and `browser escalation exceeded the call budget` depending on the wall's timing, so a per-entry failure string is not a stable identity.
- The report carries no response headers, so a re-run cannot re-derive the attribution; the attribution lives in the plan's evidence note.

## Recommendation

Closed. M060 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record. The recorded scores stand as the reference point M062's WP2 gate was measured against, with the caveat this revision adds: the artifacts behind them were not retained, so the scores are unverified and M066 WP2 re-takes them.

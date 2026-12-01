# M062 Closure — Client TLS Posture: Protocol Currency and the Impersonation Boundary

Status: closed
Date: 2026-12-01
Candidate: commit `0d995c8` (based on `9ebf3d2`) on `release/v0.4.5` — the M062 working tree (one new opt-in capture suite, one operator document, the ADR-0028 status transition), landed as one closure commit
Plan: `plans/implementation/agentic-retrieval-integrity/062-client-tls-posture-protocol-currency-and-impersonation-boundary.md` (now `closed`; this record closes it)
Baseline: commit `b61fe92` (`origin/main`, released as 0.4.5)
Corrects: nothing closed. Records the transport half of the 2026-12-01 comparison.
Prerequisite: ADR-0028, which the maintainer accepted on 2026-12-01. That acceptance is a status transition only: the decision's bullets are unchanged, and the record states that acceptance is a decision, not evidence.

## Requirement-to-evidence matrix

| WP | Requirement | Evidence | Result |
|---|---|---|---|
| WP1 | A re-runnable, loopback-only negative control that records what eggsearch's TLS stack actually offers, refuses an in-repository output path, and fails rather than reporting an empty capture as success | `tests/tls_client_hello_capture.rs` opens with `#![cfg(feature = "live-smoke")]` and holds one `#[ignore]` test. It binds a loopback `TcpListener` on an ephemeral port, drives the shipped `FetchClient` at it, reads the handshake record, and parses the ClientHello: `parse_client_hello` returns `None` for a malformed or absent hello and the test then panics with the captured byte count and prefix rather than reporting success. `refuse_repository_path` panics when the output path resolves inside the work tree. The capture records the ALPN list, the supported groups, the cipher-suite list, and the presence of GREASE and of a post-quantum group (`X25519MLKEM768`, `SECP256R1MLKEM768`, `X25519Kyber768Draft00`). The capture taken on 2026-12-01 reproduced the ADR-0028 observation exactly: `alpn=["http/1.1"] groups=[29, 23, 24] ciphers=10 grease=false post_quantum=false`, version `0.4.5`. It was written to `/tmp/eggsearch-m062/clienthello-baseline.json`, which no longer holds it, so under `plans/003-planning-process.md` §2.5 the numbers are recorded as unverified; M066 WP4 re-takes the capture. The suite itself is committed and re-runnable. | Pass (suite); capture unverified |
| WP2 | HTTP/2 protocol currency, double-gated on ADR-0028 acceptance and a non-zero M060 delta attributable to protocol negotiation, with the negotiated protocol asserted and the per-origin request bound re-derived under multiplexing | The mechanism was confirmed: adding `transport-http2` to the `eggfetch-core` feature list flips the offered ALPN to `["h2", "http/1.1"]` with the same groups, cipher count, GREASE flag, and post-quantum flag (the h2 capture was written to `/tmp/eggsearch-m062/clienthello-http2.json`, which no longer holds it, so that observation is unverified). The M060 delta was then measured against the recorded baseline: the baseline scored 7/9 in each of three consecutive runs, and the h2 build scored 6/9, 7/9, and 6/9. The delta is zero-to-negative and never positive, so the gate is not satisfied and WP2 is declined. The manifest and the lockfile were reverted in full: `git diff --stat Cargo.toml Cargo.lock` is empty, `transport-http2` does not appear in `Cargo.toml`, and the `http/1.1` default stands as the recorded outcome. The negotiated-protocol assertions and the per-origin request-bound regression were part of the package that lands only if WP2 lands, so neither was written. | Declined — gate not satisfied |
| WP3 | A named partial profile selection, startable only when the transport owner exposes one; not startable here | Not started, and no local stand-in was written. `eggfetch-core` 0.2.2 (crates.io) exposes only `TlsConfigBuilder::crypto_provider(Arc<rustls::crypto::CryptoProvider>)`; constructing a `CryptoProvider` inside eggsearch would make eggsearch the owner of cipher-suite and key-exchange-group lists, which is the exact ownership boundary ADR-0028 draws. The plan's stop condition is therefore met as written: no local `CryptoProvider` was implemented as a substitute. | Not started — upstream blocker recorded |
| WP4 | Operator documentation of what eggsearch presents and why an origin may refuse it, with no profile shipped by default and partial matching stated as partial | `docs/transport-posture.md` records the honest rustls identity on the plain HTTP path, the solver ladder for proof-of-work walls, Chrome escalation for script-completed walls, and the four reasons an origin may refuse for reasons unrelated to the TLS identity. It states that no profile ships by default, that none can be configured today, and that a profile would be partial by construction because rustls cannot express extension order. `README.md` links it from "Developing it". The document names no profile and describes no impersonation, and every tool and provider name it uses is code-derived. | Pass |

## Deviations

- **WP2 is declined rather than accepted.** The plan's acceptance rule is explicit: "WP2 shows a non-zero M060 delta and the per-origin request bound still holds under multiplexing. If it does not, WP2 is not accepted, and the status quo stands as the recorded outcome rather than as a silent default." The measured delta was zero-to-negative across three paired runs, so the gate was not satisfied and the manifest change was reverted rather than kept on the strength of the mechanism alone.
- **The h2 measurement used a temporary manifest change that is not part of this closure.** The build was produced by adding `transport-http2` to the `eggfetch-core` feature list, measuring, and reverting. The lockfile delta that change produced was written to `/tmp/eggsearch-m062/lock-http2.diff` (one added dependency edge, `h2`) with the feature trees before and after at `/tmp/eggsearch-m062/tree-before.txt` and `tree-after.txt`; those paths no longer hold the files, so the delta is unverified. Nothing of that change lands.
- **The capture output path is an environment variable.** `EGGSEARCH_TLS_CAPTURE_PATH` names the output, matching the M060 idiom, because the suite is a libtest binary and libtest rejects unknown flags.

## Verification run

- `cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored --nocapture`: exit 0. Prints `alpn=["http/1.1"] groups=[29, 23, 24] ciphers=10 grease=false post_quantum=false` and writes the capture bundle.
- `cargo tree -e features -i eggfetch-core` before and after the WP2 measurement: the baseline tree has no `transport-http2`; the measurement tree has it and retains `standard-http1`. The baseline tree is the shipped one.
- `make check` (Rust 1.89, canonical gate): exit 0 on the candidate. 103 test-binary results reported `ok`, 0 failed. `Cargo.toml` and `Cargo.lock` are unchanged from the baseline, so no size profile moved and `make release-check` was not required.
- `python3 packaging/check-planning-consistency.py`: exit 0.
- `git diff --check`: clean.
- Live-trial evidence (supplemental, not a gate): the loopback ClientHello capture was written to `/tmp/eggsearch-m062/clienthello-baseline.json` (identifier `tls_client_hello`, version `0.4.5`, date 2026-12-01) and the paired h2 capture to `/tmp/eggsearch-m062/clienthello-http2.json`; the M060 sweeps that carry the delta were written to `/tmp/eggsearch-m060/sweep-*.json`. **Those paths no longer hold the artifacts**, so under `plans/003-planning-process.md` §2.5 the observations are recorded as unverified rather than cited; M066 WP2 and WP4 re-take them into a durable directory outside the repository. No transcript is reproduced here.

## Invariants held

- ADR-0028's acceptance is a status transition only. Its decision bullets are unchanged, no `plans/000-long-term-specification.md` §4 transport capability is amended, and the record states that acceptance is a decision, not evidence.
- No MCP tool, alias, argument, provider, default set, error code, or advertised fingerprint changed.
- The shipped wire behaviour is unchanged: no profile, `http/1.1` ALPN, and `Cargo.toml` and `Cargo.lock` are byte-identical to the baseline.
- No new dependency, no vendored TLS stack, no BoringSSL, no `boring`, no `tokio-boring`, no `rquest`, and no byte-level ClientHello or HTTP/2 SETTINGS control.
- `validate_fetch_target`'s resolved-address pinning is unchanged, and `OriginController` remains the sole retry authority.
- No code identifier, configuration key, or document describes a profile as impersonating a browser, and no user-agent fallback ladder was added.

## Known limitations

- The ClientHello capture is loopback-only by design, so it records what eggsearch offers and never what a remote origin observes.
- rustls cannot express a browser's extension order, so cipher-suite and key-exchange-group order are the only matchable parts of a profile; the HTTP/2 SETTINGS fingerprint stays whatever the HTTP stack emits.
- The M060 baseline covers nine entries over five systems from one unclassified egress. A transport change measured against it can show a delta for those entries only.
- PerimeterX is unmeasured in the baseline, so no claim either way is available for that system.
- WP3 remains blocked on an upstream release. The configuration key's shape is described in the plan, but no key exists in eggsearch today.

## Recommendation

Closed. M062 is `closed` in the plan, `plans/registry.md`, and the roadmap, committed together with this record, with WP2 declined on the measured evidence and WP3 recorded as not started with its upstream blocker named. The `http/1.1` default is the recorded outcome, not a silent default. The captures and sweep bundles behind WP1 and WP2 were not retained, so those observations are recorded as unverified; the milestone changed no shipped behaviour, and M066 WP2 and WP4 re-take them.

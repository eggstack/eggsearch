# M062 — Client TLS Posture: Protocol Currency and the Impersonation Boundary

Status: closed
Date: 2026-12-01
Subsystem: agentic retrieval integrity (transport boundary; keyless reachability)
Milestone class: capability (reachability; transport posture)
Baseline: commit `b61fe92548ddf245f2d107f401bdb9f9467f133c` (`origin/main`, released as 0.4.5)
Requires: ADR-0028, accepted on 2026-12-01 by the maintainer. That acceptance is a status
transition only and no package here is authorised by it; WP2 is additionally gated on an M060
measurement.
Corrects: nothing closed. Records the transport half of the 2026-12-01 sharp-search comparison.
Decision authority: ADR-0028 (accepted 2026-12-01); ADR-0002
(transport ownership); ADR-0019 §5–§6 (identity rules, unchanged and not amended); ADR-0006
(keyless retrieval); `plans/003-planning-process.md` §7. User approval of the 2026-12-01
comparison.

References: `plans/000-long-term-specification.md` §4; ADR-0002; ADR-0006; ADR-0019; ADR-0028;
`Cargo.toml`; `src/fetch/client.rs`; `src/fetch/origin.rs`; `src/core/config.rs`;
`architecture/fetch.md`; `architecture/hardening.md`;
`plans/implementation/agentic-retrieval-integrity/060-bot-challenge-conformance-sweep.md`.

## Objective

Record, and bound, the only two transport-side changes the 2026-12-01 comparison justifies: advertising
HTTP/2 as protocol currency, and — separately, and only if ever authorised — an operator-selected,
explicitly partial TLS profile. Refuse full ClientHello impersonation for this release train. Keep the
browser as the mechanism that clears script-completed walls.

This plan changes no behaviour. It exists so the recommendation in ADR-0028 is actionable, so the
eggsearch-side work is written down with its gates, and so the cross-repository dependency on eggfetch
is stated rather than discovered late.

## Evidence (2026-12-01)

ClientHello observed from the shipped 0.4.5 binary against `lore.kernel.org`: ALPN advertises
`http/1.1` only; three named groups (`x25519`, `secp256r1`, `secp384r1`); no GREASE;
no `X25519MLKEM768`; a short fixed cipher list. A current browser advertises `h2`, a different
group order including a post-quantum hybrid, GREASE, and a much larger extension set.

Mechanism, verified in the exact pin `eggfetch-core 0.2.2`:

- `Cargo.toml:71` selects `standard-http1`; `transport-http2` is absent.
- `src/tls.rs:337-341` — `alpn_protocols` is `[h2, http/1.1]` under
  `transport-http2` and `[http/1.1]` otherwise.
- `src/client/connectors.rs:167-181` — `configure_tls_alpn` clears and rebuilds the ALPN list
  from the negotiation policy on every client path, so the `tls.rs` default is not the code path a
  client actually uses.
- `src/http_version.rs:65-82` — `from_policy` silently downgrades `Auto` to
  `Http1Only` when `transport-http2` is not compiled in.
- eggsearch never sets `HttpVersionPolicy` (no reference anywhere in `src/`), and the crate
  default is `Auto`.

Consequence: adding `transport-http2` to the feature list flips ALPN to `[h2, http/1.1]` with
no Rust source change at all. That is precisely why the change needs a measurement gate rather than a
code milestone: it is one manifest token that alters connection reuse for every fetch, and nothing today
shows it buys an outcome.

Negative controls established the same day, and they bound what may be claimed:

- Three Anubis hosts returned `200` with `[search.challenge] enabled = false`, so they evidence
  neither solver coverage nor any TLS effect. They must not be cited as either.
- `stackoverflow.com` returned `403` independently of this posture. That is M059's defect (the
  fetch path discards the non-2xx body), not a TLS observation, and this plan does not own it.

### Why an honest identity is the current default

rustls cannot express a browser's extension order at all. Anything short of a BoringSSL-class stack is
therefore partial by construction: cipher and group order can be matched, extension order and presence
cannot, and the HTTP/2 SETTINGS fingerprint remains whatever hyper emits. A fingerprint that is nearly a
browser's is not obviously better than an honest one, which is why ADR-0028 refuses to adopt any profile
without a measured delta.

## Contract and invariants

- No MCP tool, alias, argument, provider, default set, error code, or advertised fingerprint changes.
- `validate_fetch_target`'s resolved-address pinning is unchanged on every hop
  (`architecture/hardening.md`).
- `OriginController` remains sole retry authority, and its per-origin permit bound must still hold
  under multiplexing if WP2 lands.
- No profile is applied to an authenticated request, and none is combined with a third-party
  user-agent claim (ADR-0019 §5).
- Defaults preserve today's wire behaviour exactly: no profile, `http/1.1` ALPN.
- No code identifier, configuration key, or document may describe a profile as impersonating a browser.
  Partial matching is always stated as partial.

## Expected production changes

WP2 only, and only after both gates: one feature token in `Cargo.toml`, plus a regression that
asserts the negotiated protocol and the per-origin bound. WP1 adds an opt-in test and no production code.
WP3 adds one configuration key that forwards a name to eggfetch, and cannot start until eggfetch exposes
that name. WP4 is documentation. No new dependency, no crypto stack, no BoringSSL, no source-level
transport work.

## Work packages

### WP1 — Loopback ClientHello capture (S, evidence-only)

Turn the informal 2026-12-01 observation into a retained, re-runnable negative control, which is what
ADR-0028 § Verification requires before any profile can be defended.

- `tests/tls_client_hello_capture.rs`, under `#![cfg(feature = "live-smoke")]` plus
  `#[ignore]`, following M060's opt-in idiom.
- Takes an output path and refuses any path inside the work tree, so no capture can be committed.
- Binds a loopback `TcpListener` on an ephemeral port, drives one fetch client at it, reads the
  ClientHello record, and records the ALPN list, supported groups, cipher suites, and the presence of
  GREASE or a post-quantum group.
- Parses only what it reports. A malformed or absent ClientHello fails the test; it never reports an
  empty capture as success.
- Loopback only. No external host, never in CI.

Evidence: the retained capture file, its exact command, and the binary version it was taken from.

### WP2 — HTTP/2 protocol currency (M, double-gated)

Gate: ADR-0028 accepted and M060 reporting a non-zero delta attributable to protocol negotiation. This
plan may not waive either gate, and neither is satisfied by a `200`, which proves nothing on its own.

- Add `transport-http2` to the `eggfetch-core` feature list at `Cargo.toml:71`, keeping
  `standard-http1`, `advanced-routing`, `redirects`, `tls-rustls`, `json`,
  `compression-gzip`, `compression-brotli`, and `proxy` unchanged.
- Confirm the h2 path is reachable through the enabled routing and proxy features — `proxy` currently
  pulls `http1`. If `standard-http2` or `native-http2` proves necessary, record why before
  adding it.
- Assert the negotiated protocol, not merely the advertised ALPN: a loopback h2 server must negotiate
  `h2`, and a loopback http/1-only server must still succeed.
- Re-derive the per-origin bound under multiplexing. `OriginController::acquire`
  (`src/fetch/origin.rs:105`) hands out one permit per request against a per-origin semaphore. An h2
  connection multiplexes streams, so the permit count must still bound concurrent requests to an origin,
  not merely connections. Add a regression that fails if the request-level bound is exceeded.
- Record pre/post ClientHello through WP1 and the binary-size delta across the seven release targets.

Do not bundle a profile with this change. It needs no profile abstraction, and it must be measurable on
its own.

### WP3 — Named partial profile selection (S, not startable here)

Hard-blocked on an eggfetch release that exposes a named TLS profile selection API. `eggfetch-core
0.2.2` exposes only `TlsConfigBuilder::crypto_provider(Arc<rustls::crypto::CryptoProvider>)`
(`src/tls.rs:776`), and constructing a `CryptoProvider` would make eggsearch the owner of
cipher and group lists — the ownership violation ADR-0028 exists to prevent.

Shape once unblocked:

- One `[fetch]` key selecting a profile by name, absent by default.
- An unknown name is a configuration error at startup, never a silent fallback — the
  `ExplicitPathInvalid` precedent, where an explicit value never degrades silently.
- The name is forwarded to eggfetch. eggsearch does not construct, inspect, or vendor a TLS stack.
- Documented as matching cipher-suite and key-exchange-group order only, never as browser
  impersonation, with the operator-owned terms-of-service caveat.

Stop: do not implement a local `CryptoProvider` as a stand-in. That is the exact boundary ADR-0028
draws.

### WP4 — Operator documentation of the posture (S)

Document what eggsearch presents and why an origin may refuse it: honest rustls identity on the plain
HTTP path, the solver ladder for proof-of-work walls, and Chrome escalation for script-completed walls.
State plainly that no profile ships by default, and that a profile is partial by construction because
rustls cannot express extension order. `docs/` only, so no documentation-contract inventory moves,
and every provider and tool name stays code-derived.

## Ordering and dependencies

```text
ADR-0028 accepted (user decision)
    --> WP2 gate 2: M060 delta non-zero  --> WP2
WP1 (evidence only, no production change)  --> supplies the negative control WP2 reports against
upstream: eggfetch named profile API        --> WP3
WP4 (documentation)                         --> independent
```

WP1 is evidence-only and changes no production byte, so it may be scheduled before acceptance to
establish the baseline the ADR demands. Nothing else may.

M060 is the measurement prerequisite here for the same reason it is for every bot-wall claim: without a
per-system sweep, a transport change is indistinguishable from a lucky egress.

## Verification

- `cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored --nocapture`
  with an output path outside the work tree.
- `cargo tree -e features -i eggfetch-core` before and after WP2, showing `transport-http2` and
  that `standard-http1` is retained.
- `make check` on the exact candidate: fmt, clippy, feature-off parity, all-features tests, hygiene,
  dependency policy, packaging.
- `make release-check` if the manifest change moves the size profile.
- The per-origin request-bound regression under h2.
- An M060 report showing the delta, retained outside the repository with the run identified, and the
  negative control (profile off) reproducing today's ClientHello.

## Compatibility and migration

No MCP surface change. WP2 alters the transport for every fetch and is the only package that can change
observable behaviour, which is why its gate is measurement-first. A configuration naming a profile must
round-trip and must fail closed on an unknown name. Existing configurations are unaffected because the
key is absent by default and the default negotiation is unchanged.

## Acceptance criteria

- ADR-0028 is `accepted`, and that transition is made by the user, not by this plan.
- WP1's negative control reproduces the 2026-12-01 ALPN observation, and the capture is retained outside
  the repository with its command enumerated.
- WP2 shows a non-zero M060 delta and the per-origin request bound still holds under multiplexing. If it
  does not, WP2 is not accepted, and the status quo stands as the recorded outcome rather than as a
  silent default.
- WP3 is not started, and its blocker is recorded with the missing upstream API named.
- `make check` is green on the exact candidate for whatever actually lands.
- `plans/registry.md` and the roadmap status line reflect the real state.

## Stop conditions and non-goals

Stop if a package would need a new dependency, a vendored TLS stack, or a `CryptoProvider` constructed
inside eggsearch.

Do not implement full impersonation. No BoringSSL, no `boring`, `tokio-boring`, or `rquest`,
and no byte-level ClientHello or HTTP/2 SETTINGS control. The reason is recorded rather than assumed: a
C/C++ toolchain across seven cross-compiled release targets is not a dependency the policy admits for an
unmeasured benefit.

Do not implement a user-agent fallback ladder. Presenting a link-preview crawler's identity is a named
third party under ADR-0019 §5; M059's non-goals own that refusal and this plan does not reopen it.

Do not present a profile as browser identity, and do not add a default-on profile.

Do not treat this plan as authorising anything. It does not amend ADR-0019 or ADR-0002, and it
changes no current behaviour. Its packages are authorised only by their own gates; WP2's gate was not
satisfied and WP3's blocker is still upstream.

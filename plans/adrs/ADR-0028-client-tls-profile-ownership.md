# ADR-0028: Client TLS Profile Ownership and the Impersonation Boundary

Status: accepted
Date: 2026-12-01
Accepted: 2026-12-01 (maintainer instruction: "accept ADR-0028 and implement M059-M062 in order to complete the workstream agentic-retrieval-integrity-roadmap.md in full")
Decision owners: project maintainers
Affected subsystems: transport boundary; fetch; keyless reachability; dependency policy; packaging and cross-compilation.
Affected long-term sections: none. No tier below is adopted by this acceptance; adopting one
would amend the transport capability list in `plans/000-long-term-specification.md` §4 and nothing
else.
Related: ADR-0002 (eggfetch transport ownership); ADR-0019 (browser identity — this record answers
the question its alternative 6 deferred and does not supersede it); ADR-0006 (keyless retrieval);
ADR-0017 (fetch-path challenge resolution).

## Context and forces

On 2026-12-01 a comparison was run against `Belluxx/sharp-search`, which reports 66% on a
self-reported bot-detection set. Its largest single mechanism is TLS and HTTP/2 fingerprint
impersonation: the client is `curl_cffi` with `impersonate="safari"`. Its proof-of-work coverage is
nil — it detects Anubis and retries under a different user agent rather than solving anything.

eggsearch's posture differs on both axes. It solves Anubis (`fast`, `slow`, `preact`,
`metarefresh`, `sha256`) and ALTCHA (`PBKDF2/SHA-256`), and it escalates script-completed walls to a
real Chrome. But its plain-HTTP path presents a rustls ClientHello that is plainly not browser-like.
Observed from the shipped 0.4.5 binary against `lore.kernel.org` on 2026-12-01: ALPN advertises
`http/1.1` only; three named groups (x25519, secp256r1, secp384r1); no GREASE; no `X25519MLKEM768`; a
short fixed cipher list. A current browser advertises `h2`, a different group order including a
post-quantum hybrid, GREASE, and a much larger extension set.

Two facts make that observation actionable rather than fatal.

**The pinned dependency already exposes the levers.** `eggfetch-core` 0.2.2 — the exact pin in
`Cargo.lock` — carries a `transport-http2` feature that sets `alpn_protocols` to
`[h2, http/1.1]` (`src/tls.rs:338-344`), and a public
`TlsConfigBuilder::crypto_provider(Arc<rustls::crypto::CryptoProvider>)` hook (`src/tls.rs:776`);
a `CryptoProvider` carries `cipher_suites` and `kx_groups`. eggsearch selects `standard-http1`, so
HTTP/2 is compiled out and the ALPN stays `http/1.1` only. This is a build-profile fact, not a
library limitation.

**ADR-0019 did not forbid this.** Alternative 6 rejected hand-rolling impersonation *inside
eggsearch*, on the grounds that the TLS stack belongs to eggfetch under ADR-0002, and closed by
calling the question "a transport-owner dependency decision, not a solver detail." That decision has
never been taken. This record takes it up; it does not reopen the identity rules in ADR-0019 §5.

The forces: retrieval is the product goal; the dependency posture is audited and cross-compiled to
seven release targets; rustls cannot express a browser's extension order at all; a fingerprint that
is *nearly* a browser's is not obviously better than an honest one; and no measurement yet exists
showing that any profile would change an outcome for eggsearch.

## Considered alternatives

1. **Status quo.** Honest identity on the HTTP path; a real Chrome when a wall demands it.
2. **Protocol currency only.** Enable `transport-http2`. ALPN becomes `[h2, http/1.1]`. This is not
   impersonation — offering HTTP/2 is ordinary client behaviour — and it is available in the current
   pin without a version bump.
3. **A named client TLS profile** through the existing `crypto_provider` hook: a named cipher-suite
   order and kx-group order. It changes JA3's cipher field and the group list, but not extension
   order or presence, so JA4 still differs, and the HTTP/2 SETTINGS fingerprint remains whatever
   hyper emits rather than a browser's.
4. **Full impersonation through BoringSSL** (`boring` / `tokio-boring`, the approach `rquest` takes):
   byte-level ClientHello and HTTP/2 frame control.
5. **Browser-only identity.** Keep escalating to Chrome, as today.

## Decision

Accepted. The decision is:

- **Ownership.** TLS identity remains eggfetch's decision under ADR-0002. eggsearch does not build a
  profile, read profile internals, or vendor a TLS stack. It may only select a named profile through
  configuration.
- **Alternative 2 is adopted in principle**, as protocol currency and not as impersonation, and only
  once M060 measures whether it changes an outcome. It is deliberately not bundled with the tiers
  below, because it needs no profile abstraction and no policy argument.
- **Alternative 3 is permitted only as an explicitly partial, named profile**, documented as matching
  cipher and group order only, never described as browser impersonation, and default-off.
- **Alternative 4 is rejected** for the current release trains: it needs a C/C++ toolchain and
  BoringSSL in seven-target cross-compilation, and the dependency policy does not admit an unaudited
  dependency of that shape for an unmeasured benefit.
- **Alternative 5 stands** for the cases that matter today. A real browser presents a perfect
  fingerprint for free, and it remains the correct mechanism for script-completed walls.
- No profile may present a named third party's identity, and no profile changes any prohibition in
  ADR-0019 §6.

## Consequences and tradeoffs

Advantages: the question is answered at the layer that owns it; the cheap tier is separated from the
expensive one; and nothing lands without a measurement.

Costs, stated plainly: a profile is an arms race with fingerprinting and may breach individual
origins' terms, so it must be operator-owned and documented as such. Partial matching can in
principle be worse than an honest identity, which is why it needs a measured delta rather than an
assumption. Enabling HTTP/2 changes connection reuse, and therefore the origin-concurrency
accounting that currently assumes HTTP/1 connections — `OriginController`'s per-origin permits and
the circuit breaker are written against that assumption.

## Compatibility, security, and migration

No MCP tool, advertised schema, or response-shape change. Acceptance would add a configuration key
in eggsearch and a milestone in eggfetch. Defaults preserve today's wire behaviour exactly. A profile
must never be applied to an authenticated request, never be combined with a third-party user-agent
claim, and must keep the resolved-address pinning that `validate_fetch_target` already performs on
every hop.

## Verification and status

Status: **accepted**. Acceptance is a decision, not evidence; the milestone plans own the
gates, and each gate is SHA-specific. For alternative 2 or 3 an eggfetch-side milestone is also
required. Before any profile becomes non-default it must show a delta on M060's sweep,
and a ClientHello capture per profile must be retained outside the repository with the capture
command enumerated. A negative control — profile off — must reproduce today's hello, which the
2026-12-01 observation already supplies as the baseline.

This record does not amend ADR-0019 and does not change any current behaviour. Implementation is
authorised only through the milestone plans and their gates.

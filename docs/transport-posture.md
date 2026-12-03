# Transport posture

What eggsearch presents on the wire, and why an origin may refuse it.

## The plain HTTP path

The plain HTTP path presents an honest rustls client identity. The shipped build advertises
`http/1.1` in ALPN, offers three named key-exchange groups (`x25519`, `secp256r1`,
`secp384r1`), sends no GREASE values, and offers no post-quantum group. A capture of the shipped
binary's ClientHello is retained outside the repository, with its command and date enumerated in
the milestone closure record.

That identity is deliberate. eggsearch does not claim to be a browser, does not present a
link-preview crawler's identity, and does not build a TLS profile of its own: the transport,
pooling, TLS, decompression, deadlines, and redirect mechanics belong to `eggfetch-core`, and the
client TLS profile is the transport owner's decision.

No TLS profile ships by default, and none can be configured today. A profile would be partial by
construction: rustls cannot express a browser's extension order, so cipher-suite and
key-exchange-group order are matchable while extension order and presence are not, and the
HTTP/2 SETTINGS fingerprint stays whatever the HTTP stack emits.

## Why an origin may refuse

An origin can refuse eggsearch for reasons that have nothing to do with the TLS identity:

- **A bot wall.** A script-completed interstitial is cleared by escalating to a real Chrome under
  `render: "auto"`. A refusal served with a non-success status is classified from a bounded
  prefix of the body, so a challenge-bearing refusal is escalated once and a network refusal is
  reported as a block instead of being retried as a challenge.
- **A proof-of-work wall.** Anubis and ALTCHA walls are solved and replayed once when
  `[search.challenge].enabled` is true.
- **A genuine denial.** A `402` or a `404` is a refusal, not a wall, and is never rendered.
- **The query, the origin's policy, or the egress.** A block page that a browser receives on the
  same egress is not a transport problem, and no client identity fixes it.

## Measuring it

The bot-challenge conformance sweep is an opt-in diagnostic that measures per-system coverage from
your own egress. It is never part of a gate:

```bash
make bot-challenge-sweep REPORT=/tmp/eggsearch-bot-sweep.json EGRESS_CLASS=datacenter
```

Every score it prints is egress-specific and dated. The ClientHello capture is the matching
negative control for the transport posture:

```bash
EGGSEARCH_TLS_CAPTURE_PATH=/tmp/eggsearch-clienthello.json \
  cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored --nocapture
```

Both write outside the repository, and both refuse a path inside it.

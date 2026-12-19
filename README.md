# pubsign-rattle

> **Research Preview (Formal Spec):** This repository contains formal [AnTT](https://github.com/anthropics/rattle) and Rattle contract specifications for Public Sign (`_pubsign`) DNS TXT parsing invariants. Anthropic's Rattle toolchain is an experimental x86-64 Linux research preview and is **not** security-audited or intended for production workloads. For production deployments, use the 6 GA conformance-tested SDKs (`JavaScript`, `Python`, `Go`, `Rust`, `PHP`, `Java`) at [docs.pubsign.org/sdks](https://docs.pubsign.org/sdks).

## Why Rattle + Public Sign (`_pubsign`)

- **Rattle / AnTT** mathematically proves that AI-authored systems code obeys compile-time contracts (`#[total]`, `requires`, `ensures`) down to x86-64 machine bytes.
- **Public Sign (`_pubsign`)** cryptographically anchors external web records, official contacts, and policies to authoritative DNSSEC + RFC 9421 Ed25519 + RFC 9530 Content-Digest.

Together they address both halves of trustworthy AI engineering: proved code reading cryptographically anchored web data.

## Repository Contents

- `spec/PubsignTxt.antt`: AnTT formal propositions encoding `_pubsign` DNS TXT invariants (single 254-octet TXT string bound, `v=pubsign1` version tag, `alg=ed25519`, 43-char base64url 32-byte public key, and strict same-origin `jwks` URL).
- `spec/PubsignRfc9421.antt`: AnTT formal invariants for RFC 9421 HTTP Message Signatures, RFC 9530 SHA-256 `Content-Digest`, and `120s` clock-skew bounds.
- `spec/PubsignEnvelope.antt`: AnTT formal invariants for detached `pubsign.envelope.v1` offline envelopes.
- `spec/GoldenVectors.antt`: Formal proof-obligation map covering all 10 Golden Conformance Vectors (`POS-01`–`POS-02`, `NEG-01`–`NEG-08`).
- `src/pubsign_txt.rs`: Rattle `#[total]` contract stub enforcing `_pubsign` DNS TXT 254-octet and 43-char Ed25519 key bounds at compile time.
- `src/pubsign_rfc9421.rs`: Rattle `#[total]` contract stub enforcing RFC 9421 signature window ordering, `120s` clock-skew bounds, and RFC 9530 32-byte SHA-256 digest length.
- `src/pubsign_envelope.rs`: Rattle `#[total]` contract stub enforcing detached `pubsign.envelope.v1` 64-hex SHA-256 digest and 64-byte Ed25519 signature lengths.

## Protocol References

- Specification: [pubsign.org/spec](https://pubsign.org/spec)
- Golden Conformance Vectors (CC0-1.0): [pubsign.org/vectors.json](https://pubsign.org/vectors.json)
- Documentation: [docs.pubsign.org/sdks#formal-proofs](https://docs.pubsign.org/sdks#formal-proofs)
- Upstream Rattle & AnTT: [github.com/anthropics/rattle](https://github.com/anthropics/rattle)

## License

Apache-2.0. See [LICENSE](./LICENSE).

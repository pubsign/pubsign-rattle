// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Trooth, LLC
// Research Preview: Rattle + AnTT contract stub for Portable Envelopes (pubsign.envelope.v1)
// Target toolchain: https://github.com/anthropics/rattle (x86-64 Linux research preview)

#[total]
pub fn check_payload_digest_hex_len(payload_hex: &[u8]) -> bool
requires {
    length payload_hex.now <= 65535
}
ensures {
    result ≡ (length payload_hex.now ≡ PubsignEnvelope.Sha256HexLen)
}
{
    payload_hex.len() == 64
}

#[total]
pub fn check_ed25519_sig_len(sig: &[u8]) -> bool
requires {
    length sig.now <= 65535
}
ensures {
    result ≡ (length sig.now ≡ PubsignEnvelope.Ed25519SigBytes)
}
{
    sig.len() == 64
}

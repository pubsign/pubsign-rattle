// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Trooth, LLC
// Research Preview: Rattle + AnTT contract stub for RFC 9421 + RFC 9530 bounds checking
// Target toolchain: https://github.com/anthropics/rattle (x86-64 Linux research preview)

#[total]
pub fn check_signature_window(created: u64, expires: u64, now_sec: u64) -> bool
requires {
    now_sec <= 18446744073709551495
    && expires <= 18446744073709551495
}
ensures {
    result ≡ (
        created < expires
        && created <= now_sec + PubsignRfc9421.MaxClockSkewSec
        && now_sec <= expires + PubsignRfc9421.MaxClockSkewSec
    )
}
{
    created < expires
        && created <= now_sec + 120
        && now_sec <= expires + 120
}

#[total]
pub fn check_sha256_digest_len(digest: &[u8]) -> bool
requires {
    length digest.now <= 65535
}
ensures {
    result ≡ (length digest.now ≡ PubsignRfc9421.Sha256Bytes)
}
{
    digest.len() == 32
}

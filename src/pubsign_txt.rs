// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Trooth, LLC
// Research Preview: Rattle + AnTT contract stub for _pubsign DNS TXT bounds checking
// Target toolchain: https://github.com/anthropics/rattle (x86-64 Linux research preview)

#[total]
pub fn check_txt_octet_bound(raw: &[u8]) -> bool
requires {
    length raw.now <= 65535
}
ensures {
    result ≡ (length raw.now <= PubsignTxt.MaxTxtOctets)
}
{
    raw.len() <= 254
}

#[total]
pub fn check_ed25519_key_len(k_b64url: &[u8]) -> bool
requires {
    length k_b64url.now <= 254
}
ensures {
    result ≡ (length k_b64url.now ≡ PubsignTxt.Ed25519B64UrlLen)
}
{
    k_b64url.len() == 43
}

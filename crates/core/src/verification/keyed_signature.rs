// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// A signature to verify: its signer, its scheme, the key its signer holds in
// that scheme, and its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyedSignature<'a> {
    pub signer: u64,
    pub scheme: u64,
    pub key: &'a [u8],
    pub bytes: &'a [u8],
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// What a protocol asks padrino to check: a kind, a number the protocol
// chooses, and a digest, bytes; padrino interprets neither (§13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub kind: u64,
    pub digest: Vec<u8>,
}

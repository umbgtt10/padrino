// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// What a protocol asks padrino to check: a kind, a number the protocol
// chooses; a digest, bytes; and optionally a slot, where in the protocol's run
// it was made. padrino interprets none of them (§13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub kind: u64,
    pub digest: Vec<u8>,
    pub slot: Option<u64>,
}

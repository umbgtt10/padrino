// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A member's share of a threshold signature (§13): its signer and its bytes,
// in the scheme of the epoch's group key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Share {
    pub signer: u64,
    pub bytes: Vec<u8>,
}

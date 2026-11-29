// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A claim held and kept (§5): its epoch, the claim -- its kind, digest and
// slot, when it has one -- and the signers behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedClaim {
    pub epoch: u64,
    pub kind: u64,
    pub digest: Vec<u8>,
    pub slot: Option<u64>,
    pub signers: Vec<u64>,
}

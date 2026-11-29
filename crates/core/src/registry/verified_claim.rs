// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::warrants::claim::Claim;

// A claim held and kept (§5): its epoch, the claim and the signers behind it,
// ascending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedClaim {
    pub epoch: u64,
    pub claim: Claim,
    pub signers: Vec<u64>,
}

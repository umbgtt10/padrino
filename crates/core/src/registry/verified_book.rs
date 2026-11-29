// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::registry::verified_claim::VerifiedClaim;

// The verified claims' book as the checkpoint shows it (§15): the retention
// the instance was given, and the claims kept, in the order held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedBook {
    pub retention: u64,
    pub claims: Vec<VerifiedClaim>,
}

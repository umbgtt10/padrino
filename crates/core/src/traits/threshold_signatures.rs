// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// The capability for threshold signatures, in the one scheme the adapter says
// it verifies (§4): whether a signature verifies under a group key; whether a
// member's share verifies under its key; and the signature shares combine to,
// given in ascending order of their signers.
pub trait ThresholdSignatures {
    fn scheme(&self) -> u64;
    fn verifies(&self, group_key: &[u8], statement: &[u8], signature: &[u8]) -> bool;
    fn verifies_share(&self, key: &[u8], statement: &[u8], share: &[u8]) -> bool;
    fn combine(&self, group_key: &[u8], statement: &[u8], shares: &[&[u8]]) -> Vec<u8>;
}

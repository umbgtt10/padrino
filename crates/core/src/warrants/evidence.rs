// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::warrants::signature::Signature;

// Signatures, in one of the shapes the specification names (§7): signatures
// each made by one signer; one signature aggregated over the keys its signers
// hold in its scheme; or one threshold signature under the group key of the
// epoch the set is, naming no signer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    Individual {
        signatures: Vec<Signature>,
    },
    Aggregate {
        scheme: u64,
        signers: Vec<u64>,
        signature: Vec<u8>,
    },
    Threshold {
        signature: Vec<u8>,
    },
}

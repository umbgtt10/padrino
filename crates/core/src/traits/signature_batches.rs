// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::verification::signature_check::SignatureCheck;

// The capability to check signatures in a batch, in the one scheme the adapter
// says it verifies (§4): for each check, in order, whether its signature
// verifies -- the answer single signatures would give it
// (P1-ADR-BatchesAnswerAsSingles).
pub trait SignatureBatches {
    fn scheme(&self) -> u64;
    fn verify(&self, batch: &[SignatureCheck]) -> Vec<bool>;
}

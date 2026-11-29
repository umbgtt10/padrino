// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::verification::signature_check::SignatureCheck;

// The toy scheme (§17), for one scheme number, one signature at a time or in
// batches: a key is any bytes, and the signature of a statement under a key is
// the key's bytes followed by the statement's. A signature verifies exactly
// when it is that. Anyone can forge it; it is no cryptography.
pub struct ToyScheme {
    scheme: u64,
}

impl ToyScheme {
    #[must_use]
    pub fn new(scheme: u64) -> Self {
        Self { scheme }
    }

    #[must_use]
    pub fn signature(key: &[u8], statement: &[u8]) -> Vec<u8> {
        [key, statement].concat()
    }
}

impl SingleSignatures for ToyScheme {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature == Self::signature(key, statement)
    }
}

impl SignatureBatches for ToyScheme {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verify(&self, batch: &[SignatureCheck]) -> Vec<bool> {
        batch
            .iter()
            .map(|check| self.verifies(check.key, check.statement, check.signature))
            .collect()
    }
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::verification::signature_check::SignatureCheck;

// The conformance tier's toy scheme (§17), injected for one scheme number, one
// signature at a time or in batches: a signature verifies under a key over a
// statement exactly when it is the key's bytes followed by the statement's. It
// is no cryptography.
pub struct ToyScheme {
    scheme: u64,
}

impl ToyScheme {
    pub fn new(scheme: u64) -> Self {
        Self { scheme }
    }
}

impl SingleSignatures for ToyScheme {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature == [key, statement].concat()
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

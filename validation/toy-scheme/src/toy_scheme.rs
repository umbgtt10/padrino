// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use padrino::traits::aggregate_signatures::AggregateSignatures;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::traits::threshold_signatures::ThresholdSignatures;
use padrino::verification::signature_check::SignatureCheck;

// The toy scheme (§17), for one scheme number, for every shape: a key is any
// bytes, and the signature of a statement under a key is the key's bytes
// followed by the statement's, verifying exactly when it is that -- one at a
// time or in batches; an aggregate is its signers' signatures one after
// another; a threshold signature is the group key's signature, a share its
// member's. Anyone can forge it; it is no cryptography.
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
            .map(|check| {
                SingleSignatures::verifies(self, check.key, check.statement, check.signature)
            })
            .collect()
    }
}

impl AggregateSignatures for ToyScheme {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    // The toy signatures of the statement under each key, one after another,
    // in the order given -- ascending signers (§17).
    fn verifies(&self, keys: &[&[u8]], statement: &[u8], signature: &[u8]) -> bool {
        signature
            == keys
                .iter()
                .flat_map(|key| Self::signature(key, statement))
                .collect::<Vec<u8>>()
    }
}

impl ThresholdSignatures for ToyScheme {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, group_key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature == Self::signature(group_key, statement)
    }

    fn verifies_share(&self, key: &[u8], statement: &[u8], share: &[u8]) -> bool {
        share == Self::signature(key, statement)
    }

    // Shares combine, whoever made them, to the threshold signature of the
    // statement under the group key (§17).
    fn combine(&self, group_key: &[u8], statement: &[u8], _shares: &[&[u8]]) -> Vec<u8> {
        Self::signature(group_key, statement)
    }
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_signature::ToySignature;
use crate::support::toy_transcript::ToyTranscript;
use padrino::traits::aggregate_signatures::AggregateSignatures;
use padrino::traits::decryption_shares::DecryptionShares;
use padrino::traits::key_generations::KeyGenerations;
use padrino::traits::threshold_signatures::ThresholdSignatures;

// The toy scheme's aggregates, threshold signatures, key generations and
// decryption shares (§17), for one scheme: an aggregate is the toy signatures
// under each key one after another; a threshold signature is the group key's
// toy signature, a share its member's, and shares combine to the group key's; a
// transcript yields the group key and threshold it ends with when it starts
// with the members' keys; a decryption share is its member's toy signature of
// the ciphertext.
pub struct ToyGroups {
    scheme: u64,
}

impl ToyGroups {
    pub fn new(scheme: u64) -> Self {
        Self { scheme }
    }
}

impl AggregateSignatures for ToyGroups {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, keys: &[&[u8]], statement: &[u8], signature: &[u8]) -> bool {
        signature
            == keys
                .iter()
                .flat_map(|key| ToySignature::of(key, statement))
                .collect::<Vec<u8>>()
    }
}

impl ThresholdSignatures for ToyGroups {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, group_key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature == ToySignature::of(group_key, statement)
    }

    fn verifies_share(&self, key: &[u8], statement: &[u8], share: &[u8]) -> bool {
        share == ToySignature::of(key, statement)
    }

    fn combine(&self, group_key: &[u8], statement: &[u8], _shares: &[&[u8]]) -> Vec<u8> {
        ToySignature::of(group_key, statement)
    }
}

impl KeyGenerations for ToyGroups {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn group_key(&self, keys: &[&[u8]], transcript: &[u8]) -> Option<(Vec<u8>, u64)> {
        let prefix = keys.concat();
        let ending = transcript.get(prefix.len() + 8..)?;
        let group_key = ending.get(..ending.len().checked_sub(8)?)?;
        let threshold = u64::from_be_bytes(ending[group_key.len()..].try_into().ok()?);
        (transcript == ToyTranscript::of(keys, group_key, threshold))
            .then(|| (group_key.to_vec(), threshold))
    }
}

impl DecryptionShares for ToyGroups {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, key: &[u8], ciphertext: &[u8], share: &[u8]) -> bool {
        share == ToySignature::of(key, ciphertext)
    }
}

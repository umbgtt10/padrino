// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_signature::ToySignature;
use padrino::traits::aggregate_signatures::AggregateSignatures;
use padrino::traits::threshold_signatures::ThresholdSignatures;

// The toy scheme's aggregates and threshold signatures (§17), for one scheme:
// an aggregate is the toy signatures under each key one after another; a
// threshold signature is the group key's toy signature, a share its member's,
// and shares combine to the group key's.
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

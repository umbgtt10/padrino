// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::registry::group_key::GroupKey;
use crate::traits::aggregate_signatures::AggregateSignatures;
use crate::traits::threshold_signatures::ThresholdSignatures;
use crate::verification::capabilities::Capabilities;
use crate::verification::keyed_signature::KeyedSignature;
use crate::verification::signature_check::SignatureCheck;

// The injected cryptography put to work (§4): each scheme's signatures checked
// as one batch when batches are injected for it, one by one otherwise, the
// first capability of a kind for a scheme the one used. A signature nothing
// answers for fails -- in a scheme not injected, or left unanswered by a batch
// -- so an adapter that misbehaves can never make one hold.
pub struct Verifier<'a> {
    capabilities: &'a Capabilities,
}

impl<'a> Verifier<'a> {
    #[must_use]
    pub fn new(capabilities: &'a Capabilities) -> Self {
        Self { capabilities }
    }

    // The first aggregate capability injected for the scheme.
    #[must_use]
    pub fn aggregate(&self, scheme: u64) -> Option<&'a dyn AggregateSignatures> {
        self.capabilities
            .aggregates
            .iter()
            .find(|aggregates| aggregates.scheme() == scheme)
            .map(AsRef::as_ref)
    }

    // The lowest signer whose signature does not verify over the statement.
    #[must_use]
    pub fn failing(&self, statement: &[u8], signatures: &[KeyedSignature]) -> Option<u64> {
        let schemes: BTreeSet<u64> = signatures
            .iter()
            .map(|signature| signature.scheme)
            .collect();
        schemes
            .into_iter()
            .flat_map(|scheme| {
                let in_scheme: Vec<&KeyedSignature> = signatures
                    .iter()
                    .filter(|signature| signature.scheme == scheme)
                    .collect();
                let verdicts = self.verdicts(scheme, statement, &in_scheme);
                in_scheme
                    .into_iter()
                    .enumerate()
                    .filter(|(at, _)| !verdicts.get(*at).copied().unwrap_or(false))
                    .map(|(_, signature)| signature.signer)
                    .collect::<Vec<u64>>()
            })
            .min()
    }

    #[must_use]
    pub fn injects(&self, scheme: u64) -> bool {
        self.capabilities
            .singles
            .iter()
            .any(|single| single.scheme() == scheme)
            || self
                .capabilities
                .batches
                .iter()
                .any(|batches| batches.scheme() == scheme)
    }

    // The first threshold capability injected for the group key's scheme.
    #[must_use]
    pub fn threshold(&self, group_key: &GroupKey) -> Option<&'a dyn ThresholdSignatures> {
        self.capabilities
            .thresholds
            .iter()
            .find(|thresholds| thresholds.scheme() == group_key.scheme)
            .map(AsRef::as_ref)
    }

    fn verdicts(&self, scheme: u64, statement: &[u8], signatures: &[&KeyedSignature]) -> Vec<bool> {
        if let Some(batches) = self
            .capabilities
            .batches
            .iter()
            .find(|batches| batches.scheme() == scheme)
        {
            let checks: Vec<SignatureCheck> = signatures
                .iter()
                .map(|signature| SignatureCheck {
                    key: signature.key,
                    statement,
                    signature: signature.bytes,
                })
                .collect();
            return batches.verify(&checks);
        }
        self.capabilities
            .singles
            .iter()
            .find(|single| single.scheme() == scheme)
            .map_or_else(Vec::new, |single| {
                signatures
                    .iter()
                    .map(|signature| single.verifies(signature.key, statement, signature.bytes))
                    .collect()
            })
    }
}

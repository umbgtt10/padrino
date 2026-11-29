// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;
use padrino::traits::aggregate_signatures::AggregateSignatures;
use padrino::traits::decryption_shares::DecryptionShares;
use padrino::traits::key_generations::KeyGenerations;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::traits::threshold_signatures::ThresholdSignatures;
use padrino::verification::capabilities::Capabilities;

use crate::toy_scheme::ToyScheme;

// The toy scheme injected for the schemes given, for every shape of evidence --
// aggregates, threshold signatures, key generations and decryption shares
// beside individual signatures -- the two
// ways a conforming implementation answers alike (P1-ADR-BatchesAnswerAsSingles):
// individual signatures as single signatures alone, and as single signatures
// and batches.
pub struct ToyCapabilities;

impl ToyCapabilities {
    #[must_use]
    pub fn singles(schemes: &[u64]) -> Capabilities {
        Capabilities {
            singles: Self::each(schemes, |toy| Box::new(toy) as Box<dyn SingleSignatures>),
            batches: Vec::new(),
            aggregates: Self::each(schemes, |toy| Box::new(toy) as Box<dyn AggregateSignatures>),
            thresholds: Self::each(schemes, |toy| Box::new(toy) as Box<dyn ThresholdSignatures>),
            generations: Self::each(schemes, |toy| Box::new(toy) as Box<dyn KeyGenerations>),
            decryptions: Self::each(schemes, |toy| Box::new(toy) as Box<dyn DecryptionShares>),
        }
    }

    #[must_use]
    pub fn singles_and_batches(schemes: &[u64]) -> Capabilities {
        Capabilities {
            batches: Self::each(schemes, |toy| Box::new(toy) as Box<dyn SignatureBatches>),
            ..Self::singles(schemes)
        }
    }

    fn each<T>(schemes: &[u64], boxed: impl Fn(ToyScheme) -> T) -> Vec<T> {
        schemes
            .iter()
            .map(|scheme| boxed(ToyScheme::new(*scheme)))
            .collect()
    }
}

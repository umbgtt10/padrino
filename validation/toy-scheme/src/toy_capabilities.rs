// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::verification::capabilities::Capabilities;

use crate::toy_scheme::ToyScheme;

// The toy scheme injected for the schemes given, the two ways a conforming
// implementation answers alike (P1-ADR-BatchesAnswerAsSingles): as single
// signatures alone, and as single signatures and batches.
pub struct ToyCapabilities;

impl ToyCapabilities {
    #[must_use]
    pub fn singles(schemes: &[u64]) -> Capabilities {
        Capabilities {
            singles: Self::singles_for(schemes),
            batches: Vec::new(),
        }
    }

    #[must_use]
    pub fn singles_and_batches(schemes: &[u64]) -> Capabilities {
        Capabilities {
            singles: Self::singles_for(schemes),
            batches: schemes
                .iter()
                .map(|scheme| Box::new(ToyScheme::new(*scheme)) as Box<dyn SignatureBatches>)
                .collect(),
        }
    }

    fn singles_for(schemes: &[u64]) -> Vec<Box<dyn SingleSignatures>> {
        schemes
            .iter()
            .map(|scheme| Box::new(ToyScheme::new(*scheme)) as Box<dyn SingleSignatures>)
            .collect()
    }
}

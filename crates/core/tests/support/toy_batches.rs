// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_signature::ToySignature;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::verification::signature_check::SignatureCheck;
use std::cell::Cell;
use std::rc::Rc;

// The toy scheme checked in batches, for one scheme, counting the batches it
// was given; it may be told to leave its last answers out, as an adapter that
// misbehaves would.
pub struct ToyBatches {
    scheme: u64,
    batches: Rc<Cell<usize>>,
    left_out: usize,
}

impl ToyBatches {
    pub fn new(scheme: u64, batches: Rc<Cell<usize>>, left_out: usize) -> Self {
        Self {
            scheme,
            batches,
            left_out,
        }
    }
}

impl SignatureBatches for ToyBatches {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verify(&self, batch: &[SignatureCheck]) -> Vec<bool> {
        self.batches.set(self.batches.get() + 1);
        let answered = batch.len().saturating_sub(self.left_out);
        batch[..answered]
            .iter()
            .map(|check| check.signature == ToySignature::of(check.key, check.statement))
            .collect()
    }
}

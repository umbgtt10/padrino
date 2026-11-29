// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_signature::ToySignature;
use padrino::traits::single_signatures::SingleSignatures;
use std::cell::Cell;
use std::rc::Rc;

// The toy scheme checked one signature at a time, for one scheme, counting the
// signatures it was asked about.
pub struct ToySingles {
    scheme: u64,
    asked: Rc<Cell<usize>>,
}

impl ToySingles {
    pub fn new(scheme: u64, asked: Rc<Cell<usize>>) -> Self {
        Self { scheme, asked }
    }
}

impl SingleSignatures for ToySingles {
    fn scheme(&self) -> u64 {
        self.scheme
    }

    fn verifies(&self, key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        self.asked.set(self.asked.get() + 1);
        signature == ToySignature::of(key, statement)
    }
}

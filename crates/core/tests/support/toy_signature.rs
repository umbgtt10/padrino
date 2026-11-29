// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The toy scheme's signature (§17): the key's bytes followed by the
// statement's. Anyone can forge it; it is no cryptography.
pub struct ToySignature;

impl ToySignature {
    pub fn of(key: &[u8], statement: &[u8]) -> Vec<u8> {
        [key, statement].concat()
    }
}

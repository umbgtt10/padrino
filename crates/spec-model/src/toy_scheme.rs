// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The toy scheme the vectors are signed in (§17): a key is any bytes, and the
// signature of a statement under a key is the key's bytes followed by the
// statement's. It is no cryptography: anyone can forge it.
pub struct ToyScheme;

impl ToyScheme {
    #[must_use]
    pub fn verifies(key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature.len() == key.len() + statement.len()
            && signature.starts_with(key)
            && signature.ends_with(statement)
    }
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The capability to check one signature at a time, in the one scheme the
// adapter says it verifies (§4): given a key's bytes, a statement and a
// signature's bytes, whether the signature verifies.
pub trait SingleSignatures {
    fn scheme(&self) -> u64;
    fn verifies(&self, key: &[u8], statement: &[u8], signature: &[u8]) -> bool;
}

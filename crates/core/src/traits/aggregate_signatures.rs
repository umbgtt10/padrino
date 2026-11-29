// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The capability to check one signature aggregated over several keys, in the
// one scheme the adapter says it verifies (§4): given the keys' bytes, in
// ascending order of their signers, a statement and the aggregate's bytes,
// whether it verifies.
pub trait AggregateSignatures {
    fn scheme(&self) -> u64;
    fn verifies(&self, keys: &[&[u8]], statement: &[u8], signature: &[u8]) -> bool;
}

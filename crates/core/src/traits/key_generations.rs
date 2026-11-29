// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// The capability for key generations, in the one scheme the adapter says it
// verifies (§4): given the keys of the members that ran a key generation, in
// ascending order of their ids, and its transcript, the group key's bytes and
// threshold it yields, or none if it does not hold.
pub trait KeyGenerations {
    fn scheme(&self) -> u64;
    fn group_key(&self, keys: &[&[u8]], transcript: &[u8]) -> Option<(Vec<u8>, u64)>;
}

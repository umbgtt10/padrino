// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// An epoch's group key (§5): its scheme, its bytes, and its threshold -- the
// fewest members whose shares combine to a signature under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupKey {
    pub scheme: u64,
    pub bytes: Vec<u8>,
    pub threshold: u64,
}

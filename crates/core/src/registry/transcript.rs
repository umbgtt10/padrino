// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::registry::group_key::GroupKey;

// A group key a key generation yielded (§5): the epoch it is for, the next,
// and the key, held until that epoch is certified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    pub epoch: u64,
    pub group_key: GroupKey,
}

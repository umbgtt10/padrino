// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::key::Key;

// An id and its keys, at most one a scheme: an epoch's member, and the shape an
// authority is trusted in (§5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub id: u64,
    pub keys: Vec<Key>,
}

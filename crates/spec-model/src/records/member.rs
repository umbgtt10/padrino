// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::records::key::Key;

// A member of an epoch's set (§5): its id and its keys, at most one a scheme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: u64,
    pub keys: Vec<Key>,
}

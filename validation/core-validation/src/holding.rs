// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// An epoch a node came to hold, founded or certified: the node, its
// incarnation then, the epoch and the ids of its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    pub node: u64,
    pub incarnation: u64,
    pub epoch: u64,
    pub members: Vec<u64>,
}

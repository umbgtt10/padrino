// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::holding::Holding;

// What a simulation run left: every epoch any node came to hold, on any of its
// incarnations, and each node's latest epoch at the end, in node order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClusterRun {
    pub holdings: Vec<Holding>,
    pub latest: Vec<Option<u64>>,
}

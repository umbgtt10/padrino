// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::fault_policy::FaultPolicy;

// A cluster of `nodes`, fed a chain of `epochs` -- the first founded, each
// after it certified by a `quorum` of the members before -- every link sent to
// every node in each of `rounds` faulty rounds and one clean one after; the
// transport's faults; the seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClusterSetup {
    pub nodes: u64,
    pub epochs: u64,
    pub quorum: u64,
    pub rounds: u64,
    pub faults: FaultPolicy,
    pub seed: u64,
}

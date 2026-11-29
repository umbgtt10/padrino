// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

#![no_std]
#![forbid(unsafe_code)]

//! The testing ladder's cluster simulation tier: several nodes' books, one
//! padrino instance each, fed one chain of certifications -- honest and forged
//! -- over a seeded transport that loses, duplicates and reorders them, with
//! nodes that crash and restart fresh; and the cross-node invariants the books
//! must keep, each shown firing on a crafted violation.

extern crate alloc;

pub mod chain;
pub mod chain_link;
pub mod cluster_invariants;
pub mod cluster_run;
pub mod cluster_setup;
pub mod cluster_simulation;
pub mod fault_policy;
pub mod holding;
pub mod seeded_random;
pub mod violation;

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use padrino::member::Member;
use padrino::warrants::warrant::Warrant;

// A certification in flight: the epoch, its members and its warrant, and
// whether the chain's own signer made it or a forger did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainLink {
    pub epoch: u64,
    pub members: Vec<Member>,
    pub warrant: Warrant,
    pub honest: bool,
}

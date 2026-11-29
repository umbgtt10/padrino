// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::warrants::root::Root;
use crate::warrants::rule::Rule;

// What certified an epoch, or warranted a credential: the warrant's root, its
// rule and the signers its evidence names, in ascending order (§10, §11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backing {
    pub root: Root,
    pub rule: Rule,
    pub signers: Vec<u64>,
}

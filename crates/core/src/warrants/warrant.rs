// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::warrants::evidence::Evidence;
use crate::warrants::root::Root;
use crate::warrants::rule::Rule;

// What certifies an epoch's set or a credential (§7): a root, a rule and
// evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warrant {
    pub root: Root,
    pub rule: Rule,
    pub evidence: Evidence,
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::registry::backing::Backing;

// How an epoch was established (§5): founded, or certified by a warrant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Certification {
    Founded,
    Certified(Backing),
}

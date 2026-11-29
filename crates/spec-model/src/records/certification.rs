// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::records::backing::Backing;

// How an epoch was established (§5): founded, or certified on a backing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Certification {
    Founded,
    Certified(Backing),
}

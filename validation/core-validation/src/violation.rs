// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::holding::Holding;

// A cross-node invariant broken, with the holdings that break it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    DisagreeingSets { first: Holding, second: Holding },
    ForgedSetHeld { holding: Holding },
}

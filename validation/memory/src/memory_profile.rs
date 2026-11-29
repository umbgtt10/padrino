// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// What a chain's growth left the counter showing, in bytes counted from before
// the instance was created: what the instance held with its first epoch
// founded, what it held after the last certification, and what was left once
// it was dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryProfile {
    pub founded: isize,
    pub held_after_all: isize,
    pub after_drop: isize,
}

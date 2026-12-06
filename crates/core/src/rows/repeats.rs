// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// The lowest of the values given more than once, if any: what a rejection for a
// repeat names (§9, §7).
pub struct Repeats;

impl Repeats {
    #[must_use]
    pub fn lowest(values: impl IntoIterator<Item = u64>) -> Option<u64> {
        Self::lowest_of(values.into_iter().collect())
    }

    // The values sorted, and the first that equals the one before it: the
    // lowest repeated. Apart from the generic call, so every caller shares it.
    fn lowest_of(values: Vec<u64>) -> Option<u64> {
        let mut sorted = values;
        sorted.sort_unstable();
        sorted
            .windows(2)
            .find(|pair| pair[0] == pair[1])
            .map(|pair| pair[0])
    }
}

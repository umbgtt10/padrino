// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;

// The lowest of the values given more than once, if any: what a rejection for a
// repeat names (§9, §7).
pub struct Repeats;

impl Repeats {
    #[must_use]
    pub fn lowest(values: impl IntoIterator<Item = u64>) -> Option<u64> {
        let mut seen = BTreeSet::new();
        values
            .into_iter()
            .filter(|value| !seen.insert(*value))
            .min()
    }
}

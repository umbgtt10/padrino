// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// What the rows ask of a command's lists of ids and schemes: the lowest named
// more than once, which a repeated member, signer or scheme reports.
pub struct Numbers;

impl Numbers {
    #[must_use]
    pub fn lowest_repeated(numbers: &[u64]) -> Option<u64> {
        let mut sorted: Vec<u64> = numbers.to_vec();
        sorted.sort_unstable();
        sorted
            .windows(2)
            .find(|pair| pair[0] == pair[1])
            .map(|pair| pair[0])
    }
}

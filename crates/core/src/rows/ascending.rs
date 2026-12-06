// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// Entries in ascending order of a key each has, those with equal keys in the
// order given -- a stable sort's order, by one sort of the keys and the
// entries' places, the same for every kind of entry. A sort of each kind
// compiles a sort of its own, and on a board's flash each one counts.
pub struct Ascending;

impl Ascending {
    // Each entry's key and place, in ascending order of key, equal keys in the
    // order given: the place breaks the tie, so no two pairs are equal and an
    // unstable sort orders them as a stable one would.
    #[must_use]
    pub fn places<T>(entries: &[T], key: impl Fn(&T) -> u64) -> Vec<(u64, usize)> {
        let mut places: Vec<(u64, usize)> = entries
            .iter()
            .enumerate()
            .map(|(place, entry)| (key(entry), place))
            .collect();
        places.sort_unstable();
        places
    }

    // The entries themselves in that order, each moved into its place: the
    // entry that belongs at a place is found by following the places already
    // filled to where it went.
    #[must_use]
    pub fn sorted<T>(entries: Vec<T>, key: impl Fn(&T) -> u64) -> Vec<T> {
        let places = Self::places(&entries, key);
        let mut entries = entries;
        for (at, (_, place)) in places.iter().enumerate() {
            let mut from = *place;
            while from < at {
                from = places[from].1;
            }
            entries.swap(at, from);
        }
        entries
    }
}

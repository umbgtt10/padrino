// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::rows::ascending::Ascending;

// Every order of five entries, two keys repeated, by the standard library's
// stable sort: what one sort of the keys and places must give.
fn orders() -> Vec<Vec<(u64, char)>> {
    let entries = [(3, 'a'), (1, 'b'), (3, 'c'), (2, 'd'), (1, 'e')];
    (0..5_usize.pow(5))
        .map(|code| {
            (0..5)
                .map(|digit| code / 5_usize.pow(digit) % 5)
                .collect::<Vec<usize>>()
        })
        .filter(|picks| {
            let mut seen = picks.clone();
            seen.sort_unstable();
            seen.dedup();
            seen.len() == 5
        })
        .map(|picks| picks.into_iter().map(|pick| entries[pick]).collect())
        .collect()
}

#[test]
fn places_of_entries_are_their_keys_and_places_in_ascending_order_of_key() {
    // Arrange
    let entries = [(30, 'a'), (10, 'b'), (20, 'c')];

    // Act
    let places = Ascending::places(&entries, |entry| entry.0);

    // Assert
    assert_eq!(places, vec![(10, 1), (20, 2), (30, 0)]);
}

#[test]
fn places_of_entries_with_equal_keys_keep_them_in_the_order_given() {
    // Arrange
    let entries = [(7, 'a'), (3, 'b'), (7, 'c'), (3, 'd')];

    // Act
    let places = Ascending::places(&entries, |entry| entry.0);

    // Assert
    assert_eq!(places, vec![(3, 1), (3, 3), (7, 0), (7, 2)]);
}

#[test]
fn places_of_no_entries_are_none() {
    // Arrange
    let entries: [(u64, char); 0] = [];

    // Act
    let places = Ascending::places(&entries, |entry| entry.0);

    // Assert
    assert_eq!(places, Vec::new());
}

#[test]
fn sorted_of_every_order_of_five_entries_is_the_stable_sort_s() {
    // Arrange
    let orders = orders();

    // Act
    let departures: Vec<Vec<(u64, char)>> = orders
        .iter()
        .filter(|order| {
            let mut stable = order.to_vec();
            stable.sort_by_key(|entry| entry.0);
            Ascending::sorted(order.to_vec(), |entry| entry.0) != stable
        })
        .cloned()
        .collect();

    // Assert
    assert_eq!(orders.len(), 120);
    assert_eq!(departures, Vec::<Vec<(u64, char)>>::new());
}

// Past twenty entries an unstable sort no longer orders equal keys as given;
// two hundred entries over four keys, in an order a fixed generator draws.
#[test]
fn sorted_of_many_entries_over_few_keys_is_the_stable_sort_s() {
    // Arrange
    let entries: Vec<(u64, usize)> = (0..200_usize)
        .scan(2026_u64, |state, place| {
            *state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            Some((*state >> 62, place))
        })
        .collect();
    let mut stable = entries.clone();
    stable.sort_by_key(|entry| entry.0);

    // Act
    let sorted = Ascending::sorted(entries, |entry| entry.0);

    // Assert
    assert_eq!(sorted, stable);
}

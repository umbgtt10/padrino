// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::numbers::Numbers;

#[test]
fn lowest_repeated_of_distinct_numbers_is_none() {
    // Arrange & Act
    let lowest = Numbers::lowest_repeated(&[3, 1, 2]);

    // Assert
    assert_eq!(lowest, None);
}

#[test]
fn lowest_repeated_of_numbers_is_the_lowest_named_more_than_once() {
    // Arrange & Act
    let lowest = Numbers::lowest_repeated(&[5, 3, 5, 3, 9]);

    // Assert
    assert_eq!(lowest, Some(3));
}

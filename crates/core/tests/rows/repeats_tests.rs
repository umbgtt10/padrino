// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::rows::repeats::Repeats;

#[test]
fn lowest_of_distinct_values_is_none() {
    // Arrange & Act
    let lowest = [Repeats::lowest([3, 1, 2]), Repeats::lowest([])];

    // Assert
    assert_eq!(lowest, [None, None]);
}

#[test]
fn lowest_of_values_repeated_is_the_lowest_repeated() {
    // Arrange & Act
    let lowest = Repeats::lowest([5, 3, 9, 5, 3, 1]);

    // Assert
    assert_eq!(lowest, Some(3));
}

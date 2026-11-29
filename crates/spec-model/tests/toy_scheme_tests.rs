// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::toy_scheme::ToyScheme;

#[test]
fn verifies_of_a_signature_other_than_the_key_then_the_statement_is_false() {
    // Arrange
    let key = [0x0a, 0x0b];
    let statement = [0x01, 0x02, 0x03];

    // Act
    let verdicts = [
        ToyScheme::verifies(&key, &statement, &[0x0a, 0x0c, 0x01, 0x02, 0x03]),
        ToyScheme::verifies(&key, &statement, &[0x0a, 0x0b, 0x01, 0x02]),
        ToyScheme::verifies(&key, &statement, &[0x0a, 0x0b, 0x01, 0x02, 0x03, 0x04]),
        ToyScheme::verifies(&key, &statement, &[]),
    ];

    // Assert
    assert_eq!(verdicts, [false, false, false, false]);
}

#[test]
fn verifies_of_the_key_then_the_statement_is_true() {
    // Arrange
    let key = [0x0a, 0x0b];
    let statement = [0x01, 0x02, 0x03];

    // Act
    let verdict = ToyScheme::verifies(&key, &statement, &[0x0a, 0x0b, 0x01, 0x02, 0x03]);

    // Assert
    assert!(verdict);
}

#[test]
fn verifies_under_an_empty_key_is_the_statement_alone() {
    // Arrange & Act
    let verdict = ToyScheme::verifies(&[], &[0x07], &[0x07]);

    // Assert
    assert!(verdict);
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::verification::signature_check::SignatureCheck;
use padrino_toy_scheme::toy_scheme::ToyScheme;

const KEY: &[u8] = &[0x0a, 0x0b];
const STATEMENT: &[u8] = b"statement";

#[test]
fn scheme_of_the_toy_scheme_is_the_number_it_was_given() {
    // Arrange
    let toy = ToyScheme::new(2);

    // Act
    let schemes = [
        SingleSignatures::scheme(&toy),
        SignatureBatches::scheme(&toy),
    ];

    // Assert
    assert_eq!(schemes, [2, 2]);
}

#[test]
fn signature_of_a_statement_is_the_key_followed_by_the_statement() {
    // Arrange & Act
    let signature = ToyScheme::signature(KEY, b"ab");

    // Assert
    assert_eq!(signature, [0x0a, 0x0b, b'a', b'b']);
}

#[test]
fn verifies_holds_of_the_signature_alone() {
    // Arrange
    let toy = ToyScheme::new(1);
    let genuine = ToyScheme::signature(KEY, STATEMENT);
    let under_another_key = ToyScheme::signature(&[0x0c], STATEMENT);
    let of_another_statement = ToyScheme::signature(KEY, b"other");

    // Act
    let verified = [
        toy.verifies(KEY, STATEMENT, &genuine),
        toy.verifies(KEY, STATEMENT, &under_another_key),
        toy.verifies(KEY, STATEMENT, &of_another_statement),
        toy.verifies(KEY, STATEMENT, &[]),
    ];

    // Assert
    assert_eq!(verified, [true, false, false, false]);
}

#[test]
fn verify_of_a_batch_answers_each_check_as_single_signatures_would() {
    // Arrange
    let toy = ToyScheme::new(1);
    let genuine = ToyScheme::signature(KEY, STATEMENT);
    let checks = [
        SignatureCheck {
            key: KEY,
            statement: STATEMENT,
            signature: &[],
        },
        SignatureCheck {
            key: KEY,
            statement: STATEMENT,
            signature: &genuine,
        },
    ];

    // Act
    let verdicts = toy.verify(&checks);

    // Assert
    assert_eq!(verdicts, [false, true]);
}

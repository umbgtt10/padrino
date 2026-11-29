// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::toy_scheme::ToyScheme;

#[test]
fn group_key_of_a_transcript_other_than_the_keys_then_a_group_key_and_a_threshold_is_none() {
    // Arrange
    let genuine = [
        &[0xa1, 0xa2][..],
        &1_u64.to_be_bytes(),
        &[0x9b],
        &2_u64.to_be_bytes(),
    ]
    .concat();
    let transcripts = [
        [&[0xa2, 0xa1][..], &genuine[2..]].concat(),
        genuine[..genuine.len() - 1].to_vec(),
        [&genuine[..], &[0]].concat(),
        [
            &[0xa1, 0xa2][..],
            &9_u64.to_be_bytes(),
            &[0x9b],
            &2_u64.to_be_bytes(),
        ]
        .concat(),
        vec![0xa1, 0xa2, 0],
    ];

    // Act
    let yielded =
        transcripts.map(|transcript| ToyScheme::group_key(&[&[0xa1], &[0xa2]], &transcript));

    // Assert
    assert_eq!(yielded, [None, None, None, None, None]);
}

#[test]
fn group_key_of_the_keys_then_a_group_key_and_its_threshold_is_that_key() {
    // Arrange
    let transcript = [
        &[0xa1, 0xa2][..],
        &1_u64.to_be_bytes(),
        &[0x9b],
        &2_u64.to_be_bytes(),
    ]
    .concat();

    // Act
    let yielded = ToyScheme::group_key(&[&[0xa1], &[0xa2]], &transcript);

    // Assert
    assert_eq!(yielded, Some((vec![0x9b], 2)));
}

#[test]
fn transcript_of_keys_and_a_group_key_is_the_keys_then_the_key_counted_then_its_threshold() {
    // Arrange & Act
    let transcript = ToyScheme::transcript(&[&[0xa1], &[0xa2]], &[0x9b], 2);

    // Assert
    assert_eq!(
        transcript,
        [
            &[0xa1, 0xa2][..],
            &1_u64.to_be_bytes(),
            &[0x9b],
            &2_u64.to_be_bytes()
        ]
        .concat()
    );
}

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

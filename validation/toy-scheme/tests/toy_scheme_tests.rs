// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::traits::aggregate_signatures::AggregateSignatures;
use padrino::traits::decryption_shares::DecryptionShares;
use padrino::traits::key_generations::KeyGenerations;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::traits::threshold_signatures::ThresholdSignatures;
use padrino::verification::signature_check::SignatureCheck;
use padrino_toy_scheme::toy_scheme::ToyScheme;

const KEY: &[u8] = &[0x0a, 0x0b];
const STATEMENT: &[u8] = b"statement";

#[test]
fn combine_of_any_shares_is_the_threshold_signature_under_the_group_key() {
    // Arrange
    let toy = ToyScheme::new(1);

    // Act
    let combined = toy.combine(&[0x9a], STATEMENT, &[&[0x01], &[0x02]]);

    // Assert
    assert_eq!(combined, [&[0x9a][..], STATEMENT].concat());
    assert!(ThresholdSignatures::verifies(
        &toy,
        &[0x9a],
        STATEMENT,
        &combined
    ));
}

#[test]
fn group_key_of_a_transcript_is_the_key_it_ends_with_when_it_starts_with_the_members_keys() {
    // Arrange
    let toy = ToyScheme::new(1);
    let genuine = ToyScheme::transcript(&[&[0xa1], &[0xa2]], &[0x9b], 2);
    let forgeries = [
        ToyScheme::transcript(&[&[0xa2], &[0xa1]], &[0x9b], 2),
        genuine[..genuine.len() - 1].to_vec(),
        [&genuine[..], &[0]].concat(),
        vec![0xa1, 0xa2],
    ];

    // Act
    let yielded = toy.group_key(&[&[0xa1], &[0xa2]], &genuine);
    let forged = forgeries.map(|transcript| toy.group_key(&[&[0xa1], &[0xa2]], &transcript));

    // Assert
    assert_eq!(
        (yielded, forged),
        (Some((vec![0x9b], 2)), [None, None, None, None])
    );
}

#[test]
fn scheme_of_the_toy_scheme_is_the_number_it_was_given() {
    // Arrange
    let toy = ToyScheme::new(2);

    // Act
    let schemes = [
        SingleSignatures::scheme(&toy),
        SignatureBatches::scheme(&toy),
        AggregateSignatures::scheme(&toy),
        ThresholdSignatures::scheme(&toy),
        KeyGenerations::scheme(&toy),
        DecryptionShares::scheme(&toy),
    ];

    // Assert
    assert_eq!(schemes, [2, 2, 2, 2, 2, 2]);
}

#[test]
fn signature_of_a_statement_is_the_key_followed_by_the_statement() {
    // Arrange & Act
    let signature = ToyScheme::signature(KEY, b"ab");

    // Assert
    assert_eq!(signature, [0x0a, 0x0b, b'a', b'b']);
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
fn verifies_holds_of_the_signature_alone() {
    // Arrange
    let toy = ToyScheme::new(1);
    let genuine = ToyScheme::signature(KEY, STATEMENT);
    let under_another_key = ToyScheme::signature(&[0x0c], STATEMENT);
    let of_another_statement = ToyScheme::signature(KEY, b"other");

    // Act
    let verified = [
        SingleSignatures::verifies(&toy, KEY, STATEMENT, &genuine),
        SingleSignatures::verifies(&toy, KEY, STATEMENT, &under_another_key),
        SingleSignatures::verifies(&toy, KEY, STATEMENT, &of_another_statement),
        SingleSignatures::verifies(&toy, KEY, STATEMENT, &[]),
    ];

    // Assert
    assert_eq!(verified, [true, false, false, false]);
}

#[test]
fn verifies_of_a_decryption_share_holds_of_its_member_s_toy_signature_of_the_ciphertext_alone() {
    // Arrange
    let toy = ToyScheme::new(1);
    let share = ToyScheme::signature(KEY, b"ciphertext");

    // Act
    let verdicts = [
        DecryptionShares::verifies(&toy, KEY, b"ciphertext", &share),
        DecryptionShares::verifies(&toy, KEY, b"other", &share),
    ];

    // Assert
    assert_eq!(verdicts, [true, false]);
}

#[test]
fn verifies_of_an_aggregate_holds_of_its_signers_signatures_in_order_alone() {
    // Arrange
    let toy = ToyScheme::new(1);
    let keys: [&[u8]; 2] = [&[0x01], &[0x02]];
    let genuine = [
        ToyScheme::signature(&[0x01], STATEMENT),
        ToyScheme::signature(&[0x02], STATEMENT),
    ]
    .concat();
    let reversed = [
        ToyScheme::signature(&[0x02], STATEMENT),
        ToyScheme::signature(&[0x01], STATEMENT),
    ]
    .concat();

    // Act
    let verified = [
        AggregateSignatures::verifies(&toy, &keys, STATEMENT, &genuine),
        AggregateSignatures::verifies(&toy, &keys, STATEMENT, &reversed),
    ];

    // Assert
    assert_eq!(verified, [true, false]);
}

#[test]
fn verifies_share_of_a_member_is_its_toy_signature() {
    // Arrange
    let toy = ToyScheme::new(1);
    let share = ToyScheme::signature(KEY, STATEMENT);

    // Act
    let verified = [
        toy.verifies_share(KEY, STATEMENT, &share),
        toy.verifies_share(KEY, STATEMENT, &[]),
    ];

    // Assert
    assert_eq!(verified, [true, false]);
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

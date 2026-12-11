// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_groups::ToyGroups;
use crate::support::toy_signature::ToySignature;
use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::epoch_record::EpochRecord;
use padrino::registry::group_key::GroupKey;
use padrino::rows::share_rows::ShareRows;
use padrino::verification::capabilities::Capabilities;
use padrino::warrants::share::Share;

const CIPHERTEXT: &[u8] = b"ciphertext";
const STATEMENT: &[u8] = b"statement";

// Epoch 1, members 2, 3 and 4 each holding a key in scheme 1, with a group key
// in the scheme given, threshold 2, and the members given revoked.
fn books(scheme: u64, revoked: &[u64]) -> Books {
    let mut books = Books::new(
        InstanceId {
            node: 1,
            incarnation: 1,
        },
        None,
        None,
        false,
        None,
    );
    books.hold(EpochRecord {
        epoch: 1,
        members: [2, 3, 4]
            .map(|id| Member {
                id,
                keys: vec![Key {
                    scheme: 1,
                    bytes: vec![u8::try_from(id).expect("a small id")],
                }],
            })
            .to_vec(),
        group_key: Some(GroupKey {
            scheme,
            bytes: vec![0x9a],
            threshold: 2,
        }),
        certification: Certification::Founded,
    });
    for member in revoked {
        books.revoke(*member);
    }
    books
}

fn capabilities() -> Capabilities {
    Capabilities {
        singles: vec![],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![Box::new(ToyGroups::new(1)), Box::new(ToyGroups::new(2))],
        generations: vec![],
        decryptions: vec![Box::new(ToyGroups::new(1)), Box::new(ToyGroups::new(2))],
    }
}

fn genuine(signer: u8) -> Share {
    Share {
        signer: u64::from(signer),
        bytes: ToySignature::of(&[signer], STATEMENT),
    }
}

#[test]
fn combined_of_enough_genuine_shares_is_the_threshold_signature_under_the_group_key() {
    // Arrange
    let books = books(1, &[]);
    let capabilities = capabilities();

    // Act
    let combined = ShareRows::new(&books, &capabilities).combined(
        books.epoch(1).expect("epoch 1"),
        STATEMENT,
        &[genuine(4), genuine(2)],
    );

    // Assert
    assert_eq!(combined, Ok(ToySignature::of(&[0x9a], STATEMENT)));
}

#[test]
fn combined_of_shares_fails_on_the_first_fault_in_the_matrix_s_order() {
    // Arrange
    let keyed = books(1, &[3]);
    let unkeyed = books(2, &[]);
    let foreign = books(5, &[]);
    let capabilities = capabilities();
    let forged = Share {
        signer: 4,
        bytes: vec![],
    };
    let at = |books: &Books, shares: &[Share]| {
        ShareRows::new(books, &capabilities).combined(
            books.epoch(1).expect("epoch 1"),
            STATEMENT,
            shares,
        )
    };

    // Act
    let answers = [
        at(&keyed, &[genuine(9), genuine(3)]),
        at(&keyed, &[genuine(3), genuine(2)]),
        at(&foreign, &[genuine(2), genuine(4)]),
        at(&unkeyed, &[genuine(4), genuine(2)]),
        at(&keyed, &[genuine(2), forged.clone()]),
        at(&keyed, &[genuine(2)]),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Failure::UnknownSigner { signer: 9 }),
            Err(Failure::SignerRevoked { signer: 3 }),
            Err(Failure::SchemeNotInjected { scheme: 5 }),
            Err(Failure::KeyNotHeld { signer: 2 }),
            Err(Failure::SignatureInvalid { signer: 4 }),
            Err(Failure::RuleNotMet { signers: 1 }),
        ]
    );
}

#[test]
fn combined_of_shares_in_an_epoch_with_no_group_key_fails() {
    // Arrange
    let mut books = Books::new(
        InstanceId {
            node: 1,
            incarnation: 1,
        },
        None,
        None,
        false,
        None,
    );
    books.hold(EpochRecord {
        epoch: 1,
        members: vec![Member {
            id: 2,
            keys: vec![],
        }],
        group_key: None,
        certification: Certification::Founded,
    });
    let capabilities = capabilities();

    // Act
    let combined = ShareRows::new(&books, &capabilities).combined(
        books.epoch(1).expect("epoch 1"),
        STATEMENT,
        &[genuine(2)],
    );

    // Assert
    assert_eq!(combined, Err(Failure::NoGroupKey));
}

#[test]
fn decrypted_of_decryption_shares_fails_on_the_first_fault_in_the_matrix_s_order() {
    // Arrange
    let keyed = books(1, &[3]);
    let unkeyed = books(2, &[]);
    let foreign = books(5, &[]);
    let ungrouped = Books::new(
        InstanceId {
            node: 1,
            incarnation: 1,
        },
        None,
        None,
        false,
        None,
    );
    let capabilities = capabilities();
    let share = |signer: u8, ciphertext: &[u8]| Share {
        signer: u64::from(signer),
        bytes: ToySignature::of(&[signer], ciphertext),
    };
    let at = |books: &Books, shares: &[Share]| {
        ShareRows::new(books, &capabilities).decrypted(
            books.epoch(1).expect("epoch 1"),
            CIPHERTEXT,
            shares,
        )
    };
    let mut record = keyed.epoch(1).expect("epoch 1").clone();
    record.group_key = None;

    // Act
    let answers = [
        at(&keyed, &[share(9, CIPHERTEXT), share(3, CIPHERTEXT)]),
        at(&keyed, &[share(3, CIPHERTEXT), share(2, CIPHERTEXT)]),
        ShareRows::new(&ungrouped, &capabilities).decrypted(
            &record,
            CIPHERTEXT,
            &[share(2, CIPHERTEXT)],
        ),
        at(&foreign, &[share(2, CIPHERTEXT), share(4, CIPHERTEXT)]),
        at(&unkeyed, &[share(4, CIPHERTEXT), share(2, CIPHERTEXT)]),
        at(&keyed, &[share(2, CIPHERTEXT), share(4, STATEMENT)]),
        at(&keyed, &[share(2, CIPHERTEXT)]),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Failure::UnknownSigner { signer: 9 }),
            Err(Failure::SignerRevoked { signer: 3 }),
            Err(Failure::NoGroupKey),
            Err(Failure::SchemeNotInjected { scheme: 5 }),
            Err(Failure::KeyNotHeld { signer: 2 }),
            Err(Failure::SignatureInvalid { signer: 4 }),
            Err(Failure::RuleNotMet { signers: 1 }),
        ]
    );
}

#[test]
fn decrypted_of_enough_genuine_decryption_shares_is_their_signers_ascending() {
    // Arrange
    let books = books(1, &[]);
    let capabilities = capabilities();
    let shares = [4, 2].map(|signer: u8| Share {
        signer: u64::from(signer),
        bytes: ToySignature::of(&[signer], CIPHERTEXT),
    });

    // Act
    let decrypted = ShareRows::new(&books, &capabilities).decrypted(
        books.epoch(1).expect("epoch 1"),
        CIPHERTEXT,
        &shares,
    );

    // Assert
    assert_eq!(decrypted, Ok(vec![2, 4]));
}

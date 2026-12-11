// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::epoch_record::EpochRecord;
use padrino::rows::signer_rows::SignerRows;
use padrino::rows::signer_set::SignerSet;

fn books(revoked: &[u64]) -> Books {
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
    books.trust(holder(7));
    books.hold(EpochRecord {
        epoch: 1,
        members: vec![holder(2), holder(3)],
        group_key: None,
        certification: Certification::Founded,
    });
    for member in revoked {
        books.revoke(*member);
    }
    books
}

fn holder(id: u64) -> Member {
    Member {
        id,
        keys: vec![Key {
            scheme: 1,
            bytes: vec![u8::try_from(id).expect("a small id")],
        }],
    }
}

#[test]
fn keyed_of_signers_and_schemes_fails_naming_the_lowest_with_no_key_in_its_scheme() {
    // Arrange
    let books = books(&[]);
    let rows = SignerRows::new(&books, SignerSet::Epoch(books.epoch(1).expect("epoch 1")));

    // Act
    let answers = [
        rows.keyed(&[(3, 2), (2, 2), (2, 1)]),
        rows.keyed(&[(2, 1), (3, 1)]),
    ];

    // Assert
    assert_eq!(answers, [Err(Failure::KeyNotHeld { signer: 2 }), Ok(())]);
    assert_eq!(rows.key(3, 1), Some(&holder(3).keys[0]));
}

#[test]
fn known_of_signers_fails_naming_the_lowest_outside_the_set() {
    // Arrange
    let books = books(&[]);
    let rows = SignerRows::new(&books, SignerSet::Epoch(books.epoch(1).expect("epoch 1")));

    // Act
    let answers = [rows.known(&[9, 7, 2]), rows.known(&[3, 2])];

    // Assert
    assert_eq!(answers, [Err(Failure::UnknownSigner { signer: 7 }), Ok(())]);
}

#[test]
fn unrevoked_of_signers_fails_naming_the_lowest_revoked_in_an_epoch_s_set_alone() {
    // Arrange
    let books = books(&[3, 7]);
    let epoch = SignerRows::new(&books, SignerSet::Epoch(books.epoch(1).expect("epoch 1")));
    let authorities = SignerRows::new(&books, SignerSet::Authorities);

    // Act
    let answers = [epoch.unrevoked(&[2, 3]), authorities.unrevoked(&[7])];

    // Assert
    assert_eq!(answers, [Err(Failure::SignerRevoked { signer: 3 }), Ok(())]);
}

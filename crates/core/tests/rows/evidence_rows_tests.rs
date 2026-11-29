// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_signature::ToySignature;
use crate::support::toy_singles::ToySingles;
use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::epoch_record::EpochRecord;
use padrino::rows::evidence_rows::EvidenceRows;
use padrino::rows::signer_set::SignerSet;
use padrino::verification::capabilities::Capabilities;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::signature::Signature;
use std::cell::Cell;
use std::rc::Rc;

const STATEMENT: &[u8] = b"statement";

fn books(revoked: &[u64]) -> Books {
    let mut books = Books::new(
        InstanceId {
            node: 1,
            incarnation: 1,
        },
        None,
    );
    books.trust(holder(7));
    books.hold(EpochRecord {
        epoch: 1,
        members: vec![holder(2), holder(3)],
        certification: Certification::Founded,
    });
    for member in revoked {
        books.revoke(*member);
    }
    books
}

fn capabilities() -> Capabilities {
    Capabilities {
        singles: vec![
            Box::new(ToySingles::new(1, Rc::new(Cell::new(0)))),
            Box::new(ToySingles::new(2, Rc::new(Cell::new(0)))),
        ],
        batches: vec![],
    }
}

fn evidence(signatures: Vec<Signature>) -> Evidence {
    Evidence::Individual { signatures }
}

fn forged(signer: u64, scheme: u64) -> Signature {
    Signature {
        signer,
        scheme,
        bytes: vec![],
    }
}

fn genuine(signer: u64) -> Signature {
    Signature {
        signer,
        scheme: 1,
        bytes: ToySignature::of(&key_bytes(signer), STATEMENT),
    }
}

// A holder with a key in scheme 1 alone, its bytes its id repeated.
fn holder(id: u64) -> Member {
    Member {
        id,
        keys: vec![Key {
            scheme: 1,
            bytes: key_bytes(id),
        }],
    }
}

fn key_bytes(id: u64) -> Vec<u8> {
    vec![u8::try_from(id * 0x11).expect("a small id")]
}

#[test]
fn check_against_an_epoch_s_set_counts_no_authority_as_a_signer() {
    // Arrange
    let books = books(&[]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![genuine(7)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::UnknownSigner { signer: 7 }));
}

#[test]
fn check_against_the_authorities_counts_no_revocation() {
    // Arrange
    let books = books(&[7]);
    let capabilities = capabilities();

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![genuine(7)]),
        SignerSet::Authorities,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Ok(vec![7]));
}

#[test]
fn check_of_a_key_not_held_fails_naming_the_lowest_before_any_forgery() {
    // Arrange
    let books = books(&[]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![forged(2, 1), forged(3, 2)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::KeyNotHeld { signer: 3 }));
}

#[test]
fn check_of_a_revoked_signer_fails_naming_the_lowest_before_any_scheme() {
    // Arrange
    let books = books(&[3, 2]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![genuine(3), forged(2, 9)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::SignerRevoked { signer: 2 }));
}

#[test]
fn check_of_a_scheme_not_injected_fails_naming_the_lowest_before_any_key() {
    // Arrange
    let books = books(&[]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![forged(2, 2), forged(3, 8), forged(2, 9)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::SchemeNotInjected { scheme: 8 }));
}

#[test]
fn check_of_a_signature_that_does_not_verify_fails_naming_the_lowest() {
    // Arrange
    let books = books(&[]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![forged(3, 1), genuine(2)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::SignatureInvalid { signer: 3 }));
}

#[test]
fn check_of_an_unknown_signer_fails_naming_the_lowest_before_any_revocation() {
    // Arrange
    let books = books(&[3]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![genuine(9), genuine(5), genuine(3)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::UnknownSigner { signer: 5 }));
}

#[test]
fn check_of_evidence_seen_before_spares_the_verifier_and_checks_every_other_row() {
    // Arrange
    let books = books(&[3]);
    let asked = Rc::new(Cell::new(0));
    let capabilities = Capabilities {
        singles: vec![Box::new(ToySingles::new(1, Rc::clone(&asked)))],
        batches: vec![],
    };
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));
    let rows = EvidenceRows::new(&books, &capabilities);

    // Act
    let answers = [
        rows.check(&evidence(vec![forged(2, 1)]), set, STATEMENT, true),
        rows.check(&evidence(vec![genuine(3)]), set, STATEMENT, true),
    ];

    // Assert
    assert_eq!(
        answers,
        [Ok(vec![2]), Err(Failure::SignerRevoked { signer: 3 })]
    );
    assert_eq!(asked.get(), 0);
}

#[test]
fn check_of_genuine_evidence_holds_naming_its_signers_ascending() {
    // Arrange
    let books = books(&[]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));

    // Act
    let answer = EvidenceRows::new(&books, &capabilities).check(
        &evidence(vec![genuine(3), genuine(2)]),
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Ok(vec![2, 3]));
}

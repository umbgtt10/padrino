// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_groups::ToyGroups;
use crate::support::toy_signature::ToySignature;
use crate::support::toy_singles::ToySingles;
use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::epoch_record::EpochRecord;
use padrino::registry::group_key::GroupKey;
use padrino::rows::evidence_rows::EvidenceRows;
use padrino::rows::signer_set::SignerSet;
use padrino::verification::capabilities::Capabilities;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::rule::Rule;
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

fn capabilities() -> Capabilities {
    Capabilities {
        singles: vec![
            Box::new(ToySingles::new(1, Rc::new(Cell::new(0)))),
            Box::new(ToySingles::new(2, Rc::new(Cell::new(0)))),
        ],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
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

// The books of books(&[]), epoch 1 with a group key: scheme 1, bytes 9a,
// threshold 2.
fn grouped() -> Books {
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
        members: vec![holder(2), holder(3)],
        group_key: Some(GroupKey {
            scheme: 1,
            bytes: vec![0x9a],
            threshold: 2,
        }),
        certification: Certification::Founded,
    });
    books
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

// The toy scheme for scheme 1, for every shape.
fn shaped() -> Capabilities {
    Capabilities {
        aggregates: vec![Box::new(ToyGroups::new(1))],
        thresholds: vec![Box::new(ToyGroups::new(1))],
        ..capabilities()
    }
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
        Rule::AnyMember,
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
        Rule::AnyMember,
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
        Rule::AnyMember,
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
        Rule::AnyMember,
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
        Rule::AnyMember,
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
        Rule::AnyMember,
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Err(Failure::SignatureInvalid { signer: 3 }));
}

#[test]
fn check_of_a_threshold_signature_asks_its_rule_before_verifying_it() {
    // Arrange
    let books = grouped();
    let capabilities = shaped();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));
    let rows = EvidenceRows::new(&books, &capabilities);
    let forged = Evidence::Threshold { signature: vec![] };

    // Act
    let answers = [
        rows.check(&forged, Rule::AtLeast { signers: 3 }, set, STATEMENT, false),
        rows.check(&forged, Rule::AnyMember, set, STATEMENT, false),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Failure::RuleNotMet { signers: 2 }),
            Err(Failure::ThresholdInvalid)
        ]
    );
}

#[test]
fn check_of_a_threshold_signature_holds_naming_no_signer_and_needs_a_group_key() {
    // Arrange
    let (keyed, plain) = (grouped(), books(&[]));
    let capabilities = shaped();
    let signature = Evidence::Threshold {
        signature: ToySignature::of(&[0x9a], STATEMENT),
    };

    // Act
    let answers = [
        EvidenceRows::new(&keyed, &capabilities).check(
            &signature,
            Rule::AnyMember,
            SignerSet::Epoch(keyed.epoch(1).expect("epoch 1")),
            STATEMENT,
            false,
        ),
        EvidenceRows::new(&plain, &capabilities).check(
            &signature,
            Rule::AnyMember,
            SignerSet::Epoch(plain.epoch(1).expect("epoch 1")),
            STATEMENT,
            false,
        ),
        EvidenceRows::new(&keyed, &capabilities).check(
            &signature,
            Rule::AnyMember,
            SignerSet::Authorities,
            STATEMENT,
            false,
        ),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Ok(vec![]),
            Err(Failure::NoGroupKey),
            Err(Failure::NoGroupKey)
        ]
    );
}

#[test]
fn check_of_an_aggregate_holds_naming_its_signers_and_fails_forged_or_in_a_scheme_not_injected() {
    // Arrange
    let books = books(&[]);
    let capabilities = shaped();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));
    let rows = EvidenceRows::new(&books, &capabilities);
    let genuine = [
        ToySignature::of(&key_bytes(2), STATEMENT),
        ToySignature::of(&key_bytes(3), STATEMENT),
    ]
    .concat();
    let aggregate = |scheme: u64, signature: Vec<u8>| Evidence::Aggregate {
        scheme,
        signers: vec![3, 2],
        signature,
    };

    // Act
    let answers = [
        rows.check(
            &aggregate(1, genuine),
            Rule::AnyMember,
            set,
            STATEMENT,
            false,
        ),
        rows.check(
            &aggregate(1, vec![0x00]),
            Rule::AnyMember,
            set,
            STATEMENT,
            false,
        ),
        rows.check(
            &aggregate(3, vec![]),
            Rule::AnyMember,
            set,
            STATEMENT,
            false,
        ),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Ok(vec![2, 3]),
            Err(Failure::AggregateInvalid),
            Err(Failure::SchemeNotInjected { scheme: 3 })
        ]
    );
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
        Rule::AnyMember,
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
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));
    let rows = EvidenceRows::new(&books, &capabilities);

    // Act
    let answers = [
        rows.check(
            &evidence(vec![forged(2, 1)]),
            Rule::AnyMember,
            set,
            STATEMENT,
            true,
        ),
        rows.check(
            &evidence(vec![genuine(3)]),
            Rule::AnyMember,
            set,
            STATEMENT,
            true,
        ),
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
        Rule::AnyMember,
        set,
        STATEMENT,
        false,
    );

    // Assert
    assert_eq!(answer, Ok(vec![2, 3]));
}

#[test]
fn check_of_individual_evidence_asks_its_rule_once_its_signatures_verify() {
    // Arrange
    let books = books(&[]);
    let capabilities = capabilities();
    let set = SignerSet::Epoch(books.epoch(1).expect("epoch 1"));
    let rows = EvidenceRows::new(&books, &capabilities);
    let quorum = Rule::AtLeast { signers: 2 };

    // Act
    let answers = [
        rows.check(&evidence(vec![forged(3, 1)]), quorum, set, STATEMENT, false),
        rows.check(&evidence(vec![genuine(3)]), quorum, set, STATEMENT, false),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Failure::SignatureInvalid { signer: 3 }),
            Err(Failure::RuleNotMet { signers: 1 })
        ]
    );
}

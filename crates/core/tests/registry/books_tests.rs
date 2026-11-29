// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::admission::Admission;
use padrino::registry::backing::Backing;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::checkpoint::Checkpoint;
use padrino::registry::credential_answer::CredentialAnswer;
use padrino::registry::epoch_record::EpochRecord;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;

const INSTANCE: InstanceId = InstanceId {
    node: 2,
    incarnation: 3,
};

fn admission(newcomer: u64, schemes: &[u64], signers: &[u64]) -> Admission {
    Admission {
        newcomer,
        epoch: 1,
        keys: keys(schemes),
        backing: Backing {
            root: Root::Chain,
            rule: Rule::AnyMember,
            signers: signers.to_vec(),
        },
        answer: CredentialAnswer::Refused(Failure::UnknownSigner { signer: 9 }),
    }
}

fn certified(epoch: u64, signers: &[u64]) -> EpochRecord {
    EpochRecord {
        epoch,
        members: vec![member(1, &[])],
        certification: Certification::Certified(Backing {
            root: Root::Authority,
            rule: Rule::AnyMember,
            signers: signers.to_vec(),
        }),
    }
}

fn founded(epoch: u64, members: Vec<Member>) -> EpochRecord {
    EpochRecord {
        epoch,
        members,
        certification: Certification::Founded,
    }
}

fn keys(schemes: &[u64]) -> Vec<Key> {
    schemes
        .iter()
        .map(|scheme| Key {
            scheme: *scheme,
            bytes: vec![u8::try_from(*scheme).expect("a small scheme")],
        })
        .collect()
}

fn member(id: u64, schemes: &[u64]) -> Member {
    Member {
        id,
        keys: keys(schemes),
    }
}

#[test]
fn authorities_of_the_books_are_those_trusted_by_id_each_with_keys_by_scheme() {
    // Arrange
    let mut books = Books::new(INSTANCE);
    books.trust(member(8, &[2, 1]));
    books.trust(member(7, &[]));

    // Act
    let authorities = books.authorities();

    // Assert
    assert_eq!(authorities, [member(7, &[]), member(8, &[1, 2])]);
}

#[test]
fn checkpoint_of_new_books_holds_nothing_and_numbers_the_next_receipt_1() {
    // Arrange
    let books = Books::new(INSTANCE);

    // Act
    let checkpoint = books.checkpoint();

    // Assert
    assert_eq!(
        checkpoint,
        Checkpoint {
            instance: INSTANCE,
            authorities: vec![],
            epochs: vec![],
            admissions: vec![],
            revoked: vec![],
            next_receipt: 1,
        }
    );
}

#[test]
fn checkpoint_shows_every_book_in_canonical_order() {
    // Arrange
    let mut books = Books::new(INSTANCE);
    books.trust(member(8, &[2, 1]));
    books.hold(founded(4, vec![member(3, &[2, 1]), member(1, &[])]));
    books.hold(certified(5, &[3, 1]));
    books.record(admission(9, &[2, 1], &[5, 3]));
    books.record(admission(6, &[], &[1]));
    books.revoke(5);
    books.revoke(2);

    // Act
    let checkpoint = books.checkpoint();

    // Assert
    assert_eq!(
        checkpoint,
        Checkpoint {
            instance: INSTANCE,
            authorities: vec![member(8, &[1, 2])],
            epochs: vec![
                founded(4, vec![member(1, &[]), member(3, &[1, 2])]),
                certified(5, &[1, 3]),
            ],
            admissions: vec![admission(9, &[1, 2], &[3, 5]), admission(6, &[], &[1])],
            revoked: vec![2, 5],
            next_receipt: 1,
        }
    );
}

#[test]
fn count_call_numbers_each_call_one_more_than_the_last() {
    // Arrange
    let mut books = Books::new(INSTANCE);

    // Act
    let numbers = [books.count_call(), books.count_call()];

    // Assert
    assert_eq!(numbers, [1, 2]);
    assert_eq!(books.checkpoint().next_receipt, 3);
}

#[test]
fn epoch_of_an_epoch_held_is_its_record_and_of_another_none() {
    // Arrange
    let mut books = Books::new(INSTANCE);
    books.hold(founded(4, vec![member(1, &[])]));

    // Act
    let records = [books.epoch(4).cloned(), books.epoch(5).cloned()];

    // Assert
    assert_eq!(records, [Some(founded(4, vec![member(1, &[])])), None]);
}

#[test]
fn is_revoked_holds_of_a_member_revoked_alone() {
    // Arrange
    let mut books = Books::new(INSTANCE);
    books.revoke(5);

    // Act
    let revoked = [books.is_revoked(5), books.is_revoked(6)];

    // Assert
    assert_eq!(revoked, [true, false]);
}

#[test]
fn is_trusted_holds_of_an_authority_trusted_alone() {
    // Arrange
    let mut books = Books::new(INSTANCE);
    books.trust(member(7, &[]));

    // Act
    let trusted = [books.is_trusted(7), books.is_trusted(8)];

    // Assert
    assert_eq!(trusted, [true, false]);
}

#[test]
fn latest_of_the_books_is_the_highest_epoch_held_or_none() {
    // Arrange
    let mut books = Books::new(INSTANCE);
    let none = books.latest();
    books.hold(founded(4, vec![member(1, &[])]));
    books.hold(founded(5, vec![member(1, &[])]));

    // Act
    let latest = books.latest();

    // Assert
    assert_eq!([none, latest], [None, Some(5)]);
}

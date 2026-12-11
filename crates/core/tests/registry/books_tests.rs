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
use padrino::registry::equivocation::Equivocation;
use padrino::registry::group_key::GroupKey;
use padrino::registry::transcript::Transcript;
use padrino::registry::verified_book::VerifiedBook;
use padrino::registry::verified_claim::VerifiedClaim;
use padrino::warrants::claim::Claim;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::signature::Signature;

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
        group_key: None,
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
        group_key: None,
        certification: Certification::Founded,
    }
}

fn group_key(byte: u8) -> GroupKey {
    GroupKey {
        scheme: 1,
        bytes: vec![byte],
        threshold: 2,
    }
}

fn individually(signatures: Vec<Signature>) -> Evidence {
    Evidence::Individual { signatures }
}

// A claim kept in epoch 1, of the kind, digest and slot given.
fn kept(kind: u64, digest: u8, slot: Option<u64>, signers: &[u64]) -> VerifiedClaim {
    VerifiedClaim {
        epoch: 1,
        claim: Claim {
            kind,
            digest: vec![digest],
            slot,
        },
        signers: signers.to_vec(),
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

fn signed(signer: u64, byte: u8) -> Signature {
    Signature {
        signer,
        scheme: 1,
        bytes: vec![byte],
    }
}

#[test]
fn ascends_holds_of_books_given_ascending_epochs_alone() {
    // Arrange
    let ascending = Books::new(INSTANCE, None, None, true, None);
    let consecutive = Books::new(INSTANCE, None, None, false, None);

    // Act
    let ascends = [ascending.ascends(), consecutive.ascends()];

    // Assert
    assert_eq!(ascends, [true, false]);
}

#[test]
fn authorities_of_the_books_are_those_trusted_by_id_each_with_keys_by_scheme() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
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
    let books = Books::new(INSTANCE, None, None, false, None);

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
            admissions_bound: None,
            ascending_epochs: false,
            epochs_bound: None,
            revoked: vec![],
            verified: None,
            transcripts: vec![],
            next_receipt: 1,
        }
    );
}

#[test]
fn checkpoint_shows_every_book_in_canonical_order() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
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
            admissions_bound: None,
            ascending_epochs: false,
            epochs_bound: None,
            revoked: vec![2, 5],
            verified: None,
            transcripts: vec![],
            next_receipt: 1,
        }
    );
}

#[test]
fn checkpoint_shows_whether_the_epochs_ascend_and_their_bound() {
    // Arrange
    let books = Books::new(INSTANCE, None, None, true, Some(3));

    // Act
    let checkpoint = books.checkpoint();

    // Assert
    assert_eq!(
        (checkpoint.ascending_epochs, checkpoint.epochs_bound),
        (true, Some(3))
    );
}

#[test]
fn count_call_numbers_each_call_one_more_than_the_last() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);

    // Act
    let numbers = [books.count_call(), books.count_call()];

    // Assert
    assert_eq!(numbers, [1, 2]);
    assert_eq!(books.checkpoint().next_receipt, 3);
}

#[test]
fn epoch_of_an_epoch_held_is_its_record_and_of_another_none() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
    books.hold(founded(4, vec![member(1, &[])]));

    // Act
    let records = [books.epoch(4).cloned(), books.epoch(5).cloned()];

    // Assert
    assert_eq!(records, [Some(founded(4, vec![member(1, &[])])), None]);
}

#[test]
fn equivocations_of_a_kind_and_slot_name_each_signer_behind_two_digests() {
    // Arrange
    let mut books = Books::new(INSTANCE, Some(8), None, false, None);
    for (digest, slot, signers) in [
        (0xbb, Some(9), &[1][..]),
        (0xaa, Some(9), &[1, 2]),
        (0xcc, Some(8), &[2]),
        (0xee, None, &[2]),
        (0xaa, Some(9), &[3]),
        (0xbb, Some(9), &[3]),
    ] {
        books.keep(kept(7, digest, slot, signers), &individually(vec![]));
    }

    // Act
    let equivocations = books.equivocations(7, 9);

    // Assert
    assert_eq!(
        equivocations,
        [
            Equivocation {
                signer: 1,
                digests: vec![vec![0xaa], vec![0xbb]],
            },
            Equivocation {
                signer: 3,
                digests: vec![vec![0xaa], vec![0xbb]],
            },
        ]
    );
}

// One claim held twice, by two sets of signers that share one: that signer is
// behind one digest, kept twice, and no equivocation.
#[test]
fn equivocations_of_a_signer_behind_one_digest_kept_twice_are_none() {
    // Arrange
    let mut books = Books::new(INSTANCE, Some(8), None, false, None);
    books.keep(kept(7, 0xaa, Some(9), &[1, 2]), &individually(vec![]));
    books.keep(kept(7, 0xaa, Some(9), &[1, 3]), &individually(vec![]));

    // Act
    let equivocations = books.equivocations(7, 9);

    // Assert
    assert_eq!(equivocations, []);
}

#[test]
fn hold_forgets_each_transcript_for_an_epoch_below_the_one_held() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, true, None);
    books.hold(founded(10, vec![member(1, &[])]));
    books.transcribe(20, group_key(0x9b));
    books.transcribe(30, group_key(0x9c));

    // Act
    books.hold(certified(25, &[1]));

    // Assert
    let pending = [20, 30].map(|epoch| books.pending(epoch).cloned());
    assert_eq!(pending, [None, Some(group_key(0x9c))]);
}

#[test]
fn hold_under_an_epochs_bound_forgets_the_oldest_once_it_is_reached() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, Some(2));
    books.hold(founded(1, vec![member(1, &[])]));
    books.hold(certified(2, &[1]));
    let reached = books.checkpoint().epochs.len();

    // Act
    books.hold(certified(3, &[1]));

    // Assert
    let held: Vec<u64> = books
        .checkpoint()
        .epochs
        .iter()
        .map(|record| record.epoch)
        .collect();
    assert_eq!((reached, held, books.epoch(1)), (2, vec![2, 3], None));
}

#[test]
fn hold_under_an_epochs_bound_of_0_keeps_the_latest_alone() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, Some(0));
    books.hold(founded(1, vec![member(1, &[])]));

    // Act
    books.hold(certified(2, &[1]));

    // Assert
    let held: Vec<u64> = books
        .checkpoint()
        .epochs
        .iter()
        .map(|record| record.epoch)
        .collect();
    assert_eq!((held, books.latest()), (vec![2], Some(2)));
}

#[test]
fn is_revoked_holds_of_a_member_revoked_alone() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
    books.revoke(5);

    // Act
    let revoked = [books.is_revoked(5), books.is_revoked(6)];

    // Assert
    assert_eq!(revoked, [true, false]);
}

#[test]
fn is_trusted_holds_of_an_authority_trusted_alone() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
    books.trust(member(7, &[]));

    // Act
    let trusted = [books.is_trusted(7), books.is_trusted(8)];

    // Assert
    assert_eq!(trusted, [true, false]);
}

#[test]
fn keep_under_a_retention_keeps_each_claim_once_forgetting_the_oldest() {
    // Arrange
    let mut books = Books::new(INSTANCE, Some(2), None, false, None);

    // Act
    books.keep(kept(7, 0xaa, Some(1), &[1]), &individually(vec![]));
    books.keep(kept(7, 0xbb, Some(2), &[1]), &individually(vec![]));
    books.keep(kept(7, 0xbb, Some(2), &[1]), &individually(vec![]));
    books.keep(kept(7, 0xcc, Some(3), &[1]), &individually(vec![]));

    // Assert
    assert_eq!(
        books.checkpoint().verified,
        Some(VerifiedBook {
            retention: 2,
            claims: vec![kept(7, 0xbb, Some(2), &[1]), kept(7, 0xcc, Some(3), &[1])],
        })
    );
}

#[test]
fn keep_without_a_retention_keeps_nothing_and_shows_no_book() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);

    // Act
    books.keep(kept(7, 0xaa, Some(1), &[1]), &individually(vec![]));

    // Assert
    assert_eq!(books.checkpoint().verified, None);
}

#[test]
fn latest_of_the_books_is_the_highest_epoch_held_or_none() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
    let none = books.latest();
    books.hold(founded(4, vec![member(1, &[])]));
    books.hold(founded(5, vec![member(1, &[])]));

    // Act
    let latest = books.latest();

    // Assert
    assert_eq!([none, latest], [None, Some(5)]);
}

#[test]
fn pending_of_an_epoch_is_the_group_key_a_transcript_holds_for_it() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
    books.transcribe(2, group_key(0x9b));

    // Act
    let pending = [2, 3].map(|epoch| books.pending(epoch).cloned());

    // Assert
    assert_eq!(pending, [Some(group_key(0x9b)), None]);
}

#[test]
fn record_under_an_admissions_bound_forgets_the_oldest_once_it_is_reached() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, Some(2), false, None);
    books.record(admission(4, &[], &[1]));
    books.record(admission(5, &[], &[1]));
    let reached = books.checkpoint();

    // Act
    books.record(admission(6, &[], &[1]));

    // Assert
    let passed = books.checkpoint();
    assert_eq!(
        (
            reached.admissions,
            passed.admissions,
            passed.admissions_bound
        ),
        (
            vec![admission(4, &[], &[1]), admission(5, &[], &[1])],
            vec![admission(5, &[], &[1]), admission(6, &[], &[1])],
            Some(2)
        )
    );
}

#[test]
fn record_under_an_admissions_bound_of_0_keeps_none() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, Some(0), false, None);

    // Act
    books.record(admission(4, &[], &[1]));

    // Assert
    let checkpoint = books.checkpoint();
    assert_eq!(
        (checkpoint.admissions, checkpoint.admissions_bound),
        (vec![], Some(0))
    );
}

#[test]
fn retains_holds_of_books_with_a_retention_above_0_alone() {
    // Arrange & Act
    let retains = [None, Some(0), Some(1)]
        .map(|retention| Books::new(INSTANCE, retention, None, false, None).retains());

    // Assert
    assert_eq!(retains, [false, false, true]);
}

#[test]
fn seen_holds_of_the_evidence_a_claim_kept_was_held_on_alone() {
    // Arrange
    let mut books = Books::new(INSTANCE, Some(2), None, false, None);
    let held_on = individually(vec![signed(1, 0x01)]);
    books.keep(kept(7, 0xaa, Some(1), &[1]), &held_on);
    let claim = kept(7, 0xaa, Some(1), &[1]).claim;

    // Act
    let seen = [
        books.seen(1, &claim, &held_on),
        books.seen(1, &claim, &individually(vec![signed(1, 0x02)])),
        books.seen(2, &claim, &held_on),
        books.seen(1, &kept(7, 0xbb, Some(1), &[1]).claim, &held_on),
    ];

    // Assert
    assert_eq!(seen, [true, false, false, false]);
}

#[test]
fn transcribe_holds_a_group_key_for_its_epoch_until_the_epoch_is_held() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, false, None);
    books.hold(founded(1, vec![member(1, &[1])]));

    // Act
    books.transcribe(2, group_key(0x9b));
    let recorded = books.checkpoint().transcripts;
    books.hold(certified(2, &[1]));

    // Assert
    assert_eq!(
        (recorded, books.checkpoint().transcripts),
        (
            vec![Transcript {
                epoch: 2,
                group_key: group_key(0x9b),
            }],
            vec![]
        )
    );
}

#[test]
fn transcribe_keeps_the_transcripts_ascending_by_epoch() {
    // Arrange
    let mut books = Books::new(INSTANCE, None, None, true, None);
    books.transcribe(30, group_key(0x9c));

    // Act
    books.transcribe(20, group_key(0x9b));

    // Assert
    let epochs: Vec<u64> = books
        .checkpoint()
        .transcripts
        .iter()
        .map(|transcript| transcript.epoch)
        .collect();
    assert_eq!(epochs, vec![20, 30]);
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::instance_id::InstanceId;
use padrino::member::Member;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::epoch_record::EpochRecord;
use padrino::registry::group_key::GroupKey;
use padrino::rejection::Rejection;
use padrino::rows::book_rows::BookRows;
use padrino::rows::signer_set::SignerSet;
use padrino::warrants::root::Root;

// Books whose epochs ascend with gaps (§5).
fn ascending() -> Books {
    Books::new(
        InstanceId {
            node: 1,
            incarnation: 1,
        },
        None,
        None,
        true,
        None,
    )
}

fn books() -> Books {
    Books::new(
        InstanceId {
            node: 1,
            incarnation: 1,
        },
        None,
        None,
        false,
        None,
    )
}

fn founded(epoch: u64, ids: &[u64]) -> EpochRecord {
    EpochRecord {
        epoch,
        members: members(ids),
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

fn members(ids: &[u64]) -> Vec<Member> {
    ids.iter()
        .map(|id| Member {
            id: *id,
            keys: vec![],
        })
        .collect()
}

#[test]
fn certifying_a_revoked_member_is_rejected_naming_the_lowest() {
    // Arrange
    let mut books = books();
    books.revoke(5);
    books.revoke(3);

    // Act
    let answer = BookRows::new(&books).certifying(7, Root::Authority, &members(&[5, 3, 1]), None);

    // Assert
    assert_eq!(answer, Err(Rejection::RevokedMember { member: 3 }));
}

#[test]
fn certifying_after_the_latest_is_rejected_unless_it_is_the_next() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[1]));
    let rows = BookRows::new(&books);

    // Act
    let answers = [
        rows.certifying(3, Root::Chain, &members(&[1]), None),
        rows.certifying(2, Root::Chain, &members(&[1]), None),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Rejection::NotTheNextEpoch { latest: 1 }),
            Ok(SignerSet::Epoch(&founded(1, &[1])))
        ]
    );
}

#[test]
fn certifying_at_the_top_of_u64_is_rejected_as_not_the_next() {
    // Arrange
    let mut books = books();
    books.hold(founded(u64::MAX, &[1]));

    // Act
    let answer = BookRows::new(&books).certifying(0, Root::Authority, &members(&[1]), None);

    // Assert
    assert_eq!(answer, Err(Rejection::NotTheNextEpoch { latest: u64::MAX }));
}

#[test]
fn certifying_under_ascending_epochs_after_a_gap_is_checked_against_the_latest() {
    // Arrange
    let mut books = ascending();
    books.hold(founded(10, &[1]));

    // Act
    let answer = BookRows::new(&books).certifying(15, Root::Chain, &members(&[1, 2]), None);

    // Assert
    assert_eq!(answer, Ok(SignerSet::Epoch(&founded(10, &[1]))));
}

#[test]
fn certifying_under_ascending_epochs_at_the_top_of_u64_is_rejected_as_not_above() {
    // Arrange
    let mut books = ascending();
    books.hold(founded(u64::MAX, &[1]));

    // Act
    let answer = BookRows::new(&books).certifying(u64::MAX, Root::Authority, &members(&[1]), None);

    // Assert
    assert_eq!(
        answer,
        Err(Rejection::NotAboveTheLatest { latest: u64::MAX })
    );
}

#[test]
fn certifying_under_ascending_epochs_is_rejected_unless_above_the_latest() {
    // Arrange
    let mut books = ascending();
    books.hold(founded(10, &[1]));
    let rows = BookRows::new(&books);

    // Act
    let answers = [5, 10, 11, 900].map(|epoch| {
        rows.certifying(epoch, Root::Chain, &members(&[1]), None)
            .is_ok()
    });

    // Assert
    assert_eq!(
        (
            answers,
            rows.certifying(10, Root::Chain, &members(&[1]), None)
        ),
        (
            [false, false, true, true],
            Err(Rejection::NotAboveTheLatest { latest: 10 })
        )
    );
}

#[test]
fn certifying_with_another_group_key_than_a_transcript_s_is_rejected_as_contested() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[1]));
    books.transcribe(2, group_key(0x9b));
    books.revoke(4);
    let rows = BookRows::new(&books);

    // Act
    let answers = [
        rows.certifying(2, Root::Chain, &members(&[4]), Some(&group_key(0x9c))),
        rows.certifying(2, Root::Chain, &members(&[1]), Some(&group_key(0x9b))),
        rows.certifying(2, Root::Chain, &members(&[1]), None),
    ];

    // Assert
    assert_eq!(
        answers.map(|answer| answer.err()),
        [Some(Rejection::GroupKeyContested), None, None]
    );
}

#[test]
fn certifying_with_no_epoch_held_is_rejected_under_the_chain_alone() {
    // Arrange
    let books = books();
    let rows = BookRows::new(&books);

    // Act
    let answers = [
        rows.certifying(7, Root::Chain, &members(&[1]), None),
        rows.certifying(7, Root::Authority, &members(&[1]), None),
    ];

    // Assert
    assert_eq!(
        answers,
        [Err(Rejection::NoPrecedingEpoch), Ok(SignerSet::Authorities)]
    );
}

#[test]
fn founding_a_revoked_member_is_rejected_naming_the_lowest() {
    // Arrange
    let mut books = books();
    books.revoke(4);
    books.revoke(2);

    // Act
    let answer = BookRows::new(&books).founding(&members(&[4, 2, 1]));

    // Assert
    assert_eq!(answer, Err(Rejection::RevokedMember { member: 2 }));
}

#[test]
fn founding_when_an_epoch_is_held_is_rejected_as_already_founded() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[1]));
    books.revoke(2);

    // Act
    let answer = BookRows::new(&books).founding(&members(&[2]));

    // Assert
    assert_eq!(answer, Err(Rejection::AlreadyFounded));
}

#[test]
fn founding_with_no_epoch_held_and_no_member_revoked_is_asked() {
    // Arrange
    let books = books();

    // Act
    let answer = BookRows::new(&books).founding(&members(&[1]));

    // Assert
    assert_eq!(answer, Ok(()));
}

#[test]
fn held_of_an_epoch_held_is_its_record_and_of_another_rejected() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[1]));
    let rows = BookRows::new(&books);

    // Act
    let answers = [rows.held(1).cloned(), rows.held(2).cloned()];

    // Assert
    assert_eq!(
        answers,
        [Ok(founded(1, &[1])), Err(Rejection::EpochNotHeld)]
    );
}

#[test]
fn presenting_a_member_of_the_epoch_is_rejected_as_already_one() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[1, 2]));
    let rows = BookRows::new(&books);

    // Act
    let answers = [
        rows.presenting(1, 2, Root::Chain),
        rows.presenting(1, 3, Root::Chain),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Rejection::AlreadyAMember),
            Ok(SignerSet::Epoch(&founded(1, &[1, 2])))
        ]
    );
}

#[test]
fn presenting_a_revoked_newcomer_is_rejected_naming_it() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[2]));
    books.revoke(2);

    // Act
    let answer = BookRows::new(&books).presenting(1, 2, Root::Chain);

    // Assert
    assert_eq!(answer, Err(Rejection::RevokedMember { member: 2 }));
}

#[test]
fn presenting_in_an_epoch_not_held_is_rejected() {
    // Arrange
    let mut books = books();
    books.revoke(3);

    // Act
    let answer = BookRows::new(&books).presenting(1, 3, Root::Chain);

    // Assert
    assert_eq!(answer, Err(Rejection::EpochNotHeld));
}

#[test]
fn presenting_under_the_authority_is_checked_against_the_authorities() {
    // Arrange
    let mut books = books();
    books.hold(founded(1, &[1]));

    // Act
    let answer = BookRows::new(&books).presenting(1, 3, Root::Authority);

    // Assert
    assert_eq!(answer, Ok(SignerSet::Authorities));
}

#[test]
fn revoking_a_member_revoked_is_rejected_as_already_revoked() {
    // Arrange
    let mut books = books();
    books.revoke(3);
    let rows = BookRows::new(&books);

    // Act
    let answers = [rows.revoking(3), rows.revoking(4)];

    // Assert
    assert_eq!(answers, [Err(Rejection::AlreadyRevoked), Ok(())]);
}

#[test]
fn transcribing_is_rejected_unless_for_the_next_epoch_after_one_held_and_not_yet_recorded() {
    // Arrange
    let empty = books();
    let mut held = books();
    held.hold(founded(1, &[1]));
    let mut recorded = books();
    recorded.hold(founded(1, &[1]));
    recorded.transcribe(2, group_key(0x9b));

    // Act
    let answers = [
        BookRows::new(&empty)
            .transcribing(1)
            .map(|record| record.epoch),
        BookRows::new(&held)
            .transcribing(3)
            .map(|record| record.epoch),
        BookRows::new(&recorded)
            .transcribing(2)
            .map(|record| record.epoch),
        BookRows::new(&held)
            .transcribing(2)
            .map(|record| record.epoch),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Rejection::NoPrecedingEpoch),
            Err(Rejection::NotTheNextEpoch { latest: 1 }),
            Err(Rejection::TranscriptAlreadyRecorded),
            Ok(1),
        ]
    );
}

#[test]
fn transcribing_under_ascending_epochs_is_rejected_unless_above_the_latest() {
    // Arrange
    let mut books = ascending();
    books.hold(founded(10, &[1]));
    let rows = BookRows::new(&books);

    // Act
    let answers = [10, 20].map(|epoch| rows.transcribing(epoch));

    // Assert
    assert_eq!(
        answers,
        [
            Err(Rejection::NotAboveTheLatest { latest: 10 }),
            Ok(&founded(10, &[1]))
        ]
    );
}

#[test]
fn trusting_an_authority_trusted_is_rejected_as_already_trusted() {
    // Arrange
    let mut books = books();
    books.trust(Member {
        id: 7,
        keys: vec![],
    });
    let rows = BookRows::new(&books);

    // Act
    let answers = [rows.trusting(7), rows.trusting(8)];

    // Assert
    assert_eq!(answers, [Err(Rejection::AuthorityAlreadyTrusted), Ok(())]);
}

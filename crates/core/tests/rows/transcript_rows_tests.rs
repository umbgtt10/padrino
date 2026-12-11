// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_groups::ToyGroups;
use crate::support::toy_transcript::ToyTranscript;
use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::epoch_record::EpochRecord;
use padrino::registry::group_key::GroupKey;
use padrino::rows::transcript_rows::TranscriptRows;
use padrino::verification::capabilities::Capabilities;

// Epoch 1, members 3 and 2 holding keys in scheme 1, and 2 alone in scheme 2.
fn books() -> Books {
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
    let key = |scheme: u64, byte: u8| Key {
        scheme,
        bytes: vec![byte],
    };
    books.hold(EpochRecord {
        epoch: 1,
        members: vec![
            Member {
                id: 3,
                keys: vec![key(1, 0xa3)],
            },
            Member {
                id: 2,
                keys: vec![key(1, 0xa2), key(2, 0xb2)],
            },
        ],
        group_key: None,
        certification: Certification::Founded,
    });
    books
}

fn capabilities() -> Capabilities {
    Capabilities {
        singles: vec![],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![Box::new(ToyGroups::new(1)), Box::new(ToyGroups::new(2))],
        decryptions: vec![],
    }
}

#[test]
fn yielded_fails_on_the_first_fault_in_the_matrix_s_order() {
    // Arrange
    let books = books();
    let capabilities = capabilities();
    let rows = TranscriptRows::new(&books, &capabilities);
    let record = books.epoch(1).expect("epoch 1");
    let forged = ToyTranscript::of(&[&[0xa3], &[0xa2]], &[0x9b], 2);

    // Act
    let answers = [
        rows.yielded(record, 5, &[]),
        rows.yielded(record, 2, &[]),
        rows.yielded(record, 1, &forged),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Err(Failure::SchemeNotInjected { scheme: 5 }),
            Err(Failure::KeyNotHeld { signer: 3 }),
            Err(Failure::TranscriptInvalid),
        ]
    );
}

#[test]
fn yielded_of_a_genuine_transcript_is_the_group_key_in_its_scheme() {
    // Arrange
    let books = books();
    let capabilities = capabilities();
    let transcript = ToyTranscript::of(&[&[0xa2], &[0xa3]], &[0x9b], 2);

    // Act
    let yielded = TranscriptRows::new(&books, &capabilities).yielded(
        books.epoch(1).expect("epoch 1"),
        1,
        &transcript,
    );

    // Assert
    assert_eq!(
        yielded,
        Ok(GroupKey {
            scheme: 1,
            bytes: vec![0x9b],
            threshold: 2,
        })
    );
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::encoding::Encoding;
use padrino_spec_model::origin::Origin;
use padrino_spec_model::records::certification::Certification;
use padrino_spec_model::records::epoch_record::EpochRecord;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::instance_state::InstanceState;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::rules::transcript_rows::TranscriptRows;
use serde_json::Value;
use serde_json::json;

const INJECTED: [u64; 2] = [1, 2];

// Epoch 1, members 1 and 2 each holding one key, in scheme 1.
fn books() -> InstanceState {
    let mut books =
        Origin::state(&json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}}}));
    books.epochs = vec![EpochRecord {
        epoch: 1,
        members: [1, 2]
            .map(|id| Member {
                id,
                keys: vec![Key {
                    scheme: 1,
                    bytes: vec![0xa0 + u8::try_from(id).expect("a small id")],
                }],
            })
            .to_vec(),
        group_key: None,
        certification: Certification::Founded,
    }];
    books
}

// The toy transcript of members 1 and 2 yielding the group key 9b of threshold 2.
fn toy() -> Vec<u8> {
    [
        &[0xa1, 0xa2][..],
        &1_u64.to_be_bytes(),
        &[0x9b],
        &2_u64.to_be_bytes(),
    ]
    .concat()
}

fn transcript(scheme: u64, bytes: &[u8]) -> Value {
    json!({"RecordTranscript": {"epoch": "2", "scheme": scheme.to_string(), "transcript": Encoding::bytes(bytes)}})
}

#[test]
fn answer_of_a_row_not_about_a_transcript_is_none() {
    // Arrange
    let command = transcript(1, &toy());

    // Act
    let answer = TranscriptRows::answer(
        "unknown-signer",
        &Call::from_value(&command),
        &books(),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_a_transcript_s_row_to_another_command_is_none() {
    // Arrange
    let command = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}},
        "evidence": {"Individual": {"signatures": []}}}});

    // Act
    let answers = ["scheme-not-injected", "key-not-held", "transcript-invalid"]
        .map(|row| TranscriptRows::answer(row, &Call::from_value(&command), &books(), &INJECTED));

    // Assert
    assert_eq!(answers, [None, None, None]);
}

#[test]
fn answer_of_key_not_held_to_a_transcript_in_a_scheme_no_member_holds_is_the_lowest_member() {
    // Arrange
    let command = transcript(2, &toy());

    // Act
    let answer = TranscriptRows::answer(
        "key-not-held",
        &Call::from_value(&command),
        &books(),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, Some(json!({"signer": "1"})));
}

#[test]
fn answer_of_scheme_not_injected_to_a_transcript_in_a_scheme_not_injected_is_the_scheme() {
    // Arrange
    let commands = [transcript(3, &toy()), transcript(1, &toy())];

    // Act
    let answers = commands.map(|command| {
        TranscriptRows::answer(
            "scheme-not-injected",
            &Call::from_value(&command),
            &books(),
            &INJECTED,
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({"scheme": "3"})), None]);
}

#[test]
fn answer_of_transcript_invalid_to_a_forged_transcript_and_a_genuine_one() {
    // Arrange
    let commands = [transcript(1, &[0xa1]), transcript(1, &toy())];

    // Act
    let answers = commands.map(|command| {
        TranscriptRows::answer(
            "transcript-invalid",
            &Call::from_value(&command),
            &books(),
            &INJECTED,
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn yielded_of_a_genuine_transcript_is_its_group_key_in_its_scheme_and_of_a_forged_one_none() {
    // Arrange
    let commands = [transcript(1, &toy()), transcript(1, &toy()[1..])];

    // Act
    let yielded =
        commands.map(|command| TranscriptRows::yielded(&Call::from_value(&command), &books()));

    // Assert
    assert_eq!(
        yielded,
        [
            Some(GroupKey {
                scheme: 1,
                bytes: vec![0x9b],
                threshold: 2,
            }),
            None
        ]
    );
}

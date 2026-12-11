// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::records::certification::Certification;
use padrino_spec_model::records::epoch_record::EpochRecord;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::instance_state::InstanceState;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::rules::book_rows::BookRows;
use serde_json::Value;
use serde_json::json;

fn certifying(epoch: &str, root: &str) -> Value {
    json!({"CertifyEpoch": {
        "epoch": epoch, "members": [{"member": "1", "keys": []}],
        "warrant": {"root": {root: {}}, "rule": {"AnyMember": {}},
                    "evidence": {"Individual": {"signatures": [
                        {"signer": "1", "scheme": "1", "bytes": ""}]}}}
    }})
}

fn holding(epochs: &[u64], revoked: &[u64]) -> InstanceState {
    InstanceState {
        node: 1,
        incarnation: 1,
        authorities: vec![Member {
            id: 7,
            keys: vec![],
        }],
        epochs: epochs
            .iter()
            .map(|epoch| EpochRecord {
                epoch: *epoch,
                members: vec![Member {
                    id: 2,
                    keys: vec![],
                }],
                group_key: None,
                certification: Certification::Founded,
            })
            .collect(),
        admissions: vec![],
        admissions_bound: None,
        ascending_epochs: false,
        epochs_bound: None,
        revoked: revoked.to_vec(),
        retention: None,
        verified: Vec::new(),
        transcripts: Vec::new(),
        next_receipt: 1,
    }
}

fn presenting(newcomer: &str, epoch: &str) -> Value {
    json!({"PresentCredential": {
        "newcomer": newcomer, "keys": [], "epoch": epoch,
        "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}},
                    "evidence": {"Individual": {"signatures": [
                        {"signer": "2", "scheme": "1", "bytes": ""}]}}}
    }})
}

#[test]
fn answer_of_a_row_not_about_the_books_is_none() {
    // Arrange
    let command = json!({"ShowBooks": {}});

    // Act
    let answer = BookRows::answer(
        "books-shown",
        &Call::from_value(&command),
        &holding(&[], &[]),
    );

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_already_a_member_to_a_newcomer_the_epoch_names_and_one_it_does_not() {
    // Arrange
    let state = holding(&[1], &[]);
    let member = presenting("2", "1");
    let stranger = presenting("9", "1");

    // Act
    let answers = [
        BookRows::answer("already-a-member", &Call::from_value(&member), &state),
        BookRows::answer("already-a-member", &Call::from_value(&stranger), &state),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn answer_of_already_founded_with_an_epoch_held_and_with_none() {
    // Arrange
    let command = json!({"FoundEpoch": {"epoch": "1", "members": []}});

    // Act
    let answers = [
        BookRows::answer(
            "already-founded",
            &Call::from_value(&command),
            &holding(&[0], &[]),
        ),
        BookRows::answer(
            "already-founded",
            &Call::from_value(&command),
            &holding(&[], &[]),
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn answer_of_already_revoked_to_a_member_revoked_and_one_not() {
    // Arrange
    let state = holding(&[], &[4]);
    let revoked = json!({"RevokeMember": {"member": "4"}});
    let not_revoked = json!({"RevokeMember": {"member": "5"}});

    // Act
    let answers = [
        BookRows::answer("already-revoked", &Call::from_value(&revoked), &state),
        BookRows::answer("already-revoked", &Call::from_value(&not_revoked), &state),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn answer_of_authority_already_trusted_to_an_authority_trusted_and_one_not() {
    // Arrange
    let state = holding(&[], &[]);
    let trusted = json!({"TrustAuthority": {"authority": "7", "keys": []}});
    let stranger = json!({"TrustAuthority": {"authority": "8", "keys": []}});

    // Act
    let answers = [
        BookRows::answer(
            "authority-already-trusted",
            &Call::from_value(&trusted),
            &state,
        ),
        BookRows::answer(
            "authority-already-trusted",
            &Call::from_value(&stranger),
            &state,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn answer_of_epoch_not_held_to_an_epoch_held_and_one_not() {
    // Arrange
    let state = holding(&[3], &[]);
    let held = json!({"ShowEpoch": {"epoch": "3"}});
    let not_held = json!({"ShowEpoch": {"epoch": "4"}});

    // Act
    let answers = [
        BookRows::answer("epoch-not-held", &Call::from_value(&held), &state),
        BookRows::answer("epoch-not-held", &Call::from_value(&not_held), &state),
    ];

    // Assert
    assert_eq!(answers, [None, Some(json!({}))]);
}

#[test]
fn answer_of_epoch_not_next_carries_the_latest_and_never_follows_the_top_of_u64() {
    // Arrange
    let next = certifying("4", "Authority");
    let skipping = certifying("5", "Authority");
    let after_the_top = certifying("0", "Authority");

    // Act
    let answers = [
        BookRows::answer(
            "epoch-not-next",
            &Call::from_value(&next),
            &holding(&[2, 3], &[]),
        ),
        BookRows::answer(
            "epoch-not-next",
            &Call::from_value(&skipping),
            &holding(&[2, 3], &[]),
        ),
        BookRows::answer(
            "epoch-not-next",
            &Call::from_value(&next),
            &holding(&[], &[]),
        ),
        BookRows::answer(
            "epoch-not-next",
            &Call::from_value(&after_the_top),
            &holding(&[u64::MAX], &[]),
        ),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            None,
            Some(json!({"latest": "3"})),
            None,
            Some(json!({"latest": "18446744073709551615"})),
        ]
    );
}

#[test]
fn answer_of_group_key_contested_to_a_certification_bringing_another_key_the_same_or_none() {
    // Arrange
    let mut state = holding(&[1], &[]);
    state.transcripts = vec![(
        2,
        GroupKey {
            scheme: 1,
            bytes: vec![0x9b],
            threshold: 2,
        },
    )];
    let bringing = |bytes: &str| {
        let mut command = certifying("2", "Chain");
        command["CertifyEpoch"]["group_key"] =
            json!({"scheme": "1", "bytes": bytes, "threshold": "2"});
        command
    };
    let commands = [
        bringing("9c"),
        bringing("9b"),
        certifying("2", "Chain"),
        certifying("3", "Chain"),
    ];

    // Act
    let answers = commands.map(|command| {
        BookRows::answer("group-key-contested", &Call::from_value(&command), &state)
    });

    // Assert
    assert_eq!(answers, [Some(json!({})), None, None, None]);
}

#[test]
fn answer_of_no_preceding_epoch_to_a_chain_with_no_epoch_held_only() {
    // Arrange
    let chain = certifying("1", "Chain");
    let authority = certifying("1", "Authority");

    // Act
    let answers = [
        BookRows::answer(
            "no-preceding-epoch",
            &Call::from_value(&chain),
            &holding(&[], &[]),
        ),
        BookRows::answer(
            "no-preceding-epoch",
            &Call::from_value(&authority),
            &holding(&[], &[]),
        ),
        BookRows::answer(
            "no-preceding-epoch",
            &Call::from_value(&chain),
            &holding(&[0], &[]),
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({})), None, None]);
}

#[test]
fn answer_of_no_preceding_epoch_to_a_transcript_with_no_epoch_held_and_with_one() {
    // Arrange
    let command = json!({"RecordTranscript": {"epoch": "1", "scheme": "1", "transcript": ""}});

    // Act
    let answers = [holding(&[], &[]), holding(&[1], &[])]
        .map(|state| BookRows::answer("no-preceding-epoch", &Call::from_value(&command), &state));

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn answer_of_revoked_member_is_the_lowest_holder_revoked() {
    // Arrange
    let state = holding(&[1], &[6, 3]);
    let founding = json!({"FoundEpoch": {"epoch": "1", "members": [
        {"member": "6", "keys": []}, {"member": "3", "keys": []}, {"member": "1", "keys": []}
    ]}});
    let newcomer = presenting("6", "1");
    let clean = presenting("5", "1");

    // Act
    let answers = [
        BookRows::answer("revoked-member", &Call::from_value(&founding), &state),
        BookRows::answer("revoked-member", &Call::from_value(&newcomer), &state),
        BookRows::answer("revoked-member", &Call::from_value(&clean), &state),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Some(json!({"member": "3"})),
            Some(json!({"member": "6"})),
            None
        ]
    );
}

#[test]
fn answer_of_transcript_already_recorded_to_its_epoch_and_another() {
    // Arrange
    let mut state = holding(&[1], &[]);
    state.transcripts = vec![(
        2,
        GroupKey {
            scheme: 1,
            bytes: vec![0x9b],
            threshold: 2,
        },
    )];
    let commands = ["2", "3"].map(
        |epoch| json!({"RecordTranscript": {"epoch": epoch, "scheme": "1", "transcript": ""}}),
    );

    // Act
    let answers = commands.map(|command| {
        BookRows::answer(
            "transcript-already-recorded",
            &Call::from_value(&command),
            &state,
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

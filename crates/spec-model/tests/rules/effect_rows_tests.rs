// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::certification::Certification;
use padrino_spec_model::epoch_record::EpochRecord;
use padrino_spec_model::instance_state::InstanceState;
use padrino_spec_model::key::Key;
use padrino_spec_model::member::Member;
use padrino_spec_model::rules::effect_rows::EffectRows;
use serde_json::Value;
use serde_json::json;

fn books() -> InstanceState {
    InstanceState {
        node: 1,
        incarnation: 1,
        authorities: vec![Member {
            id: 7,
            keys: vec![Key {
                scheme: 1,
                bytes: vec![0x77],
            }],
        }],
        epochs: vec![EpochRecord {
            epoch: 1,
            members: vec![Member {
                id: 2,
                keys: vec![Key {
                    scheme: 1,
                    bytes: vec![0x22],
                }],
            }],
            certification: Certification::Founded,
        }],
        admissions: vec![],
        revoked: vec![],
        next_receipt: 1,
    }
}

fn warrant(signers: &[&str]) -> Value {
    let signatures: Vec<Value> = signers
        .iter()
        .map(|signer| json!({"signer": signer, "scheme": "1", "bytes": ""}))
        .collect();
    json!({"root": {"Chain": {}}, "rule": {"AnyMember": {}},
           "evidence": {"Individual": {"signatures": signatures}}})
}

#[test]
fn answer_of_a_row_not_about_what_happened_is_none() {
    // Arrange
    let command = json!({"FoundEpoch": {"epoch": "1", "members": []}});

    // Act
    let answer = EffectRows::answer("no-members", &Call::from_value(&command), &books());

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_books_shown_is_the_checkpoint_of_the_books_given() {
    // Arrange
    let command = json!({"ShowBooks": {}});

    // Act
    let answer = EffectRows::answer("books-shown", &Call::from_value(&command), &books());

    // Assert
    assert_eq!(
        answer,
        Some(json!({"checkpoint": {
            "instance": {"node": "1", "incarnation": "1"},
            "authorities": [{"authority": "7", "keys": [{"scheme": "1", "bytes": "77"}]}],
            "epochs": [{
                "epoch": "1",
                "members": [{"member": "2", "keys": [{"scheme": "1", "bytes": "22"}]}],
                "certification": {"Founded": {}},
            }],
            "admissions": [],
            "revoked": [],
            "next_receipt": "1",
        }}))
    );
}

#[test]
fn answer_of_claim_held_is_the_signers_behind_the_evidence_ascending() {
    // Arrange
    let signatures = warrant(&["5", "2"])["evidence"].clone();
    let command = json!({"VerifyClaim": {
        "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": {"AnyMember": {}},
        "evidence": signatures,
    }});

    // Act
    let answer = EffectRows::answer("claim-held", &Call::from_value(&command), &books());

    // Assert
    assert_eq!(answer, Some(json!({"signers": ["2", "5"]})));
}

#[test]
fn answer_of_each_row_a_change_follows_carries_nothing() {
    // Arrange
    let commands = [
        (
            "authority-trusted",
            json!({"TrustAuthority": {"authority": "8", "keys": []}}),
        ),
        (
            "epoch-founded",
            json!({"FoundEpoch": {"epoch": "1", "members": [{"member": "2", "keys": []}]}}),
        ),
        (
            "epoch-certified",
            json!({"CertifyEpoch": {
                "epoch": "2", "members": [{"member": "2", "keys": []}], "warrant": warrant(&["2"]),
            }}),
        ),
        (
            "newcomer-admitted",
            json!({"PresentCredential": {
                "newcomer": "9", "keys": [], "epoch": "1", "warrant": warrant(&["2"]),
            }}),
        ),
        ("member-revoked", json!({"RevokeMember": {"member": "2"}})),
    ];

    // Act
    let answers = commands
        .map(|(row, command)| EffectRows::answer(row, &Call::from_value(&command), &books()));

    // Assert
    assert_eq!(
        answers,
        [
            Some(json!({})),
            Some(json!({})),
            Some(json!({})),
            Some(json!({})),
            Some(json!({}))
        ]
    );
}

#[test]
fn answer_of_epoch_shown_is_the_record_of_the_epoch_named() {
    // Arrange
    let command = json!({"ShowEpoch": {"epoch": "1"}});

    // Act
    let answer = EffectRows::answer("epoch-shown", &Call::from_value(&command), &books());

    // Assert
    assert_eq!(
        answer,
        Some(json!({"record": {
            "epoch": "1",
            "members": [{"member": "2", "keys": [{"scheme": "1", "bytes": "22"}]}],
            "certification": {"Founded": {}},
        }}))
    );
}

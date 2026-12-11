// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::encoding::Encoding;
use padrino_spec_model::records::certification::Certification;
use padrino_spec_model::records::epoch_record::EpochRecord;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::instance_state::InstanceState;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::rules::shape_rows::ShapeRows;
use padrino_spec_model::statement::Statement;
use padrino_spec_model::subject::Subject;
use serde_json::Value;
use serde_json::json;

// Epoch 1, member 2 holding key 22 in scheme 1, with the group key given.
fn books(group_key: Option<GroupKey>) -> InstanceState {
    InstanceState {
        node: 1,
        incarnation: 1,
        authorities: vec![],
        epochs: vec![EpochRecord {
            epoch: 1,
            members: vec![Member {
                id: 2,
                keys: vec![Key {
                    scheme: 1,
                    bytes: vec![0x22],
                }],
            }],
            group_key,
            certification: Certification::Founded,
        }],
        admissions: vec![],
        admissions_bound: None,
        ascending_epochs: false,
        epochs_bound: None,
        revoked: vec![],
        retention: None,
        verified: Vec::new(),
        transcripts: Vec::new(),
        next_receipt: 1,
    }
}

fn claimed(rule: Value, evidence: Value) -> Value {
    json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": rule, "evidence": evidence}})
}

fn group() -> GroupKey {
    GroupKey {
        scheme: 1,
        bytes: vec![0x9a],
        threshold: 2,
    }
}

fn signature(signer: u64, scheme: u64, bytes: &[u8]) -> Value {
    json!({"signer": signer.to_string(), "scheme": scheme.to_string(), "bytes": Encoding::bytes(bytes)})
}

fn statement() -> Vec<u8> {
    Statement::of(&Subject::Claim {
        kind: 7,
        digest: &[0xab, 0xcd],
        slot: None,
    })
}

#[test]
fn answer_of_a_row_not_about_a_shape_is_none() {
    // Arrange
    let command = claimed(
        json!({"AnyMember": {}}),
        json!({"Threshold": {"signature": ""}}),
    );

    // Act
    let answer = ShapeRows::answer(
        "unknown-signer",
        &Call::from_value(&command),
        &books(Some(group())),
    );

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_aggregate_invalid_to_a_forged_aggregate_and_a_genuine_one() {
    // Arrange
    let aggregate = |signature: &[u8]| {
        claimed(
            json!({"AnyMember": {}}),
            json!({"Aggregate": {"scheme": "1", "signers": ["2"], "signature": Encoding::bytes(signature)}}),
        )
    };
    let genuine = [&[0x22][..], &statement()].concat();
    let commands = [aggregate(&[0x00]), aggregate(&genuine)];

    // Act
    let answers = commands.map(|command| {
        ShapeRows::answer(
            "aggregate-invalid",
            &Call::from_value(&command),
            &books(None),
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

#[test]
fn answer_of_named_signer_absent_is_the_signer_named_when_the_evidence_lacks_it() {
    // Arrange
    let ruled = |rule: Value| {
        json!({"VerifyClaim": {
            "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": rule,
            "evidence": {"Individual": {"signatures": [signature(1, 1, &[]), signature(2, 1, &[])]}},
        }})
    };
    let commands = [
        ruled(json!({"Named": {"signer": "3"}})),
        ruled(json!({"Named": {"signer": "2"}})),
        ruled(json!({"AnyMember": {}})),
    ];

    // Act
    let answers = commands.map(|command| {
        ShapeRows::answer(
            "named-signer-absent",
            &Call::from_value(&command),
            &books(None),
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "3"})), None, None]);
}

#[test]
fn answer_of_named_signer_absent_to_a_threshold_signature_is_the_signer_named() {
    // Arrange
    let command = claimed(
        json!({"Named": {"signer": "2"}}),
        json!({"Threshold": {"signature": ""}}),
    );

    // Act
    let answer = ShapeRows::answer(
        "named-signer-absent",
        &Call::from_value(&command),
        &books(Some(group())),
    );

    // Assert
    assert_eq!(answer, Some(json!({"signer": "2"})));
}

#[test]
fn answer_of_rule_not_met_is_the_number_behind_evidence_short_of_its_quorum() {
    // Arrange
    let ruled = |rule: Value| {
        json!({"VerifyClaim": {
            "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": rule,
            "evidence": {"Individual": {"signatures": [signature(1, 1, &[]), signature(2, 1, &[])]}},
        }})
    };
    let commands = [
        ruled(json!({"AtLeast": {"signers": "3"}})),
        ruled(json!({"AtLeast": {"signers": "2"}})),
        ruled(json!({"AnyMember": {}})),
    ];

    // Act
    let answers = commands.map(|command| {
        ShapeRows::answer("rule-not-met", &Call::from_value(&command), &books(None))
    });

    // Assert
    assert_eq!(answers, [Some(json!({"signers": "2"})), None, None]);
}

#[test]
fn answer_of_rule_not_met_to_a_threshold_signature_counts_its_group_key_s_threshold() {
    // Arrange
    let commands = [
        claimed(
            json!({"AtLeast": {"signers": "3"}}),
            json!({"Threshold": {"signature": ""}}),
        ),
        claimed(
            json!({"AtLeast": {"signers": "2"}}),
            json!({"Threshold": {"signature": ""}}),
        ),
    ];

    // Act
    let answers = commands.map(|command| {
        ShapeRows::answer(
            "rule-not-met",
            &Call::from_value(&command),
            &books(Some(group())),
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({"signers": "2"})), None]);
}

#[test]
fn answer_of_rule_not_met_to_shares_fewer_than_the_threshold_is_their_number() {
    // Arrange
    let combination = |shares: Value| json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "shares": shares}});
    let commands = [
        combination(json!([{"signer": "2", "bytes": ""}])),
        combination(json!([{"signer": "2", "bytes": ""}, {"signer": "3", "bytes": ""}])),
    ];

    // Act
    let answers = commands.map(|command| {
        ShapeRows::answer(
            "rule-not-met",
            &Call::from_value(&command),
            &books(Some(group())),
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({"signers": "1"})), None]);
}

#[test]
fn answer_of_threshold_invalid_to_a_forged_threshold_signature_and_a_genuine_one() {
    // Arrange
    let threshold = |signature: &[u8]| {
        claimed(
            json!({"AnyMember": {}}),
            json!({"Threshold": {"signature": Encoding::bytes(signature)}}),
        )
    };
    let genuine = [&[0x9a][..], &statement()].concat();
    let commands = [threshold(&[0x00]), threshold(&genuine)];

    // Act
    let answers = commands.map(|command| {
        ShapeRows::answer(
            "threshold-invalid",
            &Call::from_value(&command),
            &books(Some(group())),
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({})), None]);
}

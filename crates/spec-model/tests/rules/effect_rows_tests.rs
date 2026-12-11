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
use padrino_spec_model::records::verified_claim::VerifiedClaim;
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
            group_key: None,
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
fn answer_of_claim_held_to_a_threshold_signature_names_no_signer() {
    // Arrange
    let command = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": {"AnyMember": {}},
                                         "evidence": {"Threshold": {"signature": ""}}}});

    // Act
    let answer = EffectRows::answer("claim-held", &Call::from_value(&command), &books());

    // Assert
    assert_eq!(answer, Some(json!({"signers": []})));
}

#[test]
fn answer_of_decryption_shares_checked_is_their_signers_ascending() {
    // Arrange
    let command = json!({"CheckDecryptionShares": {"epoch": "1", "ciphertext": "c1", "shares": [
        {"signer": "5", "bytes": ""}, {"signer": "2", "bytes": ""}]}});

    // Act
    let answer = EffectRows::answer(
        "decryption-shares-checked",
        &Call::from_value(&command),
        &books(),
    );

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

#[test]
fn answer_of_equivocations_shown_lists_each_signer_behind_two_digests_of_the_kind_and_slot() {
    // Arrange
    let claim = |kind: u64, digest: u8, slot: Option<u64>, signers: &[u64]| VerifiedClaim {
        epoch: 1,
        kind,
        digest: vec![digest],
        slot,
        signers: signers.to_vec(),
    };
    let state = InstanceState {
        retention: Some(8),
        verified: vec![
            claim(7, 0xbb, Some(9), &[1]),
            claim(7, 0xaa, Some(9), &[1, 2]),
            claim(7, 0xcc, Some(8), &[2]),
            claim(8, 0xdd, Some(9), &[2]),
            claim(7, 0xee, None, &[2]),
            claim(7, 0xaa, Some(9), &[3]),
            claim(7, 0xbb, Some(9), &[3]),
        ],
        ..books()
    };
    let command = json!({"ShowEquivocations": {"kind": "7", "slot": "9"}});

    // Act
    let answer = EffectRows::answer("equivocations-shown", &Call::from_value(&command), &state);

    // Assert
    assert_eq!(
        answer,
        Some(json!({"equivocations": [
            {"signer": "1", "digests": ["aa", "bb"]},
            {"signer": "3", "digests": ["aa", "bb"]},
        ]}))
    );
}

#[test]
fn answer_of_shares_combined_is_the_threshold_signature_under_the_group_key() {
    // Arrange
    let state = InstanceState {
        epochs: vec![EpochRecord {
            group_key: Some(GroupKey {
                scheme: 1,
                bytes: vec![0x9a],
                threshold: 2,
            }),
            ..books().epochs[0].clone()
        }],
        ..books()
    };
    let command = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": "ab"}, "shares": []}});

    // Act
    let answer = EffectRows::answer("shares-combined", &Call::from_value(&command), &state);

    // Assert
    assert_eq!(
        answer,
        Some(json!({"signature": "9a70616472696e6f0100000000000000070000000000000001ab"}))
    );
}

#[test]
fn answer_of_transcript_recorded_is_the_group_key_it_yields_in_its_scheme() {
    // Arrange
    let transcript = [
        &[0x22][..],
        &1_u64.to_be_bytes(),
        &[0x9b],
        &2_u64.to_be_bytes(),
    ]
    .concat();
    let command = json!({"RecordTranscript": {"epoch": "2", "scheme": "1", "transcript": Encoding::bytes(&transcript)}});

    // Act
    let answer = EffectRows::answer("transcript-recorded", &Call::from_value(&command), &books());

    // Assert
    assert_eq!(
        answer,
        Some(json!({"group_key": {"scheme": "1", "bytes": "9b", "threshold": "2"}}))
    );
}

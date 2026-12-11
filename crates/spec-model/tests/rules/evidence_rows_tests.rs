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
use padrino_spec_model::rules::evidence_rows::EvidenceRows;
use padrino_spec_model::statement::Statement;
use padrino_spec_model::subject::Subject;
use serde_json::Value;
use serde_json::json;

const INJECTED: [u64; 2] = [1, 2];

fn books(revoked: &[u64]) -> InstanceState {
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
        revoked: revoked.to_vec(),
        retention: None,
        verified: Vec::new(),
        transcripts: Vec::new(),
        next_receipt: 1,
    }
}

fn claim_shaped(evidence: Value) -> Value {
    json!({"VerifyClaim": {
        "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": {"AnyMember": {}},
        "evidence": evidence
    }})
}

fn claim_signed(signatures: Value) -> Value {
    json!({"VerifyClaim": {
        "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": {"AnyMember": {}},
        "evidence": {"Individual": {"signatures": signatures}}
    }})
}

fn credential_signed(root: &str, signatures: Value) -> Value {
    json!({"PresentCredential": {
        "newcomer": "9", "keys": [], "epoch": "1",
        "warrant": {"root": {root: {}}, "rule": {"AnyMember": {}},
                    "evidence": {"Individual": {"signatures": signatures}}}
    }})
}

fn signature(signer: u64, scheme: u64, bytes: &[u8]) -> Value {
    json!({"signer": Encoding::number(signer), "scheme": Encoding::number(scheme),
           "bytes": Encoding::bytes(bytes)})
}

fn toy(key: &[u8], statement: &[u8]) -> Vec<u8> {
    [key, statement].concat()
}

#[test]
fn answer_of_a_row_not_about_the_evidence_is_none() {
    // Arrange
    let command = claim_signed(json!([]));

    // Act
    let answer = EvidenceRows::answer(
        "claim-held",
        &Call::from_value(&command),
        &books(&[]),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_a_row_not_about_the_evidence_to_a_command_carrying_none_is_none() {
    // Arrange
    let command = json!({"TrustAuthority": {"authority": "8", "keys": []}});

    // Act
    let answer = EvidenceRows::answer(
        "authority-already-trusted",
        &Call::from_value(&command),
        &books(&[]),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_an_evidence_row_to_a_transcript_is_none() {
    // Arrange
    let command = json!({"RecordTranscript": {"epoch": "2", "scheme": "3", "transcript": ""}});

    // Act
    let answers = ["scheme-not-injected", "key-not-held"]
        .map(|row| EvidenceRows::answer(row, &Call::from_value(&command), &books(&[]), &INJECTED));

    // Assert
    assert_eq!(answers, [None, None]);
}

#[test]
fn answer_of_key_not_held_to_a_signature_in_a_scheme_its_signer_has_no_key_in() {
    // Arrange
    let command = claim_signed(json!([signature(2, 2, &[0x00])]));

    // Act
    let answer = EvidenceRows::answer(
        "key-not-held",
        &Call::from_value(&command),
        &books(&[]),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, Some(json!({"signer": "2"})));
}

#[test]
fn answer_of_key_not_held_to_an_aggregate_s_signer_and_a_share_s() {
    // Arrange
    let state = InstanceState {
        epochs: vec![EpochRecord {
            group_key: Some(GroupKey {
                scheme: 2,
                bytes: vec![0x9a],
                threshold: 1,
            }),
            ..books(&[]).epochs[0].clone()
        }],
        ..books(&[])
    };
    let aggregate =
        claim_shaped(json!({"Aggregate": {"scheme": "2", "signers": ["2"], "signature": ""}}));
    let shares = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "shares": [{"signer": "2", "bytes": ""}]}});

    // Act
    let answers = [&aggregate, &shares].map(|command| {
        EvidenceRows::answer(
            "key-not-held",
            &Call::from_value(command),
            &state,
            &INJECTED,
        )
    });

    // Assert
    assert_eq!(
        answers,
        [Some(json!({"signer": "2"})), Some(json!({"signer": "2"}))]
    );
}

#[test]
fn answer_of_no_group_key_to_a_threshold_signature_or_shares_without_one() {
    // Arrange
    let threshold = claim_shaped(json!({"Threshold": {"signature": ""}}));
    let shares = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "shares": [{"signer": "2", "bytes": ""}]}});
    let individual = claim_signed(json!([signature(2, 1, &[])]));

    // Act
    let answers = [&threshold, &shares, &individual].map(|command| {
        EvidenceRows::answer(
            "no-group-key",
            &Call::from_value(command),
            &books(&[]),
            &INJECTED,
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({})), Some(json!({})), None]);
}

#[test]
fn answer_of_scheme_not_injected_is_the_lowest_scheme_not_injected() {
    // Arrange
    let foreign = claim_signed(json!([signature(2, 5, &[]), signature(7, 3, &[])]));
    let injected = claim_signed(json!([signature(2, 1, &[])]));

    // Act
    let answers = [
        EvidenceRows::answer(
            "scheme-not-injected",
            &Call::from_value(&foreign),
            &books(&[]),
            &INJECTED,
        ),
        EvidenceRows::answer(
            "scheme-not-injected",
            &Call::from_value(&injected),
            &books(&[]),
            &INJECTED,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({"scheme": "3"})), None]);
}

#[test]
fn answer_of_scheme_not_injected_to_an_aggregate_and_to_a_group_key_s_scheme() {
    // Arrange
    let state = InstanceState {
        epochs: vec![EpochRecord {
            group_key: Some(GroupKey {
                scheme: 4,
                bytes: vec![0x9a],
                threshold: 1,
            }),
            ..books(&[]).epochs[0].clone()
        }],
        ..books(&[])
    };
    let aggregate =
        claim_shaped(json!({"Aggregate": {"scheme": "3", "signers": ["2"], "signature": ""}}));
    let threshold = claim_shaped(json!({"Threshold": {"signature": ""}}));

    // Act
    let answers = [&aggregate, &threshold].map(|command| {
        EvidenceRows::answer(
            "scheme-not-injected",
            &Call::from_value(command),
            &state,
            &INJECTED,
        )
    });

    // Assert
    assert_eq!(
        answers,
        [Some(json!({"scheme": "3"})), Some(json!({"scheme": "4"}))]
    );
}

#[test]
fn answer_of_signature_invalid_to_a_chain_certification_signs_the_epoch_set() {
    // Arrange
    let members = [Member {
        id: 4,
        keys: vec![],
    }];
    let other_epoch = Statement::of(&Subject::EpochSet {
        epoch: 1,
        members: &members,
        group_key: None,
    });
    let this_epoch = Statement::of(&Subject::EpochSet {
        epoch: 2,
        members: &members,
        group_key: None,
    });
    let certification = |bytes: &[u8]| {
        json!({"CertifyEpoch": {
            "epoch": "2", "members": [{"member": "4", "keys": []}],
            "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}},
                        "evidence": {"Individual": {"signatures": [signature(2, 1, bytes)]}}}
        }})
    };
    let replayed = certification(&toy(&[0x22], &other_epoch));
    let genuine = certification(&toy(&[0x22], &this_epoch));

    // Act
    let answers = [
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&replayed),
            &books(&[]),
            &INJECTED,
        ),
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&genuine),
            &books(&[]),
            &INJECTED,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "2"})), None]);
}

#[test]
fn answer_of_signature_invalid_to_a_credential_under_the_authority_checks_the_authority_s_key() {
    // Arrange
    let statement = Statement::of(&Subject::Credential {
        epoch: 1,
        newcomer: 9,
        keys: &[],
    });
    let forged = credential_signed(
        "Authority",
        json!([signature(7, 1, &toy(&[0x22], &statement))]),
    );
    let genuine = credential_signed(
        "Authority",
        json!([signature(7, 1, &toy(&[0x77], &statement))]),
    );

    // Act
    let answers = [
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&forged),
            &books(&[]),
            &INJECTED,
        ),
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&genuine),
            &books(&[]),
            &INJECTED,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "7"})), None]);
}

#[test]
fn answer_of_signature_invalid_to_a_forged_share_and_a_genuine_one() {
    // Arrange
    let state = InstanceState {
        epochs: vec![EpochRecord {
            group_key: Some(GroupKey {
                scheme: 1,
                bytes: vec![0x9a],
                threshold: 1,
            }),
            ..books(&[]).epochs[0].clone()
        }],
        ..books(&[])
    };
    let statement = Statement::of(&Subject::Claim {
        kind: 7,
        digest: &[0xab, 0xcd],
        slot: None,
    });
    let share = |bytes: &[u8]| json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "shares": [{"signer": "2", "bytes": Encoding::bytes(bytes)}]}});
    let commands = [share(&[]), share(&toy(&[0x22], &statement))];

    // Act
    let answers = commands.map(|command| {
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&command),
            &state,
            &INJECTED,
        )
    });

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "2"})), None]);
}

#[test]
fn answer_of_signature_invalid_to_a_forged_signature_and_a_genuine_one() {
    // Arrange
    let statement = Statement::of(&Subject::Claim {
        kind: 7,
        digest: &[0xab, 0xcd],
        slot: None,
    });
    let forged = claim_signed(json!([signature(2, 1, &toy(&[0x23], &statement))]));
    let genuine = claim_signed(json!([signature(2, 1, &toy(&[0x22], &statement))]));

    // Act
    let answers = [
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&forged),
            &books(&[]),
            &INJECTED,
        ),
        EvidenceRows::answer(
            "signature-invalid",
            &Call::from_value(&genuine),
            &books(&[]),
            &INJECTED,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "2"})), None]);
}

#[test]
fn answer_of_signer_revoked_counts_an_epoch_s_set_and_never_the_authorities() {
    // Arrange
    let state = books(&[2, 7]);
    let chain = credential_signed("Chain", json!([signature(2, 1, &[])]));
    let authority = credential_signed("Authority", json!([signature(7, 1, &[])]));

    // Act
    let answers = [
        EvidenceRows::answer(
            "signer-revoked",
            &Call::from_value(&chain),
            &state,
            &INJECTED,
        ),
        EvidenceRows::answer(
            "signer-revoked",
            &Call::from_value(&authority),
            &state,
            &INJECTED,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "2"})), None]);
}

#[test]
fn answer_of_unknown_signer_is_the_lowest_signer_outside_the_set() {
    // Arrange
    let strangers = claim_signed(json!([
        signature(5, 1, &[]),
        signature(3, 1, &[]),
        signature(2, 1, &[])
    ]));
    let known = claim_signed(json!([signature(2, 1, &[])]));

    // Act
    let answers = [
        EvidenceRows::answer(
            "unknown-signer",
            &Call::from_value(&strangers),
            &books(&[]),
            &INJECTED,
        ),
        EvidenceRows::answer(
            "unknown-signer",
            &Call::from_value(&known),
            &books(&[]),
            &INJECTED,
        ),
    ];

    // Assert
    assert_eq!(answers, [Some(json!({"signer": "3"})), None]);
}

#[test]
fn answer_of_unknown_signer_to_a_chain_certification_checks_the_epoch_before_it() {
    // Arrange
    let command = json!({"CertifyEpoch": {
        "epoch": "2", "members": [{"member": "4", "keys": []}],
        "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}},
                    "evidence": {"Individual": {"signatures": [signature(7, 1, &[])]}}}
    }});

    // Act
    let answer = EvidenceRows::answer(
        "unknown-signer",
        &Call::from_value(&command),
        &books(&[]),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, Some(json!({"signer": "7"})));
}

#[test]
fn answer_of_unknown_signer_to_an_aggregate_naming_a_stranger() {
    // Arrange
    let command =
        claim_shaped(json!({"Aggregate": {"scheme": "1", "signers": ["2", "9"], "signature": ""}}));

    // Act
    let answer = EvidenceRows::answer(
        "unknown-signer",
        &Call::from_value(&command),
        &books(&[]),
        &INJECTED,
    );

    // Assert
    assert_eq!(answer, Some(json!({"signer": "9"})));
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::records::admission::Admission;
use padrino_spec_model::records::backing::Backing;
use padrino_spec_model::records::certification::Certification;
use padrino_spec_model::records::credential_answer::CredentialAnswer;
use padrino_spec_model::records::epoch_record::EpochRecord;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::instance_state::InstanceState;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::records::verified_claim::VerifiedClaim;
use padrino_spec_model::rules::changes::Changes;
use serde_json::Value;
use serde_json::json;

fn admission(newcomer: u64, answer: CredentialAnswer) -> Admission {
    Admission {
        newcomer,
        epoch: 1,
        keys: vec![Key {
            scheme: 1,
            bytes: vec![0x99],
        }],
        backing: Backing {
            root: String::from("Chain"),
            rule: json!({"AnyMember": {}}),
            signers: vec![5, 2],
        },
        answer,
    }
}

fn books() -> InstanceState {
    InstanceState {
        node: 1,
        incarnation: 1,
        authorities: vec![Member {
            id: 7,
            keys: vec![],
        }],
        epochs: vec![EpochRecord {
            epoch: 1,
            members: vec![Member {
                id: 2,
                keys: vec![],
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

// A claim in slot 3 of kind 7, in epoch 1, signed by 5 and 2.
fn claimed(digest: &str) -> Value {
    json!({"VerifyClaim": {
        "epoch": "1", "claim": {"kind": "7", "digest": digest, "slot": "3"}, "rule": {"AnyMember": {}},
        "evidence": warrant()["evidence"],
    }})
}

fn credential(newcomer: &str) -> Value {
    json!({"PresentCredential": {
        "newcomer": newcomer, "keys": [{"scheme": "1", "bytes": "99"}], "epoch": "1",
        "warrant": warrant(),
    }})
}

fn warrant() -> Value {
    json!({"root": {"Chain": {}}, "rule": {"AnyMember": {}},
    "evidence": {"Individual": {"signatures": [
        {"signer": "5", "scheme": "1", "bytes": ""},
        {"signer": "2", "scheme": "1", "bytes": ""},
    ]}}})
}

#[test]
fn applied_of_a_credential_s_evidence_failure_records_it_refused() {
    // Arrange
    let command = credential("9");
    let output = json!({"EvidenceFailed": {"UnknownSigner": {"signer": "5"}}});

    // Act
    let after = Changes::applied(
        "unknown-signer",
        &output,
        &Call::from_value(&command),
        &books(),
    );

    // Assert
    assert_eq!(
        after,
        InstanceState {
            admissions: vec![admission(
                9,
                CredentialAnswer::Refused(json!({"UnknownSigner": {"signer": "5"}}))
            )],
            ..books()
        }
    );
}

#[test]
fn applied_of_a_credential_s_evidence_failure_under_a_bound_of_0_keeps_none() {
    // Arrange
    let before = InstanceState {
        admissions_bound: Some(0),
        ascending_epochs: false,
        epochs_bound: None,
        ..books()
    };
    let output = json!({"EvidenceFailed": {"UnknownSigner": {"signer": "5"}}});

    // Act
    let after = Changes::applied(
        "unknown-signer",
        &output,
        &Call::from_value(&credential("9")),
        &before,
    );

    // Assert
    assert_eq!(after, before);
}

#[test]
fn applied_of_a_row_no_change_follows_changes_nothing() {
    // Arrange
    let calls = [
        (
            "already-founded",
            json!({"CommandRejected": {"AlreadyFounded": {}}}),
            json!({"FoundEpoch": {"epoch": "1", "members": [{"member": "2", "keys": []}]}}),
        ),
        (
            "epoch-not-held",
            json!({"CommandRejected": {"EpochNotHeld": {}}}),
            credential("9"),
        ),
        (
            "unknown-signer",
            json!({"EvidenceFailed": {"UnknownSigner": {"signer": "5"}}}),
            json!({"CertifyEpoch": {
                "epoch": "2", "members": [{"member": "2", "keys": []}], "warrant": warrant(),
            }}),
        ),
        (
            "claim-held",
            json!({"ClaimHeld": {"signers": ["2", "5"]}}),
            json!({"VerifyClaim": {
                "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": {"AnyMember": {}},
                "evidence": warrant()["evidence"],
            }}),
        ),
    ];

    // Act
    let afters = calls.map(|(row, output, command)| {
        Changes::applied(row, &output, &Call::from_value(&command), &books())
    });

    // Assert
    assert_eq!(afters, [books(), books(), books(), books()]);
}

#[test]
fn applied_of_authority_trusted_trusts_the_authority_with_its_keys() {
    // Arrange
    let command =
        json!({"TrustAuthority": {"authority": "8", "keys": [{"scheme": "2", "bytes": "88"}]}});

    // Act
    let after = Changes::applied(
        "authority-trusted",
        &json!({"AuthorityTrusted": {}}),
        &Call::from_value(&command),
        &books(),
    );

    // Assert
    assert_eq!(
        after.authorities,
        [
            Member {
                id: 7,
                keys: vec![],
            },
            Member {
                id: 8,
                keys: vec![Key {
                    scheme: 2,
                    bytes: vec![0x88],
                }],
            },
        ]
    );
}

#[test]
fn applied_of_claim_held_keeps_it_once_and_none_without_a_retention() {
    // Arrange
    let kept = VerifiedClaim {
        epoch: 1,
        kind: 7,
        digest: vec![0xcc],
        slot: Some(3),
        signers: vec![2, 5],
    };
    let holding = InstanceState {
        retention: Some(4),
        verified: vec![kept.clone()],
        ..books()
    };
    let output = json!({"ClaimHeld": {"signers": ["2", "5"]}});
    let command = claimed("cc");

    // Act
    let afters = [
        Changes::applied("claim-held", &output, &Call::from_value(&command), &holding),
        Changes::applied("claim-held", &output, &Call::from_value(&command), &books()),
    ];

    // Assert
    assert_eq!(afters.map(|after| after.verified), [vec![kept], vec![]]);
}

#[test]
fn applied_of_claim_held_keeps_it_under_a_retention_forgetting_the_oldest() {
    // Arrange
    let kept = |digest: u8, signers: &[u64]| VerifiedClaim {
        epoch: 1,
        kind: 7,
        digest: vec![digest],
        slot: Some(3),
        signers: signers.to_vec(),
    };
    let before = InstanceState {
        retention: Some(2),
        verified: vec![kept(0xaa, &[2]), kept(0xbb, &[2])],
        ..books()
    };

    // Act
    let after = Changes::applied(
        "claim-held",
        &json!({"ClaimHeld": {"signers": ["2", "5"]}}),
        &Call::from_value(&claimed("cc")),
        &before,
    );

    // Assert
    assert_eq!(after.verified, [kept(0xbb, &[2]), kept(0xcc, &[2, 5])]);
}

#[test]
fn applied_of_epoch_certified_bringing_no_group_key_takes_the_transcript_s() {
    // Arrange
    let pending = GroupKey {
        scheme: 1,
        bytes: vec![0x9b],
        threshold: 2,
    };
    let state = InstanceState {
        transcripts: vec![(2, pending.clone())],
        ..books()
    };
    let command = json!({"CertifyEpoch": {
        "epoch": "2", "members": [{"member": "3", "keys": []}], "warrant": warrant(),
    }});

    // Act
    let after = Changes::applied(
        "epoch-certified",
        &json!({"EpochCertified": {}}),
        &Call::from_value(&command),
        &state,
    );

    // Assert
    assert_eq!(
        (after.epochs[1].group_key.clone(), after.transcripts),
        (Some(pending), Vec::new())
    );
}

#[test]
fn applied_of_epoch_certified_holds_the_epoch_with_the_warrant_s_backing() {
    // Arrange
    let command = json!({"CertifyEpoch": {
        "epoch": "2", "members": [{"member": "3", "keys": []}], "warrant": warrant(),
    }});

    // Act
    let after = Changes::applied(
        "epoch-certified",
        &json!({"EpochCertified": {}}),
        &Call::from_value(&command),
        &books(),
    );

    // Assert
    assert_eq!(
        after.epochs[1..],
        [EpochRecord {
            epoch: 2,
            members: vec![Member {
                id: 3,
                keys: vec![],
            }],
            group_key: None,
            certification: Certification::Certified(Backing {
                root: String::from("Chain"),
                rule: json!({"AnyMember": {}}),
                signers: vec![5, 2],
            }),
        }]
    );
}

#[test]
fn applied_of_epoch_founded_holds_the_epoch_founded() {
    // Arrange
    let command = json!({"FoundEpoch": {"epoch": "4", "members": [{"member": "3", "keys": []}]}});
    let empty = InstanceState {
        epochs: vec![],
        ..books()
    };

    // Act
    let after = Changes::applied(
        "epoch-founded",
        &json!({"EpochFounded": {}}),
        &Call::from_value(&command),
        &empty,
    );

    // Assert
    assert_eq!(
        after.epochs,
        [EpochRecord {
            epoch: 4,
            members: vec![Member {
                id: 3,
                keys: vec![],
            }],
            group_key: None,
            certification: Certification::Founded,
        }]
    );
}

#[test]
fn applied_of_epoch_founded_with_a_group_key_holds_it_and_a_threshold_backs_no_signer() {
    // Arrange
    let founding = json!({"FoundEpoch": {"epoch": "4", "members": [], "group_key": {"scheme": "1", "bytes": "9a", "threshold": "2"}}});
    let certification = json!({"CertifyEpoch": {"epoch": "2", "members": [],
        "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}}, "evidence": {"Threshold": {"signature": ""}}}}});
    let empty = InstanceState {
        epochs: vec![],
        ..books()
    };

    // Act
    let founded = Changes::applied(
        "epoch-founded",
        &json!({"EpochFounded": {}}),
        &Call::from_value(&founding),
        &empty,
    );
    let certified = Changes::applied(
        "epoch-certified",
        &json!({"EpochCertified": {}}),
        &Call::from_value(&certification),
        &books(),
    );

    // Assert
    assert_eq!(
        founded.epochs[0].group_key,
        Some(GroupKey {
            scheme: 1,
            bytes: vec![0x9a],
            threshold: 2
        })
    );
    assert_eq!(
        certified.epochs[1].certification,
        Certification::Certified(Backing {
            root: String::from("Chain"),
            rule: json!({"AnyMember": {}}),
            signers: vec![],
        })
    );
}

#[test]
fn applied_of_member_revoked_revokes_the_member() {
    // Arrange
    let command = json!({"RevokeMember": {"member": "6"}});
    let revoked = InstanceState {
        revoked: vec![2],
        ..books()
    };

    // Act
    let after = Changes::applied(
        "member-revoked",
        &json!({"MemberRevoked": {}}),
        &Call::from_value(&command),
        &revoked,
    );

    // Assert
    assert_eq!(after.revoked, [2, 6]);
}

#[test]
fn applied_of_newcomer_admitted_records_it_admitted_after_those_before() {
    // Arrange
    let command = credential("9");
    let earlier = admission(
        8,
        CredentialAnswer::Refused(json!({"KeyNotHeld": {"signer": "2"}})),
    );
    let before = InstanceState {
        admissions: vec![earlier.clone()],
        ..books()
    };

    // Act
    let after = Changes::applied(
        "newcomer-admitted",
        &json!({"NewcomerAdmitted": {}}),
        &Call::from_value(&command),
        &before,
    );

    // Assert
    assert_eq!(
        after.admissions,
        [earlier, admission(9, CredentialAnswer::Admitted)]
    );
}

#[test]
fn applied_of_newcomer_admitted_under_a_bound_forgets_the_oldest_once_it_is_reached() {
    // Arrange
    let held = [
        admission(7, CredentialAnswer::Admitted),
        admission(
            8,
            CredentialAnswer::Refused(json!({"KeyNotHeld": {"signer": "2"}})),
        ),
    ];
    let bounded = |bound: u64| InstanceState {
        admissions: held.to_vec(),
        admissions_bound: Some(bound),
        ascending_epochs: false,
        epochs_bound: None,
        ..books()
    };
    let command = credential("9");
    let output = json!({"NewcomerAdmitted": {}});

    // Act
    let afters = [2, 3].map(|bound| {
        let call = Call::from_value(&command);
        Changes::applied("newcomer-admitted", &output, &call, &bounded(bound)).admissions
    });

    // Assert
    let admitted = admission(9, CredentialAnswer::Admitted);
    assert_eq!(
        afters,
        [
            vec![held[1].clone(), admitted.clone()],
            vec![held[0].clone(), held[1].clone(), admitted],
        ]
    );
}

#[test]
fn applied_of_transcript_recorded_holds_its_group_key_for_its_epoch() {
    // Arrange
    let command = json!({"RecordTranscript": {"epoch": "2", "scheme": "1", "transcript": ""}});
    let output = json!({"TranscriptRecorded": {"group_key": {"scheme": "1", "bytes": "9b", "threshold": "2"}}});

    // Act
    let after = Changes::applied(
        "transcript-recorded",
        &output,
        &Call::from_value(&command),
        &books(),
    );

    // Assert
    assert_eq!(
        after.transcripts,
        [(
            2,
            GroupKey {
                scheme: 1,
                bytes: vec![0x9b],
                threshold: 2,
            }
        )]
    );
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::admission::Admission;
use padrino_spec_model::backing::Backing;
use padrino_spec_model::call::Call;
use padrino_spec_model::certification::Certification;
use padrino_spec_model::credential_answer::CredentialAnswer;
use padrino_spec_model::epoch_record::EpochRecord;
use padrino_spec_model::instance_state::InstanceState;
use padrino_spec_model::key::Key;
use padrino_spec_model::member::Member;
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
            rule: String::from("AnyMember"),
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
            certification: Certification::Founded,
        }],
        admissions: vec![],
        revoked: vec![],
        next_receipt: 1,
    }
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
            certification: Certification::Certified(Backing {
                root: String::from("Chain"),
                rule: String::from("AnyMember"),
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
            certification: Certification::Founded,
        }]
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

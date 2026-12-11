// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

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
use padrino_spec_model::view::View;
use serde_json::json;

fn chain_backing(signers: Vec<u64>) -> Backing {
    Backing {
        root: String::from("Chain"),
        rule: json!({"AnyMember": {}}),
        signers,
    }
}

fn fresh() -> InstanceState {
    InstanceState {
        node: 1,
        incarnation: 2,
        authorities: vec![],
        epochs: vec![],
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

fn key(scheme: u64, bytes: &[u8]) -> Key {
    Key {
        scheme,
        bytes: bytes.to_vec(),
    }
}

#[test]
fn checkpoint_of_a_fresh_state_holds_its_instance_and_empty_books() {
    // Arrange
    let state = fresh();

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(
        checkpoint,
        json!({
            "instance": {"node": "1", "incarnation": "2"},
            "authorities": [],
            "epochs": [],
            "admissions": [],
            "revoked": [],
            "next_receipt": "1"
        })
    );
}

#[test]
fn checkpoint_of_books_holding_no_transcript_shows_none() {
    // Arrange
    let state = fresh();

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(checkpoint.get("transcripts"), None);
}

#[test]
fn checkpoint_of_books_holding_transcripts_shows_their_group_keys_ascending() {
    // Arrange
    let key = |bytes: u8| GroupKey {
        scheme: 1,
        bytes: vec![bytes],
        threshold: 2,
    };
    let state = InstanceState {
        transcripts: vec![(3, key(0x9c)), (2, key(0x9b))],
        ..fresh()
    };

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(
        checkpoint["transcripts"],
        json!([
            {"epoch": "2", "group_key": {"scheme": "1", "bytes": "9b", "threshold": "2"}},
            {"epoch": "3", "group_key": {"scheme": "1", "bytes": "9c", "threshold": "2"}},
        ])
    );
}

#[test]
fn checkpoint_of_books_lists_each_in_canonical_order() {
    // Arrange
    let state = InstanceState {
        authorities: vec![
            Member {
                id: 5,
                keys: vec![key(2, &[0xbb]), key(1, &[0xaa])],
            },
            Member {
                id: 3,
                keys: vec![],
            },
        ],
        epochs: vec![
            EpochRecord {
                epoch: 2,
                members: vec![Member {
                    id: 4,
                    keys: vec![],
                }],
                group_key: None,
                certification: Certification::Certified(chain_backing(vec![2, 1])),
            },
            EpochRecord {
                epoch: 1,
                members: vec![
                    Member {
                        id: 2,
                        keys: vec![],
                    },
                    Member {
                        id: 1,
                        keys: vec![key(1, &[0x01])],
                    },
                ],
                group_key: None,
                certification: Certification::Founded,
            },
        ],
        admissions: vec![
            Admission {
                newcomer: 9,
                epoch: 1,
                keys: vec![key(2, &[0x02]), key(1, &[0x03])],
                backing: chain_backing(vec![2]),
                answer: CredentialAnswer::Refused(json!({"UnknownSigner": {"signer": "7"}})),
            },
            Admission {
                newcomer: 8,
                epoch: 1,
                keys: vec![],
                backing: chain_backing(vec![1]),
                answer: CredentialAnswer::Admitted,
            },
        ],
        revoked: vec![9, 4],
        retention: None,
        verified: Vec::new(),
        transcripts: Vec::new(),
        next_receipt: 7,
        ..fresh()
    };

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(
        checkpoint,
        json!({
            "instance": {"node": "1", "incarnation": "2"},
            "authorities": [
                {"authority": "3", "keys": []},
                {"authority": "5", "keys": [
                    {"scheme": "1", "bytes": "aa"},
                    {"scheme": "2", "bytes": "bb"}
                ]}
            ],
            "epochs": [
                {"epoch": "1", "members": [
                    {"member": "1", "keys": [{"scheme": "1", "bytes": "01"}]},
                    {"member": "2", "keys": []}
                ], "certification": {"Founded": {}}},
                {"epoch": "2", "members": [
                    {"member": "4", "keys": []}
                ], "certification": {"Certified": {
                    "root": {"Chain": {}}, "rule": {"AnyMember": {}}, "signers": ["1", "2"]
                }}}
            ],
            "admissions": [
                {"newcomer": "9", "epoch": "1", "keys": [
                    {"scheme": "1", "bytes": "03"},
                    {"scheme": "2", "bytes": "02"}
                ], "backing": {"root": {"Chain": {}}, "rule": {"AnyMember": {}}, "signers": ["2"]},
                 "answer": {"Refused": {"UnknownSigner": {"signer": "7"}}}},
                {"newcomer": "8", "epoch": "1", "keys": [],
                 "backing": {"root": {"Chain": {}}, "rule": {"AnyMember": {}}, "signers": ["1"]},
                 "answer": {"Admitted": {}}}
            ],
            "revoked": ["4", "9"],
            "next_receipt": "7"
        })
    );
}

#[test]
fn checkpoint_of_books_with_a_retention_shows_the_claims_kept_in_order() {
    // Arrange
    let state = InstanceState {
        retention: Some(2),
        verified: vec![
            VerifiedClaim {
                epoch: 1,
                kind: 7,
                digest: vec![0xab],
                slot: Some(3),
                signers: vec![2, 1],
            },
            VerifiedClaim {
                epoch: 1,
                kind: 7,
                digest: vec![0xcd],
                slot: None,
                signers: vec![3],
            },
        ],
        ..fresh()
    };

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(
        checkpoint["verified"],
        json!({"retention": "2", "claims": [
            {"epoch": "1", "claim": {"kind": "7", "digest": "ab", "slot": "3"}, "signers": ["1", "2"]},
            {"epoch": "1", "claim": {"kind": "7", "digest": "cd"}, "signers": ["3"]},
        ]})
    );
}

#[test]
fn checkpoint_of_books_with_an_admissions_bound_shows_it_beside_the_admissions() {
    // Arrange
    let state = InstanceState {
        admissions_bound: Some(0),
        ascending_epochs: false,
        epochs_bound: None,
        ..fresh()
    };

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(
        (&checkpoint["admissions"], &checkpoint["admissions_bound"]),
        (&json!([]), &json!("0"))
    );
}

#[test]
fn checkpoint_of_books_without_a_retention_shows_no_verified_claims() {
    // Arrange
    let state = fresh();

    // Act
    let checkpoint = View::checkpoint(&state);

    // Assert
    assert_eq!(checkpoint.get("verified"), None);
}

#[test]
fn epoch_record_of_a_founded_epoch_is_its_epoch_members_and_founding() {
    // Arrange
    let record = EpochRecord {
        epoch: 0,
        members: vec![Member {
            id: 6,
            keys: vec![],
        }],
        group_key: None,
        certification: Certification::Founded,
    };

    // Act
    let shown = View::epoch_record(&record);

    // Assert
    assert_eq!(
        shown,
        json!({"epoch": "0", "members": [{"member": "6", "keys": []}],
               "certification": {"Founded": {}}})
    );
}

#[test]
fn epoch_record_of_an_epoch_with_a_group_key_shows_it() {
    // Arrange
    let record = EpochRecord {
        epoch: 1,
        members: vec![],
        group_key: Some(GroupKey {
            scheme: 1,
            bytes: vec![0x9a],
            threshold: 2,
        }),
        certification: Certification::Founded,
    };

    // Act
    let shown = View::epoch_record(&record);

    // Assert
    assert_eq!(
        shown["group_key"],
        json!({"scheme": "1", "bytes": "9a", "threshold": "2"})
    );
}

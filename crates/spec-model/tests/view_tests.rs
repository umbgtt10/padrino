// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::admission::Admission;
use padrino_spec_model::backing::Backing;
use padrino_spec_model::certification::Certification;
use padrino_spec_model::credential_answer::CredentialAnswer;
use padrino_spec_model::epoch_record::EpochRecord;
use padrino_spec_model::instance_state::InstanceState;
use padrino_spec_model::key::Key;
use padrino_spec_model::member::Member;
use padrino_spec_model::view::View;
use serde_json::json;

fn chain_backing(signers: Vec<u64>) -> Backing {
    Backing {
        root: String::from("Chain"),
        rule: String::from("AnyMember"),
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
        revoked: vec![],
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
fn epoch_record_of_a_founded_epoch_is_its_epoch_members_and_founding() {
    // Arrange
    let record = EpochRecord {
        epoch: 0,
        members: vec![Member {
            id: 6,
            keys: vec![],
        }],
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

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::statement::Statement;
use padrino_spec_model::subject::Subject;
use padrino_spec_model::value_reader::ValueReader;
use serde_json::json;

fn bytes(hexadecimal: &str) -> Vec<u8> {
    ValueReader::bytes(&json!(hexadecimal))
}

fn key(scheme: u64, bytes: &[u8]) -> Key {
    Key {
        scheme,
        bytes: bytes.to_vec(),
    }
}

#[test]
fn of_a_claim_in_a_slot_writes_the_slot_after_the_digest() {
    // Arrange
    let subject = Subject::Claim {
        kind: 7,
        digest: &[0xab, 0xcd],
        slot: Some(9),
    };

    // Act
    let statement = Statement::of(&subject);

    // Assert
    assert_eq!(
        statement,
        bytes("70616472696e6f0100000000000000070000000000000002abcd0000000000000009")
    );
}

#[test]
fn of_a_claim_is_the_specification_s_example() {
    // Arrange & Act
    let statement = Statement::of(&Subject::Claim {
        kind: 7,
        digest: &[0xab, 0xcd],
        slot: None,
    });

    // Assert
    assert_eq!(
        statement,
        bytes("70616472696e6f0100000000000000070000000000000002abcd")
    );
}

#[test]
fn of_a_credential_writes_the_epoch_the_newcomer_and_its_keys_in_ascending_order_of_scheme() {
    // Arrange
    let keys = [key(2, &[0x01]), key(1, &[0x02, 0x03])];

    // Act
    let statement = Statement::of(&Subject::Credential {
        epoch: 3,
        newcomer: 9,
        keys: &keys,
    });

    // Assert
    assert_eq!(
        statement,
        bytes(concat!(
            "70616472696e6f03",
            "0000000000000003",
            "0000000000000009",
            "0000000000000002",
            "0000000000000001",
            "0000000000000002",
            "0203",
            "0000000000000002",
            "0000000000000001",
            "01",
        ))
    );
}

#[test]
fn of_an_epoch_s_set_with_a_group_key_writes_it_after_the_members() {
    // Arrange
    let group = GroupKey {
        scheme: 1,
        bytes: vec![0x9a],
        threshold: 2,
    };
    let subject = Subject::EpochSet {
        epoch: 2,
        members: &[],
        group_key: Some(&group),
    };

    // Act
    let statement = Statement::of(&subject);

    // Assert
    assert_eq!(
        statement,
        bytes(
            "70616472696e6f0200000000000000020000000000000000000000000000000100000000000000019a0000000000000002"
        )
    );
}

#[test]
fn of_an_epoch_s_set_writes_the_epoch_and_its_members_in_ascending_order_of_id() {
    // Arrange
    let members = [
        Member {
            id: 2,
            keys: vec![key(1, &[0xaa])],
        },
        Member {
            id: 1,
            keys: vec![],
        },
    ];

    // Act
    let statement = Statement::of(&Subject::EpochSet {
        epoch: 1,
        members: &members,
        group_key: None,
    });

    // Assert
    assert_eq!(
        statement,
        bytes(concat!(
            "70616472696e6f02",
            "0000000000000001",
            "0000000000000002",
            "0000000000000001",
            "0000000000000000",
            "0000000000000002",
            "0000000000000001",
            "0000000000000001",
            "0000000000000001",
            "aa",
        ))
    );
}

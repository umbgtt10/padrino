// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::key::Key;
use padrino::member::Member;
use padrino::registry::group_key::GroupKey;
use padrino::verification::statement::Statement;
use padrino::warrants::claim::Claim;

const PREFIX: &str = "70616472696e6f";

fn hex(parts: &[&str]) -> Vec<u8> {
    let digits = parts.concat();
    (0..digits.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&digits[at..at + 2], 16).expect("a byte"))
        .collect()
}

fn key(scheme: u64, bytes: &[u8]) -> Key {
    Key {
        scheme,
        bytes: bytes.to_vec(),
    }
}

#[test]
fn claim_in_a_slot_writes_the_slot_after_the_digest() {
    // Arrange
    let claim = Claim {
        kind: 7,
        digest: vec![0xab, 0xcd],
        slot: Some(9),
    };

    // Act
    let statement = Statement::claim(&claim);

    // Assert
    assert_eq!(
        statement,
        hex(&[
            "70616472696e6f01",
            "0000000000000007",
            "0000000000000002",
            "abcd",
            "0000000000000009"
        ])
    );
}

#[test]
fn claim_of_kind_7_and_digest_abcd_is_the_specification_s_example() {
    // Arrange
    let claim = Claim {
        kind: 7,
        digest: vec![0xab, 0xcd],
        slot: None,
    };

    // Act
    let statement = Statement::claim(&claim);

    // Assert
    assert_eq!(
        statement,
        hex(&[
            "70616472696e6f01",
            "0000000000000007",
            "0000000000000002",
            "abcd"
        ])
    );
}

#[test]
fn credential_writes_the_epoch_the_newcomer_and_its_keys_by_scheme() {
    // Arrange
    let keys = [key(2, &[0xbb]), key(1, &[0xaa, 0xa0])];

    // Act
    let statement = Statement::credential(5, 9, &keys);

    // Assert
    assert_eq!(
        statement,
        hex(&[
            PREFIX,
            "03",
            "0000000000000005",
            "0000000000000009",
            "0000000000000002",
            "0000000000000001",
            "0000000000000002",
            "aaa0",
            "0000000000000002",
            "0000000000000001",
            "bb",
        ])
    );
}

#[test]
fn epoch_set_with_a_group_key_writes_it_after_the_members() {
    // Arrange
    let group = GroupKey {
        scheme: 1,
        bytes: vec![0x9a],
        threshold: 2,
    };

    // Act
    let statement = Statement::epoch_set(2, &[], Some(&group));

    // Assert
    assert_eq!(
        statement,
        hex(&[
            PREFIX,
            "02",
            "0000000000000002",
            "0000000000000000",
            "0000000000000001",
            "0000000000000001",
            "9a",
            "0000000000000002"
        ])
    );
}

#[test]
fn epoch_set_writes_its_members_by_id_and_their_keys_by_scheme() {
    // Arrange
    let members = [
        Member {
            id: 3,
            keys: vec![key(2, &[0xbb]), key(1, &[0xaa])],
        },
        Member {
            id: 1,
            keys: vec![],
        },
    ];

    // Act
    let statement = Statement::epoch_set(4, &members, None);

    // Assert
    assert_eq!(
        statement,
        hex(&[
            PREFIX,
            "02",
            "0000000000000004",
            "0000000000000002",
            "0000000000000001",
            "0000000000000000",
            "0000000000000003",
            "0000000000000002",
            "0000000000000001",
            "0000000000000001",
            "aa",
            "0000000000000002",
            "0000000000000001",
            "bb",
        ])
    );
}

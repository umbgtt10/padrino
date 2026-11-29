// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::encoding::Encoding;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use serde_json::json;

#[test]
fn bytes_of_bytes_are_their_lowercase_hexadecimal_digits() {
    // Arrange & Act
    let written = [Encoding::bytes(&[]), Encoding::bytes(&[0x00, 0xab, 0x0f])];

    // Assert
    assert_eq!(written, [json!(""), json!("00ab0f")]);
}

#[test]
fn group_key_of_a_group_key_is_its_scheme_bytes_and_threshold() {
    // Arrange
    let key = GroupKey {
        scheme: 1,
        bytes: vec![0x9b],
        threshold: 2,
    };

    // Act
    let encoded = Encoding::group_key(&key);

    // Assert
    assert_eq!(
        encoded,
        json!({"scheme": "1", "bytes": "9b", "threshold": "2"})
    );
}

#[test]
fn holders_of_holders_are_in_ascending_order_of_id_under_the_name_given() {
    // Arrange
    let holders = [
        Member {
            id: 3,
            keys: vec![],
        },
        Member {
            id: 1,
            keys: vec![],
        },
    ];

    // Act
    let written = Encoding::holders(&holders, "authority");

    // Assert
    assert_eq!(
        written,
        json!([{"authority": "1", "keys": []}, {"authority": "3", "keys": []}])
    );
}

#[test]
fn keys_of_keys_are_in_ascending_order_of_scheme() {
    // Arrange
    let keys = [
        Key {
            scheme: 2,
            bytes: vec![0x02],
        },
        Key {
            scheme: 1,
            bytes: vec![0x01],
        },
    ];

    // Act
    let written = Encoding::keys(&keys);

    // Assert
    assert_eq!(
        written,
        json!([{"scheme": "1", "bytes": "01"}, {"scheme": "2", "bytes": "02"}])
    );
}

#[test]
fn number_of_a_u64_is_its_decimal_digits() {
    // Arrange & Act
    let written = [Encoding::number(0), Encoding::number(u64::MAX)];

    // Assert
    assert_eq!(written, [json!("0"), json!("18446744073709551615")]);
}

#[test]
fn numbers_of_u64s_are_their_decimal_digits_in_ascending_order() {
    // Arrange & Act
    let written = Encoding::numbers(&[9, 4, 7]);

    // Assert
    assert_eq!(written, json!(["4", "7", "9"]));
}

#[test]
fn variant_of_a_name_and_what_it_carries_is_an_object_of_one_member() {
    // Arrange & Act
    let written = Encoding::variant("RepeatedMember", json!({"member": "3"}));

    // Assert
    assert_eq!(written, json!({"RepeatedMember": {"member": "3"}}));
}

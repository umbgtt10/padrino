// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::value_reader::ValueReader;
use serde_json::json;

#[test]
fn bytes_of_hexadecimal_digits_are_their_bytes() {
    // Arrange & Act
    let bytes = [
        ValueReader::bytes(&json!("")),
        ValueReader::bytes(&json!("00ff7a")),
    ];

    // Assert
    assert_eq!(bytes, [vec![], vec![0x00, 0xff, 0x7a]]);
}

#[test]
fn group_key_of_a_group_key_value_is_its_scheme_bytes_and_threshold() {
    // Arrange
    let value = json!({"scheme": "1", "bytes": "9b", "threshold": "2"});

    // Act
    let key = ValueReader::group_key(&value);

    // Assert
    assert_eq!(
        key,
        GroupKey {
            scheme: 1,
            bytes: vec![0x9b],
            threshold: 2,
        }
    );
}

#[test]
fn key_of_a_key_value_is_its_scheme_and_bytes() {
    // Arrange & Act
    let key = ValueReader::key(&json!({"scheme": "2", "bytes": "a1b2"}));

    // Assert
    assert_eq!(
        key,
        Key {
            scheme: 2,
            bytes: vec![0xa1, 0xb2],
        }
    );
}

#[test]
fn list_of_a_list_is_its_items() {
    // Arrange
    let value = json!(["1", "2", "3"]);

    // Act
    let count = ValueReader::list(&value).count();

    // Assert
    assert_eq!(count, 3);
}

#[test]
fn member_of_a_member_value_is_its_id_and_keys() {
    // Arrange & Act
    let member = ValueReader::member(&json!({
        "member": "4",
        "keys": [{"scheme": "1", "bytes": "aa"}]
    }));

    // Assert
    assert_eq!(
        member,
        Member {
            id: 4,
            keys: vec![Key {
                scheme: 1,
                bytes: vec![0xaa],
            }],
        }
    );
}

#[test]
fn number_of_decimal_digits_is_their_u64() {
    // Arrange & Act
    let numbers = [
        ValueReader::number(&json!("0")),
        ValueReader::number(&json!("7")),
        ValueReader::number(&json!("18446744073709551615")),
    ];

    // Assert
    assert_eq!(numbers, [0, 7, u64::MAX]);
}

#[test]
fn string_of_a_string_is_its_text() {
    // Arrange
    let value = json!("padrino");

    // Act
    let text = ValueReader::string(&value);

    // Assert
    assert_eq!(text, "padrino");
}

#[test]
fn variant_of_an_enumeration_value_is_its_name_and_what_it_carries() {
    // Arrange
    let value = json!({"RepeatedMember": {"member": "3"}});

    // Act
    let (name, carried) = ValueReader::variant(&value);

    // Assert
    assert_eq!((name, carried), ("RepeatedMember", &json!({"member": "3"})));
}

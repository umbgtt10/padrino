// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use core::str::from_utf8;
use serde_json::Value;

use crate::records::group_key::GroupKey;
use crate::records::key::Key;
use crate::records::member::Member;

// The specification's encoding read at its smallest (§1): a string, a u64
// written in decimal digits, a list, bytes written in hexadecimal digits, a
// value of an enumeration, an object of exactly one member, and the key and the
// member built of them. A value of another
// shape is outside the specification, and reading it panics.
pub struct ValueReader;

impl ValueReader {
    #[must_use]
    pub fn bytes(value: &Value) -> Vec<u8> {
        Self::string(value)
            .as_bytes()
            .chunks(2)
            .map(|pair| {
                let pair = from_utf8(pair).expect("two hexadecimal digits");
                u8::from_str_radix(pair, 16).expect("a byte in hexadecimal digits")
            })
            .collect()
    }

    #[must_use]
    pub fn group_key(value: &Value) -> GroupKey {
        GroupKey {
            scheme: Self::number(&value["scheme"]),
            bytes: Self::bytes(&value["bytes"]),
            threshold: Self::number(&value["threshold"]),
        }
    }

    #[must_use]
    pub fn key(value: &Value) -> Key {
        Key {
            scheme: Self::number(&value["scheme"]),
            bytes: Self::bytes(&value["bytes"]),
        }
    }

    pub fn list(value: &Value) -> impl Iterator<Item = &Value> {
        value.as_array().expect("a list").iter()
    }

    #[must_use]
    pub fn member(value: &Value) -> Member {
        Member {
            id: Self::number(&value["member"]),
            keys: Self::list(&value["keys"]).map(Self::key).collect(),
        }
    }

    #[must_use]
    pub fn number(value: &Value) -> u64 {
        Self::string(value)
            .parse()
            .expect("a u64 in decimal digits")
    }

    #[must_use]
    pub fn string(value: &Value) -> &str {
        value.as_str().expect("a string")
    }

    #[must_use]
    pub fn variant(value: &Value) -> (&str, &Value) {
        let members = value.as_object().expect("an enumeration's value");
        assert_eq!(members.len(), 1, "an enumeration's value has one member");
        let (name, carried) = members.iter().next().expect("one member");
        (name.as_str(), carried)
    }
}

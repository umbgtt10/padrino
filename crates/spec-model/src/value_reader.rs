// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use core::str::from_utf8;
use serde_json::Value;

// The specification's encoding read at its smallest (§1): a string, a u64
// written in decimal digits, a list, bytes written in hexadecimal digits, and a
// value of an enumeration, an object of exactly one member. A value of another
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

    pub fn list(value: &Value) -> impl Iterator<Item = &Value> {
        value.as_array().expect("a list").iter()
    }

    #[must_use]
    pub fn number(value: &Value) -> u64 {
        Self::string(value)
            .parse()
            .expect("a u64 in decimal digits")
    }

    #[must_use]
    pub fn numbers(value: &Value) -> Vec<u64> {
        Self::list(value).map(Self::number).collect()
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

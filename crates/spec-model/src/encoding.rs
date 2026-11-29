// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Write;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::records::group_key::GroupKey;
use crate::records::key::Key;
use crate::records::member::Member;

// The specification's encoding written (§1): a u64 as its decimal digits,
// bytes as their lowercase hexadecimal digits, a value of an enumeration as an
// object of one member, and the lists in canonical order -- numbers ascending,
// keys by scheme, holders by id.
pub struct Encoding;

impl Encoding {
    #[must_use]
    pub fn bytes(bytes: &[u8]) -> Value {
        let mut digits = String::new();
        for byte in bytes {
            write!(digits, "{byte:02x}").expect("writing to a string cannot fail");
        }
        Value::String(digits)
    }

    // Holders by id -- an epoch's members, or the authorities -- each its id,
    // under the name the form gives it, and its keys.
    #[must_use]
    pub fn group_key(key: &GroupKey) -> Value {
        json!({
            "scheme": Self::number(key.scheme),
            "bytes": Self::bytes(&key.bytes),
            "threshold": Self::number(key.threshold),
        })
    }

    #[must_use]
    pub fn holders(holders: &[Member], name: &str) -> Value {
        let mut sorted: Vec<&Member> = holders.iter().collect();
        sorted.sort_by_key(|holder| holder.id);
        Value::Array(
            sorted
                .into_iter()
                .map(|holder| {
                    let mut written = Map::new();
                    written.insert(String::from(name), Self::number(holder.id));
                    written.insert(String::from("keys"), Self::keys(&holder.keys));
                    Value::Object(written)
                })
                .collect(),
        )
    }

    #[must_use]
    pub fn keys(keys: &[Key]) -> Value {
        let mut sorted: Vec<&Key> = keys.iter().collect();
        sorted.sort_by_key(|key| key.scheme);
        Value::Array(
            sorted
                .into_iter()
                .map(|key| json!({"scheme": Self::number(key.scheme), "bytes": Self::bytes(&key.bytes)}))
                .collect(),
        )
    }

    #[must_use]
    pub fn number(number: u64) -> Value {
        Value::String(number.to_string())
    }

    #[must_use]
    pub fn numbers(numbers: &[u64]) -> Value {
        let mut sorted = numbers.to_vec();
        sorted.sort_unstable();
        Value::Array(sorted.into_iter().map(Self::number).collect())
    }

    #[must_use]
    pub fn variant(name: &str, carried: Value) -> Value {
        let mut variant = Map::new();
        variant.insert(String::from(name), carried);
        Value::Object(variant)
    }
}

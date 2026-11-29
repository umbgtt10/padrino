// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_toy_scheme::toy_scheme::ToyScheme;
use serde_json::Value;
use serde_json::json;
use std::fmt::Write;

// The small sets the exhaustive matrix is made of, in the specification's JSON:
// ids and schemes below 256, a holder's key in a scheme its id and the scheme
// as two bytes, and signatures genuine under that key or forged.
pub struct MatrixWords;

impl MatrixWords {
    pub fn bytes(bytes: &[u8]) -> Value {
        Value::String(bytes.iter().fold(String::new(), |mut written, byte| {
            write!(written, "{byte:02x}").expect("writing to a string");
            written
        }))
    }

    pub fn holder(id: u64, schemes: &[u64]) -> Value {
        json!({"member": Self::number(id), "keys": Self::keys(id, schemes)})
    }

    pub fn key_bytes(owner: u64, scheme: u64) -> Vec<u8> {
        [owner, scheme]
            .map(|part| u8::try_from(part).expect("a small id or scheme"))
            .to_vec()
    }

    pub fn keys(owner: u64, schemes: &[u64]) -> Value {
        Value::Array(
            schemes
                .iter()
                .map(|scheme| {
                    json!({"scheme": Self::number(*scheme), "bytes": Self::bytes(&Self::key_bytes(owner, *scheme))})
                })
                .collect(),
        )
    }

    // Members each holding one key, in scheme 1.
    pub fn members(ids: &[u64]) -> Value {
        Value::Array(ids.iter().map(|id| Self::holder(*id, &[1])).collect())
    }

    pub fn number(number: u64) -> Value {
        Value::String(number.to_string())
    }

    // A signature over the statement: genuine under the signer's key in the
    // scheme, or forged.
    pub fn signature(signer: u64, scheme: u64, genuine: bool, statement: &[u8]) -> Value {
        let bytes = if genuine {
            ToyScheme::signature(&Self::key_bytes(signer, scheme), statement)
        } else {
            Vec::new()
        };
        json!({"signer": Self::number(signer), "scheme": Self::number(scheme), "bytes": Self::bytes(&bytes)})
    }

    pub fn warrant(root: &str) -> Value {
        Self::warrant_under(root, &json!({"AnyMember": {}}))
    }

    pub fn warrant_under(root: &str, rule: &Value) -> Value {
        json!({"root": {root: {}}, "rule": rule, "evidence": {"Individual": {"signatures": []}}})
    }

    // An aggregate over the signers' keys in the scheme: genuine, the toy
    // signatures under each in ascending order of signer, or forged.
    pub fn aggregate(scheme: u64, signers: &[u64], genuine: bool, statement: &[u8]) -> Value {
        let mut ascending = signers.to_vec();
        ascending.sort_unstable();
        let bytes: Vec<u8> = if genuine {
            ascending
                .iter()
                .flat_map(|signer| {
                    ToyScheme::signature(&Self::key_bytes(*signer, scheme), statement)
                })
                .collect()
        } else {
            vec![0x00]
        };
        let named: Vec<Value> = signers.iter().map(|signer| Self::number(*signer)).collect();
        json!({"Aggregate": {"scheme": Self::number(scheme), "signers": named, "signature": Self::bytes(&bytes)}})
    }

    // A group key of threshold 2, its bytes 9a, in the scheme given.
    pub fn group_key(scheme: u64) -> Value {
        json!({"scheme": Self::number(scheme), "bytes": "9a", "threshold": "2"})
    }

    // A member's share of the statement under its key in the scheme: genuine,
    // or forged.
    pub fn share(signer: u64, scheme: u64, genuine: bool, statement: &[u8]) -> Value {
        let bytes = if genuine {
            ToyScheme::signature(&Self::key_bytes(signer, scheme), statement)
        } else {
            Vec::new()
        };
        json!({"signer": Self::number(signer), "bytes": Self::bytes(&bytes)})
    }

    // The transcript of a key generation the members given ran, holding keys
    // in the scheme, yielding the group key of the byte given and threshold 2.
    pub fn transcript(members: &[u64], scheme: u64, group_key: u8) -> Value {
        let keys: Vec<Vec<u8>> = members
            .iter()
            .map(|member| Self::key_bytes(*member, scheme))
            .collect();
        let keys: Vec<&[u8]> = keys.iter().map(Vec::as_slice).collect();
        Self::bytes(&ToyScheme::transcript(&keys, &[group_key], 2))
    }

    // A threshold signature under the group key of bytes 9a: genuine, or forged.
    pub fn threshold(genuine: bool, statement: &[u8]) -> Value {
        let bytes = if genuine {
            ToyScheme::signature(&[0x9a], statement)
        } else {
            vec![0x00]
        };
        json!({"Threshold": {"signature": Self::bytes(&bytes)}})
    }
}

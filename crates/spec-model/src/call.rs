// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec;
use alloc::vec::Vec;
use serde_json::Value;

use crate::records::member::Member;
use crate::records::signature::Signature;
use crate::value_reader::ValueReader;

// A command, read in the specification's encoding: its name and what it
// carries. A warranted command -- an epoch certified, a credential presented --
// carries its root, rule and evidence in its warrant; a claim carries its rule
// and evidence itself.
pub struct Call<'a> {
    name: &'a str,
    payload: &'a Value,
}

impl<'a> Call<'a> {
    #[must_use]
    pub fn from_value(value: &'a Value) -> Self {
        let (name, payload) = ValueReader::variant(value);
        Self { name, payload }
    }

    // A claim's kind and digest (§13).
    #[must_use]
    pub fn claim(&self) -> (u64, Vec<u8>, Option<u64>) {
        let claim = &self.payload["claim"];
        (
            ValueReader::number(&claim["kind"]),
            ValueReader::bytes(&claim["digest"]),
            claim.get("slot").map(ValueReader::number),
        )
    }

    // The holders the command gives keys for: its members, or the one holder
    // whose keys it carries -- an authority trusted, a newcomer presented.
    #[must_use]
    pub fn holders(&self) -> Vec<Member> {
        match self.payload.get("members") {
            Some(members) => ValueReader::list(members)
                .map(ValueReader::member)
                .collect(),
            None => {
                let id = self
                    .payload
                    .get("authority")
                    .unwrap_or(&self.payload["newcomer"]);
                vec![Member {
                    id: ValueReader::number(id),
                    keys: ValueReader::list(&self.payload["keys"])
                        .map(ValueReader::key)
                        .collect(),
                }]
            }
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        self.name
    }

    #[must_use]
    pub fn number(&self, field: &str) -> u64 {
        ValueReader::number(&self.payload[field])
    }

    // The warrant's root, by name, or none where the command has no warrant.
    #[must_use]
    pub fn root(&self) -> Option<&'a str> {
        self.payload
            .get("warrant")
            .map(|warrant| ValueReader::variant(&warrant["root"]).0)
    }

    // The rule the evidence must meet, by name: the warrant's, or the claim's.
    #[must_use]
    pub fn rule(&self) -> &'a Value {
        self.payload
            .get("warrant")
            .map_or(&self.payload["rule"], |warrant| &warrant["rule"])
    }

    // The evidence's signatures: the warrant's, or the claim's.
    #[must_use]
    pub fn signatures(&self) -> Vec<Signature> {
        let evidence = self
            .payload
            .get("warrant")
            .map_or(&self.payload["evidence"], |warrant| &warrant["evidence"]);
        let (_, individual) = ValueReader::variant(evidence);
        ValueReader::list(&individual["signatures"])
            .map(|signature| Signature {
                signer: ValueReader::number(&signature["signer"]),
                scheme: ValueReader::number(&signature["scheme"]),
                bytes: ValueReader::bytes(&signature["bytes"]),
            })
            .collect()
    }
}

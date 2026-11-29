// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec;
use alloc::vec::Vec;
use serde_json::Value;

use crate::records::group_key::GroupKey;
use crate::records::member::Member;
use crate::records::shape::Shape;
use crate::records::signature::Signature;
use crate::statement::Statement;
use crate::subject::Subject;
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

    // The group key a founding or a certification brings, if any (§9, §10).
    #[must_use]
    pub fn group_key(&self) -> Option<GroupKey> {
        self.payload.get("group_key").map(|key| GroupKey {
            scheme: ValueReader::number(&key["scheme"]),
            bytes: ValueReader::bytes(&key["bytes"]),
            threshold: ValueReader::number(&key["threshold"]),
        })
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

    // The signers the evidence names, in the order given: an individual
    // signature's, an aggregate's, a share's; a threshold signature names none.
    #[must_use]
    pub fn named_signers(&self) -> Vec<u64> {
        match self.shape() {
            Shape::Individual(signatures) => signatures
                .iter()
                .map(|signature| signature.signer)
                .collect(),
            Shape::Aggregate { signers, .. } => signers,
            Shape::Threshold(_) => Vec::new(),
            Shape::Shares(shares) => shares.iter().map(|(signer, _)| *signer).collect(),
        }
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

    // The evidence in its shape (§7), or the shares a combination is asked of
    // (§13).
    #[must_use]
    pub fn shape(&self) -> Shape {
        if self.name == "CombineShares" {
            return Shape::Shares(
                ValueReader::list(&self.payload["shares"])
                    .map(|share| {
                        (
                            ValueReader::number(&share["signer"]),
                            ValueReader::bytes(&share["bytes"]),
                        )
                    })
                    .collect(),
            );
        }
        let evidence = self
            .payload
            .get("warrant")
            .map_or(&self.payload["evidence"], |warrant| &warrant["evidence"]);
        let (shape, carried) = ValueReader::variant(evidence);
        match shape {
            "Aggregate" => Shape::Aggregate {
                scheme: ValueReader::number(&carried["scheme"]),
                signers: ValueReader::list(&carried["signers"])
                    .map(ValueReader::number)
                    .collect(),
                signature: ValueReader::bytes(&carried["signature"]),
            },
            "Threshold" => Shape::Threshold(ValueReader::bytes(&carried["signature"])),
            _ => Shape::Individual(
                ValueReader::list(&carried["signatures"])
                    .map(|signature| Signature {
                        signer: ValueReader::number(&signature["signer"]),
                        scheme: ValueReader::number(&signature["scheme"]),
                        bytes: ValueReader::bytes(&signature["bytes"]),
                    })
                    .collect(),
            ),
        }
    }

    // The statement the command's evidence covers (§6): an epoch's set, with
    // the group key it brings; a credential's; or a claim's.
    #[must_use]
    pub fn statement(&self) -> Vec<u8> {
        match self.name {
            "CertifyEpoch" => Statement::of(&Subject::EpochSet {
                epoch: self.number("epoch"),
                members: &self.holders(),
                group_key: self.group_key().as_ref(),
            }),
            "PresentCredential" => Statement::of(&Subject::Credential {
                epoch: self.number("epoch"),
                newcomer: self.number("newcomer"),
                keys: &self.holders()[0].keys,
            }),
            _ => {
                let (kind, digest, slot) = self.claim();
                Statement::of(&Subject::Claim {
                    kind,
                    digest: &digest,
                    slot,
                })
            }
        }
    }
}

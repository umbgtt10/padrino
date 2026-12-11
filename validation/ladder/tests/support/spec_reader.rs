// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::command::Command;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::origin::Origin;
use padrino::registry::group_key::GroupKey;
use padrino::warrants::claim::Claim;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::share::Share;
use padrino::warrants::signature::Signature;
use padrino::warrants::warrant::Warrant;
use serde_json::Value;

// The specification's JSON read into padrino's own types: a command and an
// origin, as a caller would hand them to an instance.
pub struct SpecReader;

impl SpecReader {
    pub fn command(value: &Value) -> Command {
        let (name, payload) = Self::variant(value);
        match name {
            "TrustAuthority" => Command::TrustAuthority {
                authority: Self::number(&payload["authority"]),
                keys: Self::keys(&payload["keys"]),
            },
            "FoundEpoch" => Command::FoundEpoch {
                epoch: Self::number(&payload["epoch"]),
                members: Self::members(&payload["members"]),
                group_key: payload.get("group_key").map(Self::group_key),
            },
            "CertifyEpoch" => Command::CertifyEpoch {
                epoch: Self::number(&payload["epoch"]),
                members: Self::members(&payload["members"]),
                group_key: payload.get("group_key").map(Self::group_key),
                warrant: Self::warrant(&payload["warrant"]),
            },
            "PresentCredential" => Command::PresentCredential {
                newcomer: Self::number(&payload["newcomer"]),
                keys: Self::keys(&payload["keys"]),
                epoch: Self::number(&payload["epoch"]),
                warrant: Self::warrant(&payload["warrant"]),
            },
            "RevokeMember" => Command::RevokeMember {
                member: Self::number(&payload["member"]),
            },
            "VerifyClaim" => Command::VerifyClaim {
                epoch: Self::number(&payload["epoch"]),
                claim: Self::claim(&payload["claim"]),
                rule: Self::rule(&payload["rule"]),
                evidence: Self::evidence(&payload["evidence"]),
            },
            "VerifyAuthorityClaim" => Command::VerifyAuthorityClaim {
                claim: Self::claim(&payload["claim"]),
                rule: Self::rule(&payload["rule"]),
                evidence: Self::evidence(&payload["evidence"]),
            },
            "ShowEpoch" => Command::ShowEpoch {
                epoch: Self::number(&payload["epoch"]),
            },
            "CombineShares" => Command::CombineShares {
                epoch: Self::number(&payload["epoch"]),
                claim: Self::claim(&payload["claim"]),
                shares: Self::shares(&payload["shares"]),
            },
            "RecordTranscript" => Command::RecordTranscript {
                epoch: Self::number(&payload["epoch"]),
                scheme: Self::number(&payload["scheme"]),
                transcript: Self::bytes(&payload["transcript"]),
            },
            "CheckDecryptionShares" => Command::CheckDecryptionShares {
                epoch: Self::number(&payload["epoch"]),
                ciphertext: Self::bytes(&payload["ciphertext"]),
                shares: Self::shares(&payload["shares"]),
            },
            "ShowEquivocations" => Command::ShowEquivocations {
                kind: Self::number(&payload["kind"]),
                slot: Self::number(&payload["slot"]),
            },
            "ShowBooks" => Command::ShowBooks,
            other => panic!("{other}: not a command of 0.5.0"),
        }
    }

    pub fn origin(value: &Value) -> Origin {
        let instance = &value["Fresh"]["instance"];
        Origin::Fresh(Fresh {
            instance: InstanceId {
                node: Self::number(&instance["node"]),
                incarnation: Self::number(&instance["incarnation"]),
            },
            retention: value["Fresh"].get("retention").map(Self::number),
            admissions_bound: value["Fresh"].get("admissions_bound").map(Self::number),
            ascending_epochs: value["Fresh"]
                .get("ascending_epochs")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            epochs_bound: value["Fresh"].get("epochs_bound").map(Self::number),
        })
    }

    fn bytes(value: &Value) -> Vec<u8> {
        let digits = value.as_str().expect("bytes in hexadecimal digits");
        (0..digits.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&digits[at..at + 2], 16).expect("a byte"))
            .collect()
    }

    fn claim(value: &Value) -> Claim {
        Claim {
            kind: Self::number(&value["kind"]),
            digest: Self::bytes(&value["digest"]),
            slot: value.get("slot").map(Self::number),
        }
    }

    fn evidence(value: &Value) -> Evidence {
        match Self::variant(value) {
            ("Aggregate", carried) => Evidence::Aggregate {
                scheme: Self::number(&carried["scheme"]),
                signers: Self::list(&carried["signers"]).map(Self::number).collect(),
                signature: Self::bytes(&carried["signature"]),
            },
            ("Threshold", carried) => Evidence::Threshold {
                signature: Self::bytes(&carried["signature"]),
            },
            (_, individual) => Evidence::Individual {
                signatures: Self::list(&individual["signatures"])
                    .map(|signature| Signature {
                        signer: Self::number(&signature["signer"]),
                        scheme: Self::number(&signature["scheme"]),
                        bytes: Self::bytes(&signature["bytes"]),
                    })
                    .collect(),
            },
        }
    }

    fn group_key(value: &Value) -> GroupKey {
        GroupKey {
            scheme: Self::number(&value["scheme"]),
            bytes: Self::bytes(&value["bytes"]),
            threshold: Self::number(&value["threshold"]),
        }
    }

    fn keys(value: &Value) -> Vec<Key> {
        Self::list(value)
            .map(|key| Key {
                scheme: Self::number(&key["scheme"]),
                bytes: Self::bytes(&key["bytes"]),
            })
            .collect()
    }

    fn list(value: &Value) -> impl Iterator<Item = &Value> {
        value.as_array().expect("a list").iter()
    }

    fn members(value: &Value) -> Vec<Member> {
        Self::list(value)
            .map(|member| Member {
                id: Self::number(&member["member"]),
                keys: Self::keys(&member["keys"]),
            })
            .collect()
    }

    fn number(value: &Value) -> u64 {
        value
            .as_str()
            .expect("a u64 in decimal digits")
            .parse()
            .expect("a u64")
    }

    fn rule(value: &Value) -> Rule {
        match Self::variant(value) {
            ("AnyMember", _) => Rule::AnyMember,
            ("AtLeast", carried) => Rule::AtLeast {
                signers: Self::number(&carried["signers"]),
            },
            ("Named", carried) => Rule::Named {
                signer: Self::number(&carried["signer"]),
            },
            (other, _) => panic!("{other}: not a rule of 0.3.0"),
        }
    }

    fn shares(value: &Value) -> Vec<Share> {
        Self::list(value)
            .map(|share| Share {
                signer: Self::number(&share["signer"]),
                bytes: Self::bytes(&share["bytes"]),
            })
            .collect()
    }

    fn variant(value: &Value) -> (&str, &Value) {
        let (name, carried) = value
            .as_object()
            .and_then(|object| object.iter().next())
            .expect("an object of one member");
        (name.as_str(), carried)
    }

    fn warrant(value: &Value) -> Warrant {
        let root = match Self::variant(&value["root"]).0 {
            "Authority" => Root::Authority,
            "Chain" => Root::Chain,
            other => panic!("{other}: not a root"),
        };
        Warrant {
            root,
            rule: Self::rule(&value["rule"]),
            evidence: Self::evidence(&value["evidence"]),
        }
    }
}

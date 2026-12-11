// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::failure::Failure;
use padrino::key::Key;
use padrino::member::Member;
use padrino::output::Output;
use padrino::receipt::Receipt;
use padrino::registry::admission::Admission;
use padrino::registry::backing::Backing;
use padrino::registry::certification::Certification;
use padrino::registry::checkpoint::Checkpoint;
use padrino::registry::credential_answer::CredentialAnswer;
use padrino::registry::epoch_record::EpochRecord;
use padrino::registry::equivocation::Equivocation;
use padrino::registry::group_key::GroupKey;
use padrino::registry::verified_claim::VerifiedClaim;
use padrino::rejection::Rejection;
use padrino::warrants::claim::Claim;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;
use std::fmt::Write;

// Padrino's answers written in the specification's JSON, so a receipt compares
// with a vector's as the specification states it.
pub struct SpecWriter;

impl SpecWriter {
    pub fn receipt(receipt: &Receipt) -> Value {
        json!({"number": Self::number(receipt.number), "output": Self::output(&receipt.output)})
    }

    fn admission(admission: &Admission) -> Value {
        let answer = match admission.answer {
            CredentialAnswer::Admitted => Self::variant("Admitted", json!({})),
            CredentialAnswer::Refused(failure) => Self::variant("Refused", Self::failure(failure)),
        };
        json!({
            "newcomer": Self::number(admission.newcomer),
            "epoch": Self::number(admission.epoch),
            "keys": Self::keys(&admission.keys),
            "backing": Self::backing(&admission.backing),
            "answer": answer,
        })
    }

    fn backing(backing: &Backing) -> Value {
        let root = match backing.root {
            Root::Authority => "Authority",
            Root::Chain => "Chain",
        };
        json!({
            "root": Self::variant(root, json!({})),
            "rule": Self::rule(backing.rule),
            "signers": Self::numbers(&backing.signers),
        })
    }

    fn bytes(bytes: &[u8]) -> Value {
        Value::String(bytes.iter().fold(String::new(), |mut written, byte| {
            write!(written, "{byte:02x}").expect("writing to a string");
            written
        }))
    }

    fn checkpoint(checkpoint: &Checkpoint) -> Value {
        let mut written = json!({
            "instance": {
                "node": Self::number(checkpoint.instance.node),
                "incarnation": Self::number(checkpoint.instance.incarnation),
            },
            "authorities": Self::holders(&checkpoint.authorities, "authority"),
            "epochs": checkpoint.epochs.iter().map(Self::record).collect::<Vec<Value>>(),
            "admissions": checkpoint.admissions.iter().map(Self::admission).collect::<Vec<Value>>(),
            "revoked": Self::numbers(&checkpoint.revoked),
            "next_receipt": Self::number(checkpoint.next_receipt),
        });
        if let Some(bound) = checkpoint.admissions_bound {
            written["admissions_bound"] = Self::number(bound);
        }
        if checkpoint.ascending_epochs {
            written["ascending_epochs"] = Value::Bool(true);
        }
        if let Some(bound) = checkpoint.epochs_bound {
            written["epochs_bound"] = Self::number(bound);
        }
        if !checkpoint.transcripts.is_empty() {
            written["transcripts"] = checkpoint
                .transcripts
                .iter()
                .map(|transcript| {
                    json!({
                        "epoch": Self::number(transcript.epoch),
                        "group_key": Self::group_key(&transcript.group_key),
                    })
                })
                .collect();
        }
        if let Some(book) = &checkpoint.verified {
            written["verified"] = json!({
                "retention": Self::number(book.retention),
                "claims": book.claims.iter().map(Self::verified_claim).collect::<Vec<Value>>(),
            });
        }
        written
    }

    fn failure(failure: Failure) -> Value {
        match failure {
            Failure::UnknownSigner { signer } => Self::named("UnknownSigner", "signer", signer),
            Failure::SignerRevoked { signer } => Self::named("SignerRevoked", "signer", signer),
            Failure::SchemeNotInjected { scheme } => {
                Self::named("SchemeNotInjected", "scheme", scheme)
            }
            Failure::KeyNotHeld { signer } => Self::named("KeyNotHeld", "signer", signer),
            Failure::SignatureInvalid { signer } => {
                Self::named("SignatureInvalid", "signer", signer)
            }
            Failure::RuleNotMet { signers } => Self::named("RuleNotMet", "signers", signers),
            Failure::NamedSignerAbsent { signer } => {
                Self::named("NamedSignerAbsent", "signer", signer)
            }
            Failure::NoGroupKey => Self::variant("NoGroupKey", json!({})),
            Failure::AggregateInvalid => Self::variant("AggregateInvalid", json!({})),
            Failure::ThresholdInvalid => Self::variant("ThresholdInvalid", json!({})),
            Failure::TranscriptInvalid => Self::variant("TranscriptInvalid", json!({})),
        }
    }

    fn group_key(key: &GroupKey) -> Value {
        json!({
            "scheme": Self::number(key.scheme),
            "bytes": Self::bytes(&key.bytes),
            "threshold": Self::number(key.threshold),
        })
    }

    fn holders(holders: &[Member], name: &str) -> Value {
        Value::Array(
            holders
                .iter()
                .map(|holder| {
                    let mut written = Map::new();
                    written.insert(String::from(name), Self::number(holder.id));
                    written.insert(String::from("keys"), Self::keys(&holder.keys));
                    Value::Object(written)
                })
                .collect(),
        )
    }

    fn keys(keys: &[Key]) -> Value {
        Value::Array(
            keys.iter()
                .map(|key| json!({"scheme": Self::number(key.scheme), "bytes": Self::bytes(&key.bytes)}))
                .collect(),
        )
    }

    fn named(variant: &str, field: &str, number: u64) -> Value {
        let mut carried = Map::new();
        carried.insert(String::from(field), Self::number(number));
        Self::variant(variant, Value::Object(carried))
    }

    fn number(number: u64) -> Value {
        Value::String(number.to_string())
    }

    fn numbers(numbers: &[u64]) -> Value {
        Value::Array(numbers.iter().map(|number| Self::number(*number)).collect())
    }

    fn output(output: &Output) -> Value {
        match output {
            Output::AuthorityTrusted => Self::variant("AuthorityTrusted", json!({})),
            Output::EpochFounded => Self::variant("EpochFounded", json!({})),
            Output::EpochCertified => Self::variant("EpochCertified", json!({})),
            Output::NewcomerAdmitted => Self::variant("NewcomerAdmitted", json!({})),
            Output::MemberRevoked => Self::variant("MemberRevoked", json!({})),
            Output::ClaimHeld { signers } => {
                Self::variant("ClaimHeld", json!({"signers": Self::numbers(signers)}))
            }
            Output::EpochShown { record } => {
                Self::variant("EpochShown", json!({"record": Self::record(record)}))
            }
            Output::BooksShown { checkpoint } => Self::variant(
                "BooksShown",
                json!({"checkpoint": Self::checkpoint(checkpoint)}),
            ),
            Output::EquivocationsShown { equivocations } => Self::variant(
                "EquivocationsShown",
                json!({"equivocations": equivocations.iter().map(Self::equivocation).collect::<Vec<Value>>()}),
            ),
            Output::SharesCombined { signature } => Self::variant(
                "SharesCombined",
                json!({"signature": Self::bytes(signature)}),
            ),
            Output::TranscriptRecorded { group_key } => Self::variant(
                "TranscriptRecorded",
                json!({"group_key": Self::group_key(group_key)}),
            ),
            Output::DecryptionSharesChecked { signers } => Self::variant(
                "DecryptionSharesChecked",
                json!({"signers": Self::numbers(signers)}),
            ),
            Output::EvidenceFailed(failure) => {
                Self::variant("EvidenceFailed", Self::failure(*failure))
            }
            Output::CommandRejected(rejection) => {
                Self::variant("CommandRejected", Self::rejection(*rejection))
            }
        }
    }

    fn record(record: &EpochRecord) -> Value {
        let certification = match &record.certification {
            Certification::Founded => Self::variant("Founded", json!({})),
            Certification::Certified(backing) => Self::variant("Certified", Self::backing(backing)),
        };
        let mut written = json!({
            "epoch": Self::number(record.epoch),
            "members": Self::holders(&record.members, "member"),
            "certification": certification,
        });
        if let Some(key) = &record.group_key {
            written["group_key"] = Self::group_key(key);
        }
        written
    }

    fn rejection(rejection: Rejection) -> Value {
        match rejection {
            Rejection::NoMembers => Self::variant("NoMembers", json!({})),
            Rejection::RepeatedMember { member } => Self::named("RepeatedMember", "member", member),
            Rejection::RepeatedScheme { scheme } => Self::named("RepeatedScheme", "scheme", scheme),
            Rejection::NoSignatures => Self::variant("NoSignatures", json!({})),
            Rejection::RepeatedSigner { signer } => Self::named("RepeatedSigner", "signer", signer),
            Rejection::AuthorityAlreadyTrusted => {
                Self::variant("AuthorityAlreadyTrusted", json!({}))
            }
            Rejection::AlreadyFounded => Self::variant("AlreadyFounded", json!({})),
            Rejection::NotAboveTheLatest { latest } => {
                Self::named("NotAboveTheLatest", "latest", latest)
            }
            Rejection::NotTheNextEpoch { latest } => {
                Self::named("NotTheNextEpoch", "latest", latest)
            }
            Rejection::NoPrecedingEpoch => Self::variant("NoPrecedingEpoch", json!({})),
            Rejection::TranscriptAlreadyRecorded => {
                Self::variant("TranscriptAlreadyRecorded", json!({}))
            }
            Rejection::GroupKeyContested => Self::variant("GroupKeyContested", json!({})),
            Rejection::EpochNotHeld => Self::variant("EpochNotHeld", json!({})),
            Rejection::RevokedMember { member } => Self::named("RevokedMember", "member", member),
            Rejection::AlreadyAMember => Self::variant("AlreadyAMember", json!({})),
            Rejection::AlreadyRevoked => Self::variant("AlreadyRevoked", json!({})),
        }
    }

    fn variant(name: &str, carried: Value) -> Value {
        let mut variant = Map::new();
        variant.insert(String::from(name), carried);
        Value::Object(variant)
    }

    fn claim(claim: &Claim) -> Value {
        let mut written =
            json!({"kind": Self::number(claim.kind), "digest": Self::bytes(&claim.digest)});
        if let Some(slot) = claim.slot {
            written["slot"] = Self::number(slot);
        }
        written
    }

    fn equivocation(equivocation: &Equivocation) -> Value {
        json!({
            "signer": Self::number(equivocation.signer),
            "digests": equivocation.digests.iter().map(|digest| Self::bytes(digest)).collect::<Vec<Value>>(),
        })
    }

    fn rule(rule: Rule) -> Value {
        match rule {
            Rule::AnyMember => Self::variant("AnyMember", json!({})),
            Rule::AtLeast { signers } => Self::named("AtLeast", "signers", signers),
            Rule::Named { signer } => Self::named("Named", "signer", signer),
        }
    }

    fn verified_claim(kept: &VerifiedClaim) -> Value {
        json!({"epoch": Self::number(kept.epoch), "claim": Self::claim(&kept.claim), "signers": Self::numbers(&kept.signers)})
    }
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::records::instance_state::InstanceState;
use crate::records::member::Member;
use crate::statement::Statement;
use crate::subject::Subject;
use crate::toy_scheme::ToyScheme;
use crate::value_reader::ValueReader;

// The rows the evidence answers, after the books (§7): given a row, what its
// failure carries when it applies, or nothing -- for a row that is not about
// the evidence, nothing, and nothing of the command read. Each is the lowest
// signer or scheme at fault, the signatures checked against the signer set the
// command's root names -- the authorities, or an epoch's members: for a
// certification the epoch before it, for a credential or a claim the epoch it
// names -- and over the statement its subject writes (§6), in the toy scheme,
// the one the vectors are signed in.
pub struct EvidenceRows;

impl EvidenceRows {
    #[must_use]
    pub fn answer(
        row: &str,
        call: &Call,
        state: &InstanceState,
        injected: &[u64],
    ) -> Option<Value> {
        let name = match row {
            "rule-not-met" | "named-signer-absent" => return Self::ruled(row, call),
            "scheme-not-injected" => "scheme",
            "unknown-signer" | "signer-revoked" | "key-not-held" | "signature-invalid" => "signer",
            _ => return None,
        };
        let (set, an_epoch_s) = Self::signer_set(call, state);
        let signatures = call.signatures();
        let holder = |signer: u64| set.iter().find(|member| member.id == signer);
        let lowest = match row {
            "unknown-signer" => signatures
                .iter()
                .map(|signature| signature.signer)
                .filter(|signer| holder(*signer).is_none())
                .min(),
            "signer-revoked" => signatures
                .iter()
                .map(|signature| signature.signer)
                .filter(|signer| an_epoch_s && state.revoked.contains(signer))
                .min(),
            "scheme-not-injected" => signatures
                .iter()
                .map(|signature| signature.scheme)
                .filter(|scheme| !injected.contains(scheme))
                .min(),
            "key-not-held" => signatures
                .iter()
                .filter(|signature| {
                    holder(signature.signer).is_some_and(|member| {
                        !member.keys.iter().any(|key| key.scheme == signature.scheme)
                    })
                })
                .map(|signature| signature.signer)
                .min(),
            _ => {
                let statement = Self::statement(call);
                signatures
                    .iter()
                    .filter(|signature| {
                        holder(signature.signer)
                            .and_then(|member| {
                                member
                                    .keys
                                    .iter()
                                    .find(|key| key.scheme == signature.scheme)
                            })
                            .is_some_and(|key| {
                                !ToyScheme::verifies(&key.bytes, &statement, &signature.bytes)
                            })
                    })
                    .map(|signature| signature.signer)
                    .min()
            }
        };
        lowest.map(|lowest| Encoding::variant(name, Encoding::number(lowest)))
    }

    // What the rule decides, once every signature is genuine (§7): a quorum
    // short, carrying the number behind the evidence, or a signer named and
    // absent, carrying it -- each only of its own rule.
    fn ruled(row: &str, call: &Call) -> Option<Value> {
        let signers: Vec<u64> = call
            .signatures()
            .iter()
            .map(|signature| signature.signer)
            .collect();
        let (rule, carried) = ValueReader::variant(call.rule());
        match (row, rule) {
            ("rule-not-met", "AtLeast") => {
                let quorum = ValueReader::number(&carried["signers"]);
                (u64::try_from(signers.len()).expect("a count") < quorum)
                    .then(|| Encoding::variant("signers", Encoding::number(signers.len() as u64)))
            }
            ("named-signer-absent", "Named") => {
                let named = ValueReader::number(&carried["signer"]);
                (!signers.contains(&named))
                    .then(|| Encoding::variant("signer", Encoding::number(named)))
            }
            _ => None,
        }
    }

    // The signers the evidence is checked against, and whether they are an
    // epoch's, which is what makes a revocation count.
    fn signer_set(call: &Call, state: &InstanceState) -> (Vec<Member>, bool) {
        if call.root() == Some("Authority") {
            return (state.authorities.clone(), false);
        }
        let named = call.number("epoch");
        let epoch = match call.name() {
            "CertifyEpoch" => named.checked_sub(1),
            _ => Some(named),
        };
        let members = state
            .epochs
            .iter()
            .filter(|record| Some(record.epoch) == epoch)
            .flat_map(|record| record.members.iter().cloned())
            .collect();
        (members, true)
    }

    fn statement(call: &Call) -> Vec<u8> {
        match call.name() {
            "CertifyEpoch" => Statement::of(&Subject::EpochSet {
                epoch: call.number("epoch"),
                members: &call.holders(),
            }),
            "PresentCredential" => {
                let holders = call.holders();
                Statement::of(&Subject::Credential {
                    epoch: call.number("epoch"),
                    newcomer: call.number("newcomer"),
                    keys: &holders[0].keys,
                })
            }
            _ => {
                let (kind, digest, slot) = call.claim();
                Statement::of(&Subject::Claim {
                    kind,
                    digest: &digest,
                    slot,
                })
            }
        }
    }
}

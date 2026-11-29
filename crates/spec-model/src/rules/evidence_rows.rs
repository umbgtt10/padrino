// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::records::instance_state::InstanceState;
use crate::records::shape::Shape;
use crate::rules::signer_sets::SignerSets;
use crate::toy_scheme::ToyScheme;

// The rows the evidence's signers answer, after the books (§7, §13): given a
// row, what its failure carries when it applies, or nothing -- for a row that
// is not one of these, nothing, and nothing of the command read. Each names the
// lowest signer or scheme at fault, the evidence checked against the signer set
// its root names (SignerSets): a signer outside the set; a signer revoked, when
// the set is an epoch's; a threshold signature or shares with no group key to
// be under; a scheme not injected -- an individual signature's own, an
// aggregate's, a group key's; a signer holding no key in its signature's
// scheme; and an individual signature or a share that does not verify, in the
// toy scheme, over the command's statement (§6).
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
            "no-group-key" => "",
            "scheme-not-injected" => "scheme",
            "unknown-signer" | "signer-revoked" | "key-not-held" | "signature-invalid" => "signer",
            _ => return None,
        };
        if call.name() == "RecordTranscript" {
            return None;
        }
        let shape = call.shape();
        let (set, an_epoch_s, group) = SignerSets::of(call, state);
        let group_scheme = group.as_ref().map_or(0, |key| key.scheme);
        // Every signature the evidence names: its signer, its scheme, its bytes.
        let named: Vec<(u64, u64, Vec<u8>)> = match &shape {
            Shape::Individual(signatures) => signatures
                .iter()
                .map(|signature| (signature.signer, signature.scheme, signature.bytes.clone()))
                .collect(),
            Shape::Aggregate {
                scheme, signers, ..
            } => signers
                .iter()
                .map(|signer| (*signer, *scheme, Vec::new()))
                .collect(),
            Shape::Threshold(_) => Vec::new(),
            Shape::Shares(shares) => shares
                .iter()
                .map(|(signer, bytes)| (*signer, group_scheme, bytes.clone()))
                .collect(),
        };
        let key = |signer: u64, scheme: u64| {
            set.iter()
                .find(|member| member.id == signer)
                .and_then(|member| member.keys.iter().find(|key| key.scheme == scheme))
        };
        let lowest = match row {
            "no-group-key" => {
                let needs = matches!(shape, Shape::Threshold(_) | Shape::Shares(_));
                return (needs && group.is_none()).then(|| json!({}));
            }
            "unknown-signer" => named
                .iter()
                .map(|(signer, _, _)| *signer)
                .filter(|signer| !set.iter().any(|member| member.id == *signer))
                .min(),
            "signer-revoked" => named
                .iter()
                .map(|(signer, _, _)| *signer)
                .filter(|signer| an_epoch_s && state.revoked.contains(signer))
                .min(),
            "scheme-not-injected" => {
                let schemes: Vec<u64> = match &shape {
                    Shape::Individual(_) | Shape::Aggregate { .. } => {
                        named.iter().map(|(_, scheme, _)| *scheme).collect()
                    }
                    Shape::Threshold(_) | Shape::Shares(_) => Vec::from([group_scheme]),
                };
                schemes
                    .into_iter()
                    .filter(|scheme| !injected.contains(scheme))
                    .min()
            }
            "key-not-held" => named
                .iter()
                .filter(|(signer, scheme, _)| key(*signer, *scheme).is_none())
                .map(|(signer, _, _)| *signer)
                .min(),
            _ => {
                let individual = matches!(shape, Shape::Individual(_) | Shape::Shares(_));
                let statement = call.statement(state);
                named
                    .iter()
                    .filter(|(signer, scheme, bytes)| {
                        individual
                            && key(*signer, *scheme).is_some_and(|key| {
                                !ToyScheme::verifies(&key.bytes, &statement, bytes)
                            })
                    })
                    .map(|(signer, _, _)| *signer)
                    .min()
            }
        };
        lowest.map(|lowest| Encoding::variant(name, Encoding::number(lowest)))
    }
}

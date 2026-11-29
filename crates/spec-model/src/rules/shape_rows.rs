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
use crate::value_reader::ValueReader;

// The rows the evidence's shape and its rule answer, once every signature its
// signers made is genuine (§7, §13): an aggregate that does not verify under
// its signers' keys, in ascending order of signer, in the toy scheme; a quorum
// short -- the signers behind the evidence, or the group key's threshold behind
// a threshold signature, or the shares a combination counts against it; a
// signer named and absent, which a threshold signature always is; and a
// threshold signature that does not verify under the group key. Nothing for a
// row that is not one of these, and nothing of the command read.
pub struct ShapeRows;

impl ShapeRows {
    #[must_use]
    pub fn answer(row: &str, call: &Call, state: &InstanceState) -> Option<Value> {
        if !matches!(
            row,
            "aggregate-invalid" | "threshold-invalid" | "rule-not-met" | "named-signer-absent"
        ) {
            return None;
        }
        let shape = call.shape();
        let (set, _, group) = SignerSets::of(call, state);
        match (row, &shape) {
            (
                "aggregate-invalid",
                Shape::Aggregate {
                    scheme,
                    signers,
                    signature,
                },
            ) => {
                let mut sorted = signers.clone();
                sorted.sort_unstable();
                let statement = call.statement(state);
                let expected: Vec<u8> = sorted
                    .iter()
                    .flat_map(|signer| {
                        let key = set
                            .iter()
                            .find(|member| member.id == *signer)
                            .and_then(|member| member.keys.iter().find(|key| key.scheme == *scheme))
                            .map_or(Vec::new(), |key| key.bytes.clone());
                        [key, statement.clone()].concat()
                    })
                    .collect();
                (*signature != expected).then(|| json!({}))
            }
            ("threshold-invalid", Shape::Threshold(signature)) => {
                let expected = [
                    group.map_or(Vec::new(), |key| key.bytes),
                    call.statement(state),
                ]
                .concat();
                (*signature != expected).then(|| json!({}))
            }
            ("rule-not-met", Shape::Shares(shares)) => {
                let counted = shares.len() as u64;
                group
                    .filter(|key| counted < key.threshold)
                    .map(|_| Encoding::variant("signers", Encoding::number(counted)))
            }
            ("rule-not-met", _) => {
                let behind = match shape {
                    Shape::Threshold(_) => group.map_or(0, |key| key.threshold),
                    _ => call.named_signers().len() as u64,
                };
                let (rule, carried) = ValueReader::variant(call.rule());
                (rule == "AtLeast" && behind < ValueReader::number(&carried["signers"]))
                    .then(|| Encoding::variant("signers", Encoding::number(behind)))
            }
            ("named-signer-absent", _) => {
                let (rule, carried) = ValueReader::variant(call.rule());
                let named = (rule == "Named").then(|| ValueReader::number(&carried["signer"]))?;
                (!call.named_signers().contains(&named))
                    .then(|| Encoding::variant("signer", Encoding::number(named)))
            }
            _ => None,
        }
    }
}

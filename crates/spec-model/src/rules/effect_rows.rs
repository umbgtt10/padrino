// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::instance_state::InstanceState;
use crate::view::View;

// The rows that say what happened, last of a command's (§8 to §15): given a
// row, what its output carries, or nothing for a row that is not one of them.
// A row a change follows carries nothing; a claim held carries the signers
// behind its evidence, ascending (§7); a query, what it shows of the books it
// is given.
pub struct EffectRows;

impl EffectRows {
    #[must_use]
    pub fn answer(row: &str, call: &Call, state: &InstanceState) -> Option<Value> {
        match row {
            "authority-trusted" | "epoch-founded" | "epoch-certified" | "newcomer-admitted"
            | "member-revoked" => Some(json!({})),
            "claim-held" => {
                let signers: Vec<u64> = call
                    .signatures()
                    .iter()
                    .map(|signature| signature.signer)
                    .collect();
                Some(json!({"signers": Encoding::numbers(&signers)}))
            }
            "epoch-shown" => state
                .epochs
                .iter()
                .find(|record| record.epoch == call.number("epoch"))
                .map(|record| json!({"record": View::epoch_record(record)})),
            "books-shown" => Some(json!({"checkpoint": View::checkpoint(state)})),
            _ => None,
        }
    }
}

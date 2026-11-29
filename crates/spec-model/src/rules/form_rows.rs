// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::numbers::Numbers;
use crate::records::shape::Shape;

// The rows a command's own form answers, before the books (§7, §8 to §13):
// given a row, what its rejection carries when it applies, or nothing -- for a
// row that is not about the form, nothing. Each row reads only what it asks
// about, so a command is never read for what it does not carry.
pub struct FormRows;

impl FormRows {
    #[must_use]
    pub fn answer(row: &str, call: &Call) -> Option<Value> {
        match row {
            "no-members" => call.holders().is_empty().then(|| json!({})),
            // A threshold signature names no signer, and is never empty.
            "no-signatures" => (!matches!(call.shape(), Shape::Threshold(_))
                && call.named_signers().is_empty())
            .then(|| json!({})),
            "repeated-member" => {
                let ids: Vec<u64> = call.holders().iter().map(|holder| holder.id).collect();
                Self::carried("member", Numbers::lowest_repeated(&ids))
            }
            // The lowest scheme some holder's keys name more than once.
            "repeated-scheme" => Self::carried(
                "scheme",
                call.holders()
                    .iter()
                    .filter_map(|holder| {
                        let schemes: Vec<u64> = holder.keys.iter().map(|key| key.scheme).collect();
                        Numbers::lowest_repeated(&schemes)
                    })
                    .min(),
            ),
            "repeated-signer" => {
                Self::carried("signer", Numbers::lowest_repeated(&call.named_signers()))
            }
            _ => None,
        }
    }

    // The lowest id or scheme a row found, carried under the name its
    // rejection gives it.
    fn carried(name: &str, lowest: Option<u64>) -> Option<Value> {
        lowest.map(|lowest| Encoding::variant(name, Encoding::number(lowest)))
    }
}

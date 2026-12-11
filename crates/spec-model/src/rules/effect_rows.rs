// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::records::instance_state::InstanceState;
use crate::rules::transcript_rows::TranscriptRows;
use crate::view::View;

// The rows that say what happened, last of a command's (§8 to §15): given a
// row, what its output carries, or nothing for a row that is not one of them.
// A row a change follows carries nothing; a claim held carries the signers
// behind its evidence, ascending (§7) -- none behind a threshold signature --
// and decryption shares checked, theirs; a transcript recorded, the group key
// it yields (§10);
// shares combined, the threshold signature of the statement under the epoch's
// group key, in the toy scheme (§17); a query, what it shows of the books it is
// given.
pub struct EffectRows;

impl EffectRows {
    #[must_use]
    pub fn answer(row: &str, call: &Call, state: &InstanceState) -> Option<Value> {
        match row {
            "authority-trusted" | "epoch-founded" | "epoch-certified" | "newcomer-admitted"
            | "member-revoked" => Some(json!({})),
            "claim-held" | "authority-claim-held" | "decryption-shares-checked" => {
                Some(json!({"signers": Encoding::numbers(&call.named_signers())}))
            }
            "transcript-recorded" => TranscriptRows::yielded(call, state)
                .map(|key| json!({"group_key": Encoding::group_key(&key)})),
            "epoch-shown" => state
                .epochs
                .iter()
                .find(|record| record.epoch == call.number("epoch"))
                .map(|record| json!({"record": View::epoch_record(record)})),
            "books-shown" => Some(json!({"checkpoint": View::checkpoint(state)})),
            "shares-combined" => state
                .epochs
                .iter()
                .find(|record| record.epoch == call.number("epoch"))
                .and_then(|record| record.group_key.as_ref())
                .map(|key| json!({"signature": Encoding::bytes(&[key.bytes.as_slice(), &call.statement(state)].concat())})),
            "equivocations-shown" => {
                Some(json!({"equivocations": Self::equivocations(call, state)}))
            }
            _ => None,
        }
    }

    // Each signer behind two or more claims kept of the kind and slot asked
    // whose digests differ, ascending, with those digests ascending (§13).
    fn equivocations(call: &Call, state: &InstanceState) -> Vec<Value> {
        let (kind, slot) = (call.number("kind"), call.number("slot"));
        let mut digests: BTreeMap<u64, BTreeSet<&[u8]>> = BTreeMap::new();
        for kept in state
            .verified
            .iter()
            .filter(|kept| kept.kind == kind && kept.slot == Some(slot))
        {
            for signer in &kept.signers {
                digests.entry(*signer).or_default().insert(&kept.digest);
            }
        }
        digests
            .into_iter()
            .filter(|(_, signed)| signed.len() > 1)
            .map(|(signer, signed)| {
                json!({
                    "signer": Encoding::number(signer),
                    "digests": signed.into_iter().map(Encoding::bytes).collect::<Vec<Value>>(),
                })
            })
            .collect()
    }
}

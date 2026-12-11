// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serde_json::Value;
use serde_json::json;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::records::instance_state::InstanceState;
use crate::rules::group_keys::GroupKeys;

// The rows the books answer, after the command's form and before its
// evidence (§8 to §14): given a row, what its rejection carries when it
// applies, or nothing -- for a row that is not about the books, nothing.
pub struct BookRows;

impl BookRows {
    #[must_use]
    pub fn answer(row: &str, call: &Call, state: &InstanceState) -> Option<Value> {
        let latest = state.epochs.iter().map(|record| record.epoch).max();
        match row {
            "authority-already-trusted" => {
                let authority = call.number("authority");
                state
                    .authorities
                    .iter()
                    .any(|trusted| trusted.id == authority)
                    .then(|| json!({}))
            }
            "already-founded" => latest.map(|_| json!({})),
            // At the top of u64 no epoch follows the latest (§10).
            "epoch-not-next" => latest
                .filter(|_| !state.ascending_epochs)
                .filter(|latest| latest.checked_add(1) != Some(call.number("epoch")))
                .map(|latest| json!({"latest": Encoding::number(latest)})),
            "epoch-not-above" => latest
                .filter(|_| state.ascending_epochs)
                .filter(|latest| call.number("epoch") <= *latest)
                .map(|latest| json!({"latest": Encoding::number(latest)})),
            "no-preceding-epoch" => (latest.is_none()
                && (call.root() == Some("Chain") || call.name() == "RecordTranscript"))
                .then(|| json!({})),
            "transcript-already-recorded" => {
                GroupKeys::pending(call.number("epoch"), state).map(|_| json!({}))
            }
            "group-key-contested" => GroupKeys::pending(call.number("epoch"), state)
                .filter(|pending| call.group_key().is_some_and(|key| key != **pending))
                .map(|_| json!({})),
            "epoch-not-held" => {
                let epoch = call.number("epoch");
                (!state.epochs.iter().any(|record| record.epoch == epoch)).then(|| json!({}))
            }
            "revoked-member" => call
                .holders()
                .iter()
                .map(|holder| holder.id)
                .filter(|id| state.revoked.contains(id))
                .min()
                .map(|member| json!({"member": Encoding::number(member)})),
            "already-a-member" => {
                let (epoch, newcomer) = (call.number("epoch"), call.number("newcomer"));
                state
                    .epochs
                    .iter()
                    .filter(|record| record.epoch == epoch)
                    .flat_map(|record| record.members.iter())
                    .any(|member| member.id == newcomer)
                    .then(|| json!({}))
            }
            "already-revoked" => state
                .revoked
                .contains(&call.number("member"))
                .then(|| json!({})),
            _ => None,
        }
    }
}

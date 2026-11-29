// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::call::Call;
use crate::encoding::Encoding;
use crate::records::group_key::GroupKey;
use crate::records::instance_state::InstanceState;
use crate::records::member::Member;
use crate::toy_scheme::ToyScheme;
use crate::value_reader::ValueReader;

// The rows a transcript answers, after the books (§10): its scheme not
// injected; a member of the latest epoch -- the members that ran the key
// generation -- holding no key in it, the lowest; and a transcript yielding no
// group key, in the toy scheme, given those members' keys in ascending order of
// their ids. Nothing for a row that is not one of these, or a command that is
// not a transcript.
pub struct TranscriptRows;

impl TranscriptRows {
    #[must_use]
    pub fn answer(
        row: &str,
        call: &Call,
        state: &InstanceState,
        injected: &[u64],
    ) -> Option<Value> {
        if call.name() != "RecordTranscript" {
            return None;
        }
        let scheme = call.number("scheme");
        match row {
            "scheme-not-injected" => (!injected.contains(&scheme))
                .then(|| Encoding::variant("scheme", Encoding::number(scheme))),
            "key-not-held" => Self::members(state)
                .into_iter()
                .filter(|member| !member.keys.iter().any(|key| key.scheme == scheme))
                .map(|member| member.id)
                .min()
                .map(|signer| Encoding::variant("signer", Encoding::number(signer))),
            "transcript-invalid" => Self::yielded(call, state).is_none().then(|| json!({})),
            _ => None,
        }
    }

    // The group key the transcript yields, in its scheme, or none.
    #[must_use]
    pub fn yielded(call: &Call, state: &InstanceState) -> Option<GroupKey> {
        let scheme = call.number("scheme");
        let mut members = Self::members(state);
        members.sort_by_key(|member| member.id);
        let keys: Vec<&[u8]> = members
            .iter()
            .filter_map(|member| member.keys.iter().find(|key| key.scheme == scheme))
            .map(|key| key.bytes.as_slice())
            .collect();
        ToyScheme::group_key(&keys, &ValueReader::bytes(call.field("transcript"))).map(
            |(bytes, threshold)| GroupKey {
                scheme,
                bytes,
                threshold,
            },
        )
    }

    fn members(state: &InstanceState) -> Vec<Member> {
        state
            .epochs
            .iter()
            .max_by_key(|record| record.epoch)
            .map_or(Vec::new(), |record| record.members.clone())
    }
}

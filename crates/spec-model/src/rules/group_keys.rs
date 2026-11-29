// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::call::Call;
use crate::records::group_key::GroupKey;
use crate::records::instance_state::InstanceState;

// The group keys the transcripts hold, each for the next epoch (§5), and the
// group key an epoch takes (§10): the one its founding or certification
// brings, or, given none, the one a transcript holds for it.
pub struct GroupKeys;

impl GroupKeys {
    #[must_use]
    pub fn effective(call: &Call, state: &InstanceState) -> Option<GroupKey> {
        call.group_key()
            .or_else(|| Self::pending(call.number("epoch"), state).cloned())
    }

    #[must_use]
    pub fn pending(epoch: u64, state: &InstanceState) -> Option<&GroupKey> {
        state
            .transcripts
            .iter()
            .find(|(held, _)| *held == epoch)
            .map(|(_, key)| key)
    }
}

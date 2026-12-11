// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::call::Call;
use crate::records::group_key::GroupKey;
use crate::records::instance_state::InstanceState;
use crate::records::member::Member;

// The signers a command's evidence is checked against, as its root says (§7):
// the authorities, under the authority or for an authority's claim (§13) --
// never an epoch's, and with no group key; or an epoch's members -- for a
// certification the epoch before it, the latest held (§5), for anything else
// the epoch it names -- with that epoch's group key, if any. The
// flag says whether the set is an epoch's, which is what makes a revocation
// count.
pub struct SignerSets;

impl SignerSets {
    #[must_use]
    pub fn of(call: &Call, state: &InstanceState) -> (Vec<Member>, bool, Option<GroupKey>) {
        if call.root() == Some("Authority") || call.name() == "VerifyAuthorityClaim" {
            return (state.authorities.clone(), false, None);
        }
        let epoch = match call.name() {
            "CertifyEpoch" => state.epochs.iter().map(|record| record.epoch).max(),
            _ => Some(call.number("epoch")),
        };
        state
            .epochs
            .iter()
            .find(|record| Some(record.epoch) == epoch)
            .map_or((Vec::new(), true, None), |record| {
                (record.members.clone(), true, record.group_key.clone())
            })
    }
}

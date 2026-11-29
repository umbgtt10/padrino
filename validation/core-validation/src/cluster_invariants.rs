// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::chain::Chain;
use crate::holding::Holding;
use crate::violation::Violation;

// What a cluster's holdings must keep, whatever the transport and the
// crashes, on any node and any incarnation:
// - agreement: no two holdings of one epoch name different sets;
// - validity: no forged set held -- every set held is the chain's own.
pub struct ClusterInvariants;

impl ClusterInvariants {
    // The first invariant the holdings break, or none.
    #[must_use]
    pub fn check(holdings: &[Holding]) -> Option<Violation> {
        for (at, first) in holdings.iter().enumerate() {
            let disagreeing = holdings[at + 1..]
                .iter()
                .find(|second| second.epoch == first.epoch && second.members != first.members);
            if let Some(second) = disagreeing {
                return Some(Violation::DisagreeingSets {
                    first: first.clone(),
                    second: second.clone(),
                });
            }
        }
        holdings
            .iter()
            .find(|holding| holding.members != Chain::members_of(holding.epoch))
            .map(|holding| Violation::ForgedSetHeld {
                holding: holding.clone(),
            })
    }
}

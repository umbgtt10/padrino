// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::admission::Admission;
use crate::epoch_record::EpochRecord;
use crate::member::Member;

// What an instance is (§2, §5): its id, the authorities it trusts -- each an id
// and its keys, as a member is -- its epochs, its admissions in the order
// presented, the members revoked, and the number its next receipt takes. The
// lists are held in no particular order; the view writes them canonically.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceState {
    pub node: u64,
    pub incarnation: u64,
    pub authorities: Vec<Member>,
    pub epochs: Vec<EpochRecord>,
    pub admissions: Vec<Admission>,
    pub revoked: Vec<u64>,
    pub next_receipt: u64,
}

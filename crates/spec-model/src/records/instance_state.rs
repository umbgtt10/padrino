// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::records::admission::Admission;
use crate::records::epoch_record::EpochRecord;
use crate::records::group_key::GroupKey;
use crate::records::member::Member;
use crate::records::verified_claim::VerifiedClaim;

// What an instance is (§2, §5): its id, the authorities it trusts -- each an id
// and its keys, as a member is -- its epochs, its admissions in the order
// presented and the bound they are kept under, the members revoked, whether
// its epochs ascend and the bound they are held under, and the number its next
// receipt takes. The lists are held in no particular order;
// the view writes them canonically.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceState {
    pub node: u64,
    pub incarnation: u64,
    pub authorities: Vec<Member>,
    pub epochs: Vec<EpochRecord>,
    pub admissions: Vec<Admission>,
    pub admissions_bound: Option<u64>,
    pub ascending_epochs: bool,
    pub epochs_bound: Option<u64>,
    pub revoked: Vec<u64>,
    pub retention: Option<u64>,
    pub verified: Vec<VerifiedClaim>,
    pub transcripts: Vec<(u64, GroupKey)>,
    pub next_receipt: u64,
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::instance_id::InstanceId;
use crate::member::Member;
use crate::registry::admission::Admission;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::transcript::Transcript;
use crate::registry::verified_book::VerifiedBook;

// The books written out (§15), each in canonical order: the instance id, the
// authorities by id, every epoch's record ascending, every admission held in
// the order presented and the bound they are kept under, when the instance is
// given one, whether the epochs ascend and the bound they are held under, when
// it is given one, the members revoked ascending, the verified claims' book when the
// instance has a retention, the transcripts' group keys by epoch, and the next
// receipt's number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub instance: InstanceId,
    pub authorities: Vec<Member>,
    pub epochs: Vec<EpochRecord>,
    pub admissions: Vec<Admission>,
    pub admissions_bound: Option<u64>,
    pub ascending_epochs: bool,
    pub epochs_bound: Option<u64>,
    pub revoked: Vec<u64>,
    pub verified: Option<VerifiedBook>,
    pub transcripts: Vec<Transcript>,
    pub next_receipt: u64,
}

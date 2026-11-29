// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::records::certification::Certification;
use crate::records::group_key::GroupKey;
use crate::records::member::Member;

// An epoch's record (§5): the epoch, its members, its certification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpochRecord {
    pub epoch: u64,
    pub members: Vec<Member>,
    pub group_key: Option<GroupKey>,
    pub certification: Certification,
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::member::Member;
use crate::registry::certification::Certification;
use crate::registry::group_key::GroupKey;

// An epoch held (§5): its number, its members by id, each with its keys by
// scheme, its group key when it has one, and its certification. Once held, it never changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpochRecord {
    pub epoch: u64,
    pub members: Vec<Member>,
    pub group_key: Option<GroupKey>,
    pub certification: Certification,
}

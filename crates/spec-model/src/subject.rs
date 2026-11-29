// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::records::group_key::GroupKey;
use crate::records::key::Key;
use crate::records::member::Member;

// What a statement is of (§6): a claim's kind and digest, an epoch's set, or a
// credential presented in an epoch.
pub enum Subject<'a> {
    Claim {
        kind: u64,
        digest: &'a [u8],
        slot: Option<u64>,
    },
    EpochSet {
        epoch: u64,
        members: &'a [Member],
        group_key: Option<&'a GroupKey>,
    },
    Credential {
        epoch: u64,
        newcomer: u64,
        keys: &'a [Key],
    },
}

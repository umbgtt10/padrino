// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

// On whose word (§5, §11): a warrant's root and rule, by their names in the
// specification's encoding, and the signers its evidence names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backing {
    pub root: String,
    pub rule: Value,
    pub signers: Vec<u64>,
}

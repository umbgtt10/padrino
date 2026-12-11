// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;

use crate::records::instance_state::InstanceState;
use crate::value_reader::ValueReader;

// Where an instance comes from, in this version fresh (§2): with its instance
// id, and the retention, the admissions bound, ascending epochs and the epochs
// bound it is given, if any, trusting
// no authority, holding no epoch, having recorded no admission and revoked no
// member, its first receipt number 1.
pub struct Origin;

impl Origin {
    #[must_use]
    pub fn state(value: &Value) -> InstanceState {
        let instance = &value["Fresh"]["instance"];
        InstanceState {
            node: ValueReader::number(&instance["node"]),
            incarnation: ValueReader::number(&instance["incarnation"]),
            authorities: Vec::new(),
            epochs: Vec::new(),
            admissions: Vec::new(),
            admissions_bound: value["Fresh"]
                .get("admissions_bound")
                .map(ValueReader::number),
            ascending_epochs: value["Fresh"]
                .get("ascending_epochs")
                .is_some_and(|ascending| ascending == true),
            epochs_bound: value["Fresh"].get("epochs_bound").map(ValueReader::number),
            revoked: Vec::new(),
            retention: value["Fresh"].get("retention").map(ValueReader::number),
            verified: Vec::new(),
            transcripts: Vec::new(),
            next_receipt: 1,
        }
    }
}

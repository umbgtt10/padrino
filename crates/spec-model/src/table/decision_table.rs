// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

use crate::table::row::Row;
use crate::value_reader::ValueReader;

// The decision table (§3), read from `matrix.json`: its rows in its order, each
// with the commands it answers. A command's answer is the first of its rows
// that applies.
pub struct DecisionTable {
    rows: Vec<(Vec<String>, Row)>,
}

impl DecisionTable {
    #[must_use]
    pub fn from_value(value: &Value) -> Self {
        Self {
            rows: ValueReader::list(&value["rows"])
                .map(|row| {
                    let commands = ValueReader::list(&row["commands"])
                        .map(|command| String::from(ValueReader::string(command)))
                        .collect();
                    let reason = row
                        .get("rejection")
                        .or_else(|| row.get("failure"))
                        .map(|reason| String::from(ValueReader::string(reason)));
                    (
                        commands,
                        Row {
                            id: String::from(ValueReader::string(&row["id"])),
                            output: String::from(ValueReader::string(&row["output"])),
                            reason,
                        },
                    )
                })
                .collect(),
        }
    }

    #[must_use]
    pub fn rows_for(&self, command: &str) -> Vec<&Row> {
        self.rows
            .iter()
            .filter(|(commands, _)| commands.iter().any(|named| named == command))
            .map(|(_, row)| row)
            .collect()
    }
}

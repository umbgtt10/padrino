// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::table::decision_table::DecisionTable;
use padrino_spec_model::table::row::Row;
use serde_json::json;

fn table() -> DecisionTable {
    DecisionTable::from_value(&json!({
        "version": "0.2.0",
        "rows": [
            {"id": "no-members", "commands": ["FoundEpoch", "CertifyEpoch"], "situation": "-",
             "output": "CommandRejected", "rejection": "NoMembers"},
            {"id": "unknown-signer", "commands": ["CertifyEpoch"], "situation": "-",
             "output": "EvidenceFailed", "failure": "UnknownSigner"},
            {"id": "epoch-founded", "commands": ["FoundEpoch"], "situation": "-",
             "output": "EpochFounded"}
        ]
    }))
}

#[test]
fn rows_for_a_command_are_the_rows_naming_it_in_the_table_s_order() {
    // Arrange
    let table = table();

    // Act
    let rows: Vec<&Row> = table.rows_for("FoundEpoch");

    // Assert
    assert_eq!(
        rows,
        [
            &Row {
                id: String::from("no-members"),
                output: String::from("CommandRejected"),
                reason: Some(String::from("NoMembers")),
            },
            &Row {
                id: String::from("epoch-founded"),
                output: String::from("EpochFounded"),
                reason: None,
            },
        ]
    );
}

#[test]
fn rows_for_a_command_no_row_names_are_none() {
    // Arrange
    let table = table();

    // Act
    let rows = table.rows_for("ShowBooks");

    // Assert
    assert!(rows.is_empty());
}

#[test]
fn rows_for_a_failure_row_carry_the_failure_as_their_reason() {
    // Arrange
    let table = table();

    // Act
    let rows = table.rows_for("CertifyEpoch");

    // Assert
    assert_eq!(
        rows[1].reason.as_deref(),
        Some("UnknownSigner")
    );
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, RevokeMember (§12): a member of the epoch, the member
// some situations revoke already, and an id no epoch names, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_revoke_member_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let commands: Vec<Value> = ["1", "2", "9"]
        .map(|member| json!({"RevokeMember": {"member": member}}))
        .to_vec();

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("RevokeMember"));
}

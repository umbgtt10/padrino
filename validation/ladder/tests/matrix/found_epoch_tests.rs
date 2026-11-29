// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, FoundEpoch (§9): members none, one, out of order, a
// member repeated, a scheme repeated, the member some situations revoke, at
// epoch 1 and 5, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_found_epoch_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let member_sets = [
        MatrixWords::members(&[]),
        MatrixWords::members(&[1]),
        MatrixWords::members(&[2, 1]),
        MatrixWords::members(&[1, 1]),
        json!([MatrixWords::holder(3, &[2, 1, 2])]),
        MatrixWords::members(&[2]),
    ];
    let commands: Vec<Value> = [1, 5]
        .into_iter()
        .flat_map(|epoch| {
            member_sets.clone().map(|members| {
                json!({"FoundEpoch": {"epoch": MatrixWords::number(epoch), "members": members}})
            })
        })
        .collect();

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("FoundEpoch"));
}

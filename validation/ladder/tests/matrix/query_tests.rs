// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, the queries (§13 to §15): ShowEquivocations of a kind
// and slot kept and not, ShowEpoch of epochs held and not, and ShowBooks, in
// every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_show_books_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let commands = [json!({"ShowBooks": {}})];

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("ShowBooks"));
}

#[test]
fn process_of_show_epoch_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let commands: Vec<Value> = ["1", "2", "9"]
        .map(|epoch| json!({"ShowEpoch": {"epoch": epoch}}))
        .to_vec();

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("ShowEpoch"));
}

#[test]
fn process_of_show_equivocations_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let commands: Vec<Value> = [("7", "9"), ("7", "0"), ("8", "9")]
        .map(|(kind, slot)| json!({"ShowEquivocations": {"kind": kind, "slot": slot}}))
        .to_vec();

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("ShowEquivocations"));
}

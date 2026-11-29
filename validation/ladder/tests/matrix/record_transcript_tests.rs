// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, RecordTranscript (§10): epochs 1 to 3, in schemes 1
// to 3, with the transcript of members 1 and 2, of members 1, 2 and 3, and a
// forged one, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_record_transcript_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let mut commands: Vec<Value> = Vec::new();
    for epoch in 1..=3 {
        for scheme in 1..=3 {
            for transcript in [
                MatrixWords::transcript(&[1, 2], scheme, 0x9a),
                MatrixWords::transcript(&[1, 2, 3], scheme, 0x9a),
                json!(""),
            ] {
                commands.push(json!({"RecordTranscript": {
                    "epoch": MatrixWords::number(epoch), "scheme": MatrixWords::number(scheme), "transcript": transcript,
                }}));
            }
        }
    }

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("RecordTranscript"));
}

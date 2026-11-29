// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, VerifyClaim (§13): a claim in epoch 1, in epoch 2, and
// in an epoch never held, with evidence of every kind, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_verify_claim_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let commands: Vec<Value> = [1, 2, 9]
        .into_iter()
        .flat_map(|epoch| {
            Situations::evidence().into_iter().map(move |signers| {
                Signing::signed(
                    json!({"VerifyClaim": {
                        "epoch": MatrixWords::number(epoch), "claim": {"kind": "7", "digest": "abcd"},
                        "rule": {"AnyMember": {}}, "evidence": {"Individual": {"signatures": []}},
                    }}),
                    &signers,
                )
            })
        })
        .collect();

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("VerifyClaim"));
}

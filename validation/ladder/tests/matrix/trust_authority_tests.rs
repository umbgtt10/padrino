// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, TrustAuthority (§8): an authority trusted or not, its
// keys none, one, a scheme repeated, or out of order, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_trust_authority_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let commands: Vec<Value> = [7, 8]
        .into_iter()
        .flat_map(|authority| {
            [&[][..], &[1], &[1, 1], &[2, 1]].map(|schemes| {
                json!({"TrustAuthority": {
                    "authority": MatrixWords::number(authority), "keys": MatrixWords::keys(authority, schemes),
                }})
            })
        })
        .collect();

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("TrustAuthority"));
}

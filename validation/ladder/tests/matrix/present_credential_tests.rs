// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, PresentCredential (§11): a newcomer new, a member, or
// the member some situations revoke; its keys none, one, a scheme repeated; in
// epoch 1 or one never held; under either root; with evidence of every kind, in
// every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_present_credential_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let mut commands: Vec<Value> = Vec::new();
    for newcomer in [4, 1, 2] {
        for schemes in [&[][..], &[1], &[1, 1]] {
            for epoch in [1, 9] {
                for root in ["Authority", "Chain"] {
                    for signers in Situations::evidence() {
                        commands.push(Signing::signed(
                            json!({"PresentCredential": {
                                "newcomer": MatrixWords::number(newcomer),
                                "keys": MatrixWords::keys(newcomer, schemes),
                                "epoch": MatrixWords::number(epoch),
                                "warrant": MatrixWords::warrant(root),
                            }}),
                            &signers,
                        ));
                    }
                }
            }
        }
    }

    for root in ["Authority", "Chain"] {
        for (rule, signers) in Situations::ruled() {
            commands.push(Signing::signed(
                json!({"PresentCredential": {
                    "newcomer": "4", "keys": MatrixWords::keys(4, &[1]), "epoch": "1",
                    "warrant": MatrixWords::warrant_under(root, &rule),
                }}),
                &signers,
            ));
        }
    }

    for root in ["Authority", "Chain"] {
        let template = json!({"PresentCredential": {
            "newcomer": "4", "keys": MatrixWords::keys(4, &[1]), "epoch": "1", "warrant": MatrixWords::warrant(root),
        }});
        let statement = Signing::statement(&template);
        for evidence in Situations::shaped(&statement) {
            commands.push(Signing::evidenced(template.clone(), evidence));
        }
    }

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("PresentCredential"));
}

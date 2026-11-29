// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, CertifyEpoch (§10): epochs 0 to 3, members none, one,
// a member repeated, a scheme repeated, a pair with the member some situations
// revoke, under either root, with evidence of every kind, bringing no group
// key, the one a transcript holds or another, and signed over the epoch's set
// with the transcript's key while bringing none, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_certify_epoch_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let member_sets = [
        MatrixWords::members(&[]),
        MatrixWords::members(&[3]),
        MatrixWords::members(&[3, 3]),
        json!([MatrixWords::holder(3, &[1, 1])]),
        MatrixWords::members(&[1, 2]),
    ];
    let mut commands: Vec<Value> = Vec::new();
    for epoch in 0..=3 {
        for members in &member_sets {
            for root in ["Authority", "Chain"] {
                for signers in Situations::evidence() {
                    commands.push(Signing::signed(
                        json!({"CertifyEpoch": {
                            "epoch": MatrixWords::number(epoch), "members": members, "warrant": MatrixWords::warrant(root),
                        }}),
                        &signers,
                    ));
                }
            }
        }
    }

    for epoch in 1..=2 {
        for root in ["Authority", "Chain"] {
            for (rule, signers) in Situations::ruled() {
                commands.push(Signing::signed(
                    json!({"CertifyEpoch": {
                        "epoch": MatrixWords::number(epoch), "members": MatrixWords::members(&[3]),
                        "warrant": MatrixWords::warrant_under(root, &rule),
                    }}),
                    &signers,
                ));
            }
        }
    }

    for epoch in 1..=2 {
        for root in ["Authority", "Chain"] {
            for group_key in [
                None,
                Some(MatrixWords::group_key(1)),
                Some(MatrixWords::group_key(2)),
            ] {
                let mut template = json!({"CertifyEpoch": {
                    "epoch": MatrixWords::number(epoch), "members": MatrixWords::members(&[3]),
                    "warrant": MatrixWords::warrant(root),
                }});
                if let Some(key) = group_key {
                    template["CertifyEpoch"]["group_key"] = key;
                }
                let statement = Signing::statement(&template);
                for evidence in Situations::shaped(&statement) {
                    commands.push(Signing::evidenced(template.clone(), evidence));
                }
            }
        }
    }

    for root in ["Authority", "Chain"] {
        let mut template = json!({"CertifyEpoch": {
            "epoch": "2", "members": MatrixWords::members(&[3]), "group_key": MatrixWords::group_key(1),
            "warrant": MatrixWords::warrant(root),
        }});
        let statement = Signing::statement(&template);
        template["CertifyEpoch"]
            .as_object_mut()
            .expect("a payload")
            .remove("group_key");
        for signers in Situations::evidence() {
            commands.push(Signing::signed_over(template.clone(), &signers, &statement));
        }
    }

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("CertifyEpoch"));
}

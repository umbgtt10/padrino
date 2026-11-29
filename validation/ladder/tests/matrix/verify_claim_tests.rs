// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, VerifyClaim (§13): a claim in epoch 1, in epoch 2, and
// in an epoch never held, with evidence of every kind, with no slot and in slot
// 9, and under every rule, in every situation.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_verify_claim_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let claim = |epoch: u64, rule: &Value, signers: &[(u64, u64, bool)], slot: Option<&str>| {
        let mut claim = json!({"kind": "7", "digest": "abcd"});
        if let Some(slot) = slot {
            claim["slot"] = json!(slot);
        }
        Signing::signed(
            json!({"VerifyClaim": {
                "epoch": MatrixWords::number(epoch), "claim": claim,
                "rule": rule, "evidence": {"Individual": {"signatures": []}},
            }}),
            signers,
        )
    };
    let mut commands: Vec<Value> = Vec::new();
    for epoch in [1, 2, 9] {
        for signers in Situations::evidence() {
            for slot in [None, Some("9")] {
                commands.push(claim(epoch, &json!({"AnyMember": {}}), &signers, slot));
            }
        }
        for (rule, signers) in Situations::ruled() {
            commands.push(claim(epoch, &rule, &signers, None));
        }
        for rule in [
            json!({"AnyMember": {}}),
            json!({"AtLeast": {"signers": "3"}}),
            json!({"Named": {"signer": "1"}}),
        ] {
            let template = claim(epoch, &rule, &[], None);
            let statement = Signing::statement(&template);
            for evidence in Situations::shaped(&statement) {
                commands.push(Signing::evidenced(template.clone(), evidence));
            }
        }
    }

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("VerifyClaim"));
}

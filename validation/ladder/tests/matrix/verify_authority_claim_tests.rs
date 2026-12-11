// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, VerifyAuthorityClaim (§13): a claim on the authorities'
// word, with evidence of every kind and under every rule, and authority 7's own
// -- genuine, forged, in a scheme not injected and in one it holds no key in,
// short of a quorum, other than the one named, aggregated -- in every
// situation: authority 7 trusted in some, members 1 and 2 an epoch's in others.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_verify_authority_claim_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let claim = |rule: &Value, signers: &[(u64, u64, bool)]| {
        Signing::signed(
            json!({"VerifyAuthorityClaim": {
                "claim": {"kind": "7", "digest": "abcd"},
                "rule": rule, "evidence": {"Individual": {"signatures": []}},
            }}),
            signers,
        )
    };
    let mut commands: Vec<Value> = Vec::new();
    for signers in Situations::evidence() {
        commands.push(claim(&json!({"AnyMember": {}}), &signers));
    }
    for (rule, signers) in Situations::ruled() {
        commands.push(claim(&rule, &signers));
    }
    for signers in [vec![(7, 1, false)], vec![(7, 3, true)], vec![(7, 2, true)]] {
        commands.push(claim(&json!({"AnyMember": {}}), &signers));
    }
    for rule in [
        json!({"AtLeast": {"signers": "2"}}),
        json!({"Named": {"signer": "8"}}),
        json!({"Named": {"signer": "7"}}),
    ] {
        commands.push(claim(&rule, &[(7, 1, true)]));
    }
    for rule in [
        json!({"AnyMember": {}}),
        json!({"AtLeast": {"signers": "3"}}),
        json!({"Named": {"signer": "7"}}),
    ] {
        let template = claim(&rule, &[]);
        let statement = Signing::statement(&template);
        for evidence in Situations::shaped(&statement).into_iter().chain([
            MatrixWords::aggregate(1, &[7], true, &statement),
            MatrixWords::aggregate(1, &[7], false, &statement),
        ]) {
            commands.push(Signing::evidenced(template.clone(), evidence));
        }
    }

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("VerifyAuthorityClaim"));
}

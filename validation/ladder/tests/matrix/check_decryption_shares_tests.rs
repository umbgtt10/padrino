// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix, CheckDecryptionShares (§13): in an epoch held and one
// not, no shares, one, two genuine in either order, a member twice, a
// stranger's, and a forged one, in every situation -- those with a group key in
// a scheme injected, in one its members hold no key in, and in one not
// injected among them.

use crate::support::matrix_run::MatrixRun;
use crate::support::matrix_words::MatrixWords;
use crate::support::situations::Situations;
use serde_json::Value;
use serde_json::json;

#[test]
fn process_of_check_decryption_shares_in_every_situation_agrees_and_decides_every_row() {
    // Arrange
    let ciphertext = [0xc1, 0xc2];
    let share = |signer: u64, genuine: bool| MatrixWords::share(signer, 1, genuine, &ciphertext);
    let mut commands: Vec<Value> = Vec::new();
    for epoch in [1, 9] {
        for shares in [
            vec![],
            vec![share(1, true)],
            vec![share(1, true), share(2, true)],
            vec![share(2, true), share(1, true)],
            vec![share(1, true), share(1, true)],
            vec![share(9, true), share(1, true)],
            vec![share(1, true), share(2, false)],
        ] {
            commands.push(json!({"CheckDecryptionShares": {
                "epoch": MatrixWords::number(epoch), "ciphertext": MatrixWords::bytes(&ciphertext), "shares": shares,
            }}));
        }
    }

    // Act
    let run = MatrixRun::of(&Situations::all(), &commands);

    // Assert
    assert!(run.departures().is_empty(), "{:#?}", run.departures());
    assert_eq!(*run.rows(), MatrixRun::rows_of("CheckDecryptionShares"));
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_core_validation::cluster_invariants::ClusterInvariants;
use padrino_core_validation::holding::Holding;
use padrino_core_validation::violation::Violation;

fn held(node: u64, epoch: u64, members: &[u64]) -> Holding {
    Holding {
        node,
        incarnation: 1,
        epoch,
        members: members.to_vec(),
    }
}

#[test]
fn check_of_a_forged_set_held_finds_it() {
    // Arrange
    let holdings = [held(1, 2, &[2, 3, 4]), held(2, 3, &[9])];

    // Act
    let violation = ClusterInvariants::check(&holdings);

    // Assert
    assert_eq!(
        violation,
        Some(Violation::ForgedSetHeld {
            holding: held(2, 3, &[9])
        })
    );
}

#[test]
fn check_of_holdings_of_the_chain_s_sets_finds_nothing() {
    // Arrange
    let holdings = [
        held(1, 1, &[1, 2, 3]),
        held(2, 1, &[1, 2, 3]),
        held(1, 2, &[2, 3, 4]),
        held(2, 2, &[2, 3, 4]),
    ];

    // Act
    let violation = ClusterInvariants::check(&holdings);

    // Assert
    assert_eq!(violation, None);
}

#[test]
fn check_of_two_sets_held_for_one_epoch_finds_them_before_any_forgery() {
    // Arrange
    let holdings = [held(1, 2, &[9]), held(2, 2, &[2, 3, 4])];

    // Act
    let violation = ClusterInvariants::check(&holdings);

    // Assert
    assert_eq!(
        violation,
        Some(Violation::DisagreeingSets {
            first: held(1, 2, &[9]),
            second: held(2, 2, &[2, 3, 4])
        })
    );
}

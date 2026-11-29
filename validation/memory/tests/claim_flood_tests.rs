// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, the verified claims' book: claims held one after another
// under a retention, measured by a counting allocator -- the book holding no
// more after a hundred claims than after ten, its retention reached, and
// nothing once the instance is gone.

use crate::support::installed::ALLOCATOR;
use padrino_memory::claim_flood::ClaimFlood;

#[test]
fn run_of_a_claim_flood_holds_no_more_after_a_hundred_claims_than_after_ten() {
    // Arrange
    let flood = ClaimFlood::new(&ALLOCATOR, 4);

    // Act
    let profiles = [flood.run(10), flood.run(100)];

    // Assert
    let [ten, hundred] = profiles;
    assert!(
        ten.held_after_all > ten.founded,
        "the counter never moved: {ten:?}"
    );
    assert_eq!(
        hundred.held_after_all, ten.held_after_all,
        "{hundred:?}, {ten:?}"
    );
}

#[test]
fn run_of_a_claim_flood_leaves_nothing_once_the_instance_is_gone() {
    // Arrange
    let flood = ClaimFlood::new(&ALLOCATOR, 4);

    // Act
    let profile = flood.run(100);

    // Assert
    assert_eq!(profile.after_drop, 0, "{profile:?}");
}

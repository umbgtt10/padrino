// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier: a chain of epochs certified one after another on one
// instance, measured by a counting allocator where it sees every layout -- the
// books holding what their records need, more for a longer chain, nothing for
// the refusals and queries met between the certifications, and nothing once
// the instance is gone.

use crate::support::installed::ALLOCATOR;
use padrino_memory::chain_growth::ChainGrowth;

const EPOCHS: u64 = 40;

#[test]
fn run_of_a_chain_leaves_nothing_once_the_instance_is_gone() {
    // Arrange
    let growth = ChainGrowth::new(&ALLOCATOR, true);

    // Act
    let profile = growth.run(EPOCHS);

    // Assert
    assert_eq!(profile.after_drop, 0, "{profile:?}");
}

#[test]
fn run_of_a_longer_chain_holds_more_for_its_records() {
    // Arrange
    let growth = ChainGrowth::new(&ALLOCATOR, false);

    // Act
    let profiles = [growth.run(2), growth.run(EPOCHS)];

    // Assert
    let [short, long] = profiles;
    assert!(
        short.held_after_all > short.founded,
        "the counter never moved: {short:?}"
    );
    assert!(
        long.held_after_all > short.held_after_all,
        "{long:?}, {short:?}"
    );
}

#[test]
fn run_with_refusals_and_queries_between_the_certifications_holds_what_they_alone_hold() {
    // Arrange
    let quiet = ChainGrowth::new(&ALLOCATOR, false);
    let busy = ChainGrowth::new(&ALLOCATOR, true);

    // Act
    let profiles = [quiet.run(EPOCHS), busy.run(EPOCHS)];

    // Assert
    let [quiet, busy] = profiles;
    assert_eq!(
        busy.held_after_all, quiet.held_after_all,
        "{busy:?}, {quiet:?}"
    );
}

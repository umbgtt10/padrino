// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier: a chain of epochs certified one after another on one
// instance, measured by a counting allocator where it sees every layout -- the
// books holding what their records need, more for a longer chain unless the
// epochs are bounded, nothing for
// the refusals and queries met between the certifications, and nothing once
// the instance is gone.

use crate::support::installed::ALLOCATOR;
use padrino_memory::chain_growth::ChainGrowth;

const EPOCHS: u64 = 40;

#[test]
fn run_of_a_chain_leaves_nothing_once_the_instance_is_gone() {
    // Arrange
    let growth = ChainGrowth::new(&ALLOCATOR, true, None);

    // Act
    let profile = growth.run(EPOCHS);

    // Assert
    assert_eq!(profile.after_drop, 0, "{profile:?}");
}

#[test]
fn run_of_a_longer_chain_holds_more_for_its_records() {
    // Arrange
    let growth = ChainGrowth::new(&ALLOCATOR, false, None);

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
fn run_of_a_longer_chain_under_an_epochs_bound_holds_what_a_short_one_holds() {
    // Arrange
    let growth = ChainGrowth::new(&ALLOCATOR, false, Some(2));

    // Act
    let profiles = [growth.run(4), growth.run(EPOCHS)];

    // Assert
    let [short, long] = profiles;
    assert_eq!(
        long.held_after_all, short.held_after_all,
        "{long:?}, {short:?}"
    );
}

#[test]
fn run_with_refusals_and_queries_between_the_certifications_holds_what_they_alone_hold() {
    // Arrange
    let quiet = ChainGrowth::new(&ALLOCATOR, false, None);
    let busy = ChainGrowth::new(&ALLOCATOR, true, None);

    // Act
    let profiles = [quiet.run(EPOCHS), busy.run(EPOCHS)];

    // Assert
    let [quiet, busy] = profiles;
    assert_eq!(
        busy.held_after_all, quiet.held_after_all,
        "{busy:?}, {quiet:?}"
    );
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_core_validation::seeded_random::SeededRandom;

#[test]
fn below_of_a_bound_draws_beneath_it() {
    // Arrange
    let mut random = SeededRandom::new(7);

    // Act
    let draws: Vec<u64> = (0..100).map(|_| random.below(3)).collect();

    // Assert
    assert!(draws.iter().all(|draw| *draw < 3));
    assert!([0, 1, 2].iter().all(|value| draws.contains(value)));
}

#[test]
fn chance_of_none_never_happens_and_of_all_always_does() {
    // Arrange
    let mut random = SeededRandom::new(7);

    // Act
    let happened: Vec<[bool; 2]> = (0..100)
        .map(|_| [random.chance(0), random.chance(100)])
        .collect();

    // Assert
    assert!(happened.iter().all(|pair| *pair == [false, true]));
}

#[test]
fn draw_from_one_seed_draws_alike_every_time() {
    // Arrange
    let (mut first, mut second) = (SeededRandom::new(11), SeededRandom::new(11));

    // Act
    let draws = [[first.draw(), first.draw()], [second.draw(), second.draw()]];

    // Assert
    assert_eq!(draws[0], draws[1]);
    assert_ne!(draws[0][0], draws[0][1]);
}

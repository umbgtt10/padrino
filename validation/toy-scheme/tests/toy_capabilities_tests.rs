// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_toy_scheme::toy_capabilities::ToyCapabilities;

#[test]
fn singles_and_batches_inject_the_toy_scheme_both_ways_for_each_scheme() {
    // Arrange & Act
    let capabilities = ToyCapabilities::singles_and_batches(&[1, 2]);

    // Assert
    let singles: Vec<u64> = capabilities
        .singles
        .iter()
        .map(|single| single.scheme())
        .collect();
    let batches: Vec<u64> = capabilities
        .batches
        .iter()
        .map(|batches| batches.scheme())
        .collect();
    let aggregates: Vec<u64> = capabilities
        .aggregates
        .iter()
        .map(|aggregates| aggregates.scheme())
        .collect();
    let thresholds: Vec<u64> = capabilities
        .thresholds
        .iter()
        .map(|thresholds| thresholds.scheme())
        .collect();
    let generations: Vec<u64> = capabilities
        .generations
        .iter()
        .map(|generations| generations.scheme())
        .collect();
    let decryptions: Vec<u64> = capabilities
        .decryptions
        .iter()
        .map(|decryptions| decryptions.scheme())
        .collect();
    assert_eq!(
        [
            singles,
            batches,
            aggregates,
            thresholds,
            generations,
            decryptions
        ],
        [
            vec![1, 2],
            vec![1, 2],
            vec![1, 2],
            vec![1, 2],
            vec![1, 2],
            vec![1, 2]
        ]
    );
}

#[test]
fn singles_inject_the_toy_scheme_one_signature_at_a_time_for_each_scheme() {
    // Arrange & Act
    let capabilities = ToyCapabilities::singles(&[1, 2]);

    // Assert
    let schemes: Vec<u64> = capabilities
        .singles
        .iter()
        .map(|single| single.scheme())
        .collect();
    let thresholds: Vec<u64> = capabilities
        .thresholds
        .iter()
        .map(|thresholds| thresholds.scheme())
        .collect();
    assert_eq!([schemes, thresholds], [vec![1, 2], vec![1, 2]]);
    assert!(capabilities.batches.is_empty());
}

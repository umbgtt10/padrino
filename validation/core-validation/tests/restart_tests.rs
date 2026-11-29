// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_core_validation::cluster_invariants::ClusterInvariants;
use padrino_core_validation::cluster_setup::ClusterSetup;
use padrino_core_validation::cluster_simulation::ClusterSimulation;
use padrino_core_validation::fault_policy::FaultPolicy;

#[test]
fn run_with_nodes_restarting_fresh_agrees_across_incarnations_and_completes() {
    // Arrange
    let faults = FaultPolicy {
        loss: 20,
        duplication: 20,
        crash: 8,
    };

    // Act
    let runs: Vec<(u64, _)> = (0..64)
        .map(|seed| {
            let setup = ClusterSetup {
                nodes: 4,
                epochs: 6,
                quorum: 1,
                rounds: 3,
                faults,
                seed,
            };
            (seed, ClusterSimulation::new(setup).run())
        })
        .collect();

    // Assert
    let restarted = runs
        .iter()
        .flat_map(|(_, run)| &run.holdings)
        .any(|holding| holding.incarnation > 1);
    assert!(restarted);
    for (seed, run) in runs {
        assert_eq!(ClusterInvariants::check(&run.holdings), None, "seed {seed}");
        assert_eq!(run.latest, [Some(6); 4], "seed {seed}");
    }
}

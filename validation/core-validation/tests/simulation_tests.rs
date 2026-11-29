// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_core_validation::cluster_invariants::ClusterInvariants;
use padrino_core_validation::cluster_setup::ClusterSetup;
use padrino_core_validation::cluster_simulation::ClusterSimulation;
use padrino_core_validation::fault_policy::FaultPolicy;

fn setup(seed: u64, faults: FaultPolicy) -> ClusterSetup {
    ClusterSetup {
        nodes: 4,
        epochs: 6,
        quorum: 1,
        rounds: 3,
        faults,
        seed,
    }
}

#[test]
fn run_from_one_seed_runs_alike_every_time() {
    // Arrange
    let faults = FaultPolicy {
        loss: 40,
        duplication: 30,
        crash: 10,
    };

    // Act
    let runs = [
        ClusterSimulation::new(setup(5, faults)).run(),
        ClusterSimulation::new(setup(5, faults)).run(),
    ];

    // Assert
    assert_eq!(runs[0], runs[1]);
    assert!(!runs[0].holdings.is_empty());
}

#[test]
fn run_of_a_chain_certified_by_quorums_agrees_holds_no_forgery_and_completes() {
    // Arrange
    let faults = FaultPolicy {
        loss: 30,
        duplication: 20,
        crash: 5,
    };

    // Act
    let runs: Vec<(u64, _)> = (0..32)
        .map(|seed| {
            let setup = ClusterSetup {
                quorum: 3,
                ..setup(seed, faults)
            };
            (seed, ClusterSimulation::new(setup).run())
        })
        .collect();

    // Assert
    for (seed, run) in runs {
        assert_eq!(ClusterInvariants::check(&run.holdings), None, "seed {seed}");
        assert_eq!(run.latest, [Some(6); 4], "seed {seed}");
    }
}

#[test]
fn run_of_a_clean_transport_brings_every_node_to_the_chain_s_end() {
    // Arrange
    let mut simulation = ClusterSimulation::new(setup(1, FaultPolicy::default()));

    // Act
    let run = simulation.run();

    // Assert
    assert_eq!(run.latest, [Some(6); 4]);
    assert_eq!(ClusterInvariants::check(&run.holdings), None);
}

#[test]
fn run_of_a_lossy_duplicating_transport_agrees_holds_no_forgery_and_completes() {
    // Arrange
    let faults = FaultPolicy {
        loss: 40,
        duplication: 30,
        crash: 0,
    };

    // Act
    let runs: Vec<(u64, _)> = (0..64)
        .map(|seed| (seed, ClusterSimulation::new(setup(seed, faults)).run()))
        .collect();

    // Assert
    for (seed, run) in runs {
        assert_eq!(ClusterInvariants::check(&run.holdings), None, "seed {seed}");
        assert_eq!(run.latest, [Some(6); 4], "seed {seed}");
    }
}

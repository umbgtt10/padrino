// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::command::Command;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::output::Output;
use padrino::padrino::Padrino;
use padrino_core_validation::chain::Chain;
use padrino_core_validation::chain_link::ChainLink;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;

fn certify(link: &ChainLink) -> Command {
    Command::CertifyEpoch {
        epoch: link.epoch,
        members: link.members.clone(),
        group_key: None,
        warrant: link.warrant.clone(),
    }
}

fn node() -> Padrino {
    Padrino::new(
        Origin::Fresh(Fresh {
            instance: InstanceId {
                node: 1,
                incarnation: 1,
            },
            retention: None,
            admissions_bound: None,
            ascending_epochs: false,
            epochs_bound: None,
        }),
        ToyCapabilities::singles(&[1]),
        Box::new(NoOpObserver),
    )
}

#[test]
fn links_honest_in_order_certify_every_epoch_and_forged_ones_none() {
    // Arrange
    let chain = Chain::new(4, 1);
    let mut padrino = node();
    let founded = padrino.process(chain.founding()).output;

    // Act
    let outputs: Vec<(bool, Output)> = chain
        .links()
        .iter()
        .map(|link| (link.honest, padrino.process(certify(link)).output))
        .collect();

    // Assert
    assert_eq!(founded, Output::EpochFounded);
    assert!(
        outputs
            .iter()
            .all(|(honest, output)| *honest == (*output == Output::EpochCertified))
    );
}

#[test]
fn links_of_a_chain_are_one_honest_and_two_forged_for_each_epoch_after_the_first() {
    // Arrange
    let chain = Chain::new(4, 1);

    // Act
    let links = chain.links();

    // Assert
    let epochs: Vec<(u64, bool)> = links.iter().map(|link| (link.epoch, link.honest)).collect();
    assert_eq!(
        epochs,
        [
            (2, true),
            (2, false),
            (2, false),
            (3, true),
            (3, false),
            (3, false),
            (4, true),
            (4, false),
            (4, false),
        ]
    );
}

#[test]
fn links_of_a_chain_certified_by_a_quorum_hold_its_epochs_and_never_a_forgery() {
    // Arrange
    let chain = Chain::new(4, 2);
    let mut padrino = node();
    let _ = padrino.process(chain.founding());

    // Act
    let outputs: Vec<(u64, bool, Output)> = chain
        .links()
        .iter()
        .map(|link| {
            (
                link.epoch,
                link.honest,
                padrino.process(certify(link)).output,
            )
        })
        .collect();

    // Assert
    let honest: Vec<u64> = outputs
        .iter()
        .filter(|(_, honest, _)| *honest)
        .map(|(epoch, _, _)| *epoch)
        .collect();
    assert_eq!(honest, [2, 3, 4]);
    assert_eq!(outputs.len(), 12);
    assert!(
        outputs
            .iter()
            .all(|(_, honest, output)| *honest == (*output == Output::EpochCertified))
    );
}

#[test]
fn members_of_an_epoch_are_it_and_the_two_after_it() {
    // Arrange & Act
    let members = [Chain::members_of(1), Chain::members_of(4)];

    // Assert
    assert_eq!(members, [vec![1, 2, 3], vec![4, 5, 6]]);
}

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
        }),
        ToyCapabilities::singles(&[1]),
        Box::new(NoOpObserver),
    )
}

#[test]
fn links_honest_in_order_certify_every_epoch_and_forged_ones_none() {
    // Arrange
    let chain = Chain::new(4);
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
    let chain = Chain::new(4);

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
fn members_of_an_epoch_are_it_and_the_two_after_it() {
    // Arrange & Act
    let members = [Chain::members_of(1), Chain::members_of(4)];

    // Assert
    assert_eq!(members, [vec![1, 2, 3], vec![4, 5, 6]]);
}

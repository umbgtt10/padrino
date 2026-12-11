// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;
use padrino::command::Command;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::output::Output;
use padrino::padrino::Padrino;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;

use crate::chain::Chain;
use crate::chain_link::ChainLink;
use crate::cluster_run::ClusterRun;
use crate::cluster_setup::ClusterSetup;
use crate::holding::Holding;
use crate::seeded_random::SeededRandom;

// One chain fed to every node of a cluster, the way a protocol would drive its
// books: each node founds the chain's first epoch, then in every round every
// link -- honest and forged -- is sent to every node over the faulty transport,
// lost, duplicated and reordered; a node that crashes restarts fresh under its
// next incarnation and founds the first epoch again, what it held lost. A last
// clean round sends each link once, in the chain's order, as a network healed
// would.
pub struct ClusterSimulation {
    setup: ClusterSetup,
    random: SeededRandom,
    links: Vec<ChainLink>,
    nodes: Vec<(u64, Padrino)>,
    holdings: Vec<Holding>,
}

impl ClusterSimulation {
    #[must_use]
    pub fn new(setup: ClusterSetup) -> Self {
        Self {
            setup,
            random: SeededRandom::new(setup.seed),
            links: Chain::new(setup.epochs, setup.quorum).links(),
            nodes: Vec::new(),
            holdings: Vec::new(),
        }
    }

    pub fn run(&mut self) -> ClusterRun {
        for node in 1..=self.setup.nodes {
            let started = self.started(node, 1);
            self.nodes.push(started);
        }
        for round in 0..=self.setup.rounds {
            let clean = round == self.setup.rounds;
            for Delivery { node, link } in self.deliveries(clean) {
                if !clean && self.random.chance(self.setup.faults.crash) {
                    let incarnation = self.nodes[node].0 + 1;
                    self.nodes[node] = self.started(node as u64 + 1, incarnation);
                }
                self.deliver(node, link);
            }
        }
        ClusterRun {
            holdings: self.holdings.clone(),
            latest: self
                .nodes
                .iter_mut()
                .map(
                    |(_, padrino)| match padrino.process(Command::ShowBooks).output {
                        Output::BooksShown { checkpoint } => {
                            checkpoint.epochs.last().map(|record| record.epoch)
                        }
                        _ => None,
                    },
                )
                .collect(),
        }
    }

    fn deliver(&mut self, node: usize, link: usize) {
        let link = &self.links[link];
        let (incarnation, padrino) = &mut self.nodes[node];
        let output = padrino
            .process(Command::CertifyEpoch {
                epoch: link.epoch,
                members: link.members.clone(),
                group_key: None,
                warrant: link.warrant.clone(),
            })
            .output;
        if output == Output::EpochCertified {
            self.holdings.push(Holding {
                node: node as u64 + 1,
                incarnation: *incarnation,
                epoch: link.epoch,
                members: link.members.iter().map(|member| member.id).collect(),
            });
        }
    }

    // Every link for every node: in a faulty round some lost, some twice, all
    // shuffled; in the clean one, each once in order.
    fn deliveries(&mut self, clean: bool) -> Vec<Delivery> {
        let mut sent = Vec::new();
        for node in 0..self.nodes.len() {
            for link in 0..self.links.len() {
                if clean {
                    sent.push(Delivery { node, link });
                    continue;
                }
                if self.random.chance(self.setup.faults.loss) {
                    continue;
                }
                sent.push(Delivery { node, link });
                if self.random.chance(self.setup.faults.duplication) {
                    sent.push(Delivery { node, link });
                }
            }
        }
        if !clean {
            for at in (1..sent.len()).rev() {
                let other = self.random.below(at as u64 + 1) as usize;
                sent.swap(at, other);
            }
        }
        sent
    }

    // A node fresh under the incarnation given, its chain's first epoch founded.
    fn started(&mut self, node: u64, incarnation: u64) -> (u64, Padrino) {
        let mut padrino = Padrino::new(
            Origin::Fresh(Fresh {
                instance: InstanceId { node, incarnation },
                retention: None,
                admissions_bound: None,
                ascending_epochs: false,
                epochs_bound: None,
            }),
            ToyCapabilities::singles(&[1]),
            Box::new(NoOpObserver),
        );
        if padrino
            .process(Chain::new(self.setup.epochs, self.setup.quorum).founding())
            .output
            == Output::EpochFounded
        {
            self.holdings.push(Holding {
                node,
                incarnation,
                epoch: 1,
                members: Chain::members_of(1),
            });
        }
        (incarnation, padrino)
    }
}

// A link in flight to a node: the node's place among the cluster's, and the
// link's in the chain's.
struct Delivery {
    pub node: usize,
    pub link: usize,
}

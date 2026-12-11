// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::command::Command;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::padrino::Padrino;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::signature::Signature;
use padrino::warrants::warrant::Warrant;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;

use crate::allocation_counter::AllocationCounter;
use crate::memory_profile::MemoryProfile;

// Forged credentials presented one after another on one instance keeping its
// admissions under a bound: epoch 1 founded with member 1, then each
// credential -- its own newcomer, holding a key of 32 bytes -- presented under
// the chain on a signature of member 1's that is forged, so it is refused and
// recorded. Each command is built only when it is given. The counter runs from
// before the instance is created.
pub struct CredentialFlood<'a> {
    counter: &'a dyn AllocationCounter,
    admissions_bound: u64,
}

impl<'a> CredentialFlood<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, admissions_bound: u64) -> Self {
        Self {
            counter,
            admissions_bound,
        }
    }

    pub fn run(&self, credentials: u64) -> MemoryProfile {
        self.counter.start();
        let mut padrino = Padrino::new(
            Origin::Fresh(Fresh {
                instance: InstanceId {
                    node: 1,
                    incarnation: 1,
                },
                retention: None,
                admissions_bound: Some(self.admissions_bound),
                ascending_epochs: false,
                epochs_bound: None,
            }),
            ToyCapabilities::singles(&[1]),
            Box::new(NoOpObserver),
        );
        let _ = padrino.process(Command::FoundEpoch {
            epoch: 1,
            members: vec![Member {
                id: 1,
                keys: vec![Key {
                    scheme: 1,
                    bytes: vec![0x01, 0x01],
                }],
            }],
            group_key: None,
        });
        let founded = self.counter.live();
        for newcomer in 2..credentials + 2 {
            let _ = padrino.process(Command::PresentCredential {
                newcomer,
                keys: vec![Key {
                    scheme: 1,
                    bytes: newcomer.to_be_bytes().repeat(4),
                }],
                epoch: 1,
                warrant: Warrant {
                    root: Root::Chain,
                    rule: Rule::AnyMember,
                    evidence: Evidence::Individual {
                        signatures: vec![Signature {
                            signer: 1,
                            scheme: 1,
                            bytes: newcomer.to_be_bytes().to_vec(),
                        }],
                    },
                },
            });
        }
        let held_after_all = self.counter.live();
        drop(padrino);
        let after_drop = self.counter.live();
        self.counter.stop();
        MemoryProfile {
            founded,
            held_after_all,
            after_drop,
        }
    }
}

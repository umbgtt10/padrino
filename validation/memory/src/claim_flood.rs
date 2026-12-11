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
use padrino::verification::statement::Statement;
use padrino::warrants::claim::Claim;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::rule::Rule;
use padrino::warrants::signature::Signature;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;
use padrino_toy_scheme::toy_scheme::ToyScheme;

use crate::allocation_counter::AllocationCounter;
use crate::memory_profile::MemoryProfile;

// Claims held one after another on one instance keeping them under a
// retention: epoch 1 founded with member 1, then each claim -- its own digest of
// 32 bytes, in its own slot -- held on member 1's signature. Each command is
// built only when it is given. The counter runs from before the instance is
// created.
pub struct ClaimFlood<'a> {
    counter: &'a dyn AllocationCounter,
    retention: u64,
}

impl<'a> ClaimFlood<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, retention: u64) -> Self {
        Self { counter, retention }
    }

    pub fn run(&self, claims: u64) -> MemoryProfile {
        self.counter.start();
        let mut padrino = Padrino::new(
            Origin::Fresh(Fresh {
                instance: InstanceId {
                    node: 1,
                    incarnation: 1,
                },
                retention: Some(self.retention),
                admissions_bound: None,
                ascending_epochs: false,
                epochs_bound: None,
            }),
            ToyCapabilities::singles(&[1]),
            Box::new(NoOpObserver),
        );
        let key = vec![0x01, 0x01];
        let _ = padrino.process(Command::FoundEpoch {
            epoch: 1,
            members: vec![Member {
                id: 1,
                keys: vec![Key {
                    scheme: 1,
                    bytes: key.clone(),
                }],
            }],
            group_key: None,
        });
        let founded = self.counter.live();
        for slot in 0..claims {
            let claim = Claim {
                kind: 7,
                digest: slot.to_be_bytes().repeat(4),
                slot: Some(slot),
            };
            let bytes = ToyScheme::signature(&key, &Statement::claim(&claim));
            let _ = padrino.process(Command::VerifyClaim {
                epoch: 1,
                claim,
                rule: Rule::AnyMember,
                evidence: Evidence::Individual {
                    signatures: vec![Signature {
                        signer: 1,
                        scheme: 1,
                        bytes,
                    }],
                },
            });
        }
        drop(key);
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

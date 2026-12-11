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
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::signature::Signature;
use padrino::warrants::warrant::Warrant;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;
use padrino_toy_scheme::toy_scheme::ToyScheme;

use crate::allocation_counter::AllocationCounter;
use crate::memory_profile::MemoryProfile;

// A chain grown on one instance: epoch 1 founded with members 1, 2 and 3, then
// each epoch e after it certified under the chain by member e - 1 of the epoch
// before, its members e, e + 1 and e + 2 -- and, when busy, each certification
// followed by what changes nothing: a forgery of the next epoch, the same
// certification again, a claim held, both queries, and a credential in an
// epoch not held. Under an epochs bound, the instance holds that many epochs
// at most. Each command is built only when it is given, so what the counter
// shows between two calls is what the instance holds. The counter runs from
// before the instance is created.
pub struct ChainGrowth<'a> {
    counter: &'a dyn AllocationCounter,
    busy: bool,
    epochs_bound: Option<u64>,
}

impl<'a> ChainGrowth<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, busy: bool, epochs_bound: Option<u64>) -> Self {
        Self {
            counter,
            busy,
            epochs_bound,
        }
    }

    pub fn run(&self, epochs: u64) -> MemoryProfile {
        self.counter.start();
        let mut padrino = Padrino::new(
            Origin::Fresh(Fresh {
                instance: InstanceId {
                    node: 1,
                    incarnation: 1,
                },
                retention: None,
                admissions_bound: None,
                ascending_epochs: false,
                epochs_bound: self.epochs_bound,
            }),
            ToyCapabilities::singles(&[1]),
            Box::new(NoOpObserver),
        );
        let _ = padrino.process(Command::FoundEpoch {
            epoch: 1,
            members: Self::members_of(1),
            group_key: None,
        });
        let founded = self.counter.live();
        for epoch in 2..=epochs {
            let _ = padrino.process(Self::certification(epoch, true));
            if self.busy {
                let _ = padrino.process(Self::certification(epoch + 1, false));
                let _ = padrino.process(Self::certification(epoch, true));
                let _ = padrino.process(Self::claim(epoch));
                let _ = padrino.process(Command::ShowEpoch { epoch });
                let _ = padrino.process(Command::ShowBooks);
                let _ = padrino.process(Self::credential(epoch + 7));
            }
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

    // The chain's certification of an epoch, signed by member epoch - 1:
    // genuinely, or with bytes no key made.
    fn certification(epoch: u64, genuine: bool) -> Command {
        let members = Self::members_of(epoch);
        let statement = Statement::epoch_set(epoch, &members, None);
        Command::CertifyEpoch {
            epoch,
            members,
            group_key: None,
            warrant: Warrant {
                root: Root::Chain,
                rule: Rule::AnyMember,
                evidence: Self::signed(epoch - 1, &statement, genuine),
            },
        }
    }

    // A claim held in the epoch, signed by its lowest member.
    fn claim(epoch: u64) -> Command {
        let claim = Claim {
            kind: 7,
            digest: vec![0xab; 32],
            slot: None,
        };
        let statement = Statement::claim(&claim);
        Command::VerifyClaim {
            epoch,
            claim,
            rule: Rule::AnyMember,
            evidence: Self::signed(epoch, &statement, true),
        }
    }

    // A credential presented in an epoch not held: rejected, never recorded.
    fn credential(epoch: u64) -> Command {
        Command::PresentCredential {
            newcomer: 99,
            keys: vec![],
            epoch,
            warrant: Warrant {
                root: Root::Chain,
                rule: Rule::AnyMember,
                evidence: Self::signed(1, b"", false),
            },
        }
    }

    fn key_bytes(id: u64) -> Vec<u8> {
        vec![u8::try_from(id % 256).expect("a byte"), 1]
    }

    fn members_of(epoch: u64) -> Vec<Member> {
        (epoch..epoch + 3)
            .map(|id| Member {
                id,
                keys: vec![Key {
                    scheme: 1,
                    bytes: Self::key_bytes(id),
                }],
            })
            .collect()
    }

    fn signed(signer: u64, statement: &[u8], genuine: bool) -> Evidence {
        let bytes = if genuine {
            ToyScheme::signature(&Self::key_bytes(signer), statement)
        } else {
            Vec::new()
        };
        Evidence::Individual {
            signatures: vec![Signature {
                signer,
                scheme: 1,
                bytes,
            }],
        }
    }
}

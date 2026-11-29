// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec;
use alloc::vec::Vec;
use padrino::command::Command;
use padrino::key::Key;
use padrino::member::Member;
use padrino::verification::statement::Statement;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::signature::Signature;
use padrino::warrants::warrant::Warrant;
use padrino_toy_scheme::toy_scheme::ToyScheme;

use crate::chain_link::ChainLink;

const STRANGER: u64 = 99;

// One chain of epochs, as a cluster's operator and members would make it: the
// first founded with members 1, 2 and 3; each after it, epoch e, certified under
// the chain by a genuine signature of member e - 1, the lowest of the epoch
// before, its members e, e + 1 and e + 2 -- each holding one key, in scheme 1,
// its bytes the id and the scheme. Beside each honest link, two forgeries of
// another set: one signed by a stranger, one by the same member with bytes it
// never made.
pub struct Chain {
    epochs: u64,
}

impl Chain {
    #[must_use]
    pub fn new(epochs: u64) -> Self {
        Self { epochs }
    }

    #[must_use]
    pub fn founding(&self) -> Command {
        Command::FoundEpoch {
            epoch: 1,
            members: Self::holders(&Self::members_of(1)),
        }
    }

    #[must_use]
    pub fn links(&self) -> Vec<ChainLink> {
        (2..=self.epochs)
            .flat_map(|epoch| {
                let signer = epoch - 1;
                [
                    Self::link(epoch, &Self::members_of(epoch), signer, true),
                    Self::link(epoch, &[STRANGER], STRANGER, true),
                    Self::link(epoch, &[signer, STRANGER], signer, false),
                ]
            })
            .collect()
    }

    #[must_use]
    pub fn members_of(epoch: u64) -> Vec<u64> {
        vec![epoch, epoch + 1, epoch + 2]
    }

    fn holders(ids: &[u64]) -> Vec<Member> {
        ids.iter()
            .map(|id| Member {
                id: *id,
                keys: vec![Key {
                    scheme: 1,
                    bytes: Self::key_bytes(*id),
                }],
            })
            .collect()
    }

    fn key_bytes(id: u64) -> Vec<u8> {
        vec![u8::try_from(id).expect("a small id"), 1]
    }

    // A certification of the set given, signed by the signer -- genuinely, or
    // with bytes no key made -- and honest when the set is the chain's own.
    fn link(epoch: u64, ids: &[u64], signer: u64, genuine: bool) -> ChainLink {
        let members = Self::holders(ids);
        let bytes = if genuine {
            ToyScheme::signature(
                &Self::key_bytes(signer),
                &Statement::epoch_set(epoch, &members),
            )
        } else {
            Vec::new()
        };
        ChainLink {
            epoch,
            honest: ids == Self::members_of(epoch).as_slice(),
            members,
            warrant: Warrant {
                root: Root::Chain,
                rule: Rule::AnyMember,
                evidence: Evidence::Individual {
                    signatures: vec![Signature {
                        signer,
                        scheme: 1,
                        bytes,
                    }],
                },
            },
        }
    }
}

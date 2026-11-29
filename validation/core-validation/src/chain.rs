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
// the chain by genuine signatures of the lowest `quorum` members of the epoch
// before -- under AtLeast for a quorum above 1, AnyMember otherwise -- its
// members e, e + 1 and e + 2, each holding one key, in scheme 1, its bytes the
// id and the scheme. Beside each honest link, forgeries of another set: one
// signed by a stranger, one by the same members with bytes they never made,
// and, for a quorum above 1, one genuinely signed by a single member, short of
// the quorum.
pub struct Chain {
    epochs: u64,
    quorum: u64,
}

impl Chain {
    #[must_use]
    pub fn new(epochs: u64, quorum: u64) -> Self {
        Self { epochs, quorum }
    }

    #[must_use]
    pub fn founding(&self) -> Command {
        Command::FoundEpoch {
            epoch: 1,
            members: Self::holders(&Self::members_of(1)),
            group_key: None,
        }
    }

    #[must_use]
    pub fn links(&self) -> Vec<ChainLink> {
        (2..=self.epochs)
            .flat_map(|epoch| {
                let sponsors: Vec<u64> = Self::members_of(epoch - 1)
                    .into_iter()
                    .take(usize::try_from(self.quorum).expect("a small quorum"))
                    .collect();
                let mut links = vec![
                    self.link(epoch, &Self::members_of(epoch), &sponsors, true),
                    self.link(epoch, &[STRANGER], &[STRANGER], true),
                    self.link(epoch, &[sponsors[0], STRANGER], &sponsors, false),
                ];
                if self.quorum > 1 {
                    links.push(self.link(epoch, &[sponsors[0], STRANGER], &sponsors[..1], true));
                }
                links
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

    // A certification of the set given, signed by the signers -- genuinely, or
    // with bytes no key made -- under the chain's quorum, and honest when the
    // set is the chain's own.
    fn link(&self, epoch: u64, ids: &[u64], signers: &[u64], genuine: bool) -> ChainLink {
        let members = Self::holders(ids);
        let statement = Statement::epoch_set(epoch, &members, None);
        let signatures = signers
            .iter()
            .map(|signer| Signature {
                signer: *signer,
                scheme: 1,
                bytes: if genuine {
                    ToyScheme::signature(&Self::key_bytes(*signer), &statement)
                } else {
                    Vec::new()
                },
            })
            .collect();
        let rule = if self.quorum > 1 {
            Rule::AtLeast {
                signers: self.quorum,
            }
        } else {
            Rule::AnyMember
        };
        ChainLink {
            epoch,
            honest: ids == Self::members_of(epoch).as_slice(),
            members,
            warrant: Warrant {
                root: Root::Chain,
                rule,
                evidence: Evidence::Individual { signatures },
            },
        }
    }
}

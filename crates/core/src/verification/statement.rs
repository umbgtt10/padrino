// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::key::Key;
use crate::member::Member;
use crate::registry::group_key::GroupKey;
use crate::warrants::claim::Claim;

const PREFIX: &[u8] = b"padrino";
const CLAIM: u8 = 0x01;
const EPOCH_SET: u8 = 0x02;
const CREDENTIAL: u8 = 0x03;

// The bytes a signature covers (§6): the ASCII `padrino`, a byte naming the
// statement, then its parts -- a u64 as eight bytes, most significant first;
// bytes as their number, then themselves; keys by scheme and members by id, each
// list as its number, then each entry's scheme or id followed by the rest of it.
// A claim's slot, when it has one, follows its digest; an epoch's group key,
// its scheme, bytes and threshold, follows its members.
pub struct Statement;

impl Statement {
    #[must_use]
    pub fn claim(claim: &Claim) -> Vec<u8> {
        Self::named(CLAIM)
            .chain(claim.kind.to_be_bytes())
            .chain(Self::counted(&claim.digest))
            .chain(claim.slot.into_iter().flat_map(u64::to_be_bytes))
            .collect()
    }

    #[must_use]
    pub fn credential(epoch: u64, newcomer: u64, keys: &[Key]) -> Vec<u8> {
        Self::named(CREDENTIAL)
            .chain(epoch.to_be_bytes())
            .chain(newcomer.to_be_bytes())
            .chain(Self::keys(keys))
            .collect()
    }

    #[must_use]
    pub fn epoch_set(epoch: u64, members: &[Member], group_key: Option<&GroupKey>) -> Vec<u8> {
        let members = Self::listed(
            members,
            |member| member.id,
            |member| Self::keys(&member.keys),
        );
        let group_key = group_key.into_iter().flat_map(|key| {
            key.scheme
                .to_be_bytes()
                .into_iter()
                .chain(Self::counted(&key.bytes))
                .chain(key.threshold.to_be_bytes())
        });
        Self::named(EPOCH_SET)
            .chain(epoch.to_be_bytes())
            .chain(members)
            .chain(group_key)
            .collect()
    }

    fn counted(bytes: &[u8]) -> impl Iterator<Item = u8> + '_ {
        (bytes.len() as u64)
            .to_be_bytes()
            .into_iter()
            .chain(bytes.iter().copied())
    }

    fn keys(keys: &[Key]) -> Vec<u8> {
        Self::listed(
            keys,
            |key| key.scheme,
            |key| Self::counted(&key.bytes).collect(),
        )
    }

    // Entries in ascending order of their scheme or id: their number, then each
    // one's scheme or id and the rest of it.
    fn listed<T>(entries: &[T], id: impl Fn(&T) -> u64, rest: impl Fn(&T) -> Vec<u8>) -> Vec<u8> {
        let mut sorted: Vec<&T> = entries.iter().collect();
        sorted.sort_by_key(|entry| id(entry));
        (sorted.len() as u64)
            .to_be_bytes()
            .into_iter()
            .chain(
                sorted
                    .into_iter()
                    .flat_map(|entry| id(entry).to_be_bytes().into_iter().chain(rest(entry))),
            )
            .collect()
    }

    fn named(name: u8) -> impl Iterator<Item = u8> {
        PREFIX.iter().copied().chain([name])
    }
}

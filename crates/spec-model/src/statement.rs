// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec;
use alloc::vec::Vec;

use crate::records::key::Key;
use crate::records::member::Member;
use crate::subject::Subject;

// The statements every signature covers (§6): the seven bytes of `padrino`,
// the byte naming the statement, then its parts -- a u64 as eight bytes, the
// most significant first; bytes as their number, then the bytes; a list as its
// number, then each item in ascending order of the number it is ordered by,
// that number first: keys by scheme, each then its bytes; members by id, each
// then its keys.
pub struct Statement;

// The two lists a statement carries: a holder's keys, ordered by scheme, and
// an epoch's members, ordered by id.
enum Listed<'a> {
    Keys(&'a [Key]),
    Members(&'a [Member]),
}

impl Statement {
    #[must_use]
    pub fn of(subject: &Subject) -> Vec<u8> {
        let (name, parts) = match subject {
            Subject::Claim { kind, digest, slot } => (
                0x01,
                [Self::number(*kind), Self::bytes(digest)]
                    .into_iter()
                    .chain(slot.map(Self::number))
                    .collect(),
            ),
            Subject::EpochSet {
                epoch,
                members,
                group_key,
            } => (
                0x02,
                [Self::number(*epoch), Self::list(&Listed::Members(members))]
                    .into_iter()
                    .chain(group_key.iter().flat_map(|key| {
                        [
                            Self::number(key.scheme),
                            Self::bytes(&key.bytes),
                            Self::number(key.threshold),
                        ]
                    }))
                    .collect(),
            ),
            Subject::Credential {
                epoch,
                newcomer,
                keys,
            } => (
                0x03,
                vec![
                    Self::number(*epoch),
                    Self::number(*newcomer),
                    Self::list(&Listed::Keys(keys)),
                ],
            ),
        };
        let mut statement = b"padrino".to_vec();
        statement.push(name);
        statement.extend(parts.concat());
        statement
    }

    fn bytes(bytes: &[u8]) -> Vec<u8> {
        [Self::number(bytes.len() as u64), bytes.to_vec()].concat()
    }

    fn list(listed: &Listed) -> Vec<u8> {
        let mut items: Vec<(u64, Vec<u8>)> = match listed {
            Listed::Keys(keys) => keys
                .iter()
                .map(|key| (key.scheme, Self::bytes(&key.bytes)))
                .collect(),
            Listed::Members(members) => members
                .iter()
                .map(|member| (member.id, Self::list(&Listed::Keys(&member.keys))))
                .collect(),
        };
        items.sort_by_key(|(ordered_by, _)| *ordered_by);
        let mut written = Self::number(items.len() as u64);
        for (ordered_by, then) in items {
            written.extend(Self::number(ordered_by));
            written.extend(then);
        }
        written
    }

    fn number(number: u64) -> Vec<u8> {
        number.to_be_bytes().to_vec()
    }
}

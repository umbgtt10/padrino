// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::key::Key;
use crate::member::Member;
use crate::rejection::Rejection;
use crate::rows::repeats::Repeats;
use crate::warrants::evidence::Evidence;

// What a command's own form decides, before the books (§8 to §13), each part in
// the matrix's order: members -- none, a member repeated, a scheme some
// member's keys repeat -- keys, a scheme repeated, and evidence -- no
// signature, a signer repeated.
pub struct FormRows;

impl FormRows {
    pub fn evidence(evidence: &Evidence) -> Result<(), Rejection> {
        let Evidence::Individual { signatures } = evidence;
        if signatures.is_empty() {
            return Err(Rejection::NoSignatures);
        }
        match Repeats::lowest(signatures.iter().map(|signature| signature.signer)) {
            Some(signer) => Err(Rejection::RepeatedSigner { signer }),
            None => Ok(()),
        }
    }

    pub fn keys(keys: &[Key]) -> Result<(), Rejection> {
        Self::scheme_rejected(Self::lowest_repeated_scheme(keys))
    }

    pub fn members(members: &[Member]) -> Result<(), Rejection> {
        if members.is_empty() {
            return Err(Rejection::NoMembers);
        }
        if let Some(member) = Repeats::lowest(members.iter().map(|member| member.id)) {
            return Err(Rejection::RepeatedMember { member });
        }
        Self::scheme_rejected(
            members
                .iter()
                .filter_map(|member| Self::lowest_repeated_scheme(&member.keys))
                .min(),
        )
    }

    fn lowest_repeated_scheme(keys: &[Key]) -> Option<u64> {
        Repeats::lowest(keys.iter().map(|key| key.scheme))
    }

    fn scheme_rejected(lowest: Option<u64>) -> Result<(), Rejection> {
        lowest.map_or(Ok(()), |scheme| Err(Rejection::RepeatedScheme { scheme }))
    }
}

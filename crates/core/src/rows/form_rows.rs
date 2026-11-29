// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::key::Key;
use crate::member::Member;
use crate::rejection::Rejection;
use crate::rows::repeats::Repeats;
use crate::warrants::evidence::Evidence;
use crate::warrants::share::Share;

// What a command's own form decides, before the books (§8 to §13), each part in
// the matrix's order: members -- none, a member repeated, a scheme some
// member's keys repeat -- keys, a scheme repeated, and evidence -- no
// signature or an aggregate of no signer, a signer repeated; a threshold
// signature names none, so neither applies to it.
pub struct FormRows;

impl FormRows {
    pub fn evidence(evidence: &Evidence) -> Result<(), Rejection> {
        let named: Vec<u64> = match evidence {
            Evidence::Individual { signatures } => signatures
                .iter()
                .map(|signature| signature.signer)
                .collect(),
            Evidence::Aggregate { signers, .. } => signers.clone(),
            Evidence::Threshold { .. } => return Ok(()),
        };
        if named.is_empty() {
            return Err(Rejection::NoSignatures);
        }
        match Repeats::lowest(named) {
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

    // A combination's shares: none, or a signer repeated (§13).
    pub fn shares(shares: &[Share]) -> Result<(), Rejection> {
        if shares.is_empty() {
            return Err(Rejection::NoSignatures);
        }
        Repeats::lowest(shares.iter().map(|share| share.signer))
            .map_or(Ok(()), |signer| Err(Rejection::RepeatedSigner { signer }))
    }

    fn lowest_repeated_scheme(keys: &[Key]) -> Option<u64> {
        Repeats::lowest(keys.iter().map(|key| key.scheme))
    }

    fn scheme_rejected(lowest: Option<u64>) -> Result<(), Rejection> {
        lowest.map_or(Ok(()), |scheme| Err(Rejection::RepeatedScheme { scheme }))
    }
}

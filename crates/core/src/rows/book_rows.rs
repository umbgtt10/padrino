// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::member::Member;
use crate::registry::books::Books;
use crate::registry::epoch_record::EpochRecord;
use crate::rejection::Rejection;
use crate::warrants::root::Root;

// What the books decide, after a command's form and before its evidence (§8 to
// §14), each command's rows in the matrix's order. At the top of u64 no epoch
// follows the latest (§10).
pub struct BookRows<'a> {
    books: &'a Books,
}

impl<'a> BookRows<'a> {
    #[must_use]
    pub fn new(books: &'a Books) -> Self {
        Self { books }
    }

    pub fn certifying(&self, epoch: u64, root: Root, members: &[Member]) -> Result<(), Rejection> {
        match self.books.latest() {
            Some(latest) if latest.checked_add(1) != Some(epoch) => {
                return Err(Rejection::NotTheNextEpoch { latest });
            }
            None if root == Root::Chain => return Err(Rejection::NoPrecedingEpoch),
            _ => {}
        }
        self.revoked_member(members.iter().map(|member| member.id))
    }

    pub fn founding(&self, members: &[Member]) -> Result<(), Rejection> {
        Self::rejected_if(self.books.latest().is_some(), Rejection::AlreadyFounded)?;
        self.revoked_member(members.iter().map(|member| member.id))
    }

    pub fn held(&self, epoch: u64) -> Result<&'a EpochRecord, Rejection> {
        self.books.epoch(epoch).ok_or(Rejection::EpochNotHeld)
    }

    pub fn presenting(&self, epoch: u64, newcomer: u64) -> Result<(), Rejection> {
        let record = self.held(epoch)?;
        self.revoked_member([newcomer])?;
        Self::rejected_if(
            record.members.iter().any(|member| member.id == newcomer),
            Rejection::AlreadyAMember,
        )
    }

    pub fn revoking(&self, member: u64) -> Result<(), Rejection> {
        self.lowest_revoked([member])
            .map_or(Ok(()), |_| Err(Rejection::AlreadyRevoked))
    }

    pub fn trusting(&self, authority: u64) -> Result<(), Rejection> {
        Self::rejected_if(
            self.books.is_trusted(authority),
            Rejection::AuthorityAlreadyTrusted,
        )
    }

    fn lowest_revoked(&self, ids: impl IntoIterator<Item = u64>) -> Option<u64> {
        ids.into_iter()
            .filter(|id| self.books.is_revoked(*id))
            .min()
    }

    fn rejected_if(applies: bool, rejection: Rejection) -> Result<(), Rejection> {
        if applies { Err(rejection) } else { Ok(()) }
    }

    // The lowest of the ids revoked, if any, as the member a rejection names.
    fn revoked_member(&self, ids: impl IntoIterator<Item = u64>) -> Result<(), Rejection> {
        self.lowest_revoked(ids)
            .map_or(Ok(()), |member| Err(Rejection::RevokedMember { member }))
    }
}

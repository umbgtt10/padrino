// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::member::Member;
use crate::registry::books::Books;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::group_key::GroupKey;
use crate::rejection::Rejection;
use crate::rows::signer_set::SignerSet;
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

    // Under the chain, the evidence is checked against the epoch before, the
    // latest; under the authority, against the authorities.
    // A group key brought must be the one a transcript holds for the epoch,
    // if one does.
    pub fn certifying(
        &self,
        epoch: u64,
        root: Root,
        members: &[Member],
        group_key: Option<&GroupKey>,
    ) -> Result<SignerSet<'a>, Rejection> {
        if let Some(latest) = self.books.latest() {
            self.following(latest, epoch)?;
        }
        let set = match (root, self.books.latest()) {
            (Root::Chain, None) => return Err(Rejection::NoPrecedingEpoch),
            (Root::Chain, Some(latest)) => {
                SignerSet::Epoch(self.books.epoch(latest).expect("the latest epoch is held"))
            }
            (Root::Authority, _) => SignerSet::Authorities,
        };
        let pending = self.books.pending(epoch);
        Self::rejected_if(
            group_key.is_some_and(|brought| pending.is_some_and(|held| held != brought)),
            Rejection::GroupKeyContested,
        )?;
        self.revoked_member(members.iter().map(|member| member.id))?;
        Ok(set)
    }

    pub fn founding(&self, members: &[Member]) -> Result<(), Rejection> {
        Self::rejected_if(self.books.latest().is_some(), Rejection::AlreadyFounded)?;
        self.revoked_member(members.iter().map(|member| member.id))
    }

    pub fn held(&self, epoch: u64) -> Result<&'a EpochRecord, Rejection> {
        self.books.epoch(epoch).ok_or(Rejection::EpochNotHeld)
    }

    // Under the chain, the evidence is checked against the epoch presented in;
    // under the authority, against the authorities.
    pub fn presenting(
        &self,
        epoch: u64,
        newcomer: u64,
        root: Root,
    ) -> Result<SignerSet<'a>, Rejection> {
        let record = self.held(epoch)?;
        self.revoked_member([newcomer])?;
        Self::rejected_if(
            record.members.iter().any(|member| member.id == newcomer),
            Rejection::AlreadyAMember,
        )?;
        Ok(match root {
            Root::Authority => SignerSet::Authorities,
            Root::Chain => SignerSet::Epoch(record),
        })
    }

    pub fn revoking(&self, member: u64) -> Result<(), Rejection> {
        self.lowest_revoked([member])
            .map_or(Ok(()), |_| Err(Rejection::AlreadyRevoked))
    }

    // A transcript is for an epoch that may follow the latest, run by the
    // latest's members, recorded once.
    pub fn transcribing(&self, epoch: u64) -> Result<&'a EpochRecord, Rejection> {
        let latest = self.books.latest().ok_or(Rejection::NoPrecedingEpoch)?;
        self.following(latest, epoch)?;
        Self::rejected_if(
            self.books.pending(epoch).is_some(),
            Rejection::TranscriptAlreadyRecorded,
        )?;
        self.held(latest)
    }

    pub fn trusting(&self, authority: u64) -> Result<(), Rejection> {
        Self::rejected_if(
            self.books.is_trusted(authority),
            Rejection::AuthorityAlreadyTrusted,
        )
    }

    // Whether the epoch may follow the latest (§5): the next, or, given
    // ascending epochs, any above it. At the top of u64 none may.
    fn following(&self, latest: u64, epoch: u64) -> Result<(), Rejection> {
        if self.books.ascends() {
            Self::rejected_if(epoch <= latest, Rejection::NotAboveTheLatest { latest })
        } else {
            Self::rejected_if(
                latest.checked_add(1) != Some(epoch),
                Rejection::NotTheNextEpoch { latest },
            )
        }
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

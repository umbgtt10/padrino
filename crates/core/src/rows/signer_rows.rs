// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::failure::Failure;
use crate::key::Key;
use crate::member::Member;
use crate::registry::books::Books;
use crate::rows::signer_set::SignerSet;

// What the evidence's signers answer, whatever its shape (§7): a signer
// outside the set; a signer revoked, when the set is an epoch's; a signer
// holding no key in its signature's scheme -- each failing with the lowest at
// fault. A signer's key in a scheme, for the verifier.
pub struct SignerRows<'a> {
    books: &'a Books,
    set: SignerSet<'a>,
}

impl<'a> SignerRows<'a> {
    #[must_use]
    pub fn new(books: &'a Books, set: SignerSet<'a>) -> Self {
        Self { books, set }
    }

    #[must_use]
    pub fn key(&self, signer: u64, scheme: u64) -> Option<&'a Key> {
        self.members()
            .iter()
            .find(|member| member.id == signer)
            .and_then(|member| member.keys.iter().find(|key| key.scheme == scheme))
    }

    // Each signer named, with the scheme its signature is in.
    pub fn keyed(&self, named: &[(u64, u64)]) -> Result<(), Failure> {
        named
            .iter()
            .filter(|(signer, scheme)| self.key(*signer, *scheme).is_none())
            .map(|(signer, _)| *signer)
            .min()
            .map_or(Ok(()), |signer| Err(Failure::KeyNotHeld { signer }))
    }

    pub fn known(&self, signers: &[u64]) -> Result<(), Failure> {
        let members = self.members();
        signers
            .iter()
            .copied()
            .filter(|signer| !members.iter().any(|member| member.id == *signer))
            .min()
            .map_or(Ok(()), |signer| Err(Failure::UnknownSigner { signer }))
    }

    pub fn unrevoked(&self, signers: &[u64]) -> Result<(), Failure> {
        let an_epoch_s = matches!(self.set, SignerSet::Epoch(_));
        signers
            .iter()
            .copied()
            .filter(|signer| an_epoch_s && self.books.is_revoked(*signer))
            .min()
            .map_or(Ok(()), |signer| Err(Failure::SignerRevoked { signer }))
    }

    fn members(&self) -> &'a [Member] {
        match self.set {
            SignerSet::Authorities => self.books.authorities(),
            SignerSet::Epoch(record) => &record.members,
        }
    }
}

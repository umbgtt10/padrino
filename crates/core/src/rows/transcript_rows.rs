// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::registry::books::Books;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::group_key::GroupKey;
use crate::rows::signer_rows::SignerRows;
use crate::rows::signer_set::SignerSet;
use crate::traits::key_generations::KeyGenerations;
use crate::verification::capabilities::Capabilities;
use crate::verification::verifier::Verifier;

// What a transcript decides, after the books (§10), in the matrix's order: its
// scheme not injected for key generations, a member of the epoch that ran it
// holding no key in that scheme, and a transcript yielding no group key given
// those members' keys, in ascending order of their ids. Otherwise the group key
// it yields, in its scheme.
pub struct TranscriptRows<'a> {
    books: &'a Books,
    capabilities: &'a Capabilities,
}

impl<'a> TranscriptRows<'a> {
    #[must_use]
    pub fn new(books: &'a Books, capabilities: &'a Capabilities) -> Self {
        Self {
            books,
            capabilities,
        }
    }

    pub fn yielded(
        &self,
        record: &EpochRecord,
        scheme: u64,
        transcript: &[u8],
    ) -> Result<GroupKey, Failure> {
        let generations = Verifier::first(
            &self.capabilities.generations,
            scheme,
            KeyGenerations::scheme,
        )
        .ok_or(Failure::SchemeNotInjected { scheme })?;
        let signers = SignerRows::new(self.books, SignerSet::Epoch(record));
        let pairs: Vec<(u64, u64)> = record
            .members
            .iter()
            .map(|member| (member.id, scheme))
            .collect();
        signers.keyed(&pairs)?;
        let keys: Vec<&[u8]> = record
            .members
            .iter()
            .filter_map(|member| signers.key(member.id, scheme))
            .map(|key| key.bytes.as_slice())
            .collect();
        generations
            .group_key(&keys, transcript)
            .map(|(bytes, threshold)| GroupKey {
                scheme,
                bytes,
                threshold,
            })
            .ok_or(Failure::TranscriptInvalid)
    }
}

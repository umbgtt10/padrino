// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::registry::books::Books;
use crate::registry::epoch_record::EpochRecord;
use crate::rows::signer_rows::SignerRows;
use crate::rows::signer_set::SignerSet;
use crate::verification::capabilities::Capabilities;
use crate::verification::verifier::Verifier;
use crate::warrants::share::Share;

// What a combination of shares decides, after the books (§13), in the
// matrix's order: a signer outside the epoch, a signer revoked, no group key,
// its scheme not injected, a member holding no key in it, a share that does
// not verify under its member's key, fewer shares than the group key's
// threshold. Otherwise the shares combine, in ascending order of signer, to the
// threshold signature the capability makes of them.
pub struct ShareRows<'a> {
    books: &'a Books,
    capabilities: &'a Capabilities,
}

impl<'a> ShareRows<'a> {
    #[must_use]
    pub fn new(books: &'a Books, capabilities: &'a Capabilities) -> Self {
        Self {
            books,
            capabilities,
        }
    }

    pub fn combined(
        &self,
        record: &EpochRecord,
        statement: &[u8],
        shares: &[Share],
    ) -> Result<Vec<u8>, Failure> {
        let signers = SignerRows::new(self.books, SignerSet::Epoch(record));
        let named: Vec<u64> = shares.iter().map(|share| share.signer).collect();
        signers.known(&named)?;
        signers.unrevoked(&named)?;
        let group = record.group_key.as_ref().ok_or(Failure::NoGroupKey)?;
        let thresholds = Verifier::new(self.capabilities).threshold(group).ok_or(
            Failure::SchemeNotInjected {
                scheme: group.scheme,
            },
        )?;
        let pairs: Vec<(u64, u64)> = named.iter().map(|signer| (*signer, group.scheme)).collect();
        signers.keyed(&pairs)?;
        let mut ascending: Vec<&Share> = shares.iter().collect();
        ascending.sort_by_key(|share| share.signer);
        if let Some(share) = ascending.iter().find(|share| {
            signers
                .key(share.signer, group.scheme)
                .is_some_and(|key| !thresholds.verifies_share(&key.bytes, statement, &share.bytes))
        }) {
            return Err(Failure::SignatureInvalid {
                signer: share.signer,
            });
        }
        if (shares.len() as u64) < group.threshold {
            return Err(Failure::RuleNotMet {
                signers: shares.len() as u64,
            });
        }
        let bytes: Vec<&[u8]> = ascending
            .iter()
            .map(|share| share.bytes.as_slice())
            .collect();
        Ok(thresholds.combine(&group.bytes, statement, &bytes))
    }
}

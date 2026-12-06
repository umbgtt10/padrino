// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::registry::books::Books;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::group_key::GroupKey;
use crate::rows::ascending::Ascending;
use crate::rows::signer_rows::SignerRows;
use crate::rows::signer_set::SignerSet;
use crate::traits::decryption_shares::DecryptionShares;
use crate::traits::threshold_signatures::ThresholdSignatures;
use crate::verification::capabilities::Capabilities;
use crate::verification::verifier::Verifier;
use crate::warrants::share::Share;

// What members' shares decide, after the books (§13), in the matrix's order: a
// signer outside the epoch, a signer revoked, no group key, its scheme not
// injected for the shares' kind, a member holding no key in it, a share that
// does not verify under its member's key, fewer shares than the group key's
// threshold. Otherwise a threshold signature's shares combine, in ascending
// order of signer, to the signature the capability makes of them; decryption
// shares answer their signers, ascending.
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
        let (group, thresholds, ascending) = self.checked(
            record,
            shares,
            |group| {
                Verifier::first(
                    &self.capabilities.thresholds,
                    group.scheme,
                    ThresholdSignatures::scheme,
                )
            },
            |thresholds, key, share| thresholds.verifies_share(key, statement, share),
        )?;
        let bytes: Vec<&[u8]> = ascending
            .iter()
            .map(|share| share.bytes.as_slice())
            .collect();
        Ok(thresholds.combine(&group.bytes, statement, &bytes))
    }

    pub fn decrypted(
        &self,
        record: &EpochRecord,
        ciphertext: &[u8],
        shares: &[Share],
    ) -> Result<Vec<u64>, Failure> {
        let (_, _, ascending) = self.checked(
            record,
            shares,
            |group| {
                Verifier::first(
                    &self.capabilities.decryptions,
                    group.scheme,
                    DecryptionShares::scheme,
                )
            },
            |decryptions, key, share| decryptions.verifies(key, ciphertext, share),
        )?;
        Ok(ascending.iter().map(|share| share.signer).collect())
    }

    // The shares checked in the matrix's order, each under its member's key by
    // the capability found for the group key's scheme: the group key, that
    // capability, and the shares in ascending order of signer.
    fn checked<'r, 's, C: ?Sized>(
        &self,
        record: &'r EpochRecord,
        shares: &'s [Share],
        found: impl FnOnce(&GroupKey) -> Option<&'a C>,
        verifies: impl Fn(&C, &[u8], &[u8]) -> bool,
    ) -> Result<(&'r GroupKey, &'a C, Vec<&'s Share>), Failure> {
        let signers = SignerRows::new(self.books, SignerSet::Epoch(record));
        let named: Vec<u64> = shares.iter().map(|share| share.signer).collect();
        signers.known(&named)?;
        signers.unrevoked(&named)?;
        let group = record.group_key.as_ref().ok_or(Failure::NoGroupKey)?;
        let capability = found(group).ok_or(Failure::SchemeNotInjected {
            scheme: group.scheme,
        })?;
        let pairs: Vec<(u64, u64)> = named.iter().map(|signer| (*signer, group.scheme)).collect();
        signers.keyed(&pairs)?;
        let ascending: Vec<&Share> =
            Ascending::sorted(shares.iter().collect(), |share| share.signer);
        if let Some(share) = ascending.iter().find(|share| {
            signers
                .key(share.signer, group.scheme)
                .is_some_and(|key| !verifies(capability, &key.bytes, &share.bytes))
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
        Ok((group, capability, ascending))
    }
}

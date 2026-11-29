// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::registry::books::Books;
use crate::rows::signer_set::SignerSet;
use crate::verification::capabilities::Capabilities;
use crate::verification::keyed_signature::KeyedSignature;
use crate::verification::verifier::Verifier;
use crate::warrants::evidence::Evidence;
use crate::warrants::signature::Signature;

// What the evidence itself decides, after the books (§7), in the matrix's
// order -- a signer outside the set, a signer revoked when the set is an
// epoch's, a scheme not injected, a key not held in a signature's scheme, a
// signature that does not verify -- each naming the lowest signer or scheme at
// fault. Evidence holding answers the signers behind it, ascending. Nothing is
// verified until every earlier row has passed, and evidence seen before -- held
// on by a claim kept -- is not verified again (§13).
pub struct EvidenceRows<'a> {
    books: &'a Books,
    capabilities: &'a Capabilities,
}

impl<'a> EvidenceRows<'a> {
    #[must_use]
    pub fn new(books: &'a Books, capabilities: &'a Capabilities) -> Self {
        Self {
            books,
            capabilities,
        }
    }

    pub fn check(
        &self,
        evidence: &Evidence,
        set: SignerSet,
        statement: &[u8],
        seen: bool,
    ) -> Result<Vec<u64>, Failure> {
        let Evidence::Individual { signatures } = evidence;
        let (members, an_epoch_s) = match set {
            SignerSet::Authorities => (self.books.authorities(), false),
            SignerSet::Epoch(record) => (record.members.as_slice(), true),
        };
        let verifier = Verifier::new(self.capabilities);
        let holder = |signer: u64| members.iter().find(|member| member.id == signer);
        let key = |signature: &Signature| {
            holder(signature.signer).and_then(|member| {
                member
                    .keys
                    .iter()
                    .find(|key| key.scheme == signature.scheme)
            })
        };
        if let Some(signer) =
            Self::lowest_signer(signatures, |signature| holder(signature.signer).is_none())
        {
            return Err(Failure::UnknownSigner { signer });
        }
        if let Some(signer) = Self::lowest_signer(signatures, |signature| {
            an_epoch_s && self.books.is_revoked(signature.signer)
        }) {
            return Err(Failure::SignerRevoked { signer });
        }
        if let Some(scheme) = signatures
            .iter()
            .map(|signature| signature.scheme)
            .filter(|scheme| !verifier.injects(*scheme))
            .min()
        {
            return Err(Failure::SchemeNotInjected { scheme });
        }
        if let Some(signer) = Self::lowest_signer(signatures, |signature| key(signature).is_none())
        {
            return Err(Failure::KeyNotHeld { signer });
        }
        let keyed: Vec<KeyedSignature> = signatures
            .iter()
            .filter_map(|signature| {
                key(signature).map(|key| KeyedSignature {
                    signer: signature.signer,
                    scheme: signature.scheme,
                    key: &key.bytes,
                    bytes: &signature.bytes,
                })
            })
            .collect();
        if !seen && let Some(signer) = verifier.failing(statement, &keyed) {
            return Err(Failure::SignatureInvalid { signer });
        }
        let mut signers: Vec<u64> = signatures
            .iter()
            .map(|signature| signature.signer)
            .collect();
        signers.sort_unstable();
        Ok(signers)
    }

    fn lowest_signer(
        signatures: &[Signature],
        at_fault: impl Fn(&Signature) -> bool,
    ) -> Option<u64> {
        signatures
            .iter()
            .filter(|signature| at_fault(signature))
            .map(|signature| signature.signer)
            .min()
    }
}

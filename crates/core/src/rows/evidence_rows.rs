// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::registry::books::Books;
use crate::registry::epoch_record::EpochRecord;
use crate::rows::rule_rows::RuleRows;
use crate::rows::signer_rows::SignerRows;
use crate::rows::signer_set::SignerSet;
use crate::traits::aggregate_signatures::AggregateSignatures;
use crate::traits::threshold_signatures::ThresholdSignatures;
use crate::verification::capabilities::Capabilities;
use crate::verification::keyed_signature::KeyedSignature;
use crate::verification::verifier::Verifier;
use crate::warrants::evidence::Evidence;
use crate::warrants::rule::Rule;
use crate::warrants::signature::Signature;

// What the evidence itself decides, after the books (§7), in the matrix's
// order, each shape its own way. Individual signatures and an aggregate: a
// signer outside the set, a signer revoked when the set is an epoch's, a
// scheme not injected for the shape, a key not held, a signature or the
// aggregate not verifying -- then the rule, over the signers behind it. A
// threshold signature: no group key to be under, its scheme not injected, the
// rule against the group key's threshold, then the signature itself. Evidence
// holding answers the signers behind it, ascending -- none behind a threshold
// signature. Nothing is verified until every earlier row has passed, and
// evidence seen before -- held on by a claim kept -- is not verified again
// (§13).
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
        rule: Rule,
        set: SignerSet,
        statement: &[u8],
        seen: bool,
    ) -> Result<Vec<u64>, Failure> {
        let signers = SignerRows::new(self.books, set);
        let verifier = Verifier::new(self.capabilities);
        match evidence {
            Evidence::Individual { signatures } => {
                Self::individual(&signers, &verifier, signatures, statement, seen)?;
                Self::ascending(signatures.iter().map(|signature| signature.signer), rule)
            }
            Evidence::Aggregate {
                scheme,
                signers: named,
                signature,
            } => {
                signers.known(named)?;
                signers.unrevoked(named)?;
                let aggregates = Verifier::first(
                    &self.capabilities.aggregates,
                    *scheme,
                    AggregateSignatures::scheme,
                )
                .ok_or(Failure::SchemeNotInjected { scheme: *scheme })?;
                let pairs: Vec<(u64, u64)> =
                    named.iter().map(|signer| (*signer, *scheme)).collect();
                signers.keyed(&pairs)?;
                let mut ascending = named.clone();
                ascending.sort_unstable();
                let keys: Vec<&[u8]> = ascending
                    .iter()
                    .filter_map(|signer| {
                        signers
                            .key(*signer, *scheme)
                            .map(|key| key.bytes.as_slice())
                    })
                    .collect();
                if !seen && !aggregates.verifies(&keys, statement, signature) {
                    return Err(Failure::AggregateInvalid);
                }
                Self::ascending(ascending.into_iter(), rule)
            }
            Evidence::Threshold { signature } => {
                let SignerSet::Epoch(EpochRecord {
                    group_key: Some(group),
                    ..
                }) = set
                else {
                    return Err(Failure::NoGroupKey);
                };
                let thresholds = Verifier::first(
                    &self.capabilities.thresholds,
                    group.scheme,
                    ThresholdSignatures::scheme,
                )
                .ok_or(Failure::SchemeNotInjected {
                    scheme: group.scheme,
                })?;
                RuleRows::met_by_threshold(rule, group.threshold)?;
                if !seen && !thresholds.verifies(&group.bytes, statement, signature) {
                    return Err(Failure::ThresholdInvalid);
                }
                Ok(Vec::new())
            }
        }
    }

    // The signers behind the evidence, ascending, once its rule is met.
    fn ascending(signers: impl Iterator<Item = u64>, rule: Rule) -> Result<Vec<u64>, Failure> {
        let mut ascending: Vec<u64> = signers.collect();
        ascending.sort_unstable();
        RuleRows::met(rule, &ascending)?;
        Ok(ascending)
    }

    // Individual signatures: their signers known and unrevoked, their schemes
    // injected, their keys held, each verified -- unless seen before.
    fn individual(
        signers: &SignerRows,
        verifier: &Verifier,
        signatures: &[Signature],
        statement: &[u8],
        seen: bool,
    ) -> Result<(), Failure> {
        let named: Vec<u64> = signatures
            .iter()
            .map(|signature| signature.signer)
            .collect();
        signers.known(&named)?;
        signers.unrevoked(&named)?;
        if let Some(scheme) = signatures
            .iter()
            .map(|signature| signature.scheme)
            .filter(|scheme| !verifier.injects(*scheme))
            .min()
        {
            return Err(Failure::SchemeNotInjected { scheme });
        }
        let pairs: Vec<(u64, u64)> = signatures
            .iter()
            .map(|signature| (signature.signer, signature.scheme))
            .collect();
        signers.keyed(&pairs)?;
        let keyed: Vec<KeyedSignature> = signatures
            .iter()
            .filter_map(|signature| {
                signers
                    .key(signature.signer, signature.scheme)
                    .map(|key| KeyedSignature {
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
        Ok(())
    }
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::instance_id::InstanceId;
use crate::key::Key;
use crate::member::Member;
use crate::registry::admission::Admission;
use crate::registry::backing::Backing;
use crate::registry::certification::Certification;
use crate::registry::checkpoint::Checkpoint;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::equivocation::Equivocation;
use crate::registry::verified_book::VerifiedBook;
use crate::registry::verified_claim::VerifiedClaim;
use crate::warrants::claim::Claim;
use crate::warrants::evidence::Evidence;

// The books (§5), and the count of the calls they answered: the authorities,
// the epochs, the admissions, the revocations and the verified claims, each kept in canonical order
// as it is changed -- holders by id, keys by scheme, signers ascending -- so a
// checkpoint is the books as they are. The epochs held are consecutive, held in
// ascending order, so the latest is the last.
pub struct Books {
    instance: InstanceId,
    authorities: Vec<Member>,
    epochs: Vec<EpochRecord>,
    admissions: Vec<Admission>,
    revoked: BTreeSet<u64>,
    retention: Option<u64>,
    verified: Vec<KeptClaim>,
    next_receipt: u64,
}

impl Books {
    #[must_use]
    pub fn new(instance: InstanceId, retention: Option<u64>) -> Self {
        Self {
            instance,
            authorities: Vec::new(),
            epochs: Vec::new(),
            admissions: Vec::new(),
            revoked: BTreeSet::new(),
            retention,
            verified: Vec::new(),
            next_receipt: 1,
        }
    }

    #[must_use]
    pub fn authorities(&self) -> &[Member] {
        &self.authorities
    }

    #[must_use]
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            instance: self.instance,
            authorities: self.authorities.clone(),
            epochs: self.epochs.clone(),
            admissions: self.admissions.clone(),
            revoked: self.revoked.iter().copied().collect(),
            verified: self.retention.map(|retention| VerifiedBook {
                retention,
                claims: self
                    .verified
                    .iter()
                    .map(|kept| kept.claim.clone())
                    .collect(),
            }),
            next_receipt: self.next_receipt,
        }
    }

    pub fn count_call(&mut self) -> u64 {
        let number = self.next_receipt;
        self.next_receipt += 1;
        number
    }

    #[must_use]
    pub fn epoch(&self, epoch: u64) -> Option<&EpochRecord> {
        self.epochs.iter().find(|record| record.epoch == epoch)
    }

    // Each signer behind two or more claims kept of the kind and slot whose
    // digests differ, ascending, with those digests ascending (§13).
    #[must_use]
    pub fn equivocations(&self, kind: u64, slot: u64) -> Vec<Equivocation> {
        let mut signed: BTreeMap<u64, BTreeSet<&[u8]>> = BTreeMap::new();
        for kept in &self.verified {
            let claim = &kept.claim.claim;
            if claim.kind == kind && claim.slot == Some(slot) {
                for signer in &kept.claim.signers {
                    signed.entry(*signer).or_default().insert(&claim.digest);
                }
            }
        }
        signed
            .into_iter()
            .filter(|(_, digests)| digests.len() > 1)
            .map(|(signer, digests)| Equivocation {
                signer,
                digests: digests.into_iter().map(<[u8]>::to_vec).collect(),
            })
            .collect()
    }

    pub fn hold(&mut self, record: EpochRecord) {
        let certification = match record.certification {
            Certification::Certified(backing) => Certification::Certified(Self::ascending(backing)),
            Certification::Founded => Certification::Founded,
        };
        self.epochs.push(EpochRecord {
            epoch: record.epoch,
            members: Self::by_id(record.members),
            group_key: record.group_key,
            certification,
        });
    }

    #[must_use]
    pub fn is_revoked(&self, member: u64) -> bool {
        self.revoked.contains(&member)
    }

    #[must_use]
    pub fn is_trusted(&self, authority: u64) -> bool {
        self.authorities
            .iter()
            .any(|trusted| trusted.id == authority)
    }

    // A claim held, kept with the evidence it was held on, when there is a
    // retention and none alike is kept; the oldest forgotten past the retention.
    pub fn keep(&mut self, claim: VerifiedClaim, evidence: &Evidence) {
        let Some(retention) = self.retention else {
            return;
        };
        if self.verified.iter().any(|kept| kept.claim == claim) {
            return;
        }
        self.verified.push(KeptClaim {
            claim,
            evidence: evidence.clone(),
        });
        let excess = self
            .verified
            .len()
            .saturating_sub(usize::try_from(retention).unwrap_or(usize::MAX));
        self.verified.drain(..excess);
    }

    #[must_use]
    pub fn latest(&self) -> Option<u64> {
        self.epochs.last().map(|record| record.epoch)
    }

    pub fn record(&mut self, admission: Admission) {
        self.admissions.push(Admission {
            keys: Self::by_scheme(admission.keys),
            backing: Self::ascending(admission.backing),
            ..admission
        });
    }

    pub fn revoke(&mut self, member: u64) {
        self.revoked.insert(member);
    }

    // Whether a claim kept was held on this very evidence, signature for
    // signature, in the epoch and for the claim given.
    #[must_use]
    pub fn seen(&self, epoch: u64, claim: &Claim, evidence: &Evidence) -> bool {
        self.verified.iter().any(|kept| {
            kept.claim.epoch == epoch && kept.claim.claim == *claim && kept.evidence == *evidence
        })
    }

    pub fn trust(&mut self, authority: Member) {
        let at = self
            .authorities
            .partition_point(|trusted| trusted.id < authority.id);
        self.authorities.insert(
            at,
            Member {
                id: authority.id,
                keys: Self::by_scheme(authority.keys),
            },
        );
    }

    fn ascending(backing: Backing) -> Backing {
        let mut signers = backing.signers;
        signers.sort_unstable();
        Backing { signers, ..backing }
    }

    // Holders by id, each with its keys by scheme.
    fn by_id(holders: Vec<Member>) -> Vec<Member> {
        let mut holders: Vec<Member> = holders
            .into_iter()
            .map(|holder| Member {
                id: holder.id,
                keys: Self::by_scheme(holder.keys),
            })
            .collect();
        holders.sort_by_key(|holder| holder.id);
        holders
    }

    fn by_scheme(mut keys: Vec<Key>) -> Vec<Key> {
        keys.sort_by_key(|key| key.scheme);
        keys
    }
}

// A claim kept, with the evidence it was held on: what lets evidence seen
// twice be verified once (§13).
struct KeptClaim {
    pub claim: VerifiedClaim,
    pub evidence: Evidence,
}

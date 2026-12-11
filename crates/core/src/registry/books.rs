// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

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
use crate::registry::group_key::GroupKey;
use crate::registry::transcript::Transcript;
use crate::registry::verified_book::VerifiedBook;
use crate::registry::verified_claim::VerifiedClaim;
use crate::rows::ascending::Ascending;
use crate::warrants::claim::Claim;
use crate::warrants::evidence::Evidence;

// The books (§5), and the count of the calls they answered: the authorities,
// the epochs, the admissions, the revocations, the transcripts and the verified
// claims, each kept in canonical order as it is changed -- holders by id, keys
// by scheme, signers ascending -- so a checkpoint is the books as they are. The
// epochs held are consecutive, or, given ascending epochs, ascending with gaps,
// held in ascending order either way, so the latest is the last; the
// transcripts, each for an epoch above the latest, are held by epoch. The
// epochs, the admissions and the verified claims are each kept under the bound
// the instance was given for them, the oldest forgotten past it -- the latest
// epoch never.
pub struct Books {
    instance: InstanceId,
    authorities: Vec<Member>,
    epochs: Vec<EpochRecord>,
    admissions: Vec<Admission>,
    admissions_bound: Option<u64>,
    ascending_epochs: bool,
    epochs_bound: Option<u64>,
    revoked: Vec<u64>,
    retention: Option<u64>,
    verified: Vec<KeptClaim>,
    transcripts: Vec<Transcript>,
    next_receipt: u64,
}

impl Books {
    #[must_use]
    pub fn new(
        instance: InstanceId,
        retention: Option<u64>,
        admissions_bound: Option<u64>,
        ascending_epochs: bool,
        epochs_bound: Option<u64>,
    ) -> Self {
        Self {
            instance,
            authorities: Vec::new(),
            epochs: Vec::new(),
            admissions: Vec::new(),
            admissions_bound,
            ascending_epochs,
            epochs_bound,
            revoked: Vec::new(),
            retention,
            verified: Vec::new(),
            transcripts: Vec::new(),
            next_receipt: 1,
        }
    }

    // Whether the epochs ascend with gaps, rather than one at a time (§5).
    #[must_use]
    pub fn ascends(&self) -> bool {
        self.ascending_epochs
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
            admissions_bound: self.admissions_bound,
            ascending_epochs: self.ascending_epochs,
            epochs_bound: self.epochs_bound,
            revoked: self.revoked.clone(),
            verified: self.retention.map(|retention| VerifiedBook {
                retention,
                claims: self
                    .verified
                    .iter()
                    .map(|kept| kept.claim.clone())
                    .collect(),
            }),
            transcripts: self.transcripts.clone(),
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
        let mut signed: Vec<(u64, &[u8])> = Vec::new();
        for kept in &self.verified {
            let claim = &kept.claim.claim;
            if claim.kind == kind && claim.slot == Some(slot) {
                for signer in &kept.claim.signers {
                    signed.push((*signer, &claim.digest));
                }
            }
        }
        let mut found = Vec::new();
        for places in
            Ascending::places(&signed, |pair| pair.0).chunk_by(|one, other| one.0 == other.0)
        {
            found.extend(Self::equivocation(&signed, places));
        }
        found
    }

    // An epoch held, taking the group key a transcript held for it and
    // forgetting those held for an epoch below it, which no certification can
    // take now; the oldest epoch forgotten past the epochs bound, if any.
    pub fn hold(&mut self, record: EpochRecord) {
        self.transcripts
            .retain(|transcript| transcript.epoch > record.epoch);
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
        if let Some(bound) = self.epochs_bound {
            self.epochs
                .drain(..Self::excess(self.epochs.len(), bound.max(1)));
        }
    }

    #[must_use]
    pub fn is_revoked(&self, member: u64) -> bool {
        self.revoked.binary_search(&member).is_ok()
    }

    #[must_use]
    pub fn is_trusted(&self, authority: u64) -> bool {
        self.authorities
            .iter()
            .any(|trusted| trusted.id == authority)
    }

    // A claim held, kept with the evidence it was held on when none alike is
    // kept; the oldest forgotten past the retention. Books with no retention
    // keep at most none, as a retention of 0 does -- and are never handed a
    // claim, since its record is made only when they retain.
    pub fn keep(&mut self, claim: VerifiedClaim, evidence: &Evidence) {
        if self.verified.iter().any(|kept| kept.claim == claim) {
            return;
        }
        self.verified.push(KeptClaim {
            claim,
            evidence: evidence.clone(),
        });
        self.verified
            .drain(..Self::excess(self.verified.len(), self.retention.unwrap_or(0)));
    }

    #[must_use]
    pub fn latest(&self) -> Option<u64> {
        self.epochs.last().map(|record| record.epoch)
    }

    // The group key a transcript holds for the epoch.
    #[must_use]
    pub fn pending(&self, epoch: u64) -> Option<&GroupKey> {
        self.transcripts
            .iter()
            .find(|transcript| transcript.epoch == epoch)
            .map(|transcript| &transcript.group_key)
    }

    // A credential's admission, after those before it; the oldest forgotten
    // past the admissions bound, when there is one.
    pub fn record(&mut self, admission: Admission) {
        self.admissions.push(Admission {
            keys: Self::by_scheme(admission.keys),
            backing: Self::ascending(admission.backing),
            ..admission
        });
        if let Some(bound) = self.admissions_bound {
            self.admissions
                .drain(..Self::excess(self.admissions.len(), bound));
        }
    }

    // Whether the books keep a claim at all: a retention above 0. Asked before a
    // claim's record is made, so books that keep none never pay for one.
    #[must_use]
    pub fn retains(&self) -> bool {
        self.retention.is_some_and(|most| most > 0)
    }

    // A member revoked, in its place among those revoked before, ascending,
    // the list grown by the one alone; a member revoked already is refused
    // before it reaches the books.
    pub fn revoke(&mut self, member: u64) {
        self.revoked.reserve_exact(1);
        self.revoked.insert(
            self.revoked.partition_point(|revoked| *revoked < member),
            member,
        );
    }

    // Whether a claim kept was held on this very evidence, signature for
    // signature, in the epoch and for the claim given.
    #[must_use]
    pub fn seen(&self, epoch: u64, claim: &Claim, evidence: &Evidence) -> bool {
        self.verified.iter().any(|kept| {
            kept.claim.epoch == epoch && kept.claim.claim == *claim && kept.evidence == *evidence
        })
    }

    // A group key held for the epoch, until the epoch is held.
    pub fn transcribe(&mut self, epoch: u64, group_key: GroupKey) {
        self.transcripts.reserve_exact(1);
        self.transcripts.insert(
            self.transcripts
                .partition_point(|transcript| transcript.epoch < epoch),
            Transcript { epoch, group_key },
        );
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
        let holders: Vec<Member> = holders
            .into_iter()
            .map(|holder| Member {
                id: holder.id,
                keys: Self::by_scheme(holder.keys),
            })
            .collect();
        Ascending::sorted(holders, |holder| holder.id)
    }

    fn by_scheme(keys: Vec<Key>) -> Vec<Key> {
        Ascending::sorted(keys, |key| key.scheme)
    }

    // A signer's digests, each once, ascending -- an equivocation when there are
    // two or more.
    fn equivocation(signed: &[(u64, &[u8])], places: &[(u64, usize)]) -> Option<Equivocation> {
        let mut digests: Vec<&[u8]> = Vec::with_capacity(places.len());
        for (_, place) in places {
            let digest = signed[*place].1;
            digests.insert(digests.partition_point(|held| *held < digest), digest);
        }
        digests.dedup();
        (digests.len() > 1).then(|| Equivocation {
            signer: places[0].0,
            digests: digests.into_iter().map(<[u8]>::to_vec).collect(),
        })
    }

    // How many of a book's entries, the oldest first, lie past the most it
    // keeps.
    fn excess(held: usize, most: u64) -> usize {
        held.saturating_sub(usize::try_from(most).unwrap_or(usize::MAX))
    }
}

// A claim kept, with the evidence it was held on: what lets evidence seen
// twice be verified once (§13).
struct KeptClaim {
    pub claim: VerifiedClaim,
    pub evidence: Evidence,
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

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

// The books (§5), and the count of the calls they answered: the authorities,
// the epochs, the admissions and the revocations, each kept in canonical order
// as it is changed -- holders by id, keys by scheme, signers ascending -- so a
// checkpoint is the books as they are. The epochs held are consecutive, held in
// ascending order, so the latest is the last.
pub struct Books {
    instance: InstanceId,
    authorities: Vec<Member>,
    epochs: Vec<EpochRecord>,
    admissions: Vec<Admission>,
    revoked: BTreeSet<u64>,
    next_receipt: u64,
}

impl Books {
    #[must_use]
    pub fn new(instance: InstanceId) -> Self {
        Self {
            instance,
            authorities: Vec::new(),
            epochs: Vec::new(),
            admissions: Vec::new(),
            revoked: BTreeSet::new(),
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

    pub fn hold(&mut self, record: EpochRecord) {
        let certification = match record.certification {
            Certification::Certified(backing) => Certification::Certified(Self::ascending(backing)),
            Certification::Founded => Certification::Founded,
        };
        self.epochs.push(EpochRecord {
            epoch: record.epoch,
            members: Self::by_id(record.members),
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

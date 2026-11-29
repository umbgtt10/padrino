// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::registry::checkpoint::Checkpoint;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::equivocation::Equivocation;
use crate::registry::group_key::GroupKey;
use crate::rejection::Rejection;

// What happened (§3): a past participle when a command takes effect or a query
// is answered; EvidenceFailed when the evidence does not make it hold;
// CommandRejected when it could not be asked. It says what happened, never what
// was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    AuthorityTrusted,
    EpochFounded,
    EpochCertified,
    NewcomerAdmitted,
    MemberRevoked,
    ClaimHeld { signers: Vec<u64> },
    EpochShown { record: EpochRecord },
    BooksShown { checkpoint: Checkpoint },
    EquivocationsShown { equivocations: Vec<Equivocation> },
    SharesCombined { signature: Vec<u8> },
    TranscriptRecorded { group_key: GroupKey },
    DecryptionSharesChecked { signers: Vec<u64> },
    EvidenceFailed(Failure),
    CommandRejected(Rejection),
}

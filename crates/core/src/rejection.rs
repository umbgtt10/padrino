// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Why a command could not be asked: its form is wrong, or it contradicts the
// books (§3). Where one names a member, a scheme or a signer, it is the lowest
// at fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    NoMembers,
    RepeatedMember { member: u64 },
    RepeatedScheme { scheme: u64 },
    NoSignatures,
    RepeatedSigner { signer: u64 },
    AuthorityAlreadyTrusted,
    AlreadyFounded,
    NotTheNextEpoch { latest: u64 },
    NotAboveTheLatest { latest: u64 },
    NoPrecedingEpoch,
    TranscriptAlreadyRecorded,
    GroupKeyContested,
    EpochNotHeld,
    RevokedMember { member: u64 },
    AlreadyAMember,
    AlreadyRevoked,
}

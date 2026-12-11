// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::key::Key;
use crate::member::Member;
use crate::registry::group_key::GroupKey;
use crate::warrants::claim::Claim;
use crate::warrants::evidence::Evidence;
use crate::warrants::rule::Rule;
use crate::warrants::share::Share;
use crate::warrants::warrant::Warrant;

// Every call (§3, §8 to §15): imperative, each answered by a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    TrustAuthority {
        authority: u64,
        keys: Vec<Key>,
    },
    FoundEpoch {
        epoch: u64,
        members: Vec<Member>,
        group_key: Option<GroupKey>,
    },
    CertifyEpoch {
        epoch: u64,
        members: Vec<Member>,
        group_key: Option<GroupKey>,
        warrant: Warrant,
    },
    PresentCredential {
        newcomer: u64,
        keys: Vec<Key>,
        epoch: u64,
        warrant: Warrant,
    },
    RevokeMember {
        member: u64,
    },
    VerifyClaim {
        epoch: u64,
        claim: Claim,
        rule: Rule,
        evidence: Evidence,
    },
    VerifyAuthorityClaim {
        claim: Claim,
        rule: Rule,
        evidence: Evidence,
    },
    ShowEpoch {
        epoch: u64,
    },
    ShowEquivocations {
        kind: u64,
        slot: u64,
    },
    CombineShares {
        epoch: u64,
        claim: Claim,
        shares: Vec<Share>,
    },
    RecordTranscript {
        epoch: u64,
        scheme: u64,
        transcript: Vec<u8>,
    },
    CheckDecryptionShares {
        epoch: u64,
        ciphertext: Vec<u8>,
        shares: Vec<Share>,
    },
    ShowBooks,
}

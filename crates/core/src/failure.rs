// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Why evidence does not make what it backs hold (§7): the first fault in the
// matrix's order, naming the lowest signer or scheme at fault -- or, once every
// signature is genuine, the rule not met: the number behind a quorum short, the
// signer a rule names and the evidence lacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    UnknownSigner { signer: u64 },
    SignerRevoked { signer: u64 },
    SchemeNotInjected { scheme: u64 },
    KeyNotHeld { signer: u64 },
    SignatureInvalid { signer: u64 },
    RuleNotMet { signers: u64 },
    NamedSignerAbsent { signer: u64 },
    NoGroupKey,
    AggregateInvalid,
    ThresholdInvalid,
    TranscriptInvalid,
}

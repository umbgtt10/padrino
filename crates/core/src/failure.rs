// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Why evidence does not make what it backs hold (§7): the first fault in the
// matrix's order, naming the lowest signer or scheme at fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    UnknownSigner { signer: u64 },
    SignerRevoked { signer: u64 },
    SchemeNotInjected { scheme: u64 },
    KeyNotHeld { signer: u64 },
    SignatureInvalid { signer: u64 },
}

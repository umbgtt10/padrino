// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// What evidence must show once every signature in it is genuine (§7): at least
// one signature; at least a number of signers -- a quorum; or one signer named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    AnyMember,
    AtLeast { signers: u64 },
    Named { signer: u64 },
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A signer behind two or more claims kept of one kind and slot whose digests
// differ (§13): the signer, and those digests, each once, ascending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Equivocation {
    pub signer: u64,
    pub digests: Vec<Vec<u8>>,
}

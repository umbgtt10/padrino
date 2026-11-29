// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A signature evidence carries: its signer's id, the scheme it is in, and its
// bytes (§7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub signer: u64,
    pub scheme: u64,
    pub bytes: Vec<u8>,
}

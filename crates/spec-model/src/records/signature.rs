// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A signature made by one signer (§7): the signer's id, a scheme and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub signer: u64,
    pub scheme: u64,
    pub bytes: Vec<u8>,
}

// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A public key (§4): a scheme, never interpreted, and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub scheme: u64,
    pub bytes: Vec<u8>,
}

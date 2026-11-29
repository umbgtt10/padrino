// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// A public key: the scheme it is in, a number padrino never interprets, and its
// bytes (§4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub scheme: u64,
    pub bytes: Vec<u8>,
}

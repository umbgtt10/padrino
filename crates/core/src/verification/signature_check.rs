// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// One signature for a batch to check: the key's bytes, the statement and the
// signature's bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignatureCheck<'a> {
    pub key: &'a [u8],
    pub statement: &'a [u8],
    pub signature: &'a [u8],
}

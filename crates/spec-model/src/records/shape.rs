// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::records::signature::Signature;

// A command's evidence, read in its shape (§7, §13): individual signatures; an
// aggregate over its signers' keys in one scheme; a threshold signature under
// a group key; or the shares a combination is asked of, each a signer and its
// bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Individual(Vec<Signature>),
    Aggregate {
        scheme: u64,
        signers: Vec<u64>,
        signature: Vec<u8>,
    },
    Threshold(Vec<u8>),
    Shares(Vec<(u64, Vec<u8>)>),
}

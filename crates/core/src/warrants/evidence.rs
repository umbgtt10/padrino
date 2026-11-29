// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::warrants::signature::Signature;

// Signatures, in one of the shapes the specification names (§7); 0.2.0 names
// one, signatures each made by one signer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    Individual { signatures: Vec<Signature> },
}

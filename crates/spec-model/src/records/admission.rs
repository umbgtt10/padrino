// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::records::backing::Backing;
use crate::records::credential_answer::CredentialAnswer;
use crate::records::key::Key;

// A credential presented and its answer (§11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admission {
    pub newcomer: u64,
    pub epoch: u64,
    pub keys: Vec<Key>,
    pub backing: Backing,
    pub answer: CredentialAnswer,
}

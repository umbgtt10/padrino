// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::backing::Backing;
use crate::credential_answer::CredentialAnswer;
use crate::key::Key;

// A credential presented and its answer (§11): the newcomer, the epoch it was
// presented in, its keys by scheme, its backing and its answer. An admission
// makes no one a member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admission {
    pub newcomer: u64,
    pub epoch: u64,
    pub keys: Vec<Key>,
    pub backing: Backing,
    pub answer: CredentialAnswer,
}

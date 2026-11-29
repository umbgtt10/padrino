// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::failure::Failure;

// A credential's answer, as its admission records it (§11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialAnswer {
    Admitted,
    Refused(Failure),
}

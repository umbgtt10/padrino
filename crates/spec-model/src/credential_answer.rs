// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serde_json::Value;

// A credential's answer (§11): admitted, or refused for its evidence's failure,
// the failure as the specification writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CredentialAnswer {
    Admitted,
    Refused(Value),
}

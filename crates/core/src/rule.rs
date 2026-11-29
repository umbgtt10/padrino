// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// What evidence must show once every signature in it is genuine (§7); 0.2.0
// names one, at least one signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    AnyMember,
}

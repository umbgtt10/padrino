// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Where a warrant's evidence is checked (§7): against the authorities, or
// against an epoch's members -- the chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    Authority,
    Chain,
}

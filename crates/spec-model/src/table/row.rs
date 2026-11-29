// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;

// A row of the decision table (§3): its id, the output it answers, and the
// rejection or failure that output carries, where it carries one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub output: String,
    pub reason: Option<String>,
}

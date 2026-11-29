// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::registry::epoch_record::EpochRecord;

// The signers evidence is checked against, as the root says (§7): the
// authorities, or an epoch's members -- the one set a revocation counts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignerSet<'a> {
    Authorities,
    Epoch(&'a EpochRecord),
}

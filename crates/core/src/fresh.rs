// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::instance_id::InstanceId;

// What a fresh instance is created with (§2): its instance id; optionally a
// retention, the most verified claims it keeps -- none kept without one; and
// optionally an admissions bound, the most admissions it keeps -- every one
// kept without one; from 0.7.0, whether its epochs ascend -- certified with
// gaps between them, consecutive without -- and optionally an epochs bound,
// the most epochs it holds -- every one held without one. It trusts no
// authority, holds no epoch, has recorded no admission, revoked no member and
// kept no claim, and its first receipt is number 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fresh {
    pub instance: InstanceId,
    pub retention: Option<u64>,
    pub admissions_bound: Option<u64>,
    pub ascending_epochs: bool,
    pub epochs_bound: Option<u64>,
}
